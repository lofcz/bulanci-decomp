use super::motion::{Motion, Prediction};
use crate::arena::{Hud, PlayerFrames};
use crate::audio::AudioFrame;
use crate::input::{ButtonChange, CommandButtons, Input};
use crate::menus::{LocalPlayer, MatchSetup, Mode};
use crate::network::NetworkClient;
use anyhow::{ensure, Context, Result};
use bulanci_core::engine::TICK_RATE;
use bulanci_core::levels::{LevelSource, LevelState};
use bulanci_core::lockstep::{
    AuthoritativeFrame, Authority, Command, InputFrame, MatchConfig, Phase, Predictor, RosterEntry,
    Snapshot, StateHash, HISTORY_TICKS, MAX_PLAYERS,
};
use bulanci_core::replay::{Replay, ReplayPlayer, REPLAY_PART_TICKS};
use bulanci_core::{FrameInputs, RoundMode, RoundRules, WorldState};
use std::sync::Arc;
use std::time::Duration;
use winit::keyboard::KeyCode;

const SECOND: u64 = 1_000_000_000;
const LONG_FRAME: Duration = Duration::from_millis(250);
const SEEK_BUDGET: Duration = Duration::from_millis(6);

#[derive(Default)]
struct Ticker {
    credit: u64,
}

impl Ticker {
    fn accumulate(&mut self, delta: Duration, speed: u64) -> usize {
        self.credit += delta.min(LONG_FRAME).as_nanos() as u64 * TICK_RATE * speed;
        let ticks = self.credit / SECOND;
        self.credit %= SECOND;
        ticks as usize
    }
}

struct Controls {
    slots: Vec<u8>,
    keys: Vec<[KeyCode; 6]>,
    buttons: Vec<CommandButtons>,
}

impl Controls {
    fn new(slots: Vec<u8>, players: &[LocalPlayer]) -> Result<Self> {
        ensure!(
            slots.len() == players.len(),
            "local controls do not match assigned slots"
        );
        let keys = players.iter().map(|p| p.keys).collect();
        Ok(Self {
            slots,
            keys,
            buttons: vec![CommandButtons::default(); players.len()],
        })
    }

    fn clear(&mut self) {
        for buttons in &mut self.buttons {
            buttons.cancel();
        }
    }

    fn begin<'a>(&mut self, input: Option<&'a Input>, blocked: bool) -> &'a [ButtonChange] {
        let Some(input) = input else {
            self.clear();
            return &[];
        };
        for (seat, (keys, buttons)) in self.keys.iter().zip(&mut self.buttons).enumerate() {
            buttons.begin(input, keys, seat == 0, blocked);
        }
        if blocked {
            &[]
        } else {
            &input.changes
        }
    }

    fn advance(&mut self, changes: &mut &[ButtonChange], until: Duration) {
        while let Some((&change, rest)) = changes.split_first() {
            if change.at > until {
                break;
            }
            for (seat, (keys, buttons)) in self.keys.iter().zip(&mut self.buttons).enumerate() {
                buttons.apply(change, keys, seat == 0);
            }
            *changes = rest;
        }
    }

    #[cfg(test)]
    fn latch(&mut self, input: Option<&Input>) {
        let mut events = self.begin(input, false);
        self.advance(&mut events, Duration::MAX);
    }

    fn frames(&mut self, tick: u64) -> impl Iterator<Item = InputFrame> + '_ {
        self.slots
            .iter()
            .zip(&mut self.buttons)
            .map(move |(&player, buttons)| {
                let [left, right, up, down, shoot, next_weapon] = buttons.sample();
                InputFrame {
                    tick,
                    player,
                    inputs: FrameInputs {
                        up,
                        down,
                        left,
                        right,
                        shoot,
                        next_weapon,
                    },
                }
            })
    }
}

pub fn config(
    setup: &MatchSetup,
    source: &LevelSource,
    seed: u32,
    countdown: bool,
) -> Result<MatchConfig> {
    let rules = if setup.total == 1 {
        RoundRules::training()
    } else {
        let mode = match setup.mode {
            Mode::Kills => RoundMode::ScoreLimit,
            Mode::Lives => RoundMode::DeathLimit,
            Mode::Time => RoundMode::TimeLimit,
        };
        RoundRules {
            mode,
            limit: setup.limit,
            weapon_mode: setup.weapon_mode,
            ..RoundRules::default()
        }
    };
    let config = MatchConfig {
        capacity: setup.total,
        seed,
        rules,
        countdown,
        ..MatchConfig::for_source(source)?
    };
    config.validate()?;
    Ok(config)
}

enum Timeline {
    Local(Box<Authority>),
    Connected(Box<Predictor>),
    Playback(Box<ReplayPlayer>),
}

fn record_replay_scores(snapshot: &Snapshot, hud: &mut Hud) {
    if snapshot.phase != Phase::Lobby {
        hud.record_tick(&snapshot.simulation, snapshot.tick);
    }
}

pub struct Session {
    pub(super) hud: Hud,
    pub(super) seat_colors: [Option<u8>; MAX_PLAYERS as usize],
    timeline: Timeline,
    motion: Motion,
    recording: Option<Replay>,
    repair: Option<ReplayRepair>,
    finished_part: Option<Replay>,
    controls: Controls,
    ticker: Ticker,
    pub(super) scrubber: super::scrubber::Scrubber,
    replay_paused: bool,
    replay_speed: u64,
    pub(super) first_tick: u64,
    pub(super) tick_limit: Option<u64>,
    awaiting_snapshot: bool,
}

struct ReplayRepair {
    start: u64,
    prefix: Option<Replay>,
}

