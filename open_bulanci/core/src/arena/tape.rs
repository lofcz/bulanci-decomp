use super::{simulation_id, Arena, Command, Frame, Pilot, Settings, HZ, MAX_PLAYERS};
use anyhow::{ensure, Context, Result};
use blake2::{Blake2s256, Digest};
use serde::{Deserialize, Serialize};
use std::io::Read;
use std::path::Path;

pub const MAGIC: &[u8; 4] = b"OBRA";
const VERSION: u16 = 1;
const BLOCK: u32 = HZ * 2;
const MAX_TICKS: u32 = HZ * 60 * 60 * 4;
pub const MAX_FILE: usize = 256 << 20;
const MAX_BLOCK: usize = 1024 * 1024;
type Digest32 = [u8; 32];

pub fn digest(frame: &Frame) -> Digest32 {
    Blake2s256::digest(postcard::to_allocvec(frame).expect("serializable arena state")).into()
}

#[derive(Serialize, Deserialize)]
struct Tick {
    pilots: Vec<Pilot>,
    changed: Vec<(u8, Command)>,
    hash: Digest32,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct Tape {
    pub settings: Settings,
    pub ticks: u32,
    blocks: Vec<Vec<u8>>,
}

impl Tape {
    pub fn encode(&self) -> Result<Vec<u8>> {
        let mut bytes = Vec::new();
        bytes.extend_from_slice(MAGIC);
        bytes.extend_from_slice(&VERSION.to_le_bytes());
        bytes.extend_from_slice(&simulation_id());
        let body = postcard::to_allocvec(self)?;
        bytes.extend_from_slice(&Blake2s256::digest(&body));
        bytes.extend_from_slice(&body);
        ensure!(
            bytes.len() <= MAX_FILE,
            "arena recording exceeds file size limit"
        );
        Ok(bytes)
    }

    pub fn decode(bytes: &[u8]) -> Result<Self> {
        const DATA: usize = 6 + std::mem::size_of::<[u8; 32]>();
        const BODY: usize = DATA + size_of::<Digest32>();
        ensure!(
            bytes.len() > BODY && bytes.len() <= MAX_FILE && bytes.starts_with(MAGIC),
            "invalid arena recording"
        );
        ensure!(
            bytes[4..6] == VERSION.to_le_bytes() && bytes[6..DATA] == simulation_id(),
            "use the matching Open Bulánci arena build and pack"
        );
        ensure!(
            Blake2s256::digest(&bytes[BODY..])[..] == bytes[DATA..BODY],
            "corrupt arena recording"
        );
        let (tape, tail): (Self, _) = postcard::take_from_bytes(&bytes[BODY..])?;
        ensure!(
            tail.is_empty()
                && tape.ticks <= MAX_TICKS
                && tape.blocks.len() == tape.ticks.div_ceil(BLOCK) as usize,
            "invalid arena duration"
        );
        tape.settings.validate()?;
        Ok(tape)
    }

    pub fn load(path: &Path) -> Result<Self> {
        let mut bytes = Vec::new();
        std::fs::File::open(path)?
            .take(MAX_FILE as u64 + 1)
            .read_to_end(&mut bytes)?;
        Self::decode(&bytes)
    }

    pub fn verify(&self) -> Result<Frame> {
        let mut player = Playback::new(self.settings)?;
        while player.advance(self)? {}
        Ok(player.arena.frame)
    }
}

pub struct Recorder {
    tape: Tape,
    previous: Vec<Command>,
    buffer: Vec<u8>,
}

impl Recorder {
    pub fn new(settings: Settings) -> Self {
        Self {
            tape: Tape {
                settings,
                ticks: 0,
                blocks: vec![],
            },
            previous: vec![Command::default(); settings.seats as usize],
            buffer: Vec::new(),
        }
    }

    pub fn append(&mut self, frame: &Frame, pilots: &[Pilot], commands: &[Command]) -> Result<()> {
        ensure!(
            frame.tick == self.tape.ticks + 1
                && frame.tick <= MAX_TICKS
                && self.previous.len() == commands.len(),
            "arena recording lost continuity"
        );
        let delta = Tick {
            pilots: pilots.to_vec(),
            changed: commands
                .iter()
                .enumerate()
                .filter(|(index, c)| **c != self.previous[*index])
                .map(|(index, &c)| (index as u8, c))
                .collect(),
            hash: digest(frame),
        };
        let bytes = postcard::to_allocvec(&delta)?;
        ensure!(
            self.buffer.len() + bytes.len() <= MAX_BLOCK,
            "too much arena input"
        );
        self.buffer.extend_from_slice(&bytes);
        self.tape.ticks = frame.tick;
        self.previous.copy_from_slice(commands);
        if frame.tick.is_multiple_of(BLOCK) {
            self.flush()?;
        }
        Ok(())
    }

