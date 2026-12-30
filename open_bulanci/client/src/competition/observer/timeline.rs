use super::{cues, Cue};
use bulanci_core::arena::{net, Frame, Phase, HZ};
use std::collections::VecDeque;
use std::sync::Arc;
use std::time::Duration;

const TICK_RATE: u64 = HZ as u64;
const HISTORY: u64 = 20 * TICK_RATE;
pub(super) const PRE_ROLL: u64 = 3 * TICK_RATE;
pub(super) const POST_ROLL: u64 = TICK_RATE;
const QUARTER_SPEEDS: [u8; 5] = [1, 2, 4, 8, 16];
const UNITS_PER_TICK: u128 = 4 * Duration::from_secs(1).as_nanos();
const NORMAL: usize = 2;
const SLOW: usize = 1;

struct Snapshot {
    frame: Frame,
    sounds: Box<[net::Sound]>,
}

#[derive(Clone, Default)]
struct Tape {
    frames: VecDeque<Arc<Snapshot>>,
    cues: VecDeque<Cue>,
}

impl Tape {
    fn bounds(&self) -> (u64, u64) {
        let tick = |s: &Arc<Snapshot>| u64::from(s.frame.tick);
        (
            self.frames.front().map_or(0, tick),
            self.frames.back().map_or(0, tick),
        )
    }

    fn push(&mut self, frame: &Frame, sounds: &[net::Sound]) {
        let now = u64::from(frame.tick);
        if self
            .frames
            .back()
            .is_some_and(|last| last.frame.tick == frame.tick)
        {
            self.frames.pop_back();
            while self.cues.back().is_some_and(|cue| cue.tick == now) {
                self.cues.pop_back();
            }
        }
        let first = now.saturating_sub(HISTORY);
        while self
            .frames
            .front()
            .is_some_and(|f| u64::from(f.frame.tick) < first)
        {
            self.frames.pop_front();
        }
        while self.cues.front().is_some_and(|cue| cue.tick < first) {
            self.cues.pop_front();
        }
        self.cues.extend(cues(frame));
        self.frames.push_back(Arc::new(Snapshot {
            frame: frame.clone(),
            sounds: sounds.into(),
        }));
    }
}

struct Playback {
    tape: Tape,
    cursor: u128,
    blended: Option<Frame>,
    paused: bool,
    rate: usize,
    highlight: Option<Cue>,
}

impl Playback {
    fn tick(&self) -> u64 {
        (self.cursor / UNITS_PER_TICK) as u64
    }

    fn index(&self) -> usize {
        self.tape
            .frames
            .partition_point(|f| u64::from(f.frame.tick) <= self.tick())
            .saturating_sub(1)
    }

    fn seek(&mut self, target: u64) {
        let (first, last) = self.tape.bounds();
        self.cursor = u128::from(target.clamp(first, last)) * UNITS_PER_TICK;
        self.highlight = None;
        self.blended = None;
    }

    fn sample(&mut self) {
        let index = self.index();
        let frames = &self.tape.frames;
        let (Some(a), Some(b)) = (frames.get(index), frames.get(index + 1)) else {
            self.blended = None;
            return;
        };
        let (a, b) = (&a.frame, &b.frame);
        let span = b.tick - a.tick;
        let offset = self.cursor - u128::from(a.tick) * UNITS_PER_TICK;
        if offset == 0
            || span > 2 * net::SNAPSHOT_INTERVAL
            || a.phase != Phase::Live
            || b.phase != Phase::Live
        {
            self.blended = None;
            return;
        }
        if self.blended.as_ref().is_none_or(|f| f.tick != a.tick) {
            self.blended = Some(a.clone());
        }
        let alpha = offset as f64 / (f64::from(span) * UNITS_PER_TICK as f64);
        if let Some(view) = &mut self.blended {
            net::interpolate(view, a, b, alpha, None);
        }
    }
}

#[derive(Default)]
pub(super) struct Timeline {
    live: Tape,
    replay: Option<Playback>,
}

impl Timeline {
    pub fn push(&mut self, frame: &Frame, sounds: &[net::Sound]) {
        if self.live.frames.is_empty() {
            self.live();
        }
        self.live.push(frame, sounds);
    }
    pub fn witnessed(&self, cue: &Cue) -> bool {
        self.live
            .frames
            .iter()
            .rev()
            .map(|s| &s.frame)
            .take_while(|frame| u64::from(frame.tick) >= cue.tick.saturating_sub(PRE_ROLL))
            .any(|frame| {
                frame
                    .player(cue.subject)
                    .is_some_and(|p| p.visible && p.connected)
            })
    }