impl Session {
    fn remember_seats<'a>(
        colors: &mut [Option<u8>; MAX_PLAYERS as usize],
        roster: &'a [RosterEntry],
        commands: impl Iterator<Item = &'a Command>,
    ) {
        let joined = commands.filter_map(|command| match command {
            Command::Join(seat) => Some(seat),
            _ => None,
        });
        for seat in roster.iter().chain(joined) {
            if let Some(color) = colors.get_mut(seat.id as usize) {
                *color = Some(seat.team);
            }
        }
    }

    pub fn local(settings: &MatchSetup, config: MatchConfig, source: LevelSource) -> Result<Self> {
        let roster = settings
            .players
            .iter()
            .enumerate()
            .map(|(slot, player)| RosterEntry {
                id: slot as u8,
                name: player.name.clone(),
                team: player.color,
            })
            .collect();
        let simulation = config.simulation()?;
        let controls = Controls::new((0..config.capacity).collect(), &settings.players)?;
        let mut host = Authority::with_source(config, simulation, roster, source)?;
        let mut recording = Replay::new(host.snapshot());
        host.schedule(1, Command::Start)?;
        recording.record(host.advance()?)?;
        Ok(Self::new(
            Timeline::Local(Box::new(host)),
            Some(recording),
            controls,
            0,
        ))
    }

    fn replay_part_start(tick: u64) -> u64 {
        tick.saturating_sub(1) / REPLAY_PART_TICKS * REPLAY_PART_TICKS
    }

    pub fn online(snapshot: Snapshot, slots: &[u8], players: &[LocalPlayer]) -> Result<Self> {
        ensure!(
            slots
                .iter()
                .enumerate()
                .all(|(seat, id)| !slots[..seat].contains(id)
                    && snapshot.roster.iter().any(|entry| entry.id == *id)),
            "local controls require distinct active player slots"
        );
        let controls = Controls::new(slots.to_owned(), players)?;
        let first_tick = Self::replay_part_start(snapshot.tick);
        let recording = Replay::new(snapshot.clone());
        let mut peer = Predictor::new(snapshot)?;
        peer.set_local_player(*slots.first().context("missing local player slot")?)?;
        Ok(Self::new(
            Timeline::Connected(Box::new(peer)),
            Some(recording),
            controls,
            first_tick,
        ))
    }

    pub fn playback(replay: impl Into<Arc<Replay>>) -> Result<Self> {
        let mut player = replay.into().shared_player()?;
        while player.snapshot().phase == Phase::Lobby {
            ensure!(player.advance()?, "replay ends before the match starts");
        }
        let initial_tick = player.snapshot().tick;
        Ok(Self::new(
            Timeline::Playback(Box::new(player)),
            None,
            Controls::new(vec![], &[])?,
            initial_tick,
        ))
    }

    fn new(
        timeline: Timeline,
        recording: Option<Replay>,
        controls: Controls,
        first_tick: u64,
    ) -> Self {
        let mut hud = Hud::default();
        let mut motion = Motion::default();
        match &timeline {
            Timeline::Local(host) => hud.record_tick(host.simulation(), host.tick()),
            Timeline::Playback(player) => record_replay_scores(player.snapshot(), &mut hud),
            Timeline::Connected(peer) => {
                motion.reset(peer.confirmed_snapshot());
                hud.record_network_scores(peer);
            }
        }
        let mut seat_colors = Default::default();
        if let Some(replay) = &recording {
            Self::remember_seats(&mut seat_colors, &replay.initial.roster, std::iter::empty());
        }
        Self {
            hud,
            seat_colors,
            motion,
            timeline,
            recording,
            repair: None,
            finished_part: None,
            controls,
            ticker: Ticker::default(),
            scrubber: Default::default(),
            replay_paused: false,
            replay_speed: 1,
            first_tick,
            tick_limit: None,
            awaiting_snapshot: false,
        }
    }

    pub fn locals(&self) -> &[u8] {
        &self.controls.slots
    }
    pub(crate) fn age_prediction_errors(&mut self, elapsed: Duration) {
        if matches!(self.timeline, Timeline::Connected(_)) {
            self.motion.age_corrections(elapsed);
        }
    }

    pub(super) fn at_tick_limit(&self) -> bool {
        self.tick_limit
            .is_some_and(|tick| self.confirmed().0 >= tick)
    }

    pub(super) fn limit_checkpoint(&mut self) -> Result<()> {
        self.limit_checkpoint_from(None)
    }

    fn limit_checkpoint_from(&mut self, previous: Option<Snapshot>) -> Result<()> {
        let Some(limit) = self.tick_limit else {
            return Ok(());
        };
        if self.confirmed().0 <= limit || self.needs_history() {
            return Ok(());
        }
        let Timeline::Connected(peer) = &mut self.timeline else {
            return Ok(());
        };
        if self
            .finished_part
            .as_ref()
            .is_some_and(|part| (part.initial.tick..=part.last_tick()).contains(&limit))
        {
            self.recording = self.finished_part.take();
        }
        let replay = self
            .recording
            .as_mut()
            .filter(|r| (r.initial.tick..=r.last_tick()).contains(&limit))
            .with_context(|| format!("No match history for requested tick {limit}"))?;
        let end = (limit - replay.initial.tick) as usize;
        let start = previous.filter(|snapshot| {
            replay.frames[..end]
                .binary_search_by_key(&snapshot.tick, |frame| frame.tick)
                .is_ok_and(|index| replay.frames[index].hash == snapshot.hash)
        });
        let initial = if let Some(snapshot) = start {
            self.hud.rewind_scores();
            snapshot
        } else {
            self.hud = Hud::default();
            replay.initial.clone()
        };
        let begin = (initial.tick - replay.initial.tick) as usize;
        let mut restored = Predictor::new(initial)?;
        record_replay_scores(restored.confirmed_snapshot(), &mut self.hud);
        for frame in &replay.frames[begin..end] {
            restored.receive(frame.to_frame())?;
            record_replay_scores(restored.confirmed_snapshot(), &mut self.hud);
        }
        if let Some(&slot) = self.controls.slots.first() {
            restored.set_local_player(slot)?;
        }
        **peer = restored;
        replay.frames.truncate(end);
        self.first_tick = replay.initial.tick;
        self.motion.reset(peer.confirmed_snapshot());
        self.hud.record_network_scores(peer);
        Ok(())
    }

    pub(super) fn player_frames(&self) -> PlayerFrames {
        match &self.timeline {
            Timeline::Connected(peer) if !self.awaiting_snapshot && !self.at_tick_limit() => {
                self.motion.frames(peer, self.locals())
            }
            _ => Default::default(),
        }
    }

    #[cfg(test)]
    fn player_offsets(&self) -> [bulanci_core::Position; MAX_PLAYERS as usize] {
        let frames = self.player_frames();
        std::array::from_fn(|slot| {
            let Some(frame) = frames[slot] else {
                return Default::default();
            };
            let current = self.simulation().player(slot as u8).unwrap().pos;
            bulanci_core::Position::new(frame.position.x - current.x, frame.position.y - current.y)
        })
    }

    pub(super) fn network_peer(&self) -> Option<&Predictor> {
        match &self.timeline {
            Timeline::Connected(peer) => Some(peer),
            _ => None,
        }
    }

    pub(super) fn predicted_audio(&self) -> Option<(u64, &WorldState)> {
        self.network_peer().map(|peer| (peer.tick(), peer.world()))
    }

    pub(super) fn audio_source(&self) -> AudioFrame<'_> {
        if let Timeline::Connected(peer) = &self.timeline {
            AudioFrame::confirmed(peer.confirmed_snapshot())
        } else {
            AudioFrame::local(self.world(), self.level(), self.countdown())
        }
    }

    pub fn playback_active(&self) -> bool {
        matches!(self.timeline, Timeline::Playback(_))
    }
    pub(super) fn simulation(&self) -> &bulanci_core::engine::EngineSimulation {
        match &self.timeline {
            Timeline::Local(h) => h.simulation(),
            Timeline::Connected(p) => p.simulation(),
            Timeline::Playback(p) => &p.snapshot().simulation,
        }
    }
    pub fn world(&self) -> &WorldState {
        &self.simulation().state
    }
    pub fn level(&self) -> Option<&LevelState> {
        match &self.timeline {
            Timeline::Local(h) => h.level(),
            Timeline::Connected(p) => p.level(),
            Timeline::Playback(p) => p.snapshot().level.as_ref(),
        }
    }
    pub fn countdown(&self) -> Option<u8> {
        match &self.timeline {
            Timeline::Local(h) => h.countdown(),
            Timeline::Connected(p) => p.countdown(),
            Timeline::Playback(p) => p.snapshot().countdown(),
        }
    }
    pub fn complete(&self) -> bool {
        self.round_over() && !self.needs_history()
    }

    pub(super) fn round_over(&self) -> bool {
        match &self.timeline {
            Timeline::Local(h) => h.phase() == Phase::Ended,
            Timeline::Connected(p) => p.confirmed_snapshot().phase == Phase::Ended,
            Timeline::Playback(p) => p.finished(),
        }
    }
    pub fn confirmed(&self) -> (u64, StateHash) {
        match &self.timeline {
            Timeline::Local(h) => (h.tick(), h.hash()),
            Timeline::Connected(p) => (p.confirmed_tick(), p.confirmed_hash()),
            Timeline::Playback(p) => (p.snapshot().tick, p.snapshot().hash),
        }
    }
    pub fn replay_status(&self) -> Option<(u64, u64, bool, u64)> {
        match &self.timeline {
            Timeline::Playback(p) => Some((
                p.snapshot().tick,
                p.last_tick(),
                self.replay_paused,
                self.replay_speed,
            )),
            _ => None,
        }
    }
    fn begin_next_part(&mut self, checkpoint: Snapshot) -> Result<()> {
        let complete = !self.needs_history();
        let tick = checkpoint.tick;
        if let Some(recording) = &mut self.recording {
            let part = recording.continue_from(checkpoint)?;
            if complete {
                self.finished_part = Some(part);
            }
        } else {
            self.recording = Some(Replay::new(checkpoint));
        }
        self.first_tick = tick;
        Ok(())
    }

    fn part_end(&self) -> u64 {
        self.first_tick.saturating_add(REPLAY_PART_TICKS)
    }

    fn prepare_recording(&mut self) -> Result<()> {
        if self.confirmed().0 == self.part_end() {
            if let Timeline::Local(host) = &self.timeline {
                self.begin_next_part(host.snapshot())?;
            }
        }
        Ok(())
    }

    pub fn take_finished_part(&mut self) -> Option<Replay> {
        self.finished_part.take()
    }

    pub fn receive(
        &mut self,
        frame: AuthoritativeFrame,
        network: &mut NetworkClient,
    ) -> Result<()> {
        self.receive_frames([frame], network, |_| {})
    }

    pub(super) fn receive_frames(
        &mut self,
        frames: impl IntoIterator<Item = AuthoritativeFrame>,
        network: &mut NetworkClient,
        mut on_confirmed: impl FnMut(&Snapshot),
    ) -> Result<()> {
        if self.awaiting_snapshot {
            return Ok(());
        }
        let restoring = self.needs_history();
        let boundary = self.part_end();
        let Timeline::Connected(peer) = &mut self.timeline else {
            return Ok(());
        };
        let before = peer.confirmed_tick();
        let predicted = Prediction::capture(peer);
        let mut checkpoint = (before == boundary).then(|| peer.confirmed_snapshot().clone());
        let result = peer.receive_batch_with(frames, |state, frame| {
            self.motion.confirm(state, frame);
            Self::remember_seats(&mut self.seat_colors, &[], frame.commands.iter());
            record_replay_scores(state, &mut self.hud);
            if state.tick == boundary {
                checkpoint = Some(state.clone());
            }
            on_confirmed(state);
        });
        if peer.confirmed_tick() != before {
            self.motion.reconcile(predicted, peer, &self.controls.slots);
            if peer.confirmed_snapshot().phase == Phase::Ended {
                network.confirm_round_end();
            }
            self.hud.record_network_scores(peer);
            self.record_received(checkpoint, boundary)?;
            if restoring && !self.needs_history() {
                network.cancel_replay();
            } else if !restoring && self.needs_history() {
                self.request_history(network)?;
            }
        }
        if let Err(e) = result {
            eprintln!("Requesting synchronized state after {e:#}");
            network.request_snapshot()?;
            self.awaiting_snapshot = true;
        }
        Ok(())
    }

    pub fn needs_history(&self) -> bool {
        self.repair.is_some()
            || matches!(&self.timeline, Timeline::Connected(_))
                && self
                    .recording
                    .as_ref()
                    .is_some_and(|r| r.initial.tick > self.first_tick)
    }

    pub(super) fn request_history(&mut self, network: &mut NetworkClient) -> Result<()> {
        if let Some(repair) = &mut self.repair {
            network.request_history(&mut repair.prefix)?;
        } else {
            network.request_replay()?;
        }
        Ok(())
    }

    fn resume_recording(&mut self, checkpoint: Snapshot, first: u64) {
        if let Some(prefix) = self.recording.take() {
            if self.repair.is_none()
                && prefix.initial.tick == self.first_tick
                && !prefix.is_empty()
                && prefix.last_tick() < checkpoint.tick
            {
                self.repair = Some(ReplayRepair {
                    start: self.first_tick,
                    prefix: Some(prefix),
                });
            }
        }
        self.recording = Some(Replay::new(checkpoint));
        self.first_tick = first;
    }

    pub fn history_unavailable(&mut self) {
        self.repair = None;
        if self.needs_history() {
            eprintln!("Replay unavailable because the server could not restore the full match");
            self.recording = None;
        }
    }

    pub fn take_recording(&mut self) -> Option<Replay> {
        if self.needs_history() {
            return None;
        }
        self.recording.take().filter(|r| !r.is_empty())
    }

    pub fn receive_history(&mut self, history: Replay) -> Result<()> {
        if !self.needs_history() {
            return Ok(());
        }
        if let Some(replay) = &mut self.recording {
            if let Some(repair) = &mut self.repair {
                if history.initial.tick != repair.start && history.initial.tick != self.first_tick {
                    return Ok(());
                }
                let crossing = history.initial.tick < self.first_tick;
                let destination = if crossing {
                    self.first_tick
                } else {
                    replay.initial.tick
                };
                if history.last_tick() < destination {
                    repair.prefix = Some(history);
                    return Ok(());
                }
                if crossing {
                    ensure!(
                        history.last_tick() == self.first_tick,
                        "wrong replay part boundary"
                    );
                    if replay.initial.tick == self.first_tick {
                        ensure!(
                            history.cursor().1 == replay.initial.hash,
                            "wrong replay part hash"
                        );
                    }
                    self.finished_part = Some(history);
                    self.repair = None;
                    return Ok(());
                }
                self.repair = None;
            }
            if history.last_tick() < replay.initial.tick
                || history.initial.tick >= replay.initial.tick
            {
                return Ok(());
            }
            anyhow::ensure!(
                history.initial.tick == self.first_tick,
                "missing start of match"
            );
            replay.merge_history(history)?;
            Self::remember_seats(
                &mut self.seat_colors,
                &replay.initial.roster,
                replay.frames.iter().flat_map(|f| f.commands.iter()),
            );
        }
        Ok(())
    }
    pub fn sync(&mut self, snapshot: Snapshot) -> Result<()> {
        if self.at_tick_limit() {
            return Ok(());
        }
        let previous = self
            .tick_limit
            .filter(|&limit| snapshot.tick > limit)
            .and_then(|_| self.network_peer())
            .map(|peer| peer.confirmed_snapshot().clone());
        self.sync_through(snapshot, self.part_end())?;
        if previous.is_some() {
            self.limit_checkpoint_from(previous)?;
        }
        Ok(())
    }

    fn sync_through(&mut self, snapshot: Snapshot, boundary: u64) -> Result<()> {
        if let Timeline::Connected(peer) = &mut self.timeline {
            let before = peer.confirmed_snapshot();
            let through = before.tick;
            let replaced = before.hash != snapshot.hash;
            let crossing = (snapshot.tick > boundary
                || boundary.saturating_sub(through) < HISTORY_TICKS as u64)
                .then(|| before.clone());
            let catch_up = (snapshot.tick > before.tick.saturating_add(1)
                && snapshot.simulation.state.players.iter().any(|player| {
                    !player.is_bot()
                        && before
                            .simulation
                            .player(player.id)
                            .is_some_and(|p| p.deaths != player.deaths || p.kills != player.kills)
                }))
            .then(|| before.clone());
            peer.sync(snapshot)?;
            if self.awaiting_snapshot || replaced || through != peer.confirmed_tick() {
                self.motion.reset(peer.confirmed_snapshot());
            }
            Self::remember_seats(
                &mut self.seat_colors,
                &peer.confirmed_snapshot().roster,
                peer.confirmed_frames_since(through)
                    .flat_map(|f| &f.commands),
            );
            if let Some(initial) = catch_up {
                self.hud.recover_scores(initial, peer);
            }
            self.hud.record_network_scores(peer);
            self.awaiting_snapshot = false;
            self.record_received(crossing, boundary)?;
        }
        Ok(())
    }

    fn record_received(&mut self, checkpoint: Option<Snapshot>, boundary: u64) -> Result<()> {
        if let Timeline::Connected(peer) = &self.timeline {
            if peer.confirmed_tick() > boundary {
                let previous = checkpoint.context("missing replay boundary checkpoint")?;
                let checkpoint = if previous.tick == boundary {
                    previous
                } else {
                    let mut tail = Replay::new(previous);
                    if let Err(reason) = tail.record_confirmed(peer) {
                        eprintln!("Restoring current replay part after {reason:#}");
                        let first =
                            boundary + Self::replay_part_start(peer.confirmed_tick() - boundary);
                        self.resume_recording(peer.confirmed_snapshot().clone(), first);
                        return Ok(());
                    }
                    tail.frames
                        .truncate((boundary - tail.initial.tick) as usize);
                    tail.verify()?
                };
                if let Some(recording) = &mut self.recording {
                    for frame in peer
                        .confirmed_frames_since(recording.last_tick())
                        .take_while(|frame| frame.tick <= boundary)
                    {
                        recording.record(frame.clone())?;
                    }
                }
                self.begin_next_part(checkpoint)?;
            }
        }
        if let Timeline::Connected(peer) = &self.timeline {
            if let Some(replay) = &mut self.recording {
                if let Err(reason) = replay.record_confirmed(peer) {
                    eprintln!("Restoring match history after {reason:#}");
                    let first = self.first_tick
                        + Self::replay_part_start(peer.confirmed_tick() - self.first_tick);
                    self.resume_recording(peer.confirmed_snapshot().clone(), first);
                }
            }
        }
        Ok(())
    }

    fn local_command(
        host: &mut Authority,
        recording: &mut Option<Replay>,
        command: Command,
    ) -> Result<()> {
        host.schedule(host.tick() + 1, command)?;
        let frame = host.advance()?;
        if let Some(replay) = recording {
            replay.record(frame)?;
        }
        Ok(())
    }

    pub fn end_round(&mut self, network: Option<&mut NetworkClient>) -> Result<()> {
        if self.round_over() {
            return Ok(());
        }
        self.prepare_recording()?;
        match &mut self.timeline {
            Timeline::Local(host) => Self::local_command(host, &mut self.recording, Command::End)?,
            Timeline::Connected(_) => network.context("connection lost")?.end_round()?,
            Timeline::Playback(_) => {}
        }
        Ok(())
    }

    pub fn pause(&mut self, network: Option<&mut NetworkClient>, paused: bool) -> Result<()> {
        if self.round_over() {
            return Ok(());
        }
        self.controls.clear();
        self.prepare_recording()?;
        match &mut self.timeline {
            Timeline::Local(h) => {
                if (h.phase() == Phase::Paused) != paused {
                    let owners = if paused {
                        self.controls
                            .slots
                            .iter()
                            .fold(0, |mask, id| mask | (1 << id))
                    } else {
                        0
                    };
                    Self::local_command(h, &mut self.recording, Command::PauseSlots(owners))?;
                    self.hud.record_tick(h.simulation(), h.tick());
                }
            }
            Timeline::Connected(_) => network.context("connection lost")?.set_paused(paused)?,
            Timeline::Playback(_) => {}
        }
        Ok(())
    }
    pub(super) fn playback_keys(&mut self, input: &Input) -> Result<bool> {
        let mut seek = self.scrubber.active();
        if let Timeline::Playback(player) = &mut self.timeline {
            let now = player.snapshot().tick;
            if let Some(target) = self.scrubber.request(
                input,
                self.first_tick,
                now,
                player.last_tick(),
                &mut self.replay_paused,
            ) {
                let target = target.min(self.tick_limit.unwrap_or(u64::MAX));
                if target < now {
                    self.hud.rewind_scores();
                }
                let started = web_time::Instant::now();
                if player.seek_while(target, |snapshot| {
                    record_replay_scores(snapshot, &mut self.hud);
                    snapshot.phase == Phase::Lobby || started.elapsed() < SEEK_BUDGET
                })? {
                    record_replay_scores(player.snapshot(), &mut self.hud);
                    self.scrubber.arrive();
                }
                seek = true;
            }
            seek |= self.scrubber.active();
            if seek {
                self.ticker = Ticker::default();
            }
            if input.just_pressed(KeyCode::ArrowUp) {
                self.replay_speed = (self.replay_speed * 2).min(8);
            }
            if input.just_pressed(KeyCode::ArrowDown) {
                self.replay_speed = (self.replay_speed / 2).max(1);
            }
            if self.replay_paused && !seek && input.just_pressed(KeyCode::Period) {
                player.advance()?;
                record_replay_scores(player.snapshot(), &mut self.hud);
            }
        }
        Ok(seek)
    }
    pub(super) fn bonus_keys(
        &mut self,
        input: &Input,
        mut network: Option<&mut NetworkClient>,
    ) -> Result<()> {
        if self.awaiting_snapshot
            || self.playback_active()
            || self.countdown().is_some()
            || self.world().round.paused
        {
            return Ok(());
        }
        let Some(&source) = self.controls.slots.first() else {
            return Ok(());
        };
        for &pressed in &input.pressed {
            if matches!(pressed, KeyCode::Escape | KeyCode::Pause) {
                break;
            }
            let Some(key) = crate::input::bonus_key(pressed) else {
                continue;
            };
            if self
                .controls
                .keys
                .iter()
                .any(|keys| keys.contains(&pressed))
            {
                continue;
            }
            match &mut self.timeline {
                Timeline::Local(host) if host.phase() == Phase::Playing => {
                    host.schedule(host.tick() + 1, Command::BonusKey { source, key })?;
                }
                Timeline::Connected(peer) if peer.phase() == Phase::Playing => {
                    network
                        .as_deref_mut()
                        .context("network peer without connection")?
                        .send_bonus_key(key)?;
                }
                _ => break,
            }
        }
        Ok(())
    }

    fn pause_timers_pending(&self) -> bool {
        self.simulation().pause_timers_pending() || self.hud.score_timer_pending(self.simulation())
    }

    fn predict_to(&mut self, input_tick: u64, mut after_tick: impl FnMut(&Self)) -> Result<()> {
        let Timeline::Connected(peer) = &self.timeline else {
            return Ok(());
        };
        let target = peer
            .advance_target(input_tick)
            .min(self.tick_limit.unwrap_or(u64::MAX));
        while let Timeline::Connected(peer) = &mut self.timeline {
            if peer.tick() >= target || peer.phase() == Phase::Ended {
                break;
            }
            peer.advance()?;
            if peer.tick() == target || peer.phase() == Phase::Ended {
                self.hud.record_network_scores(peer);
            }
            after_tick(self);
        }
        Ok(())
    }

    pub fn update(
        &mut self,
        delta: Duration,
        input: Option<&Input>,
        mut network: Option<&mut NetworkClient>,
        menu_open: bool,
        mut after_tick: impl FnMut(&Self),
    ) -> Result<()> {
        if self.round_over() || self.at_tick_limit() {
            return Ok(());
        }
        if let Some(client) = network.as_deref() {
            self.motion
                .advance(delta, client.interpolation_delay_ticks());
        }
        let blocked = menu_open || self.world().round.paused;
        let controls = input.filter(|_| !blocked);
        if let Some(input) = controls {
            self.bonus_keys(input, network.as_deref_mut())?;
        }
        let paused_local = menu_open && network.is_none();
        if (paused_local
            && !(matches!(&self.timeline, Timeline::Local(host) if host.phase() == Phase::Paused)
                && self.pause_timers_pending()))
            || self.replay_paused
            || self.scrubber.active()
            || self.awaiting_snapshot
        {
            self.controls.clear();
            return Ok(());
        }
        let mut changes = self.controls.begin(input, blocked);
        let now = input.map_or(Duration::ZERO, |input| input.command_time);
        let steps = self.ticker.accumulate(delta, self.replay_speed);
        for remaining in (0..steps).rev() {
            if !changes.is_empty() {
                let age = (remaining as u64 * SECOND + self.ticker.credit) / TICK_RATE;
                let deadline = now.saturating_sub(Duration::from_nanos(age));
                self.controls.advance(&mut changes, deadline);
            }
            if matches!(self.timeline, Timeline::Local(_)) {
                self.prepare_recording()?;
            }
            match &mut self.timeline {
                Timeline::Local(h) => {
                    if !paused_local {
                        for frame in self.controls.frames(h.tick() + 1) {
                            h.submit(frame)?;
                        }
                    }
                    let frame = h.advance()?;
                    self.hud.record_tick(h.simulation(), h.tick());
                    if let Some(replay) = &mut self.recording {
                        replay.record(frame)?;
                    }
                }
                Timeline::Connected(peer) => {
                    if peer.confirmed_snapshot().phase == Phase::Ended {
                        break;
                    }
                    let endpoint = network
                        .as_deref_mut()
                        .context("network peer without connection")?;
                    let Some(tick) =
                        endpoint.next_input_tick(peer.tick(), peer.config().input_delay)
                    else {
                        continue;
                    };
                    let predicted = Prediction::capture(peer);
                    endpoint.submit_controls(peer, self.controls.frames(tick), blocked)?;
                    self.motion.reconcile(predicted, peer, &self.controls.slots);
                    self.predict_to(tick, &mut after_tick)?;
                    continue;
                }
                Timeline::Playback(player) => {
                    player.advance()?;
                    record_replay_scores(player.snapshot(), &mut self.hud);
                }
            }
            after_tick(self);
            if self.round_over()
                || self.at_tick_limit()
                || (paused_local && !self.pause_timers_pending())
            {
                break;
            }
        }
        self.controls.advance(&mut changes, Duration::MAX);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(not(target_arch = "wasm32"))]
    use crate::app::ClientApp;
    #[test]
    fn exact_fixed_rate_at_low_and_high_refresh() {
        for hz in [30u64, 60, 75, 120, 144, 240] {
            let mut ticker = Ticker::default();
            let mut steps = 0;
            for i in 1..=hz * 60 {
                steps += ticker.accumulate(
                    Duration::from_nanos(i * SECOND / hz - (i - 1) * SECOND / hz),
                    1,
                );
            }
            assert_eq!(steps, 60 * TICK_RATE as usize);
        }
    }
    fn two_players() -> MatchSetup {
        use crate::menus::{Network, Settings};
        let settings = Settings::default();
        MatchSetup {
            players: settings.players(2).to_vec(),
            total: 2,
            mode: Mode::Time,
            weapon_mode: settings.weapon_mode,
            limit: 90,
            network: Network::Local,
            address: String::new(),
            room: String::new(),
            level: settings.level,
        }
    }

    fn split_lobby(countdown: bool) -> Result<Authority> {
        let config = MatchConfig {
            capacity: 3,
            networked: true,
            countdown,
            ..Default::default()
        };
        let roster = (0..config.capacity)
            .map(|id| RosterEntry {
                id,
                team: id,
                name: format!("P{id}"),
            })
            .collect();
        let mut host = Authority::new(config.clone(), config.simulation()?, roster)?;
        host.schedule(1, Command::Start)?;
        Ok(host)
    }

    fn split_match(countdown: bool) -> Result<Authority> {
        let mut host = split_lobby(countdown)?;
        host.advance()?;
        Ok(host)
    }

    #[test]
    fn online_controls_reject_duplicate_and_unoccupied_prediction_slots() -> Result<()> {
        let start = split_match(false)?.snapshot();
        let profiles = two_players().players;
        for seats in [[1, 1], [1, 3], [0, MAX_PLAYERS]] {
            assert!(Session::online(start.clone(), &seats, &profiles).is_err());
        }
        let game = Session::online(start, &[2, 0], &profiles)?;
        assert_eq!(game.locals(), [2, 0]);
        Ok(())
    }

    #[test]
    fn tick_limit_stops_local_catchup_and_accelerated_playback_on_the_same_frame() -> Result<()> {
        let setup = two_players();
        let source = LevelSource::stock(setup.level)?;
        let config = config(&setup, &source, 57, false)?;
        let mut local = Session::local(&setup, config.clone(), source.clone())?;
        let mut full = Session::local(&setup, config, source)?;
        for game in [&mut local, &mut full] {
            game.update(Duration::from_millis(17), None, None, false, |_| {})?;
            game.pause(None, true)?;
            game.pause(None, false)?;
        }
        full.update(LONG_FRAME, None, None, false, |_| {})?;
        let mut replay = Session::playback(full.take_recording().unwrap())?;
        replay.replay_speed = 8;
        for game in [&mut local, &mut replay] {
            game.tick_limit = Some(8);
            let mut last = 0;
            game.update(LONG_FRAME, None, None, false, |s| last = s.confirmed().0)?;
            assert_eq!(last, 8);
            assert!(!game.complete());
            game.update(LONG_FRAME, None, None, false, |_| panic!("past limit"))?;
        }
        assert_eq!(local.confirmed(), replay.confirmed());
        assert_eq!(local.world(), replay.world());
        let saved = local.take_recording().unwrap();
        assert_eq!(saved.last_tick(), 8);
        assert_eq!(saved.verify()?.hash, replay.confirmed().1);
        Ok(())
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn tick_limit_matches_the_host_after_batch_prediction_or_snapshot_recovery() -> Result<()> {
        use crate::network::NetworkEvent;
        use bulanci_core::Position;
        use std::net::{Ipv4Addr, UdpSocket};

        let mut host = split_lobby(false)?;
        let start = host.snapshot();
        let setup = two_players();
        let session = |snapshot| {
            let mut game = Session::online(snapshot, &[1, 2], &setup.players)?;
            game.tick_limit = Some(8);
            Ok::<_, anyhow::Error>(game)
        };
        let mut live = session(start.clone())?;
        let mut sync = session(start.clone())?;
        let socket = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0))?;
        let mut client = NetworkClient::join(socket.local_addr()?, "P1")?;
        live.receive(host.advance()?, &mut client)?;
        live.predict_to(20, |_| {})?;
        assert_eq!(live.network_peer().unwrap().tick(), 8);
        let mut events = Vec::new();
        let mut expected = None;
        for tick in 2..=12 {
            host.submit(InputFrame {
                tick,
                player: 0,
                inputs: FrameInputs {
                    down: true,
                    ..Default::default()
                },
            })?;
            events.push(NetworkEvent::Frame(host.advance()?));
            if tick == 6 {
                sync.sync(host.sync_snapshot())?;
            }
            if tick == 8 {
                expected = Some(host.snapshot());
            }
        }
        let expected = expected.unwrap();
        events.push(NetworkEvent::ReplayUnavailable);
        super::super::limit_confirmations(&mut events, 8);
        assert!(matches!(
            events.pop(),
            Some(NetworkEvent::ReplayUnavailable)
        ));
        for event in events.into_iter().rev() {
            let NetworkEvent::Frame(frame) = event else {
                unreachable!()
            };
            live.receive(frame, &mut client)?;
        }
        sync.sync(host.sync_snapshot())?;
        assert_eq!(sync.confirmed(), (expected.tick, expected.hash));
        let mut split = session(start.clone())?;
        split.sync_through(host.sync_snapshot(), 10)?;
        assert!(split.finished_part.is_some());
        let mut late = session(host.snapshot())?;
        late.limit_checkpoint()?;
        assert!(late.needs_history());
        let mut history = Replay::new(start);
        history.record_authoritative(&host)?;
        late.receive_history(history)?;
        for mut game in [live, sync, split, late] {
            game.limit_checkpoint()?;
            game.motion.advance(Duration::ZERO, 3);
            assert!(game.take_finished_part().is_none());
            assert_eq!(game.player_offsets(), [Position::default(); 4]);
            assert_eq!(game.confirmed(), (expected.tick, expected.hash));
            assert_eq!(game.world(), &expected.simulation.state);
            assert_eq!(game.take_recording().unwrap().verify()?, expected);
        }
        Ok(())
    }

    #[test]
    fn same_tick_resync_discards_motion_only_when_the_checkpoint_changed() -> Result<()> {
        use bulanci_core::Position;
        use std::net::{Ipv4Addr, UdpSocket};

        let mut branch = split_lobby(false)?;
        let mut host = split_lobby(false)?;
        let mut game = Session::online(branch.snapshot(), &[1, 2], &two_players().players)?;
        let socket = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0))?;
        let mut client = NetworkClient::join(socket.local_addr()?, "P1")?;
        for tick in 1..=12 {
            if tick > 1 {
                branch.submit(InputFrame {
                    tick,
                    player: 0,
                    inputs: FrameInputs {
                        right: true,
                        ..Default::default()
                    },
                })?;
            }
            game.receive(branch.advance()?, &mut client)?;
            host.advance()?;
        }
        game.motion.advance(Duration::ZERO, 3);
        let moving = game.player_offsets();
        assert!(moving[0].x < 0);
        game.sync(branch.sync_snapshot())?;
        assert_eq!(game.player_offsets(), moving);
        assert_ne!(host.hash(), branch.hash());
        game.sync(host.sync_snapshot())?;
        game.motion.advance(Duration::ZERO, 3);
        assert_eq!(game.player_offsets(), [Position::default(); 4]);
        assert_eq!(game.world(), host.world());
        assert_eq!(game.take_recording().unwrap().verify()?, host.snapshot());
        Ok(())
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn gameplay_capture(
        depth: crate::gpu::ColorDepth,
    ) -> Result<impl FnMut(&mut ClientApp) -> Result<image::RgbaImage>> {
        use crate::gfx::Canvas;
        use crate::gpu::Renderer;

        let mut renderer = futures_lite::future::block_on(Renderer::with_color_depth(None, depth))?;
        let mut canvas = Canvas::new();
        Ok(move |app: &mut ClientApp| {
            let game = app.game.session.as_mut().unwrap();
            game.motion.advance(Duration::ZERO, 3);
            app.draw(&mut canvas);
            renderer.draw(&canvas)?;
            renderer.capture()
        })
    }

    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    #[ignore = "requires a wgpu adapter and orig/bulanci.exe"]
    fn same_tick_resync_renders_the_corrected_player_on_the_next_frame() -> Result<()> {
        use crate::options::Options;

        let setup = two_players();
        let source = LevelSource::stock(setup.level)?;
        let mut settings = config(&setup, &source, 7240, false)?;
        settings.networked = true;
        let Timeline::Local(host) = Session::local(&setup, settings, source)?.timeline else {
            unreachable!()
        };
        let current = host.snapshot();
        let mut stale = current.clone();
        let actor = stale.simulation.player_mut(0).unwrap();
        actor.pos.x += if actor.pos.x < 400 { 32 } else { -32 };
        stale.hash = stale.state_hash()?;
        let mut app = ClientApp::isolated(&Options::reference([])?)?;
        let connect = |snapshot| Session::online(snapshot, &[1], &setup.players[1..]);
        let mut capture = gameplay_capture(crate::gpu::ColorDepth::Rgb565)?;
        app.enter_play(connect(stale)?, None);
        let before = capture(&mut app)?;
        app.game.session.as_mut().unwrap().sync(current.clone())?;
        let corrected = capture(&mut app)?;
        app.enter_play(connect(current)?, None);
        let expected = capture(&mut app)?;
        assert!(before != expected);
        assert!(corrected == expected);
        Ok(())
    }

    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    #[ignore = "requires a wgpu adapter and orig/bulanci.exe"]
    fn remote_turn_keeps_body_and_firing_animation_on_the_displayed_tick() -> Result<()> {
        use crate::gpu::ColorDepth;
        use std::net::{Ipv4Addr, UdpSocket};

        let setup = two_players();
        let source = LevelSource::stock(setup.level)?;
        let mut settings = config(&setup, &source, 7240, false)?;
        settings.networked = true;
        let Timeline::Local(mut host) = Session::local(&setup, settings, source)?.timeline else {
            unreachable!()
        };
        let connect = |snapshot| Session::online(snapshot, &[1], &setup.players[1..]);
        let mut game = connect(host.snapshot())?;
        let socket = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0))?;
        let mut client = NetworkClient::join(socket.local_addr()?, "P1")?;
        for tick in 2..=9 {
            host.submit(InputFrame {
                tick,
                player: 0,
                inputs: FrameInputs {
                    right: true,
                    shoot: tick == 4,
                    ..Default::default()
                },
            })?;
            game.receive(host.advance()?, &mut client)?;
        }
        let firing = host.simulation().player(0).unwrap().clone();
        for tick in 10..=12 {
            for player in [0, 1] {
                host.submit(InputFrame {
                    tick,
                    player,
                    inputs: FrameInputs {
                        up: player == 0,
                        left: player == 1,
                        ..Default::default()
                    },
                })?;
            }
            game.receive(host.advance()?, &mut client)?;
        }
        let mut reference = host.snapshot();
        let turned = reference.simulation.player_mut(0).unwrap();
        assert_ne!(turned.facing_dir, firing.facing_dir);
        assert_ne!(turned.weapon_frame, firing.weapon_frame);
        turned.pos = firing.pos;
        reference.hash = reference.state_hash()?;
        let early = reference.clone();
        *reference.simulation.player_mut(0).unwrap() = firing;
        reference.hash = reference.state_hash()?;
        let mut app = ClientApp::isolated(&crate::options::Options::reference([])?)?;
        for depth in [ColorDepth::Rgb565, ColorDepth::TrueColor] {
            let mut capture = gameplay_capture(depth)?;
            app.enter_play(game, None);
            let actual = capture(&mut app)?;
            game = app.game.session.take().unwrap();
            app.enter_play(connect(early.clone())?, None);
            let turned_early = capture(&mut app)?;
            app.enter_play(connect(reference.clone())?, None);
            let expected = capture(&mut app)?;
            assert!(turned_early != expected, "{depth:?}");
            assert!(actual == expected, "{depth:?}");
        }
        Ok(())
    }

    fn eight_bit_portal() -> Result<Session> {
        let setup = two_players();
        let source = LevelSource::stock(65859)?;
        let mut settings = config(&setup, &source, 17, false)?;
        settings.networked = true;
        let Timeline::Local(host) = Session::local(&setup, settings, source)?.timeline else {
            unreachable!()
        };
        let mut start = host.snapshot();
        let actor = start.simulation.player_mut(0).unwrap();
        let bounds = actor.hitbox();
        actor.pos = actor.pos.offset(40 - bounds.x1, 195 - bounds.y1);
        start.hash = start.state_hash()?;
        Session::online(start, &[1], &setup.players[1..])
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    #[ignore = "requires a wgpu adapter and orig/bulanci.exe"]
    fn predicted_eight_bit_exit_renders_like_the_authoritative_match() -> Result<()> {
        let mut app = ClientApp::isolated(&crate::options::Options::reference([])?)?;
        let mut capture = gameplay_capture(crate::gpu::ColorDepth::Rgb565)?;
        let mut game = eight_bit_portal()?;
        let initial = game.network_peer().unwrap().confirmed_snapshot().clone();
        let mut host = Authority::from_snapshot(initial)?;
        for tick in [20, 36] {
            game.predict_to(tick, |_| {})?;
            app.enter_play(game, None);
            let predicted = capture(&mut app)?;
            game = app.game.session.take().unwrap();
            while host.tick() < tick {
                host.advance()?;
            }
            let expected = Session::online(host.snapshot(), &[1], &two_players().players[1..])?;
            app.enter_play(expected, None);
            assert!(predicted == capture(&mut app)?, "tick {tick}");
        }
        Ok(())
    }

    #[test]
    fn predicted_eight_bit_exit_does_not_jump_back_to_the_unconfirmed_portal() -> Result<()> {
        let mut game = eight_bit_portal()?;
        let initial = game.network_peer().unwrap().confirmed_snapshot().clone();
        game.motion.advance(Duration::ZERO, 3);
        game.predict_to(20, |_| {})?;
        assert!(game.world().teleports.iter().any(|t| t.player_id == 0));
        let exit = game.simulation().player(0).unwrap().pos;
        assert!(exit.x > 400);
        assert_eq!(game.player_offsets()[0], bulanci_core::Position::default());
        game.predict_to(36, |_| {})?;
        assert!(game.world().teleports.iter().all(|t| t.player_id != 0));
        assert_eq!(game.simulation().player(0).unwrap().pos, exit);
        assert_eq!(game.player_offsets()[0], bulanci_core::Position::default());
        let Timeline::Connected(peer) = &mut game.timeline else {
            unreachable!()
        };
        let before = Prediction::capture(peer);
        peer.predict(InputFrame {
            player: 1,
            tick: 35,
            inputs: FrameInputs {
                right: true,
                ..Default::default()
            },
        })?;
        assert!(peer.rollbacks() > 0);
        assert_eq!(peer.predicted_teleport_mask(), 1);
        game.motion.reconcile(before, peer, &game.controls.slots);
        assert_eq!(game.simulation().player(0).unwrap().pos, exit);
        assert_eq!(game.player_offsets()[0], bulanci_core::Position::default());
        let mut host = Authority::from_snapshot(initial)?;
        while host.tick() < 36 {
            host.advance()?;
        }
        game.sync(host.sync_snapshot())?;
        assert_eq!(game.network_peer().unwrap().predicted_teleport_mask(), 0);
        assert_eq!(game.world(), host.world());
        Ok(())
    }

    #[test]
    fn corrected_portal_entry_removes_its_prediction_on_rewind() -> Result<()> {
        let mut game = eight_bit_portal()?;
        let mut outside = game.network_peer().unwrap().confirmed_snapshot().clone();
        outside.simulation.player_mut(0).unwrap().pos.x += 100;
        outside.hash = outside.state_hash()?;
        game.predict_to(36, |_| {})?;
        assert_eq!(game.network_peer().unwrap().predicted_teleport_mask(), 1);
        game.sync(outside)?;
        let peer = game.network_peer().unwrap();
        assert_eq!(peer.tick(), 36);
        assert_eq!(peer.predicted_teleport_mask(), 0);
        assert_eq!(
            peer.world().players[0].pos,
            peer.confirmed_snapshot().simulation.state.players[0].pos
        );
        Ok(())
    }

    #[test]
    fn walking_out_of_a_portal_never_rewinds_the_arrival_or_stops_another_seat() -> Result<()> {
        use crate::network::clock::MAX_INTERPOLATION;
        use bulanci_core::Position;
        use std::net::{Ipv4Addr, UdpSocket};

        let mut start = split_match(false)?.snapshot();
        assert!(start.simulation.teleport(0, 320, 250, true));
        start.hash = start.state_hash()?;
        let mut host = Authority::from_snapshot(start.clone())?;
        let mut game = Session::online(start, &[2], &two_players().players[..1])?;
        let socket = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0))?;
        let mut client = NetworkClient::join(socket.local_addr()?, "P2")?;
        let mut history = Vec::new();
        let mut arrived = None;
        let delay = MAX_INTERPOLATION as usize;
        for tick in 2..=48 {
            let walking = host.world().teleports.is_empty();
            for player in [0, 1] {
                host.submit(InputFrame {
                    tick,
                    player,
                    inputs: FrameInputs {
                        right: player == 0 && walking,
                        down: player == 1,
                        ..Default::default()
                    },
                })?;
            }
            game.receive(host.advance()?, &mut client)?;
            let poses = [0, 1].map(|id| host.simulation().player(id).unwrap().pos);
            let index = history.len();
            history.push(poses);
            if index < delay {
                continue;
            }
            game.motion
                .advance(host.config().tick_duration(), MAX_INTERPOLATION);
            let [first, second, ..] = game.player_offsets();
            assert_eq!(
                poses[1].offset(second.x, second.y),
                history[index - delay][1]
            );
            if host.world().teleports.is_empty() {
                let entry = *arrived.get_or_insert(index);
                assert_eq!(
                    poses[0].offset(first.x, first.y),
                    history[entry.max(index - delay)][0],
                    "tick {tick}"
                );
            } else {
                assert_eq!(first, Position::default());
            }
        }
        assert!(history.last().unwrap()[0].x > history[arrived.unwrap()][0].x);
        Ok(())
    }

    #[test]
    fn reordered_confirmations_smooth_only_the_corrected_seat_and_interpolate_the_remote(
    ) -> Result<()> {
        use bulanci_core::Position;
        use std::net::{Ipv4Addr, UdpSocket};

        let mut start = split_match(false)?.snapshot();
        for player in &mut start.simulation.state.players {
            player.pos = Position::new(200 + i32::from(player.id) * 160, 200);
        }
        start.hash = start.state_hash()?;
        let mut host = Authority::from_snapshot(start.clone())?;
        let mut game = Session::online(start.clone(), &[1, 2], &two_players().players)?;
        let socket = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0))?;
        let mut client = NetworkClient::join(socket.local_addr()?, "P1")?;
        let Timeline::Connected(peer) = &mut game.timeline else {
            unreachable!()
        };
        let mut frames = vec![];
        let mut path = vec![];
        for tick in 2..=11 {
            let frame = |player| InputFrame {
                tick,
                player,
                inputs: FrameInputs {
                    right: player == 1,
                    up: player == 2,
                    down: player == 0,
                    ..Default::default()
                },
            };
            for player in [1, 2] {
                peer.predict(frame(player))?;
            }
            peer.advance()?;
            for player in [0, 2] {
                host.submit(frame(player))?;
            }
            frames.push(host.advance()?);
            path.push(host.simulation().player(0).unwrap().pos);
        }
        let predicted = peer.simulation().player(1).unwrap().pos;
        let corrected = host.simulation().player(1).unwrap().pos;
        assert!(predicted.x > corrected.x);
        assert_ne!(path[6], path[9]);
        for frame in frames.iter().rev().chain(frames.iter()) {
            game.receive(frame.clone(), &mut client)?;
        }
        let authoritative = host.snapshot();
        assert_eq!(game.confirmed(), (authoritative.tick, authoritative.hash));
        let rendered = |game: &Session, slot: u8| {
            let offset = game.player_offsets()[slot as usize];
            game.simulation()
                .player(slot)
                .unwrap()
                .pos
                .offset(offset.x, offset.y)
        };
        game.motion.advance(Duration::ZERO, 3);
        assert_eq!(rendered(&game, 0), path[6]);
        assert_eq!(rendered(&game, 1), predicted);
        assert_eq!(game.player_offsets()[2], Position::default());
        game.age_prediction_errors(Duration::from_millis(50));
        game.motion.advance(Duration::from_millis(50), 3);
        let halfway = rendered(&game, 1);
        assert!(halfway.x > corrected.x && halfway.x < predicted.x);
        game.age_prediction_errors(Duration::from_millis(50));
        game.motion.advance(Duration::from_millis(50), 3);
        assert_eq!(rendered(&game, 1), corrected);
        assert_eq!(rendered(&game, 0), path[9]);
        assert_eq!(game.world(), host.world());
        let mut replay = Replay::new(start);
        let Timeline::Connected(peer) = &game.timeline else {
            unreachable!()
        };
        replay.record_confirmed(peer)?;
        assert_eq!(replay.verify()?, authoritative);
        let playback = Session::playback(replay)?;
        assert_eq!(playback.player_offsets(), [Position::default(); 4]);

        host.schedule(host.tick() + 1, Command::PauseSlots(1))?;
        game.receive(host.advance()?, &mut client)?;
        assert_eq!(game.player_offsets(), [Position::default(); 4]);
        Ok(())
    }

    #[test]
    fn expanding_the_prediction_lead_reports_each_split_weapon_marker_once() -> Result<()> {
        use bulanci_core::{GameEvent, Weapon};

        let mut start = split_match(false)?.snapshot();
        start.simulation.give_weapon(1, Weapon::MachineGun);
        start.simulation.give_weapon(2, Weapon::RocketLauncher);
        start.hash = start.state_hash()?;
        let mut host = Authority::from_snapshot(start.clone())?;
        let mut game = Session::online(start, &[1, 2], &two_players().players)?;
        let Timeline::Connected(peer) = &mut game.timeline else {
            unreachable!()
        };
        for player in [1, 2] {
            let shot = InputFrame {
                player,
                tick: 2,
                inputs: FrameInputs {
                    shoot: true,
                    ..Default::default()
                },
            };
            host.submit(shot.clone())?;
            peer.predict(shot)?;
        }
        let mut markers = Vec::new();
        let until = host.tick() + TICK_RATE;
        game.predict_to(until, |frame| {
            for &event in &frame.world().events {
                if let GameEvent::WeaponMarker {
                    player,
                    weapon,
                    marker,
                } = event
                {
                    assert!(frame.locals().contains(&player));
                    markers.push((player, weapon, marker));
                }
            }
        })?;
        assert_eq!(
            markers,
            [
                (1, Weapon::MachineGun, 0),
                (2, Weapon::RocketLauncher, 0),
                (1, Weapon::MachineGun, 1),
                (1, Weapon::MachineGun, 2),
                (1, Weapon::MachineGun, 3),
            ]
        );
        host.submit(InputFrame {
            player: 0,
            tick: 2,
            inputs: FrameInputs {
                left: true,
                ..Default::default()
            },
        })?;
        let Timeline::Connected(peer) = &mut game.timeline else {
            unreachable!()
        };
        peer.receive(host.advance()?)?;
        assert!(peer.rollbacks() > 0);
        assert_eq!(peer.tick(), until);
        game.predict_to(until, |_| panic!("repeated predicted event"))?;
        Ok(())
    }

    #[test]
    fn network_audio_uses_the_confirmed_countdown_even_after_predicted_start() -> Result<()> {
        let mut host = split_match(true)?;
        while host.countdown() != Some(4) {
            host.advance()?;
        }
        let mut game = Session::online(host.snapshot(), &[1, 2], &two_players().players)?;
        game.predict_to(host.tick() + TICK_RATE, |_| {})?;
        assert_eq!(game.countdown(), None);
        assert_eq!(game.world().tick, 1);
        let frame = game.audio_source();
        assert_eq!((frame.world.tick, frame.countdown), (0, Some(4)));
        assert_eq!(frame.command_tick, host.tick());
        assert_eq!(game.predicted_audio().unwrap().0, host.tick() + TICK_RATE);
        Ok(())
    }

    #[cfg(not(target_arch = "wasm32"))]
    mod prediction {
        use super::*;
        use crate::network::NetworkEvent;
        use bulanci_core::lockstep::MAX_PREDICTION;
        use bulanci_core::transport::{
            receive, send, Message, Packet, CHUNK_BYTES, DATAGRAM_LIMIT,
        };
        use std::net::{Ipv4Addr, UdpSocket};

        fn shot() -> InputFrame {
            InputFrame {
                tick: 2,
                player: 0,
                inputs: FrameInputs {
                    shoot: true,
                    ..FrameInputs::default()
                },
            }
        }

        fn score_match() -> Result<(Authority, Session, NetworkClient, UdpSocket)> {
            let config = MatchConfig {
                networked: true,
                rules: RoundRules {
                    mode: RoundMode::ScoreLimit,
                    limit: 1,
                    ..RoundRules::default()
                },
                ..MatchConfig::default()
            };
            let roster = (0..2)
                .map(|id| RosterEntry {
                    id,
                    team: id,
                    name: format!("P{id}"),
                })
                .collect();
            let simulation = config.simulation()?;
            let mut host = Authority::new(config, simulation, roster)?;
            let initial = host.snapshot();
            let mut game = Session::online(initial.clone(), &[0], &two_players().players[..1])?;
            let socket = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0))?;
            socket.set_read_timeout(Some(Duration::from_secs(2)))?;
            let mut client = NetworkClient::join(socket.local_addr()?, "P0")?;
            let mut bytes = [0; DATAGRAM_LIMIT + 1];
            let (n, to) = socket.recv_from(&mut bytes)?;
            let Some(Packet::Direct { ticket, round, .. }) = Packet::decode(&bytes[..n]) else {
                panic!("expected direct join");
            };
            socket.set_nonblocking(true)?;
            let deliver = |message| {
                send(
                    &socket,
                    to,
                    &Packet::Direct {
                        ticket,
                        round,
                        message,
                    },
                )
            };
            let encoded = initial.encode()?;
            for (index, chunk) in encoded.chunks(CHUNK_BYTES).enumerate() {
                deliver(Message::SnapshotChunk {
                    id: 1,
                    slot: 0,
                    tick: 0,
                    index: index as u32,
                    count: encoded.len().div_ceil(CHUNK_BYTES) as u32,
                    data: chunk.to_vec(),
                })?;
            }
            host.schedule(1, Command::Start)?;
            deliver(Message::Frame(host.advance()?))?;
            for event in client.poll()? {
                if let NetworkEvent::Frame(frame) = event {
                    game.receive(frame, &mut client)?;
                }
            }
            assert_eq!(game.confirmed(), (1, host.hash()));
            Ok((host, game, client, socket))
        }

        #[test]
        fn split_session_sends_one_complete_packet_per_simulation_step() -> Result<()> {
            let (mut client, socket, host) = crate::network::sparse_guest().unwrap();
            socket.set_nonblocking(true)?;
            let mut session = Session::online(host.snapshot(), &[2, 3], &two_players().players)?;
            let mut input = Input::default();
            let shoot = session.controls.keys[0][4];
            let weapon = session.controls.keys[1][5];
            input.key(shoot, true);
            input.key(weapon, true);
            let mut bytes = [0; DATAGRAM_LIMIT + 1];
            let mut first = None;
            for step in 0..3 {
                session.update(
                    host.config().tick_duration(),
                    Some(&input),
                    Some(&mut client),
                    false,
                    |_| {},
                )?;
                let mut packets = Vec::new();
                while let Some((n, _)) = receive(&socket, &mut bytes)? {
                    if let Some(Packet::Direct {
                        message: Message::Inputs(inputs),
                        ..
                    }) = Packet::decode(&bytes[..n])
                    {
                        packets.push(inputs);
                    }
                }
                assert_eq!(packets.len(), 1 + usize::from(step == 0));
                if step == 0 {
                    assert_eq!(packets[1], packets[0]);
                }
                let batch = &packets[0];
                let start = *first.get_or_insert(batch[0].tick);
                assert_eq!(batch.len(), 2 * (step + 1));
                for (i, pair) in batch.chunks_exact(2).enumerate() {
                    assert_eq!([pair[0].player, pair[1].player], [2, 3]);
                    assert!(pair.iter().all(|f| f.tick == start + i as u64));
                    assert_eq!(pair[0].inputs.shoot, i < 2);
                    assert_eq!(pair[1].inputs.next_weapon, i < 2);
                    assert!(!pair[1].inputs.shoot && !pair[0].inputs.next_weapon);
                }
                input.reset();
                if step == 1 {
                    input.key(shoot, false);
                    input.key(weapon, false);
                }
            }
            Ok(())
        }

        #[test]
        fn queued_resume_keeps_only_controls_held_through_the_network_menu() -> Result<()> {
            let (mut host, mut game, mut client, socket) = score_match()?;
            let [left, right, _, _, shoot, weapon] = game.controls.keys[0];
            let walking = FrameInputs {
                right: true,
                ..Default::default()
            };
            host.submit(InputFrame {
                tick: 2,
                player: 0,
                inputs: FrameInputs {
                    next_weapon: true,
                    ..walking
                },
            })?;
            game.receive(host.advance()?, &mut client)?;
            let started = game.world().players[0].walk_started_ms;
            host.schedule(3, Command::PauseSlots(2))?;
            game.receive(host.advance()?, &mut client)?;
            let mut input = Input::default();
            input.key(right, true);
            input.key(weapon, true);
            input.reset();
            input.key(weapon, false);
            input.key(shoot, true);
            input.key(left, true);
            input.key(left, false);
            for step in 0..3 {
                if step == 1 {
                    input.key(weapon, true);
                }
                if step == 2 {
                    input.key(right, false);
                }
                game.update(
                    Duration::from_millis(17),
                    Some(&input),
                    Some(&mut client),
                    step != 0,
                    |_| {},
                )?;
                input.reset();
            }
            let mut sent = Vec::new();
            let mut bytes = [0; DATAGRAM_LIMIT + 1];
            while let Some((n, _)) = receive(&socket, &mut bytes)? {
                if let Some(Packet::Direct {
                    message: Message::Inputs(inputs),
                    ..
                }) = Packet::decode(&bytes[..n])
                {
                    for frame in inputs {
                        if host.submit(frame.clone())? {
                            sent.push(frame);
                        }
                    }
                }
            }
            sent.sort_by_key(|frame| frame.tick);
            assert_eq!(sent.len(), 3);
            assert_eq!(sent[0].inputs, walking);
            assert_eq!(sent[1].inputs, walking);
            assert_eq!(sent[2].inputs, FrameInputs::default());
            host.schedule(sent[0].tick, Command::PauseSlots(0))?;
            while host.tick() < sent[2].tick {
                game.receive(host.advance()?, &mut client)?;
                let player = host.simulation().player(0).unwrap();
                if host.tick() >= sent[0].tick && host.tick() < sent[2].tick {
                    assert_eq!(player.walk_started_ms, started);
                    assert_eq!(player.previous_input, walking);
                }
            }
            assert!(!host.simulation().player(0).unwrap().walking);
            assert_eq!(game.take_recording().unwrap().verify()?, host.snapshot());
            Ok(())
        }

        #[test]
        fn controls_reach_the_host_through_a_predicted_win_or_a_full_prediction_window(
        ) -> Result<()> {
            for predicted_win in [true, false] {
                let (mut host, mut game, mut client, socket) = score_match()?;
                let Timeline::Connected(peer) = &mut game.timeline else {
                    unreachable!()
                };
                if predicted_win {
                    peer.predict(shot())?;
                }
                for _ in 0..MAX_PREDICTION {
                    peer.advance()?;
                }
                let stopped = peer.tick();
                assert_eq!(peer.phase() == Phase::Ended, predicted_win);
                assert_eq!(peer.confirmed_snapshot().phase, Phase::Playing);
                let key = game.controls.keys[0][5];
                let mut input = Input::default();
                input.key(key, true);
                input.key(key, false);
                game.update(
                    Duration::from_millis(17),
                    Some(&input),
                    Some(&mut client),
                    false,
                    |_| panic!("no simulation step should be repeated"),
                )?;
                let mut bytes = [0; DATAGRAM_LIMIT + 1];
                while let Some((n, _)) = receive(&socket, &mut bytes)? {
                    if let Some(Packet::Direct {
                        message: Message::Inputs(inputs),
                        ..
                    }) = Packet::decode(&bytes[..n])
                    {
                        for input in inputs {
                            host.submit(input)?;
                        }
                    }
                }
                while host.tick() < stopped {
                    game.receive(host.advance()?, &mut client)?;
                }
                let Timeline::Connected(peer) = &mut game.timeline else {
                    unreachable!()
                };
                assert_eq!(peer.phase(), Phase::Playing);
                assert_eq!(peer.rollbacks() > 0, predicted_win);
                peer.advance_to(stopped + 1)?;
                let frame = host.advance()?;
                assert!(frame.inputs[0].inputs.next_weapon);
                assert_eq!(peer.hash(), frame.hash);
                game.receive(frame, &mut client)?;
                host.schedule(host.tick() + 1, Command::End)?;
                game.receive(host.advance()?, &mut client)?;
                assert_eq!(game.take_recording().unwrap().verify()?, host.snapshot());
            }
            Ok(())
        }

        #[test]
        fn damaged_batch_records_the_verified_prefix_before_requesting_a_snapshot() -> Result<()> {
            let (mut host, mut game, mut client, socket) = score_match()?;
            game.predict_to(12, |_| {})?;
            host.schedule(2, Command::PauseSlots(2))?;
            host.schedule(3, Command::PauseSlots(0))?;
            let pause = host.advance()?;
            let resume = host.advance()?;
            let prefix = host.snapshot();
            host.submit(InputFrame { tick: 4, ..shot() })?;
            let valid = host.advance()?;
            let mut damaged = valid.clone();
            damaged.hash[0] ^= 1;
            let mut confirmed = Vec::new();
            game.receive_frames([pause, resume, damaged], &mut client, |state| {
                confirmed.push((state.tick, state.phase));
            })?;
            assert_eq!(confirmed, [(2, Phase::Paused), (3, Phase::Playing)]);
            assert_eq!(game.confirmed(), (prefix.tick, prefix.hash));
            assert_eq!(game.recording.as_ref().unwrap().verify()?, prefix);
            assert_eq!(game.network_peer().unwrap().rollbacks(), 1);
            assert!(game.awaiting_snapshot);
            game.receive_frames([valid], &mut client, |_| panic!("still awaiting snapshot"))?;
            let mut bytes = [0; DATAGRAM_LIMIT + 1];
            let mut requests = 0;
            while let Some((n, _)) = receive(&socket, &mut bytes)? {
                if matches!(
                    Packet::decode(&bytes[..n]),
                    Some(Packet::Direct {
                        message: Message::RequestSnapshot { .. },
                        ..
                    })
                ) {
                    requests += 1;
                }
            }
            assert_eq!(requests, 1);
            game.sync(host.sync_snapshot_since(prefix.tick))?;
            assert!(!game.awaiting_snapshot);
            assert_eq!(game.confirmed(), (host.tick(), host.hash()));
            assert_eq!(game.take_recording().unwrap().verify()?, host.snapshot());
            Ok(())
        }

        #[test]
        fn confirmed_score_limit_closes_the_input_queue_without_an_end_command() -> Result<()> {
            let (mut host, mut game, mut client, socket) = score_match()?;
            let pending = InputFrame {
                tick: TICK_RATE + 1,
                ..shot()
            };
            client.submit(pending.clone())?;
            host.submit(shot())?;
            let mut frames = Vec::new();
            let mut expected = Vec::new();
            while host.phase() != Phase::Ended && host.tick() < TICK_RATE {
                let frame = host.advance()?;
                assert!(!frame.commands.contains(&Command::End));
                expected.push((frame.tick, host.world().events.clone()));
                frames.push(frame);
            }
            let mut observed = Vec::new();
            game.receive_frames(frames, &mut client, |snapshot| {
                let audio = AudioFrame::confirmed(snapshot);
                observed.push((audio.command_tick, audio.world.events.clone()));
            })?;
            assert_eq!(observed, expected);
            assert!(observed.iter().any(|(_, events)| events
                .iter()
                .any(|event| matches!(event, bulanci_core::GameEvent::Fired { .. }))));
            assert!(game.complete());
            let mut bytes = [0; DATAGRAM_LIMIT + 1];
            while receive(&socket, &mut bytes)?.is_some() {}
            client.submit(pending)?;
            client.set_paused(true)?;
            client.send_bonus_key(0)?;
            assert!(receive(&socket, &mut bytes)?.is_none());
            let delay = host.config().input_delay;
            assert_eq!(client.next_input_tick(host.tick(), delay), None);
            assert_eq!(client.stats().unwrap().input_delay, delay);
            assert_eq!(game.take_recording().unwrap().verify()?, host.snapshot());
            Ok(())
        }
    }

    #[test]
    fn multiplayer_weapon_selection_replays_while_training_always_uses_all_weapons() -> Result<()> {
        use bulanci_core::{Weapon, WeaponMode};
        let mut setup = two_players();
        setup.weapon_mode = WeaponMode::BasicWeapons;
        let source = LevelSource::stock(setup.level)?;
        let mut game = Session::local(&setup, config(&setup, &source, 57, false)?, source.clone())?;
        assert_eq!(
            game.world().round.rules.weapon_mode,
            WeaponMode::BasicWeapons
        );
        assert_eq!(game.world().pickups.len(), 1);
        assert_eq!(game.world().pickups[0].weapon, Weapon::Shotgun);
        let playback = Session::playback(game.take_recording().unwrap())?;
        assert_eq!(playback.world(), game.world());
        setup.total = 1;
        setup.players.truncate(1);
        let training = Session::local(&setup, config(&setup, &source, 57, false)?, source)?;
        assert_eq!(training.world().round.rules, RoundRules::training());
        assert!(training.world().pickups.is_empty());
        assert_eq!(setup.weapon_mode, WeaponMode::BasicWeapons);
        Ok(())
    }

    #[test]
    fn departed_seat_colors_survive_recording_handoff_and_recovered_history() -> Result<()> {
        let config = MatchConfig {
            capacity: 4,
            networked: true,
            ..Default::default()
        };
        let roster = [(0, 5), (3, 7)]
            .into_iter()
            .map(|(id, team)| RosterEntry {
                id,
                team,
                name: format!("Player {id}"),
            })
            .collect();
        let simulation = config.simulation()?;
        let mut host = Authority::new(config, simulation, roster)?;
        let players = two_players().players;
        let mut live = Session::online(host.snapshot(), &[0], &players[..1])?;
        let mut history = Replay::new(host.snapshot());
        host.schedule(1, Command::Start)?;
        history.record(host.advance()?)?;
        host.schedule(
            2,
            Command::Join(RosterEntry {
                id: 1,
                team: 6,
                name: "Player 1".into(),
            }),
        )?;
        history.record(host.advance()?)?;
        host.schedule(3, Command::Leave(1))?;
        host.schedule(3, Command::Leave(3))?;
        history.record(host.advance()?)?;
        live.sync(host.sync_snapshot())?;
        let mut late = Session::online(host.snapshot(), &[0], &players[..1])?;
        assert_eq!(late.seat_colors[3], None);
        late.receive_history(history)?;
        for session in [&mut live, &mut late] {
            assert!(session.take_recording().is_some());
            assert_eq!(session.seat_colors, [Some(5), Some(6), None, Some(7)]);
        }
        Ok(())
    }

    #[test]
    fn replay_rotation_preserves_the_departed_victim_for_both_local_players() -> Result<()> {
        let config = MatchConfig {
            capacity: 4,
            networked: true,
            rules: RoundRules {
                limit: 2,
                ..Default::default()
            },
            ..Default::default()
        };
        let roster = (0..4)
            .map(|id| RosterEntry {
                id,
                team: 2 * id + 1,
                name: format!("P{id}"),
            })
            .collect();
        let mut host = Authority::new(config.clone(), config.simulation()?, roster)?;
        let players = two_players().players;
        let mut live = Session::online(host.snapshot(), &[0, 1], &players)?;
        host.schedule(1, Command::Start)?;
        host.submit(InputFrame {
            tick: 2,
            player: 2,
            inputs: FrameInputs {
                shoot: true,
                ..Default::default()
            },
        })?;
        for _ in 0..TICK_RATE {
            host.advance()?;
        }
        assert_eq!(host.simulation().player(2).unwrap().kills_by_victim[3], 1);
        let mut late = Session::online(host.snapshot(), &[0, 1], &players)?;
        host.schedule(host.tick() + 1, Command::Leave(3))?;
        host.advance()?;
        for session in [&mut live, &mut late] {
            session.sync(host.sync_snapshot())?;
        }
        let cut = host.tick();
        let mut tail = Replay::new(host.snapshot());
        while host.tick() < 2 * TICK_RATE {
            tail.record(host.advance()?)?;
        }
        late.receive_history(tail.clone())?;
        assert!(late.needs_history());
        for session in [&mut live, &mut late] {
            session.sync_through(host.snapshot(), cut)?;
            assert!(session.needs_history());
            session.receive_history(tail.clone())?;
            assert!(session.complete());
            assert_eq!(session.world().round.winner, Some(2));
            assert_eq!(session.take_recording().as_ref(), Some(&tail));
            assert_eq!(session.seat_colors[3], Some(7));
        }
        assert_eq!(live.take_finished_part().unwrap().verify()?, tail.initial);
        assert!(late.take_finished_part().is_none());
        assert_eq!(Replay::decode(&tail.encode()?)?.verify()?, host.snapshot());
        Ok(())
    }

    #[test]
    fn split_snapshot_recovery_rotates_before_the_buffered_final_frames() -> Result<()> {
        let config = MatchConfig {
            capacity: 3,
            networked: true,
            seed: 7240,
            ..MatchConfig::for_map(65856)?
        };
        let roster = (0..config.capacity)
            .map(|id| RosterEntry {
                id,
                team: id,
                name: format!("P{id}"),
            })
            .collect();
        let mut host = Authority::new(config.clone(), config.simulation()?, roster)?;
        let mut first = Replay::new(host.snapshot());
        host.schedule(1, Command::Start)?;
        first.record(host.advance()?)?;
        let before = host.sync_snapshot();
        host.schedule(2, Command::PauseSlots(0b110))?;
        first.record(host.advance()?)?;
        let at_cut = host.sync_snapshot();
        let boundary = host.tick();
        let mut last = Replay::new(host.snapshot());
        host.schedule(3, Command::PauseSlots(0))?;
        host.submit(InputFrame {
            tick: 3,
            player: 2,
            inputs: FrameInputs {
                shoot: true,
                ..Default::default()
            },
        })?;
        last.record(host.advance()?)?;
        host.schedule(4, Command::Leave(0))?;
        last.record(host.advance()?)?;
        let penultimate = host.snapshot();
        host.schedule(5, Command::End)?;
        last.record(host.advance()?)?;
        for snapshot in [before, at_cut] {
            let mut session =
                Session::online(first.initial.clone(), &[1, 2], &two_players().players)?;
            let Timeline::Connected(peer) = &mut session.timeline else {
                unreachable!()
            };
            for frame in last.frames.iter().rev() {
                peer.receive(frame.to_frame())?;
            }
            if snapshot.tick < boundary {
                peer.receive(first.frames.last().unwrap().to_frame())?;
            }
            assert_eq!(peer.confirmed_tick(), 0);
            session.sync_through(snapshot, boundary)?;
            assert!(session.complete());
            assert_eq!(session.confirmed(), (host.tick(), host.hash()));
            let head = session.take_finished_part().unwrap();
            let tail = session.take_recording().unwrap();
            assert_eq!(head, first);
            assert_eq!(tail, last);
            assert_eq!(head.verify()?, tail.initial);
            let mut player = Replay::decode(&tail.encode()?)?.into_player()?;
            assert!(!player.seek_while(host.tick(), |s| s.tick < penultimate.tick)?);
            assert_eq!(player.snapshot(), &penultimate);
            for _ in 0..2 {
                player.seek(host.tick())?;
                assert!(player.finished());
                assert_eq!(player.snapshot(), &host.snapshot());
                player.seek(boundary)?;
                assert_eq!(player.snapshot(), &tail.initial);
            }
        }
        Ok(())
    }

    #[test]
    fn a_reordered_end_after_four_hours_keeps_the_complete_next_part() -> Result<()> {
        use std::net::{Ipv4Addr, UdpSocket};
        let mut start = split_match(false)?.snapshot();
        start.tick = REPLAY_PART_TICKS - 1;
        start.hash = start.state_hash()?;
        let mut host = Authority::from_snapshot(start.clone())?;
        let mut session = Session::online(start, &[1, 2], &two_players().players)?;
        let socket = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0))?;
        let mut network = NetworkClient::join(socket.local_addr()?, "P1")?;
        host.schedule(REPLAY_PART_TICKS, Command::PauseSlots(0b110))?;
        let missing = host.advance()?;
        let mut last = Replay::new(host.snapshot());
        host.schedule(REPLAY_PART_TICKS + 1, Command::End)?;
        let end = host.advance()?;
        last.record(end.clone())?;
        session.receive(end, &mut network)?;
        assert!(session.needs_history());
        session.receive(missing, &mut network)?;
        assert!(session.complete());
        assert!(session.take_finished_part().is_none());
        assert_eq!(session.take_recording().as_ref(), Some(&last));
        assert_eq!(last.verify()?, host.snapshot());
        Ok(())
    }

    #[test]
    fn resync_across_a_replay_boundary_keeps_every_tick_and_the_exact_checkpoint() -> Result<()> {
        let setup = two_players();
        let source = LevelSource::stock(setup.level)?;
        let mut game = Session::local(&setup, config(&setup, &source, 123, false)?, source)?;
        let first = game.recording.as_ref().unwrap().initial.clone();
        let mut at_cut = Session::online(first.clone(), &[0], &setup.players[..1])?;
        let mut guest = Session::online(first, &[0], &setup.players[..1])?;
        let Timeline::Local(host) = &game.timeline else {
            unreachable!()
        };
        guest.sync(host.sync_snapshot())?;
        let mut late = Session::online(host.snapshot(), &[0], &setup.players[..1])?;
        let mut missing = Session::online(host.snapshot(), &[0], &setup.players[..1])?;
        let mut rejected = Session::online(host.snapshot(), &[0], &setup.players[..1])?;
        rejected.history_unavailable();
        assert!(late.needs_history() && missing.needs_history());
        game.update(Duration::from_millis(100), None, None, false, |_| {})?;
        game.pause(None, true)?;
        let Timeline::Local(host) = &game.timeline else {
            unreachable!()
        };
        let checkpoint = host.snapshot();
        let cut = checkpoint.tick;
        at_cut.sync(host.sync_snapshot())?;
        let mut wrong = checkpoint.clone();
        wrong.hash[0] ^= 1;
        assert!(game.begin_next_part(wrong).is_err());
        assert!(game.take_finished_part().is_none());
        game.begin_next_part(checkpoint.clone())?;
        game.pause(None, false)?;
        game.update(Duration::from_millis(100), None, None, false, |_| {})?;
        game.end_round(None)?;
        let Timeline::Local(host) = &game.timeline else {
            unreachable!()
        };
        guest.sync_through(host.sync_snapshot(), cut)?;
        late.sync_through(host.sync_snapshot(), cut)?;
        rejected.sync_through(host.sync_snapshot(), cut)?;
        missing.sync_through(host.snapshot(), cut)?;
        at_cut.sync_through(host.snapshot(), cut)?;
        assert!(guest.complete());
        assert!(late.complete());
        assert!(missing.needs_history() && !missing.complete());
        assert!(at_cut.needs_history());
        let head = game.take_finished_part().unwrap();
        let tail = game.take_recording().unwrap();
        assert!(rejected.complete());
        assert!(rejected.take_finished_part().is_none());
        assert_eq!(rejected.take_recording().as_ref(), Some(&tail));
        assert!(late.take_finished_part().is_none());
        assert_eq!(late.take_recording().as_ref(), Some(&tail));
        assert!(missing.take_finished_part().is_none());
        assert!(missing.take_recording().is_none());
        missing.receive_history(head.clone())?;
        assert!(missing.needs_history());
        missing.receive_history(tail.clone())?;
        assert!(missing.complete());
        assert_eq!(missing.take_recording().as_ref(), Some(&tail));
        assert_eq!(at_cut.take_finished_part().as_ref(), Some(&head));
        at_cut.receive_history(tail.clone())?;
        assert_eq!(at_cut.take_recording().as_ref(), Some(&tail));
        assert_eq!(guest.take_finished_part().as_ref(), Some(&head));
        assert_eq!(guest.take_recording().as_ref(), Some(&tail));
        assert_eq!(Replay::decode(&head.encode()?)?.verify()?, checkpoint);
        assert_eq!(tail.initial, checkpoint);
        assert_eq!(tail.frames[0].tick, cut + 1);
        assert_eq!(
            Replay::decode(&tail.encode()?)?.verify()?.hash,
            game.confirmed().1
        );
        Ok(())
    }

    #[cfg(not(target_arch = "wasm32"))]
    mod exports {
        use super::*;
        use crate::gameplay::save_round;
        use std::{fs, path::PathBuf};

        struct Directory(PathBuf);

        impl Directory {
            fn new() -> Result<Self> {
                let path =
                    std::env::temp_dir().join(format!("bulanci-replay-{}", fastrand::u64(..)));
                fs::create_dir(&path)?;
                Ok(Self(path))
            }
        }

        impl Drop for Directory {
            fn drop(&mut self) {
                let _ = fs::remove_dir_all(&self.0);
            }
        }

        #[test]
        fn rematch_numbering_only_advances_after_a_successful_export() -> Result<()> {
            let root = Directory::new()?;
            let dir = root.0.join("recordings");
            let base = dir.join("room.obr");
            let mut rounds = 0;
            assert!(save_round(b"opening", &base, &mut rounds).is_err());
            assert_eq!(rounds, 0);
            fs::create_dir(&dir)?;
            fs::write(&base, b"previous session")?;
            assert_eq!(save_round(b"opening", &base, &mut rounds)?, base);
            fs::write(dir.join("room-2.obr"), b"keep")?;
            assert_eq!(
                save_round(b"rematch", &base, &mut rounds)?,
                dir.join("room-3.obr")
            );
            let offline = root.0.join("offline");
            fs::rename(&dir, &offline)?;
            assert!(save_round(b"final", &base, &mut rounds).is_err());
            assert_eq!(rounds, 3);
            fs::rename(offline, &dir)?;
            assert_eq!(
                save_round(b"final", &base, &mut rounds)?,
                dir.join("room-4.obr")
            );
            assert_eq!(fs::read(base)?, b"opening");
            assert_eq!(fs::read(dir.join("room-2.obr"))?, b"keep");
            assert_eq!(fs::read(dir.join("room-3.obr"))?, b"rematch");
            assert_eq!(fs::read(dir.join("room-4.obr"))?, b"final");
            Ok(())
        }

        #[test]
        #[ignore = "requires orig/bulanci.exe"]
        fn recovered_exports_keep_the_opening_part_and_the_final_rematch() -> Result<()> {
            let mut app = ClientApp::isolated(&crate::options::Options::reference([])?)?;
            let root = Directory::new()?;
            let dir = root.0.join("recordings");
            let base = dir.join("match.obr");
            app.game.output = Some(base.clone());
            let mut host = split_lobby(false)?;
            let start = host.snapshot();
            let online = || Session::online(start.clone(), &[1, 2], &two_players().players);
            let mut match_one = online()?;
            host.advance()?;
            host.advance()?;
            let checkpoint = host.snapshot();
            host.schedule(host.tick() + 1, Command::End)?;
            host.advance()?;
            match_one.sync_through(host.sync_snapshot(), checkpoint.tick)?;
            app.game.session = Some(match_one);
            assert!(app.save_finished_part(false).is_err());
            fs::create_dir(&dir)?;
            app.finish_recording()?;
            let first = Replay::load(&base)?;
            let second = Replay::load(dir.join("match-2.obr"))?;
            assert_eq!(first.initial, start);
            assert_eq!(first.verify()?, checkpoint);
            assert_eq!(second.initial, checkpoint);
            assert_eq!(second.verify()?, host.snapshot());
            let mut rematch = online()?;
            rematch.sync(host.sync_snapshot())?;
            app.game.session = Some(rematch);
            let offline = root.0.join("offline");
            fs::rename(&dir, &offline)?;
            assert!(app.finish_recording().is_err());
            fs::rename(offline, &dir)?;
            app.finish_recording()?;
            app.finish_recording()?;
            let last = Replay::load(dir.join("match-3.obr"))?;
            assert_eq!(last.initial, start);
            assert_eq!(last.verify()?, host.snapshot());
            assert!(!dir.join("match-4.obr").exists());
            Ok(())
        }
    }

    #[test]
    fn online_recording_waits_for_the_start_even_with_confirmed_later_frames() -> Result<()> {
        let setup = two_players();
        let source = LevelSource::stock(setup.level)?;
        let mut host = Session::local(&setup, config(&setup, &source, 123, false)?, source)?;
        let checkpoint = host.recording.as_ref().unwrap().verify()?;
        let mut client = Session::online(checkpoint, &[0], &setup.players[..1])?;
        host.update(Duration::from_millis(100), None, None, false, |_| {})?;
        let full = host.take_recording().unwrap();
        let Timeline::Local(authority) = &host.timeline else {
            unreachable!()
        };
        client.sync(authority.sync_snapshot())?;
        assert!(client.needs_history());
        assert_eq!(client.recording.as_ref().unwrap().frames, &full.frames[1..]);
        assert!(client.take_recording().is_none());
        client.receive_history(full.clone())?;
        assert_eq!(client.take_recording(), Some(full));
        assert!(client.take_recording().is_none());
        Ok(())
    }

    #[test]
    fn missing_history_does_not_hide_the_final_score_or_publish_a_partial_replay() -> Result<()> {
        let setup = two_players();
        let source = LevelSource::stock(setup.level)?;
        let mut host = Session::local(&setup, config(&setup, &source, 123, false)?, source)?;
        let checkpoint = host.recording.as_ref().unwrap().verify()?;
        let mut late = Session::online(checkpoint, &[0], &setup.players[..1])?;
        let mut live = Session::online(
            host.recording.as_ref().unwrap().initial.clone(),
            &[0],
            &setup.players[..1],
        )?;
        host.update(Duration::from_millis(100), None, None, false, |_| {})?;
        host.end_round(None)?;
        let Timeline::Local(authority) = &host.timeline else {
            unreachable!()
        };
        for peer in [&mut late, &mut live] {
            peer.sync(authority.sync_snapshot())?;
        }
        assert!(late.needs_history());
        assert!(late.round_over());
        assert!(!late.complete());
        assert!(live.complete());
        for peer in [&mut late, &mut live] {
            peer.history_unavailable();
            assert!(peer.complete());
            assert_eq!(peer.confirmed(), host.confirmed());
        }
        assert!(late.take_recording().is_none());
        assert_eq!(live.take_recording(), host.take_recording());
        Ok(())
    }

    #[test]
    fn existing_split_bindings_do_not_also_record_bonus_commands() -> Result<()> {
        let mut setup = two_players();
        setup.players[1].keys[4] = KeyCode::F5;
        let source = LevelSource::stock(setup.level)?;
        let mut session = Session::local(&setup, config(&setup, &source, 57, false)?, source)?;
        let mut input = Input::default();
        input.key(KeyCode::F5, true);
        input.key(KeyCode::F6, true);
        session.update(Duration::from_millis(17), Some(&input), None, false, |_| {})?;
        let replay = session.recording.as_ref().unwrap();
        let frame = replay.frames.last().unwrap();
        assert_eq!(
            frame.commands.as_ref(),
            [Command::BonusKey { source: 0, key: 1 }]
        );
        assert!(frame.controls(1).unwrap().shoot);
        assert_eq!(replay.verify()?.hash, session.confirmed().1);
        Ok(())
    }

    #[test]
    fn bonus_keyboard_edges_replay_at_the_same_tick_and_skip_countdown() -> Result<()> {
        let setup = two_players();
        let source = LevelSource::stock(setup.level)?;
        let mut keys = Input::default();
        for key in [KeyCode::F5, KeyCode::F8, KeyCode::F8, KeyCode::F6] {
            keys.key(key, true);
            keys.key(key, true);
            keys.key(key, false);
        }
        for countdown in [true, false] {
            let config = config(&setup, &source, 57, countdown)?;
            let mut session = Session::local(&setup, config, source.clone())?;
            session.update(Duration::from_millis(17), Some(&keys), None, false, |_| {})?;
            for _ in 0..3 {
                session.update(Duration::from_millis(200), None, None, false, |_| {})?;
            }
            assert_eq!(session.world().players[0].invisible, !countdown);
            let replay = session.recording.as_ref().unwrap();
            assert_eq!(replay.verify()?.hash, session.confirmed().1);
        }
        Ok(())
    }

    #[test]
    fn a_local_bonus_resolves_during_pause_and_replays_with_the_world_frozen() -> Result<()> {
        let setup = two_players();
        let source = LevelSource::stock(setup.level)?;
        let mut game = Session::local(&setup, config(&setup, &source, 57, false)?, source)?;
        let mut keys = Input::default();
        for key in [KeyCode::F5, KeyCode::F8, KeyCode::F8, KeyCode::F6] {
            keys.key(key, true);
            keys.key(key, false);
        }
        let before = game.confirmed().0;
        game.update(Duration::from_millis(17), Some(&keys), None, false, |_| {})?;
        game.pause(None, true)?;
        let frozen = (game.world().tick, game.level().unwrap().now_ms);
        assert!(!game.world().players[0].invisible);
        let mut activated = None;
        for _ in 0..2 {
            game.update(Duration::from_millis(200), None, None, true, |state| {
                if state.world().players[0].invisible {
                    activated.get_or_insert(state.confirmed().0);
                }
            })?;
        }
        assert!(game.world().players[0].invisible);
        assert_eq!(game.world().round.paused_slots, 0b11);
        assert_eq!((game.world().tick, game.level().unwrap().now_ms), frozen);
        let done = game.confirmed();
        assert_eq!(activated.unwrap() - before, TICK_RATE * 400 / 1000);
        let replay = game.recording.as_ref().unwrap();
        let paused = Replay::decode(&replay.encode()?)?.verify()?;
        assert_eq!(paused.hash, done.1);
        assert!(paused.simulation.player(0).unwrap().invisible);
        game.pause(None, false)?;
        assert_eq!(game.world().round.paused_slots, 0);
        assert!(game.world().players[0].invisible);
        game.pause(None, true)?;
        let paused_again = game.confirmed();
        game.update(Duration::from_millis(200), None, None, true, |_| {})?;
        assert_eq!(game.confirmed(), paused_again);
        game.pause(None, false)?;
        assert_eq!(
            game.recording.as_ref().unwrap().verify()?.hash,
            game.confirmed().1
        );
        Ok(())
    }

    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    #[ignore = "requires the supplied game resources"]
    fn local_pause_records_the_score_reels_and_stops_when_they_settle() -> Result<()> {
        let config = MatchConfig::default();
        let roster = (0..2)
            .map(|id| RosterEntry {
                id,
                name: format!("P{id}"),
                team: id,
            })
            .collect();
        let mut host = Authority::new(config.clone(), config.simulation()?, roster)?;
        host.schedule(1, Command::Start)?;
        host.advance()?;
        let recording = Replay::new(host.snapshot());
        let setup = two_players();
        let game = Session::new(
            Timeline::Local(Box::new(host)),
            Some(recording),
            Controls::new(vec![0, 1], &setup.players)?,
            1,
        );
        let options = crate::options::Options::reference([])?;
        let mut app = crate::app::ClientApp::isolated(&options)?;
        app.enter_play(game, None);
        let game = app.game.session.as_mut().unwrap();
        let mut input = Input::default();
        input.key(setup.players[0].keys[4], true);
        game.update(config.tick_duration(), Some(&input), None, false, |_| {})?;
        while game.world().deaths.is_empty() && game.confirmed().0 < TICK_RATE {
            game.update(config.tick_duration(), None, None, false, |_| {})?;
        }
        assert_eq!(game.world().players[0].score, 1);
        let hit = game.confirmed().0;
        let frozen = game.simulation().elapsed_ms();
        game.pause(None, true)?;
        assert!(game.pause_timers_pending());
        for _ in 0..10 {
            game.update(Duration::from_millis(200), None, None, true, |_| {})?;
        }
        assert_eq!(game.simulation().elapsed_ms(), frozen);
        assert_eq!(game.confirmed().0 - hit, TICK_RATE * 14 / 10);
        assert!(!game.pause_timers_pending());
        let paused = game.confirmed();
        let mut replay = Session::playback(game.take_recording().unwrap())?;
        while !replay.complete() {
            replay.update(config.tick_duration(), None, None, false, |_| {})?;
        }
        assert_eq!(replay.confirmed(), paused);
        assert_eq!(replay.simulation().elapsed_ms(), frozen);
        Ok(())
    }

    #[test]
    fn resuming_a_timed_round_waits_for_the_next_tick_in_live_play_and_replay() -> Result<()> {
        let mut setup = two_players();
        setup.total = 1;
        setup.players.truncate(1);
        let source = LevelSource::stock(setup.level)?;
        let mut settings = config(&setup, &source, 57, false)?;
        settings.rules.limit = 1;
        let mut game = Session::local(&setup, settings, source)?;
        let tick = Duration::from_nanos(SECOND.div_ceil(TICK_RATE));
        for _ in 2..TICK_RATE {
            game.update(tick, None, None, false, |_| {})?;
        }
        game.pause(None, true)?;
        assert_eq!(game.level().unwrap().now_ms, 983);
        game.pause(None, false)?;
        let resumed = game.confirmed();
        assert!(!game.complete());
        assert_eq!(game.level().unwrap().now_ms, 983);
        assert_eq!(game.hud.timer_seconds(game.world(), 983), 1);
        game.update(tick, None, None, false, |_| {})?;
        assert!(game.complete());
        assert_eq!(game.level().unwrap().now_ms, 1000);
        assert_eq!(game.hud.timer_seconds(game.world(), 1000), 0);
        let bytes = game.take_recording().unwrap().encode()?;
        let mut replay = Session::playback(Replay::decode(&bytes)?)?;
        for _ in replay.confirmed().0..resumed.0 {
            replay.update(tick, None, None, false, |_| {})?;
        }
        assert_eq!(replay.confirmed(), resumed);
        assert!(!replay.complete());
        assert_eq!(replay.hud.timer_seconds(replay.world(), 983), 1);
        replay.update(tick, None, None, false, |_| {})?;
        assert!(replay.complete());
        assert_eq!(replay.confirmed(), game.confirmed());
        assert_eq!(replay.hud.timer_seconds(replay.world(), 1000), 0);
        Ok(())
    }

    #[test]
    fn local_pause_tracks_both_seats_and_replays_resume() -> Result<()> {
        let setup = two_players();
        let source = LevelSource::stock(setup.level)?;
        let mut game = Session::local(&setup, config(&setup, &source, 123, false)?, source)?;
        game.pause(None, true)?;
        assert_eq!(game.world().round.paused_slots, 0b11);
        game.pause(None, false)?;
        assert_eq!(game.world().round.paused_slots, 0);
        let recording = game.recording.as_ref().unwrap();
        assert_eq!(recording.verify()?.hash, game.confirmed().1);
        Ok(())
    }

    #[test]
    fn reconnect_after_a_history_gap_keeps_the_verified_prefix_across_part_rollover() -> Result<()>
    {
        let mut host = split_lobby(false)?;
        let mut game = Session::online(host.snapshot(), &[1, 2], &two_players().players)?;
        let mut tape = Replay::new(host.snapshot());
        for _ in 0..8 {
            tape.record(host.advance()?)?;
        }
        game.sync(host.sync_snapshot())?;
        let prefix = tape.clone();
        for _ in 0..4 {
            tape.record(host.advance()?)?;
        }
        let cut = host.snapshot();
        let mut next = Replay::new(cut.clone());
        next.record(host.advance()?)?;
        game.sync_through(host.snapshot(), cut.tick)?;
        assert!(game.needs_history());
        let previous = game.repair.as_mut().unwrap().prefix.take().unwrap();
        assert_eq!(previous, prefix);
        let bytes = tape.encode_since(previous.cursor())?;
        game.receive_history(previous.resume(&bytes)?)?;
        assert_eq!(game.take_finished_part(), Some(tape));
        assert!(game.needs_history());
        game.receive_history(next.clone())?;
        assert!(!game.needs_history());
        assert_eq!(game.take_recording(), Some(next));
        Ok(())
    }

    #[test]
    fn a_second_resync_reuses_the_history_that_was_still_in_flight() -> Result<()> {
        let mut host = split_lobby(false)?;
        let mut game = Session::online(host.snapshot(), &[1, 2], &two_players().players)?;
        let mut tape = Replay::new(host.snapshot());
        tape.record(host.advance()?)?;
        game.sync(host.sync_snapshot())?;
        for attempt in 0..2 {
            let end = host.tick() + 8;
            while host.tick() < end {
                tape.record(host.advance()?)?;
            }
            game.sync(host.snapshot())?;
            assert!(game.needs_history());
            let prefix = game.repair.as_mut().unwrap().prefix.take().unwrap();
            assert_eq!(prefix.last_tick(), end - 8 - attempt);
            let bytes = tape.encode_since(prefix.cursor())?;
            if attempt == 0 {
                tape.record(host.advance()?)?;
                game.sync(host.snapshot())?;
            }
            game.receive_history(prefix.resume(&bytes)?)?;
        }
        assert!(!game.needs_history());
        assert_eq!(game.take_recording(), Some(tape));
        Ok(())
    }

    #[test]
    fn resync_recovers_the_whole_match_even_if_an_old_transfer_arrives_first() -> Result<()> {
        let setup = two_players();
        let source = LevelSource::stock(setup.level)?;
        let mut local = Session::local(&setup, config(&setup, &source, 57, false)?, source)?;
        let mut history = local.recording.take().unwrap();
        let mut remote = Session::online(history.initial.clone(), &[0], &setup.players[..1])?;
        let Timeline::Local(host) = &mut local.timeline else {
            unreachable!()
        };
        let early = history.clone();
        for _ in 0..TICK_RATE * 20 {
            history.record(host.advance()?)?;
        }
        remote.sync(host.snapshot())?;
        assert!(remote.needs_history());
        remote.receive_history(early)?;
        assert!(remote.needs_history());
        remote.receive_history(history.clone())?;
        assert!(!remote.needs_history());
        assert_eq!(remote.recording.as_ref(), Some(&history));
        assert_eq!(history.verify()?.hash, remote.confirmed().1);
        Ok(())
    }

    #[test]
    fn full_and_partial_replays_emit_each_frame_once_through_restart() -> Result<()> {
        for finished in [false, true] {
            let setup = two_players();
            let source = LevelSource::stock(setup.level)?;
            let mut session = Session::local(&setup, config(&setup, &source, 57, false)?, source)?;
            let first = session.confirmed();
            session.update(Duration::from_millis(100), None, None, false, |_| {})?;
            if finished {
                session.end_round(None)?;
            }
            let last = session.confirmed();
            let mut playback = Session::playback(session.take_recording().unwrap())?;
            for _ in 0..2 {
                let mut ticks = Vec::new();
                playback.update(LONG_FRAME, None, None, false, |s| {
                    ticks.push(s.confirmed().0)
                })?;
                assert!(ticks.into_iter().eq(first.0 + 1..=last.0));
                assert_eq!(playback.confirmed(), last);
                assert!(playback.complete());
                assert_eq!(playback.world().round.finished, finished);
                playback.update(LONG_FRAME, None, None, false, |_| {
                    panic!("duplicate final tick")
                })?;
                let mut restart = Input::default();
                restart.key(KeyCode::Space, true);
                assert!(playback.playback_keys(&restart)?);
                assert_eq!(playback.confirmed(), first);
                assert!(!playback.complete());
            }
        }
        Ok(())
    }

    #[test]
    fn paused_replay_rewinds_to_the_first_visible_frame() -> Result<()> {
        for countdown in [false, true] {
            let setup = two_players();
            let source = LevelSource::stock(setup.level)?;
            let settings = config(&setup, &source, 57, countdown)?;
            let mut session = Session::local(&setup, settings, source)?;
            let first = session.confirmed();
            let lights = session.countdown();
            session.update(Duration::from_millis(100), None, None, false, |_| {})?;
            let recording = session.take_recording().unwrap();
            assert!(Session::playback(Replay::new(recording.initial.clone())).is_err());
            let mut playback = Session::playback(recording)?;
            let mut input = Input::default();
            input.key(KeyCode::Space, true);
            assert!(!playback.playback_keys(&input)?);
            assert!(playback.replay_paused);
            for rewind in [KeyCode::Home, KeyCode::ArrowLeft] {
                for key in [KeyCode::Period, rewind] {
                    let mut input = Input::default();
                    input.key(key, true);
                    assert_eq!(playback.playback_keys(&input)?, key == rewind);
                    playback.update(
                        Duration::from_millis(40),
                        Some(&input),
                        None,
                        false,
                        |_| {},
                    )?;
                    if key == KeyCode::Period {
                        assert_eq!(playback.confirmed().0, first.0 + 1);
                    }
                }
                assert!(playback.level().is_some());
                assert_eq!(playback.countdown(), lights);
                assert_eq!(playback.confirmed(), first);
            }
            let mut last = Input::default();
            last.key(KeyCode::ArrowRight, true);
            assert!(playback.playback_keys(&last)?);
            assert!(playback.complete());
            assert!(playback.playback_keys(&input)?);
            assert_eq!(playback.confirmed(), first);
            assert!(!playback.replay_paused);
        }
        Ok(())
    }

    #[test]
    fn command_ticks_follow_dispatch_times_across_refresh_rates_and_hitches() -> Result<()> {
        use crate::gfx::Rect;
        use crate::input::TouchMode;
        use winit::event::TouchPhase::*;

        let run = |frames: Vec<u64>| -> Result<Vec<bulanci_core::replay::RecordedFrame>> {
            let setup = two_players();
            let source = LevelSource::stock(setup.level)?;
            let mut session = Session::local(&setup, config(&setup, &source, 57, false)?, source)?;
            let mut input = Input::default();
            let viewport = Rect::viewport(800, 600);
            input.set_touch_mode(TouchMode::Play { shared: true });
            let mut events = [6, 12, 24, 27, 30, 43, 45, 54, 60, 74, 83, 91]
                .into_iter()
                .peekable();
            let mut previous = Duration::ZERO;
            for millis in frames {
                while let Some(time) = events.next_if(|&time| time <= millis) {
                    input.command_time = Duration::from_millis(time);
                    match time {
                        6 => input.touch(1, Started, (105., 340.), viewport),
                        12 => input.key(KeyCode::Numpad4, true),
                        24 => input.touch(1, Moved, (155., 392.), viewport),
                        27 => input.key(KeyCode::Numpad0, true),
                        30 => input.touch(2, Started, (703., 393.), viewport),
                        43 => input.key(KeyCode::Numpad0, false),
                        45 => input.touch(2, Ended, (703., 393.), viewport),
                        54 => input.touch(3, Started, (592., 436.), viewport),
                        60 => input.touch(3, Ended, (592., 436.), viewport),
                        74 => input.key(KeyCode::Numpad1, true),
                        83 => input.key(KeyCode::Numpad1, false),
                        91 => input.touch(1, Ended, (155., 392.), viewport),
                        _ => unreachable!(),
                    }
                }
                let now = Duration::from_millis(millis);
                input.command_time = now;
                session.update(now - previous, Some(&input), None, false, |_| {})?;
                previous = now;
                input.reset();
            }
            let replay = session.take_recording().unwrap();
            assert_eq!(replay.verify()?.hash, session.confirmed().1);
            Ok(replay.frames)
        };
        let expected = run((1u64..=12).map(|i| (i * 1000).div_ceil(60)).collect())?;
        assert_eq!(expected.len(), 13);
        assert!(expected[1].controls(0).unwrap().up);
        assert!(!expected[1].controls(1).unwrap().shoot);
        assert!(expected[2].controls(0).unwrap().right);
        assert!(expected[2].controls(0).unwrap().shoot);
        assert!(expected[2].controls(1).unwrap().shoot);
        assert!(!expected[3].controls(0).unwrap().shoot);
        assert!(expected[4].controls(0).unwrap().next_weapon);
        assert!(expected[5].controls(1).unwrap().next_weapon);
        assert!(!expected[6].controls(0).unwrap().right);
        for hz in [30u64, 75, 120, 144, 240] {
            let mut frames = (1..=hz / 5).map(|i| i * 1000 / hz).collect::<Vec<_>>();
            if frames.last() != Some(&200) {
                frames.push(200);
            }
            assert_eq!(run(frames)?, expected, "{hz} Hz");
        }
        assert_eq!(run(vec![9, 139, 152, 167, 200])?, expected);
        assert_eq!(
            run(vec![
                9, 17, 50, 54, 60, 67, 100, 107, 114, 150, 157, 166, 200
            ])?,
            expected
        );
        Ok(())
    }

    #[test]
    fn capped_catch_up_keeps_the_fractional_input_deadline() -> Result<()> {
        let setup = two_players();
        let source = LevelSource::stock(setup.level)?;
        let mut game = Session::local(&setup, config(&setup, &source, 57, false)?, source)?;
        let mut input = Input::default();
        input.command_time = Duration::from_millis(1);
        game.update(input.command_time, Some(&input), None, false, |_| {})?;
        input.command_time = Duration::from_secs(1);
        input.key(KeyCode::KeyA, true);
        input.key(KeyCode::KeyA, false);
        input.command_time += Duration::from_nanos(1);
        input.key(KeyCode::Numpad1, true);
        input.key(KeyCode::Numpad1, false);
        input.command_time = Duration::from_millis(1001);
        game.update(Duration::from_secs(1), Some(&input), None, false, |_| {})?;
        input.reset();
        input.command_time = Duration::from_millis(1017);
        game.update(Duration::from_millis(16), Some(&input), None, false, |_| {})?;
        let replay = game.take_recording().unwrap();
        let caught_up = (LONG_FRAME.as_nanos() * TICK_RATE as u128 / SECOND as u128) as usize;
        assert_eq!(replay.frames.len(), caught_up + 2);
        for (tick, frame) in replay.frames.iter().enumerate().skip(1) {
            assert_eq!(frame.controls(0).unwrap().shoot, tick == caught_up);
            assert_eq!(
                frame.controls(1).unwrap().next_weapon,
                tick == caught_up + 1
            );
        }
        assert_eq!(replay.verify()?.hash, game.confirmed().1);
        Ok(())
    }

    #[test]
    fn release_then_press_between_ticks_rearms_shoot_and_cycle_once() -> Result<()> {
        use crate::gfx::Rect;
        use crate::input::TouchMode;
        use winit::event::TouchPhase::*;

        let setup = two_players();
        let source = LevelSource::stock(setup.level)?;
        let mut game = Session::local(&setup, config(&setup, &source, 57, false)?, source)?;
        let mut input = Input::default();
        input.set_touch_mode(TouchMode::Play { shared: true });
        let viewport = Rect::viewport(800, 600);
        let fire = (703., 393.);
        input.touch(1, Started, fire, viewport);
        input.key(KeyCode::Numpad1, true);
        game.update(Duration::from_millis(17), Some(&input), None, false, |_| {})?;
        input.reset();
        input.key(KeyCode::KeyA, true);
        input.touch(1, Ended, fire, viewport);
        input.key(KeyCode::Numpad1, true);
        game.update(Duration::from_millis(17), Some(&input), None, false, |_| {})?;
        input.reset();
        input.key(KeyCode::KeyA, false);
        input.key(KeyCode::Numpad1, false);
        game.update(Duration::from_millis(4), Some(&input), None, false, |_| {})?;
        input.reset();
        input.touch(2, Started, fire, viewport);
        input.key(KeyCode::Numpad1, true);
        game.update(Duration::from_millis(13), Some(&input), None, false, |_| {})?;
        input.reset();
        input.touch(2, Ended, fire, viewport);
        input.key(KeyCode::Numpad1, false);
        game.update(Duration::from_millis(34), Some(&input), None, false, |_| {})?;
        let replay = game.take_recording().unwrap();
        assert_eq!(replay.frames.len(), 6);
        for (frame, held) in replay.frames[1..]
            .iter()
            .zip([true, true, false, true, false])
        {
            assert_eq!(frame.controls(0).unwrap().shoot, held);
            assert_eq!(frame.controls(1).unwrap().next_weapon, held);
        }
        assert_eq!(replay.verify()?.hash, game.confirmed().1);
        Ok(())
    }

    #[test]
    fn fresh_press_on_resume_rearms_the_last_playing_command() -> Result<()> {
        use crate::gfx::Rect;
        use winit::event::WindowEvent;

        for pause in [false, true] {
            let setup = two_players();
            let source = LevelSource::stock(setup.level)?;
            let mut game = Session::local(&setup, config(&setup, &source, 57, false)?, source)?;
            let mut input = Input::default();
            let tick = Duration::from_millis(17);
            input.key(KeyCode::KeyA, true);
            input.key(KeyCode::Numpad1, true);
            game.update(tick, Some(&input), None, false, |_| {})?;
            input.reset();
            if pause {
                game.pause(None, true)?;
                input.key(KeyCode::KeyA, false);
                input.key(KeyCode::Numpad1, false);
                game.update(tick, Some(&input), None, true, |_| {})?;
                input.reset();
                game.pause(None, false)?;
            } else {
                input.handle(&WindowEvent::Focused(false), Rect::default());
                input.handle(&WindowEvent::Focused(true), Rect::default());
            }
            for key in [KeyCode::KeyA, KeyCode::Numpad1] {
                input.key(key, true);
                input.key(key, false);
            }
            game.update(tick * 3, Some(&input), None, false, |_| {})?;
            let replay = game.take_recording().unwrap();
            let resumed = &replay.frames[replay.frames.len() - 3..];
            for (frame, held) in resumed.iter().zip([false, true, false]) {
                assert_eq!(frame.controls(0).unwrap().shoot, held);
                assert_eq!(frame.controls(1).unwrap().next_weapon, held);
            }
            assert_eq!(replay.verify()?.hash, game.confirmed().1);
        }
        Ok(())
    }

    #[test]
    fn deferred_presses_are_bounded_and_do_not_cross_input_ownership() -> Result<()> {
        use crate::gfx::Rect;
        use winit::event::WindowEvent;

        let setup = two_players();
        for boundary in ["active", "blur", "pause", "new_seats"] {
            let mut controls = Controls::new(vec![2, 3], &setup.players)?;
            let mut input = Input::default();
            for _ in 0..10 {
                for key in [KeyCode::KeyA, KeyCode::Numpad1] {
                    input.key(key, true);
                    input.key(key, false);
                }
            }
            controls.latch(Some(&input));
            input.reset();
            let first = controls.frames(1).collect::<Vec<_>>();
            assert!(first[0].inputs.shoot && first[1].inputs.next_weapon);
            match boundary {
                "blur" => {
                    input.handle(&WindowEvent::Focused(false), Rect::default());
                    input.handle(&WindowEvent::Focused(true), Rect::default());
                }
                "pause" => {
                    controls.begin(Some(&input), true);
                }
                "new_seats" => controls = Controls::new(vec![3, 2], &setup.players)?,
                _ => {}
            }
            controls.latch(Some(&input));
            for tick in 2..=8 {
                let sent = controls.frames(tick).collect::<Vec<_>>();
                let pressed = boundary == "active" && tick == 3;
                assert_eq!(sent[0].inputs.shoot, pressed, "{boundary}, {tick}");
                assert_eq!(sent[1].inputs.next_weapon, pressed, "{boundary}, {tick}");
                assert!(!sent[0].inputs.next_weapon && !sent[1].inputs.shoot);
            }
        }
        Ok(())
    }

    #[test]
    fn shared_touch_turn_and_weapon_actions_survive_a_split_frame() -> Result<()> {
        use crate::gfx::Rect;
        use crate::input::TouchMode;
        use winit::event::TouchPhase::*;

        let setup = two_players();
        let source = LevelSource::stock(setup.level)?;
        let mut game = Session::local(&setup, config(&setup, &source, 57, false)?, source)?;
        let mut input = Input::default();
        input.set_touch_mode(TouchMode::Play { shared: true });
        let viewport = Rect::viewport(800, 600);
        input.touch(1, Started, (105., 340.), viewport);
        input.touch(2, Started, (703., 393.), viewport);
        input.touch(2, Ended, (703., 393.), viewport);
        input.key(KeyCode::Numpad4, true);
        game.update(Duration::from_millis(8), Some(&input), None, false, |_| {})?;
        input.reset();
        input.touch(1, Moved, (155., 392.), viewport);
        input.touch(3, Started, (592., 436.), viewport);
        input.touch(3, Ended, (592., 436.), viewport);
        input.key(KeyCode::Numpad0, true);
        game.update(Duration::from_millis(9), Some(&input), None, false, |_| {})?;
        let frame = game.recording.as_ref().unwrap().frames.last().unwrap();
        assert_eq!(
            frame.controls(0).unwrap(),
            FrameInputs {
                right: true,
                shoot: true,
                next_weapon: true,
                ..Default::default()
            }
        );
        assert_eq!(
            frame.controls(1).unwrap(),
            FrameInputs {
                left: true,
                shoot: true,
                ..Default::default()
            }
        );
        input.reset();
        input.key(KeyCode::Numpad0, false);
        game.update(Duration::from_millis(17), Some(&input), None, false, |_| {})?;
        let player = &game.world().players[0];
        assert_eq!(player.facing_dir, bulanci_core::RIGHT);
        assert!(player.walking && !player.previous_input.next_weapon);
        assert!(!player.previous_input.shoot);
        let replay = game.recording.as_ref().unwrap();
        assert_eq!(replay.verify()?.hash, game.confirmed().1);
        Ok(())
    }

    #[test]
    fn two_clients_can_reuse_keys_without_sharing_actions() -> Result<()> {
        let setup = two_players();
        let source = LevelSource::stock(setup.level)?;
        let mut host = Session::local(&setup, config(&setup, &source, 57, false)?, source)?;
        let initial = host.recording.as_ref().unwrap().verify()?;
        let settings = crate::menus::Settings::default();
        let Timeline::Local(authority) = &mut host.timeline else {
            unreachable!()
        };
        for (slot, key) in [(0, KeyCode::Space), (1, KeyCode::KeyC)] {
            let mut peer = Session::online(initial.clone(), &[slot], settings.players(1))?;
            let mut input = Input::default();
            input.key(KeyCode::ArrowRight, true);
            input.key(key, true);
            peer.controls.latch(Some(&input));
            for frame in peer.controls.frames(initial.tick + 1) {
                authority.submit(frame)?;
            }
        }
        let frame = authority.advance()?;
        for action in &frame.inputs {
            assert!(action.inputs.right);
            assert_eq!(action.inputs.shoot, action.player == 0);
            assert_eq!(action.inputs.next_weapon, action.player == 1);
        }
        let replay = host.recording.as_mut().unwrap();
        replay.record(frame)?;
        assert_eq!(replay.verify()?.hash, host.confirmed().1);
        Ok(())
    }

    #[test]
    fn cancelled_finger_between_ticks_only_drops_its_own_action() -> Result<()> {
        use crate::gfx::Rect;
        use crate::input::TouchMode;
        use winit::event::TouchPhase::*;

        let setup = two_players();
        let viewport = Rect::viewport(800, 600);
        for keyboard_shot in [false, true] {
            let mut controls = Controls::new(vec![2, 3], &setup.players)?;
            let mut input = Input::default();
            input.set_touch_mode(TouchMode::Play { shared: true });
            input.touch(1, Started, (703., 393.), viewport);
            input.touch(2, Started, (592., 436.), viewport);
            input.key(KeyCode::Numpad0, true);
            if keyboard_shot {
                input.key(setup.players[0].keys[4], true);
                input.key(setup.players[0].keys[4], false);
            }
            controls.latch(Some(&input));
            input.reset();
            input.touch(1, Cancelled, (703., 393.), viewport);
            input.touch(2, Ended, (592., 436.), viewport);
            controls.latch(Some(&input));
            let frames: Vec<_> = controls.frames(1).collect();
            assert_eq!(frames[0].inputs.shoot, keyboard_shot);
            assert!(frames[0].inputs.next_weapon);
            assert!(frames[1].inputs.shoot && !frames[1].inputs.next_weapon);
            input.reset();
            controls.latch(Some(&input));
            let next = controls.frames(2).next().unwrap();
            assert_eq!(next.inputs, FrameInputs::default());
        }
        Ok(())
    }

    #[test]
    fn blur_and_refocus_before_the_next_tick_discard_pending_shots() -> Result<()> {
        use crate::gfx::Rect;
        use winit::event::WindowEvent;

        let setup = two_players();
        let mut controls = Controls::new(vec![1, 3], &setup.players)?;
        let mut input = Input::default();
        input.key(KeyCode::KeyA, true);
        input.key(KeyCode::Numpad1, true);
        controls.latch(Some(&input));
        input.reset();
        input.handle(&WindowEvent::Focused(false), Rect::default());
        input.handle(&WindowEvent::Focused(true), Rect::default());
        input.key(KeyCode::Numpad0, true);
        controls.latch(Some(&input));
        let frames: Vec<_> = controls.frames(1).collect();
        assert_eq!(frames[0].player, 1);
        assert_eq!(frames[0].inputs, FrameInputs::default());
        assert_eq!(frames[1].player, 3);
        assert!(frames[1].inputs.shoot && !frames[1].inputs.next_weapon);
        Ok(())
    }

    #[test]
    fn fullscreen_chord_does_not_fire_a_rebound_key_or_consume_the_other_seat() -> Result<()> {
        use crate::menus::{Menus, Settings};
        use winit::keyboard::KeyCode::*;

        let mut menu = Menus::new(Settings::default(), Vec::new());
        let mut setup = two_players();
        setup.players[0].keys[4] = Enter;
        let mut controls = Controls::new(vec![2, 3], &setup.players)?;
        let mut input = Input::default();
        input.key(AltLeft, true);
        input.key(Enter, true);
        input.key(Numpad0, true);
        input.key(Numpad0, false);
        assert!(menu.handle_display_shortcut(&mut input));
        controls.latch(Some(&input));
        let first = controls.frames(1).collect::<Vec<_>>();
        assert!(!first[0].inputs.shoot && first[1].inputs.shoot);
        input.reset();
        input.key(AltLeft, false);
        controls.latch(Some(&input));
        assert!(controls.frames(2).all(|frame| !frame.inputs.shoot));
        input.reset();
        input.key(Enter, false);
        input.key(Enter, true);
        input.key(Enter, false);
        input.key(AltRight, true);
        assert!(!menu.handle_display_shortcut(&mut input));
        controls.latch(Some(&input));
        let last = controls.frames(3).collect::<Vec<_>>();
        assert!(last[0].inputs.shoot && !last[1].inputs.shoot);
        Ok(())
    }

    #[test]
    fn short_taps_only_affect_the_next_tick() {
        let player = crate::menus::Settings::default().profiles[0].clone();
        let mut c = Controls::new(vec![1], &[player]).unwrap();
        let mut input = Input::default();
        input.key(KeyCode::Space, true);
        input.key(KeyCode::Space, false);
        c.latch(Some(&input));
        input.reset();
        c.latch(Some(&input));
        for n in 1..=3 {
            let frame = c.frames(n).next().unwrap();
            assert_eq!(frame.player, 1);
            assert_eq!(frame.inputs.shoot, n == 1);
        }
    }
}
