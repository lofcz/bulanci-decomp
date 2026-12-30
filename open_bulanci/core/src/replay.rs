use crate::lockstep::{self, AuthoritativeFrame, Authority, Predictor, Snapshot, Timeline};
use anyhow::{ensure, Context, Result};
use serde::{Deserialize, Serialize};
use std::fs::{self, File};
use std::io::Read;
use std::path::Path;

const REPLAY_MAGIC: &[u8; 4] = b"OBRP";
const MAX_REPLAY_BYTES: usize = 64 * 1024 * 1024;
const MAX_FRAMES: usize = 60 * 60 * 60 * 4;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Replay {
    pub initial: Snapshot,
    pub frames: Vec<AuthoritativeFrame>,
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
        self.frames
            .last()
            .map_or(self.initial.tick, |frame| frame.tick)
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
        self.frames.push(frame);
        Ok(())
    }

    fn append<'a>(
        &mut self,
        frames: impl Iterator<Item = &'a AuthoritativeFrame>,
        through: u64,
    ) -> Result<usize> {
        let before = self.len();
        for frame in frames {
            self.record(frame.clone())?;
        }
        ensure!(
            self.last_tick() == through,
            "missing replay history through tick {through}"
        );
        Ok(self.len() - before)
    }

    pub fn record_confirmed(&mut self, peer: &Predictor) -> Result<usize> {
        ensure!(
            *peer.config() == self.initial.config,
            "different replay configuration"
        );
        self.append(
            peer.confirmed_frames_since(self.last_tick()),
            peer.confirmed_tick(),
        )
    }

    pub fn record_authoritative(&mut self, host: &Authority) -> Result<usize> {
        ensure!(
            *host.config() == self.initial.config,
            "different replay configuration"
        );
        self.append(host.frames_since(self.last_tick()), host.tick())
    }

    pub fn verify(&self) -> Result<Snapshot> {
        ensure!(
            self.frames.len() <= MAX_FRAMES,
            "replay exceeds duration limit"
        );
        let mut game = Timeline::new(self.initial.clone())?;
        for frame in &self.frames {
            game.apply(frame)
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

    pub fn encode(&self) -> Result<Vec<u8>> {
        self.validate()?;
        lockstep::encode(REPLAY_MAGIC, self, MAX_REPLAY_BYTES)
    }

    pub fn decode(bytes: &[u8]) -> Result<Self> {
        let replay: Self = lockstep::decode(REPLAY_MAGIC, bytes, MAX_REPLAY_BYTES)?;
        replay.validate()?;
        Ok(replay)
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
        self.validate()?;
        let game = Timeline::new(self.initial.clone())?;
        Ok(ReplayPlayer {
            replay: self,
            game,
            position: 0,
        })
    }
}

pub struct ReplayPlayer {
    replay: Replay,
    game: Timeline,
    position: usize,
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
        self.game.apply(frame)?;
        self.position += 1;
        Ok(true)
    }

    pub fn seek(&mut self, tick: u64) -> Result<()> {
        ensure!(
            (self.replay.initial.tick..=self.last_tick()).contains(&tick),
            "tick outside replay"
        );
        if tick < self.snapshot().tick {
            self.game = Timeline::new(self.replay.initial.clone())?;
            self.position = 0;
        }
        while self.snapshot().tick < tick {
            ensure!(self.advance()?, "replay ended before tick {tick}");
        }
        Ok(())
    }
}