    fn tape(&self) -> &Tape {
        self.replay.as_ref().map_or(&self.live, |p| &p.tape)
    }

    pub fn frame(&self) -> Option<&Frame> {
        match &self.replay {
            Some(p) => p
                .blended
                .as_ref()
                .or_else(|| p.tape.frames.get(p.index()).map(|s| &s.frame)),
            None => self.latest(),
        }
    }

    pub fn latest(&self) -> Option<&Frame> {
        self.live.frames.back().map(|s| &s.frame)
    }

    pub fn review_frames(
        &self,
        after: u32,
        through: u32,
    ) -> impl Iterator<Item = (&Frame, &[net::Sound])> {
        let frames = &self.tape().frames;
        let start = frames.partition_point(|s| s.frame.tick <= after);
        frames
            .range(start..)
            .take_while(move |s| s.frame.tick <= through)
            .map(|s| (&s.frame, s.sounds.as_ref()))
    }

    pub fn cues(&self) -> &VecDeque<Cue> {
        &self.tape().cues
    }

    pub fn history(&self, start: u32, end: u32) -> impl Iterator<Item = &Frame> {
        let frames = &self.tape().frames;
        let first = frames.partition_point(|s| s.frame.tick < start);
        frames
            .range(first..)
            .take_while(move |s| s.frame.tick <= end)
            .map(|s| &s.frame)
    }

    pub fn bounds(&self) -> (u64, u64) {
        self.tape().bounds()
    }

    pub fn paused(&self) -> bool {
        self.replay.as_ref().is_some_and(|p| p.paused)
    }

    pub fn rate(&self) -> Option<f64> {
        self.replay
            .as_ref()
            .map(|p| f64::from(QUARTER_SPEEDS[p.rate]) / 4.)
    }

    pub fn highlight(&self) -> Option<Cue> {
        self.replay.as_ref()?.highlight
    }

    fn pin(&mut self) -> &mut Playback {
        self.replay.get_or_insert_with(|| Playback {
            cursor: u128::from(self.live.bounds().1) * UNITS_PER_TICK,
            tape: self.live.clone(),
            blended: None,
            paused: true,
            rate: NORMAL,
            highlight: None,
        })
    }

    pub fn instant(&mut self, cue: Option<Cue>) {
        let p = self.pin();
        let end = cue.map_or_else(|| p.tape.bounds().1, |cue| cue.tick);
        p.seek(end.saturating_sub(PRE_ROLL));
        p.rate = SLOW;
        p.paused = false;
        p.highlight = cue;
    }

    pub fn live(&mut self) {
        self.replay = None;
    }

    pub fn toggle(&mut self) {
        if let Some(p) = &mut self.replay {
            p.paused = !p.paused;
        } else {
            self.pin();
        }
    }

    pub fn speed(&mut self, delta: isize) {
        if self.replay.is_none() {
            let p = self.pin();
            p.seek(p.tape.bounds().1.saturating_sub(PRE_ROLL));
            p.paused = false;
        }
        let p = self.pin();
        p.rate = p
            .rate
            .saturating_add_signed(delta)
            .min(QUARTER_SPEEDS.len() - 1);
    }

    pub fn scrub(&mut self, position: f64) {
        let p = self.pin();
        let (first, last) = p.tape.bounds();
        p.seek(first + ((last - first) as f64 * position.clamp(0., 1.)).round() as u64);
        p.paused = true;
    }

    pub fn skip(&mut self, seconds: i64) {
        let p = self.pin();
        p.seek(p.tick().saturating_add_signed(seconds * TICK_RATE as i64));
    }

    pub fn step(&mut self, delta: isize) {
        let p = self.pin();
        let i = p
            .index()
            .saturating_add_signed(delta)
            .min(p.tape.frames.len().saturating_sub(1));
        if let Some(f) = p.tape.frames.get(i) {
            p.seek(f.frame.tick.into());
        }
        p.paused = true;
    }

    pub fn update(&mut self, dt: Duration) {
        let Some(p) = self.replay.as_mut().filter(|p| !p.paused) else {
            return;
        };
        p.cursor += dt.as_nanos() * u128::from(HZ) * u128::from(QUARTER_SPEEDS[p.rate]);
        let (_, end) = p.tape.bounds();
        let stop = match p.highlight {
            Some(cue) => end
                .min(cue.tick.saturating_add(POST_ROLL))
                .saturating_add(TICK_RATE / 5),
            None => end,
        };
        if p.cursor > u128::from(stop) * UNITS_PER_TICK {
            self.live();
        } else {
            p.sample();
        }
    }
}