    fn flush(&mut self) -> Result<()> {
        if !self.buffer.is_empty() {
            self.tape
                .blocks
                .push(zstd::bulk::compress(&self.buffer, 1)?);
            self.buffer.clear();
        }
        Ok(())
    }

    pub fn finish(mut self) -> Result<Tape> {
        self.flush()?;
        Ok(self.tape)
    }
}

const MAX_CHECKPOINTS: u32 = 48;
const CHECKPOINT_INTERVAL: u32 = 4 * BLOCK;

struct Checkpoint {
    arena: Arena,
    commands: Vec<Command>,
}

pub struct IndexedPlayback {
    tape: Tape,
    player: Playback,
    scanner: Option<Box<Playback>>,
    stride: u32,
    checkpoints: Vec<Checkpoint>,
}

impl IndexedPlayback {
    pub fn new(tape: Tape) -> Result<Self> {
        let player = Playback::new(tape.settings)?;
        let stride = tape.ticks.div_ceil(MAX_CHECKPOINTS).div_ceil(BLOCK) * BLOCK;
        Ok(Self {
            tape,
            player,
            scanner: None,
            stride: stride.max(CHECKPOINT_INTERVAL),
            checkpoints: Vec::new(),
        })
    }

    pub fn duration(&self) -> u32 {
        self.tape.ticks
    }

    pub fn into_tape(self) -> Tape {
        self.tape
    }

    pub fn frame(&self) -> &Frame {
        &self.player.arena.frame
    }

    pub fn advance(&mut self) -> Result<&Frame> {
        if self.player.advance(&self.tape)? {
            Self::checkpoint(
                &mut self.checkpoints,
                &self.player,
                self.stride,
                self.tape.ticks,
            );
        }
        Ok(self.frame())
    }

    pub fn indexed_tick(&self) -> u32 {
        self.scanner.as_ref().map_or(0, |p| p.arena.frame.tick)
    }

    pub fn index_next(&mut self) -> Result<Option<&Frame>> {
        if self.indexed_tick() >= self.duration() {
            return Ok(None);
        }
        if self.scanner.is_none() {
            self.scanner = Some(Box::new(Playback::new(self.tape.settings)?));
        }
        let player = self.scanner.as_mut().unwrap();
        player.advance(&self.tape)?;
        Self::checkpoint(&mut self.checkpoints, player, self.stride, self.tape.ticks);
        Ok(Some(&player.arena.frame))
    }

    fn checkpoint(points: &mut Vec<Checkpoint>, player: &Playback, stride: u32, total: u32) {
        let tick = player.arena.frame.tick;
        if tick == (points.len() as u32 + 1) * stride && tick < total {
            points.push(Checkpoint {
                arena: player.arena.clone(),
                commands: player.commands.clone(),
            });
        }
    }

    pub fn restore(&mut self, through: u32) -> Result<&Frame> {
        ensure!(through <= self.duration(), "seek beyond arena recording");
        let index = ((through / self.stride) as usize).min(self.checkpoints.len());
        let tick = self.frame().tick;
        if tick > through || tick < (index as u32) * self.stride {
            self.player = if index == 0 {
                Playback::new(self.tape.settings)?
            } else {
                let checkpoint = &self.checkpoints[index - 1];
                Playback {
                    arena: checkpoint.arena.clone(),
                    commands: checkpoint.commands.clone(),
                    buffer: Vec::new(),
                    offset: 0,
                }
            };
        }
        Ok(self.frame())
    }
}

pub struct Playback {
    pub arena: Arena,
    commands: Vec<Command>,
    buffer: Vec<u8>,
    offset: usize,
}

impl Playback {
    pub fn new(settings: Settings) -> Result<Self> {
        Ok(Self {
            arena: Arena::new(settings)?,
            commands: vec![Command::default(); settings.seats as usize],
            buffer: vec![],
            offset: 0,
        })
    }

