use crate::engine::TICK_RATE;
use crate::lockstep::{
    self, AuthoritativeFrame, Authority, Command, InputFrame, Predictor, Snapshot, StateHash,
    Timeline, MAX_PLAYERS,
};
use anyhow::{ensure, Context, Result};
use serde::{Deserialize, Serialize};
use std::cmp::Reverse;
use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::Read;
use std::path::Path;
use std::sync::Arc;

pub const REPLAY_MAGIC: &[u8; 4] = b"OBRP";
pub const REPLAY_TAIL_MAGIC: &[u8; 4] = b"OBRT";
pub const MAX_REPLAY_BYTES: usize = 64 * 1024 * 1024;
pub const REPLAY_PART_TICKS: u64 = TICK_RATE * 60 * 60 * 4;
const MAX_FRAMES: usize = REPLAY_PART_TICKS as usize;
const CHECKPOINT_INTERVAL: usize = 5 * TICK_RATE as usize;
const CHECKPOINT_BUDGET: usize = 8 * 1024 * 1024;

type RecordedInputs = [Option<lockstep::buttons::Buttons>; MAX_PLAYERS as usize];

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct RecordedFrame {
    pub tick: u64,
    pub hash: StateHash,
    inputs: RecordedInputs,
    pub commands: Box<[Command]>,
}

impl RecordedFrame {
    fn capture(frame: &AuthoritativeFrame) -> Self {
        let mut inputs = [None; MAX_PLAYERS as usize];
        for input in &frame.inputs {
            inputs[input.player as usize] = Some(input.inputs.into());
        }
        Self {
            tick: frame.tick,
            hash: frame.hash,
            inputs,
            commands: frame.commands.as_slice().into(),
        }
    }

    pub fn controls(&self, player: u8) -> Option<crate::FrameInputs> {
        self.inputs
            .get(player as usize)
            .copied()
            .flatten()
            .map(Into::into)
    }

    pub fn to_frame(&self) -> AuthoritativeFrame {
        let inputs = (0..MAX_PLAYERS)
            .filter_map(|player| {
                self.controls(player).map(|inputs| InputFrame {
                    player,
                    inputs,
                    tick: self.tick,
                })
            })
            .collect();
        AuthoritativeFrame {
            tick: self.tick,
            inputs,
            hash: self.hash,
            commands: self.commands.to_vec(),
        }
    }

    fn validate(&self, capacity: u8) -> Result<()> {
        Command::validate_batch(&self.commands, capacity)?;
        ensure!(
            self.inputs[capacity as usize..].iter().all(Option::is_none),
            "invalid input slot"
        );
        Ok(())
    }

