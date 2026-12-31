use super::{
    cues,
    dashboard::TRACK,
    timeline::{POST_ROLL, PRE_ROLL},
    Cue, Frame, KeyCode, Observer, Timeline,
};
use bulanci_core::arena::HZ;
use std::collections::BTreeMap;

#[derive(Clone, Copy)]
pub(super) struct Recording {
    pub total: u32,
    pub quarters: u8,
    pub paused: bool,
    pub seek: Option<u32>,
}

#[derive(Default)]
pub(super) struct Highlights {
    events: BTreeMap<u64, Cue>,
    pub bar: BTreeMap<i32, Cue>,
    pub pending: Option<(u32, Cue)>,
}

impl Highlights {
    pub fn adjacent(&self, now: u64, back: bool) -> Option<Cue> {
        if back {
            self.events.range(..now).next_back()
        } else {
            self.events.range(now + 1..).next()
        }
        .map(|(_, cue)| *cue)
    }

    pub fn nearest(&self, x: i32) -> Option<Cue> {
        self.bar
            .range(x - 4..=x + 4)
            .min_by_key(|(pos, _)| pos.abs_diff(x))
            .map(|(_, cue)| *cue)
    }
}

impl Observer {
    pub fn restart_recording(&mut self, previous: &mut Self, total: u32) {
        self.set_recording(total);
        if previous.recording.is_some_and(|tape| tape.total == total) {
            self.highlights = std::mem::take(&mut previous.highlights);
            self.highlights.pending = None;
            self.browser = std::mem::take(&mut previous.browser);
        }
    }

    pub fn showing_results(&self) -> bool {
        self.at_end() && !self.browsing() && self.recording.is_some_and(|tape| tape.seek.is_none())
    }

    pub fn index_recording(&mut self, frame: &Frame) {
        let Some(tape) = self.recording else {
            return;
        };
        self.browser.index(frame);
        let Some(cue) = cues(frame).max_by_key(|cue| cue.other.is_none()) else {
            return;
        };
        self.highlights.events.insert(cue.tick, cue);
        let x = (cue.tick * TRACK as u64 / u64::from(tape.total.max(1))) as i32;
        let marker = self.highlights.bar.entry(x).or_insert(cue);
        if marker.other.is_some() {
            *marker = cue;
        }
    }

    pub(super) fn highlight(&mut self, cue: Cue) {
        if let Some(tape) = self.recording {
            let (first, last) = self.timeline.bounds();
            if first > cue.tick.saturating_sub(PRE_ROLL) || cue.tick > last {
                let target = (cue.tick + POST_ROLL).min(u64::from(tape.total)) as u32;
                self.request_seek(target);
                self.highlights.pending = Some((target, cue));
                return;
            }
        }
        self.replay(Some(cue));
    }

    pub fn set_recording(&mut self, total: u32) {
        if self.recording.is_none_or(|tape| tape.total != total) {
            self.highlights = Highlights::default();
            self.browser = Default::default();
        }
        self.recording
            .get_or_insert(Recording {
                total,
                quarters: 4,
                paused: false,
                seek: None,
            })
            .total = total;
    }

    pub fn reset_timeline(&mut self) {
        self.timeline = Timeline::default();
        self.director.resume();
        if let Some(tape) = self.recording.as_mut() {
            tape.seek = None;
        }
    }

    pub fn take_seek(&mut self) -> Option<u32> {
        self.recording.as_mut()?.seek.take()
    }

    pub fn playback_speed(&self) -> u8 {
        if self.reviewing() || self.at_end() {
            return 0;
        }
        self.recording
            .map_or(4, |r| if r.paused { 0 } else { r.quarters })
    }

    pub(super) fn at_end(&self) -> bool {
        self.recording.is_some_and(|r| {
            !self.reviewing()
                && r.seek
                    .or_else(|| self.frame().map(|f| f.tick))
                    .is_some_and(|t| t >= r.total)
        })
    }

    pub(super) fn request_seek(&mut self, tick: u32) {
        if let Some(tape) = self.recording.as_mut() {
            self.highlights.pending = None;
            tape.seek = Some(tick.min(tape.total));
            self.timeline.live();
            self.director.resume();
        }
    }

    pub(super) fn recording_key(&mut self, key: KeyCode) -> bool {
        use KeyCode::*;
        let Some(tape) = self.recording else {
            return false;
        };
        let now = tape
            .seek
            .or_else(|| self.frame().map(|f| f.tick))
            .unwrap_or_default();
        let review = self.reviewing();
        let control = self.recording.as_mut().unwrap();
        let target = match key {
            Home => 0,
            End => tape.total,
            ArrowLeft => now.saturating_sub(3 * HZ),
            ArrowRight => now.saturating_add(3 * HZ),
            _ if review => return false,
            Space if now >= tape.total => {
                control.paused = false;
                0
            }
            Space => {
                control.paused = !control.paused;
                return true;
            }
            Comma | Period => {
                control.paused = true;
                if key == Comma {
                    now.saturating_sub(1)
                } else {
                    now.saturating_add(1)
                }
            }
            BracketLeft | BracketRight => {
                control.quarters = if key == BracketLeft {
                    (control.quarters / 2).max(1)
                } else {
                    (control.quarters * 2).min(16)
                };
                return true;
            }
            _ => return false,
        };
        self.request_seek(target);
        true
    }
}