    pub fn advance(&mut self, tape: &Tape) -> Result<bool> {
        let tick = self.arena.frame.tick;
        if tick == tape.ticks {
            return Ok(false);
        }
        if tick.is_multiple_of(BLOCK) {
            let block = tape
                .blocks
                .get((tick / BLOCK) as usize)
                .context("missing replay block")?;
            self.buffer = zstd::bulk::decompress(block, MAX_BLOCK)?;
            self.offset = 0;
        }
        let (delta, tail): (Tick, _) = postcard::take_from_bytes(&self.buffer[self.offset..])?;
        ensure!(
            delta.changed.len() <= self.commands.len() && delta.pilots.len() <= MAX_PLAYERS,
            "invalid replay controls"
        );
        self.offset = self.buffer.len() - tail.len();
        if (tick + 1).is_multiple_of(BLOCK) || tick + 1 == tape.ticks {
            ensure!(tail.is_empty(), "trailing controls in replay");
        }
        for pilot in delta.pilots {
            self.arena.assign(&pilot)?;
        }
        let mut last = None;
        for (seat, cmd) in delta.changed {
            ensure!(
                last.is_none_or(|id| id < seat) && cmd.valid(),
                "invalid arena input"
            );
            last = Some(seat);
            *self
                .commands
                .get_mut(usize::from(seat))
                .context("invalid arena seat")? = cmd;
        }
        self.arena.step(&self.commands);
        ensure!(
            digest(&self.arena.frame) == delta.hash,
            "arena replay diverged at tick {}",
            tick + 1
        );
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::{Mode, Point, Weapon};

    #[test]
    fn event_scan_shares_verified_checkpoints_without_advancing_the_viewer() -> Result<()> {
        let settings = Settings {
            seats: 2,
            ..Settings::new(Mode::Tdm)
        };
        let mut game = crate::arena::Match::new(settings, true)?;
        let end = CHECKPOINT_INTERVAL * 2 + 5;
        let mut expected = vec![digest(game.frame())];
        for _ in 0..end {
            expected.push(digest(game.step()?));
        }
        let mut archive = IndexedPlayback::new(game.finish()?.unwrap())?;
        archive.advance()?;
        while let Some(frame) = archive.index_next()? {
            assert_eq!(digest(frame), expected[frame.tick as usize]);
            assert_eq!(archive.frame().tick, 1);
        }
        assert_eq!(archive.indexed_tick(), end);
        assert_eq!(archive.restore(end)?.tick, 2 * CHECKPOINT_INTERVAL);
        while archive.frame().tick < end {
            archive.advance()?;
        }
        assert_eq!(digest(archive.frame()), expected[end as usize]);
        assert_eq!(archive.restore(0)?.tick, 0);
        assert!(archive.index_next()?.is_none());
        assert_eq!(archive.checkpoints.len(), 2);
        Ok(())
    }

    #[test]
    fn seeking_restores_input_combat_and_handoffs_at_block_boundaries() -> Result<()> {
        let settings = Settings {
            seats: 6,
            ..Settings::new(Mode::Tdm)
        };
        let mut game = crate::arena::Match::new(settings, true)?;
        let end = CHECKPOINT_INTERVAL * 3 + 9;
        let mut expected = vec![digest(game.frame())];
        for tick in 1..=end {
            if tick == BLOCK {
                game.assign(Pilot::human(5, "Míša"))?;
            }
            if tick == 2 * CHECKPOINT_INTERVAL + 1 {
                game.assign(Pilot::bot(5))?;
            }
            if !game.frame().player(5).unwrap().bot {
                game.set(
                    5,
                    Command {
                        mx: 1,
                        aim: Point::new(90, 180, 16),
                        fire: true,
                        ..Command::default()
                    },
                )?;
            }
            expected.push(digest(game.step()?));
        }
        let tape = game.finish()?.unwrap();
        let mut archive = IndexedPlayback::new(tape)?;
        for target in [end, 2 * CHECKPOINT_INTERVAL, 30, end - 1, 0, BLOCK + 1, end] {
            let tick = archive.restore(target)?.tick;
            assert!(
                tick <= target && target - tick < CHECKPOINT_INTERVAL || target == end && tick == 0
            );
            while archive.frame().tick < target {
                archive.advance()?;
            }
            assert_eq!(digest(archive.frame()), expected[target as usize]);
        }
        assert_eq!(archive.checkpoints.len(), 3);
        assert!(archive.restore(end + 1).is_err());
        Ok(())
    }

    #[test]
    fn handoffs_and_held_input_across_blocks() -> Result<()> {
        let config = Settings::new(Mode::BattleRoyale);
        let mut game = Arena::new(config)?;
        let mut recorder = Recorder::new(config);
        let mut commands = vec![Command::default(); MAX_PLAYERS];
        let last = MAX_PLAYERS - 1;
        for tick in 1..=BLOCK * 2 + 10 {
            let pilots = if tick == 1 {
                vec![Pilot::human(last as u8, "Hana")]
            } else if tick == BLOCK + 2 {
                vec![Pilot::bot(last as u8)]
            } else {
                vec![]
            };
            for p in &pilots {
                game.assign(p)?;
            }
            commands[last] = Command {
                mx: 1,
                my: -1,
                aim: Point::new(200, 100, 16),
                dash: tick == BLOCK,
                fire: tick == BLOCK + 1,
                weapon: (tick == BLOCK).then_some(Weapon::Smoke),
                ..Command::default()
            };
            game.step(&commands);
            recorder.append(&game.frame, &pilots, &commands)?;
        }
        let mut bytes = recorder.finish()?.encode()?;
        let tape = Tape::decode(&bytes)?;
        assert_eq!(tape.verify()?, game.frame);
        *bytes.last_mut().unwrap() ^= 1;
        assert!(Tape::decode(&bytes).is_err());
        Ok(())
    }
}