    fn play(&self, game: &mut Timeline) -> Result<()> {
        ensure!(
            game.snapshot.tick.checked_add(1) == Some(self.tick),
            "nonconsecutive frame"
        );
        self.validate(game.snapshot.config.capacity)?;
        let inputs = self.inputs.map(|v| v.map(Into::into));
        game.play_controls(&self.commands, &inputs, &self.hash)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Replay {
    pub initial: Snapshot,
    pub frames: Vec<RecordedFrame>,
}

impl Replay {
    pub fn new(initial: Snapshot) -> Self {
        Self {
            initial,
            frames: Vec::new(),
        }
    }

    pub fn len(&self) -> usize {
        self.frames.len()
    }
    pub fn is_empty(&self) -> bool {
        self.frames.is_empty()
    }

    pub fn last_tick(&self) -> u64 {
        self.cursor().0
    }

    pub fn continue_from(&mut self, checkpoint: Snapshot) -> Result<Self> {
        ensure!(
            checkpoint.config == self.initial.config
                && (checkpoint.tick, checkpoint.hash) == self.cursor(),
            "replay checkpoint does not match the final frame"
        );
        checkpoint.validate()?;
        Ok(std::mem::replace(self, Self::new(checkpoint)))
    }

    pub fn record(&mut self, frame: AuthoritativeFrame) -> Result<()> {
        ensure!(
            self.frames.len() < MAX_FRAMES,
            "replay exceeds duration limit"
        );
        ensure!(
            self.last_tick().checked_add(1) == Some(frame.tick),
            "nonconsecutive replay frame"
        );
        frame.validate(self.initial.config.capacity)?;
        self.frames.push(RecordedFrame::capture(&frame));
        Ok(())
    }

    fn append<'a, I: Iterator<Item = &'a AuthoritativeFrame>>(
        &mut self,
        through: u64,
        hash: StateHash,
        checkpoint: Option<&Snapshot>,
        since: impl Fn(u64) -> I,
    ) -> Result<usize> {
        let (cursor, previous) = self.cursor();
        if through == cursor && previous == hash {
            return Ok(0);
        }
        ensure!(through >= cursor, "recording ahead of confirmed match");
        ensure!(
            through - self.initial.tick <= MAX_FRAMES as u64,
            "replay exceeds duration limit"
        );
        let mut frames = since(cursor.saturating_sub(1)).peekable();
        let overlap = frames.next_if(|frame| frame.tick == cursor);
        if overlap.is_some_and(|frame| frame.hash != previous)
            || (overlap.is_none() && !self.is_empty())
        {
            let mut recent = since(self.initial.tick).peekable();
            let first = recent.peek().context("missing replay history")?.tick;
            ensure!(
                first - 1 <= cursor,
                "missing replay history through tick {through}"
            );
            let keep = (first - 1 - self.initial.tick) as usize;
            let anchor = checkpoint
                .filter(|state| {
                    state.tick == first - 1
                        && state.tick == cursor
                        && state.hash == previous
                        && state.config == self.initial.config
                })
                .unwrap_or(&self.initial);
            let start = (anchor.tick - self.initial.tick) as usize;
            let mut game = Timeline::new(anchor.clone())?;
            for frame in &self.frames[start..keep] {
                frame.play(&mut game)?;
            }
            for frame in recent {
                game.play_recorded(frame)?;
            }
            ensure!(
                game.snapshot.tick == through && game.snapshot.hash == hash,
                "replay correction did not reach confirmed state"
            );
            self.frames.truncate(keep);
            self.frames
                .extend(since(self.initial.tick).map(RecordedFrame::capture));
            return Ok(self.len() - keep);
        }
        let mut next = cursor;
        let mut tail = previous;
        for frame in frames {
            ensure!(
                next.checked_add(1) == Some(frame.tick),
                "missing replay history through tick {through}"
            );
            frame.validate(self.initial.config.capacity)?;
            next = frame.tick;
            tail = frame.hash;
        }
        ensure!(
            next == through && tail == hash,
            "missing replay history through tick {through}"
        );
        self.frames
            .extend(since(cursor).map(RecordedFrame::capture));
        Ok((through - cursor) as usize)
    }

    pub fn record_confirmed(&mut self, peer: &Predictor) -> Result<usize> {
        self.record_confirmed_from(peer, None)
    }

    pub fn record_confirmed_from(
        &mut self,
        peer: &Predictor,
        checkpoint: Option<&Snapshot>,
    ) -> Result<usize> {
        ensure!(
            *peer.config() == self.initial.config,
            "different replay configuration"
        );
        self.append(
            peer.confirmed_tick(),
            peer.confirmed_hash(),
            checkpoint,
            |tick| peer.confirmed_frames_since(tick),
        )
    }

    pub fn record_authoritative(&mut self, host: &Authority) -> Result<usize> {
        ensure!(
            *host.config() == self.initial.config,
            "different replay configuration"
        );
        self.append(host.tick(), host.hash(), None, |tick| {
            host.frames_since(tick)
        })
    }

    pub fn merge_history(&mut self, mut earlier: Replay) -> Result<()> {
        ensure!(
            earlier.initial.config == self.initial.config,
            "different replay configuration"
        );
        earlier.validate()?;
        self.validate()?;
        ensure!(
            (earlier.initial.tick..=earlier.last_tick()).contains(&self.initial.tick),
            "replay history does not cover local checkpoint"
        );
        let prefix = (self.initial.tick - earlier.initial.tick) as usize;
        ensure!(
            prefix + self.len() <= MAX_FRAMES,
            "replay exceeds duration limit"
        );
        let checkpoint = earlier.frames[..prefix]
            .last()
            .map_or(earlier.initial.hash, |frame| frame.hash);
        ensure!(
            checkpoint == self.initial.hash,
            "replay checkpoint mismatch"
        );
        let overlap = (earlier.len() - prefix).min(self.len());
        ensure!(
            earlier.frames[prefix..prefix + overlap] == self.frames[..overlap],
            "replay history disagrees with confirmed match"
        );
        earlier.frames.truncate(prefix + overlap);
        earlier.frames.extend(self.frames.drain(overlap..));
        *self = earlier;
        Ok(())
    }

    pub fn verify(&self) -> Result<Snapshot> {
        ensure!(
            self.frames.len() <= MAX_FRAMES,
            "replay exceeds duration limit"
        );
        let mut game = Timeline::new(self.initial.clone())?;
        for frame in &self.frames {
            frame
                .play(&mut game)
                .with_context(|| format!("replay failed at tick {}", frame.tick))?;
        }
        Ok(game.snapshot)
    }

    fn validate(&self) -> Result<()> {
        ensure!(
            self.frames.len() <= MAX_FRAMES,
            "replay exceeds duration limit"
        );
        self.initial.validate()?;
        let mut tick = self.initial.tick;
        for frame in &self.frames {
            ensure!(
                tick.checked_add(1) == Some(frame.tick),
                "nonconsecutive replay frame"
            );
            frame.validate(self.initial.config.capacity)?;
            tick = frame.tick;
        }
        Ok(())
    }

    pub fn cursor(&self) -> (u64, StateHash) {
        self.frames
            .last()
            .map_or((self.initial.tick, self.initial.hash), |frame| {
                (frame.tick, frame.hash)
            })
    }

    pub fn encode(&self) -> Result<Vec<u8>> {
        self.validate()?;
        let header = postcard::to_allocvec(&(&self.initial, self.len()))?;
        Self::encode_frames(REPLAY_MAGIC, header, &self.frames)
    }

    pub fn encode_since(&self, cursor: (u64, StateHash)) -> Result<Vec<u8>> {
        let start = usize::try_from(
            cursor
                .0
                .checked_sub(self.initial.tick)
                .context("checkpoint predates replay")?,
        )?;
        let frames = self
            .frames
            .get(start..)
            .context("checkpoint beyond replay")?;
        let previous = self.frames[..start]
            .last()
            .map_or(self.initial.hash, |frame| frame.hash);
        ensure!(cursor.1 == previous, "replay checkpoint mismatch");
        let header = postcard::to_allocvec(&(cursor, frames.len()))?;
        Self::encode_frames(REPLAY_TAIL_MAGIC, header, frames)
    }

    fn encode_frames(
        magic: &[u8; 4],
        mut raw: Vec<u8>,
        frames: &[RecordedFrame],
    ) -> Result<Vec<u8>> {
        for frame in frames {
            raw = postcard::to_extend(&(&frame.inputs, &frame.commands), raw)?;
        }
        raw.reserve_exact(frames.len() * size_of::<StateHash>());
        for frame in frames {
            raw.extend_from_slice(&frame.hash);
        }
        lockstep::encode_payload(magic, &raw, MAX_REPLAY_BYTES)
    }

    pub fn decode(bytes: &[u8]) -> Result<Self> {
        let raw = lockstep::decode_payload(REPLAY_MAGIC, bytes, MAX_REPLAY_BYTES)?;
        let ((initial, len), body) = postcard::take_from_bytes::<(Snapshot, usize)>(&raw)?;
        initial.validate()?;
        Self::new(initial).decode_frames(len, body)
    }

    pub fn resume(self, bytes: &[u8]) -> Result<Self> {
        let raw = lockstep::decode_payload(REPLAY_TAIL_MAGIC, bytes, MAX_REPLAY_BYTES)?;
        let ((cursor, len), body) = postcard::take_from_bytes::<((u64, StateHash), usize)>(&raw)?;
        ensure!(cursor == self.cursor(), "replay checkpoint mismatch");
        self.decode_frames(len, body)
    }

    fn decode_frames(mut self, len: usize, body: &[u8]) -> Result<Self> {
        const HASH_BYTES: usize = size_of::<StateHash>();
        const MIN_FRAME_BYTES: usize = MAX_PLAYERS as usize + 1 + HASH_BYTES;
        ensure!(
            len <= MAX_FRAMES.saturating_sub(self.len()) && len <= body.len() / MIN_FRAME_BYTES,
            "invalid replay frame count"
        );
        let (mut actions, hashes) = body.split_at(body.len() - len * HASH_BYTES);
        self.frames.reserve(len);
        for digest in hashes.chunks_exact(HASH_BYTES) {
            let ((keys, commands), rest) =
                postcard::take_from_bytes::<(RecordedInputs, Box<[Command]>)>(actions)?;
            actions = rest;
            let tick = self
                .last_tick()
                .checked_add(1)
                .context("invalid replay tick")?;
            let frame = RecordedFrame {
                tick,
                inputs: keys,
                commands,
                hash: digest.try_into().unwrap(),
            };
            frame.validate(self.initial.config.capacity)?;
            self.frames.push(frame);
        }
        ensure!(actions.is_empty(), "trailing replay actions");
        Ok(self)
    }

    pub fn save(&self, path: impl AsRef<Path>) -> Result<()> {
        fs::write(path, self.encode()?)?;
        Ok(())
    }

    pub fn load(path: impl AsRef<Path>) -> Result<Self> {
        let mut bytes = Vec::new();
        let max = MAX_REPLAY_BYTES + MAX_REPLAY_BYTES / 128 + 1024;
        File::open(path)?
            .take(max as u64 + 1)
            .read_to_end(&mut bytes)?;
        Self::decode(&bytes)
    }

    pub fn player(&self) -> Result<ReplayPlayer> {
        self.clone().into_player()
    }

    pub fn into_player(self) -> Result<ReplayPlayer> {
        Arc::new(self).shared_player()
    }

    pub fn shared_player(self: Arc<Self>) -> Result<ReplayPlayer> {
        self.validate()?;
        let game = Timeline::new(self.initial.clone())?;
        Ok(ReplayPlayer {
            replay: self,
            game,
            position: 0,
            checkpoints: Checkpoints::default(),
        })
    }
}

pub struct ReplayPlayer {
    replay: Arc<Replay>,
    game: Timeline,
    position: usize,
    checkpoints: Checkpoints,
}

#[derive(Default)]
struct Checkpoints {
    states: BTreeMap<usize, Box<[u8]>>,
    bytes: usize,
    opening: Option<usize>,
}

impl Checkpoints {
    fn store(&mut self, position: usize, state: Box<[u8]>, budget: usize) {
        if state.len() > budget {
            return;
        }
        self.bytes += state.len();
        if let Some(previous) = self.states.insert(position, state) {
            self.bytes -= previous.len();
        }
        while self.bytes > budget {
            let Some(victim) = self
                .states
                .keys()
                .copied()
                .filter(|&frame| Some(frame) != self.opening)
                .min_by_key(|&frame| {
                    let interval = frame / CHECKPOINT_INTERVAL;
                    (
                        frame == position,
                        interval.trailing_zeros(),
                        Reverse(position.abs_diff(frame)),
                    )
                })
            else {
                break;
            };
            self.bytes -= self.states.remove(&victim).unwrap().len();
        }
    }

    fn before(&self, target: usize) -> Option<(usize, &[u8])> {
        self.states
            .range(..=target)
            .next_back()
            .map(|(&position, bytes)| (position, bytes.as_ref()))
    }
}

impl ReplayPlayer {
    pub fn snapshot(&self) -> &Snapshot {
        &self.game.snapshot
    }
    pub fn finished(&self) -> bool {
        self.position == self.replay.len()
    }
    pub fn last_tick(&self) -> u64 {
        self.replay.last_tick()
    }

    pub fn advance(&mut self) -> Result<bool> {
        let Some(frame) = self.replay.frames.get(self.position) else {
            return Ok(false);
        };
        if let Err(error) = frame.play(&mut self.game) {
            let verified = self.position;
            self.restore_before(verified)?;
            while self.position < verified {
                self.replay.frames[self.position].play(&mut self.game)?;
                self.position += 1;
            }
            return Err(error);
        }
        self.position += 1;
        let opening = frame.commands.contains(&Command::Start);
        if (opening || self.position % CHECKPOINT_INTERVAL == 0)
            && !self.checkpoints.states.contains_key(&self.position)
        {
            let bytes = self.snapshot().checkpoint()?;
            if opening {
                self.checkpoints.opening = Some(self.position);
            }
            self.checkpoints
                .store(self.position, bytes, CHECKPOINT_BUDGET);
        }
        Ok(true)
    }

    fn restore_before(&mut self, target: usize) -> Result<()> {
        let (position, state) = if let Some((position, bytes)) = self.checkpoints.before(target) {
            let hash = self.replay.frames[position - 1].hash;
            (position, Some((bytes, hash)))
        } else {
            (0, None)
        };
        self.game.replay_from(&self.replay.initial, state)?;
        self.position = position;
        Ok(())
    }

    pub fn seek(&mut self, tick: u64) -> Result<()> {
        self.seek_with(tick, |_| {})
    }

    pub fn seek_with(&mut self, tick: u64, mut on_step: impl FnMut(&Snapshot)) -> Result<()> {
        self.seek_while(tick, |snapshot| {
            on_step(snapshot);
            true
        })?;
        Ok(())
    }

    pub fn seek_while(
        &mut self,
        tick: u64,
        mut after_step: impl FnMut(&Snapshot) -> bool,
    ) -> Result<bool> {
        ensure!(
            (self.replay.initial.tick..=self.last_tick()).contains(&tick),
            "tick outside replay"
        );
        let target = (tick - self.replay.initial.tick) as usize;
        if target == self.position {
            return Ok(true);
        }
        if target < self.position
            || self
                .checkpoints
                .before(target)
                .is_some_and(|(position, _)| position > self.position)
        {
            self.restore_before(target)?;
        }
        while self.snapshot().tick < tick {
            ensure!(self.advance()?, "replay ended before tick {tick}");
            if !after_step(self.snapshot()) {
                break;
            }
        }
        Ok(self.snapshot().tick == tick)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replay_columns_preserve_neutral_input_empty_seats_and_consecutive_hashes() -> Result<()> {
        use crate::lockstep::{MatchConfig, RosterEntry};
        let config = MatchConfig {
            capacity: MAX_PLAYERS,
            ..Default::default()
        };
        let roster = (0..MAX_PLAYERS)
            .map(|id| RosterEntry {
                id,
                name: format!("Player {id}"),
                team: id,
            })
            .collect();
        let mut host = Authority::new(config.clone(), config.simulation()?, roster)?;
        host.schedule(1, Command::Start)?;
        host.advance()?;
        let mut replay = Replay::new(host.snapshot());
        host.schedule(2, Command::Leave(1))?;
        host.schedule(3, Command::PauseSlots(1 << 3))?;
        host.schedule(4, Command::Pause(false))?;
        host.schedule(5, Command::End)?;
        host.submit(InputFrame {
            tick: 2,
            player: 3,
            inputs: crate::FrameInputs {
                left: true,
                shoot: true,
                next_weapon: true,
                ..Default::default()
            },
        })?;
        while host.tick() < 5 {
            replay.record(host.advance()?)?;
        }
        let bytes = replay.encode()?;
        let restored = Replay::decode(&bytes)?;
        assert_eq!(restored, replay);
        assert_eq!(restored.verify()?, host.snapshot());
        for known in 0..=replay.len() {
            let mut prefix = restored.clone();
            prefix.frames.truncate(known);
            let tail = replay.encode_since(prefix.cursor())?;
            assert!(Replay::decode(&tail).is_err());
            assert_eq!(prefix.clone().resume(&tail)?, replay);
            let mut wrong = prefix.cursor();
            wrong.1[0] ^= 1;
            assert!(replay.encode_since(wrong).is_err());
            if let Some(frame) = prefix.frames.last_mut() {
                frame.hash = wrong.1;
                assert!(prefix.resume(&tail).is_err());
            }
        }
        let keys = restored.frames[0].to_frame().inputs;
        assert_eq!(
            keys.iter().map(|key| key.player).collect::<Vec<_>>(),
            [0, 2, 3]
        );
        assert_eq!(keys[0].inputs, crate::FrameInputs::default());
        assert!(keys[2].inputs.next_weapon);

        let pack = |raw: &[u8]| lockstep::encode_payload(REPLAY_MAGIC, raw, MAX_REPLAY_BYTES);
        let mut raw = lockstep::decode_payload(REPLAY_MAGIC, &bytes, MAX_REPLAY_BYTES)?;
        let hashes_start = raw.len() - replay.len() * size_of::<StateHash>();
        raw.insert(hashes_start, 0);
        assert!(Replay::decode(&pack(&raw)?).is_err());
        let short = postcard::to_allocvec(&(&replay.initial, MAX_FRAMES))?;
        assert!(Replay::decode(&pack(&short)?).is_err());
        Ok(())
    }

    #[test]
    fn seeking_can_yield_change_direction_and_resume_at_a_verified_checkpoint() -> Result<()> {
        let config = lockstep::MatchConfig::default();
        let roster = (0..config.capacity)
            .map(|id| lockstep::RosterEntry {
                id,
                name: format!("Player {id}"),
                team: id,
            })
            .collect();
        let mut host = Authority::new(config.clone(), config.simulation()?, roster)?;
        host.schedule(1, Command::Start)?;
        host.advance()?;
        let mut replay = Replay::new(host.snapshot());
        for _ in 0..CHECKPOINT_INTERVAL * 2 {
            replay.record(host.advance()?)?;
        }
        let start = replay.initial.tick;
        let checkpoint = start + CHECKPOINT_INTERVAL as u64;
        let end = replay.last_tick();
        let mut player = replay.into_player()?;
        let mut visited = Vec::new();
        assert!(!player.seek_while(end, |snapshot| {
            visited.push(snapshot.tick);
            snapshot.tick < checkpoint + 2
        })?);
        assert!(visited.into_iter().eq(start + 1..=checkpoint + 2));
        assert_eq!(player.snapshot().tick, checkpoint + 2);
        assert!(player.seek_while(start, |_| unreachable!())?);
        assert!(!player.seek_while(end, |_| false)?);
        assert_eq!(player.snapshot().tick, checkpoint + 1);
        assert!(player.seek_while(checkpoint, |_| unreachable!())?);
        assert!(player.seek_while(end, |s| s.tick != end)?);
        assert_eq!(player.snapshot(), &host.snapshot());
        Ok(())
    }

    #[test]
    fn rewind_skips_hidden_lobby_ticks_even_under_cache_pressure() -> Result<()> {
        let config = lockstep::MatchConfig::for_map(65857)?;
        let roster = vec![lockstep::RosterEntry {
            id: 0,
            name: "Player".into(),
            team: 0,
        }];
        let mut host = Authority::new(config.clone(), config.simulation()?, roster)?;
        let mut replay = Replay::new(host.snapshot());
        for _ in 0..CHECKPOINT_INTERVAL + 17 {
            replay.record(host.advance()?)?;
        }
        let lobby = host.snapshot();
        host.schedule(host.tick() + 1, Command::Start)?;
        replay.record(host.advance()?)?;
        let opening = host.snapshot();
        replay.record(host.advance()?)?;
        let mut player = replay.into_player()?;
        player.seek(host.tick())?;
        assert!(player.seek_while(opening.tick, |_| false)?);
        assert_eq!(player.snapshot(), &opening);
        let budget = player
            .checkpoints
            .before(opening.tick as usize)
            .unwrap()
            .1
            .len();
        player
            .checkpoints
            .store(2 * CHECKPOINT_INTERVAL, Box::new([1]), budget);
        assert!(player.checkpoints.bytes <= budget);
        player.seek(lobby.tick)?;
        assert_eq!(player.snapshot(), &lobby);
        assert!(player.seek_while(host.tick(), |_| false)?);
        assert_eq!(player.snapshot(), &host.snapshot());
        Ok(())
    }

    #[test]
    fn long_replays_retain_checkpoints_throughout_the_match_within_the_byte_budget() {
        let mut checkpoints = Checkpoints::default();
        let budget = 32;
        for index in 1..=128 {
            let position = index * CHECKPOINT_INTERVAL;
            checkpoints.store(position, Box::new([index as u8; 2]), budget);
            assert!(checkpoints.bytes <= budget);
            assert_eq!(checkpoints.before(position).unwrap().0, position);
        }
        for index in 16..=128 {
            let target = index * CHECKPOINT_INTERVAL;
            let (position, bytes) = checkpoints.before(target).unwrap();
            assert!(target - position < 16 * CHECKPOINT_INTERVAL);
            assert_eq!(usize::from(bytes[0]), position / CHECKPOINT_INTERVAL);
        }
        let revisited = 9 * CHECKPOINT_INTERVAL;
        for size in [4, 1, 5] {
            checkpoints.store(revisited, vec![1; size].into(), budget);
            assert_eq!(checkpoints.before(revisited).unwrap().0, revisited);
            assert_eq!(
                checkpoints.bytes,
                checkpoints.states.values().map(|x| x.len()).sum::<usize>()
            );
            assert!(checkpoints.bytes <= budget);
        }
        let used = checkpoints.bytes;
        checkpoints.store(CHECKPOINT_INTERVAL, vec![0; budget + 1].into(), budget);
        assert_eq!(checkpoints.bytes, used);
    }
}
