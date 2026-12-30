use crate::network::clock::MAX_INTERPOLATION;
use bulanci_core::engine::{PLAYER_WIDTH, TICK_RATE};
use bulanci_core::lockstep::{
    AuthoritativeFrame, Command, Phase, Predictor, Snapshot, MAX_PLAYERS,
};
use bulanci_core::{GameEvent, Position, WorldState};
use std::collections::VecDeque;
use std::time::Duration;

const SMOOTHING_TIME: Duration = Duration::from_millis(100);
const HISTORY: usize = MAX_INTERPOLATION as usize + 2;
const CLOCK_SLEW: f64 = 0.1;
const SLOTS: usize = MAX_PLAYERS as usize;

#[derive(Clone, Copy)]
struct Pose {
    position: Position,
    deaths: i32,
    color: u8,
}

impl Pose {
    fn follows(self, previous: Self) -> bool {
        self.deaths == previous.deaths
            && self.color == previous.color
            && continuous(difference(self.position, previous.position))
    }
}

fn difference(a: Position, b: Position) -> Position {
    Position::new(a.x.saturating_sub(b.x), a.y.saturating_sub(b.y))
}

fn continuous(offset: Position) -> bool {
    let (x, y) = (i64::from(offset.x), i64::from(offset.y));
    (x * x).saturating_add(y * y) <= i64::from(PLAYER_WIDTH).pow(2)
}

fn scaled(delta: Position, factor: f64) -> Position {
    let scale = |v| (f64::from(v) * factor).round() as i32;
    Position::new(scale(delta.x), scale(delta.y))
}

type Poses = [Option<Pose>; SLOTS];

fn positions(world: &WorldState) -> Poses {
    let mut result = [None; SLOTS];
    for player in &world.players {
        let Some(slot) = result.get_mut(player.id as usize) else {
            continue;
        };
        if player.is_alive && player.fade_started_ms.is_none() {
            *slot = Some(Pose {
                position: player.pos,
                deaths: player.deaths,
                color: player.color,
            });
        }
    }
    for id in world
        .teleports
        .iter()
        .map(|t| t.player_id)
        .chain(world.events.iter().filter_map(|event| match event {
            GameEvent::Teleport { player } | GameEvent::Respawn { player } => Some(*player),
            _ => None,
        }))
    {
        if let Some(slot) = result.get_mut(id as usize) {
            *slot = None;
        }
    }
    result
}

#[derive(Default, Clone, Copy)]
struct Correction {
    delta: Position,
    remaining: Duration,
}

impl Correction {
    fn offset(&self) -> Position {
        scaled(
            self.delta,
            self.remaining.as_secs_f64() / SMOOTHING_TIME.as_secs_f64(),
        )
    }

    fn correct(&mut self, before: Pose, now: Pose) {
        if !now.follows(before) {
            *self = Self::default();
        } else if before.position != now.position {
            let residual = self.offset();
            let delta = difference(before.position, now.position).offset(residual.x, residual.y);
            *self = if continuous(delta) {
                Self {
                    delta,
                    remaining: SMOOTHING_TIME,
                }
            } else {
                Self::default()
            };
        }
    }
}

struct Sample {
    tick: u64,
    poses: Poses,
}

pub(super) struct Prediction {
    tick: u64,
    rollbacks: u64,
    poses: Poses,
}

impl Prediction {
    pub fn capture(peer: &Predictor) -> Option<Self> {
        (peer.phase() == Phase::Playing
            && peer.countdown().is_none()
            && peer.tick() > peer.confirmed_tick())
        .then(|| Self {
            tick: peer.tick(),
            rollbacks: peer.rollbacks(),
            poses: positions(peer.world()),
        })
    }
}

#[derive(Default)]
pub(super) struct Motion {
    corrections: [Correction; SLOTS],
    samples: VecDeque<Sample>,
    render_tick: Option<f64>,
}

impl Motion {
    pub fn reset(&mut self, initial: &Snapshot) {
        self.clear();
        if initial.phase == Phase::Playing && initial.countdown().is_none() {
            self.samples.push_back(Sample {
                tick: initial.tick,
                poses: positions(&initial.simulation.state),
            });
        }
    }

    fn clear(&mut self) {
        self.corrections = Default::default();
        self.samples.clear();
        self.render_tick = None;
    }

    pub fn confirm(&mut self, snapshot: &Snapshot, frame: &AuthoritativeFrame) {
        if snapshot.phase != Phase::Playing || snapshot.countdown().is_some() {
            self.clear();
            return;
        }
        let poses = positions(&snapshot.simulation.state);
        let mut reset = [false; SLOTS];
        for command in &frame.commands {
            if let Command::Leave(id) = command {
                reset[*id as usize] = true;
            }
        }
        if let Some(previous) = self.samples.back() {
            for (slot, &current) in poses.iter().enumerate() {
                if let Some(last) = previous.poses[slot] {
                    reset[slot] |= current.is_none_or(|pose| !pose.follows(last));
                }
            }
        }
        for (slot, reset) in reset.into_iter().enumerate() {
            if reset {
                for sample in &mut self.samples {
                    sample.poses[slot] = None;
                }
                self.corrections[slot] = Correction::default();
            }
        }
        if self.samples.len() == HISTORY {
            self.samples.pop_front();
        }
        self.samples.push_back(Sample {
            tick: snapshot.tick,
            poses,
        });
    }

    pub fn reconcile(&mut self, before: Option<Prediction>, peer: &Predictor, locals: &[u8]) {
        let Some(before) = before else { return };
        if before.rollbacks == peer.rollbacks() {
            return;
        }
        if peer.tick() != before.tick
            || peer.phase() != Phase::Playing
            || peer.countdown().is_some()
        {
            self.corrections = Default::default();
            return;
        }
        let current = positions(peer.world());
        for &id in locals {
            let slot = id as usize;
            match (before.poses[slot], current[slot]) {
                (Some(previous), Some(now)) => self.corrections[slot].correct(previous, now),
                _ => self.corrections[slot] = Correction::default(),
            }
        }
    }

    pub fn advance(&mut self, elapsed: Duration, delay: u64) {
        for correction in &mut self.corrections {
            correction.remaining = correction.remaining.saturating_sub(elapsed);
        }
        let Some(newest) = self.samples.back() else {
            return;
        };
        let latest = newest.tick as f64;
        let oldest = self.samples.front().unwrap().tick as f64;
        let target = (latest - delay.clamp(1, MAX_INTERPOLATION) as f64).max(oldest);
        self.render_tick = Some(match self.render_tick {
            Some(tick) if tick >= oldest && elapsed < SMOOTHING_TIME => {
                let step = elapsed.as_secs_f64() * TICK_RATE as f64;
                let drift = (target - tick - step).clamp(-step * CLOCK_SLEW, step * CLOCK_SLEW);
                (tick + step + drift).min(latest)
            }
            Some(tick) => tick.max(target).min(latest),
            None => target,
        });
    }

    fn interpolate(&self, slot: usize, current: Pose) -> Option<Position> {
        let time = self.render_tick?;
        let first = self.samples.front()?.tick;
        let index = (time.floor() as u64).saturating_sub(first) as usize;
        let sample = self.samples.get(index)?;
        let from = sample.poses[slot]?;
        let to = self.samples.get(index + 1).unwrap_or(sample).poses[slot]?;
        if !current.follows(to) {
            return None;
        }
        let step = scaled(
            difference(to.position, from.position),
            (time - sample.tick as f64).clamp(0.0, 1.0),
        );
        Some(difference(
            from.position.offset(step.x, step.y),
            current.position,
        ))
    }

    pub fn offsets(&self, peer: &Predictor, locals: &[u8]) -> [Position; SLOTS] {
        if peer.phase() != Phase::Playing || peer.countdown().is_some() {
            return Default::default();
        }
        let live = positions(peer.world());
        std::array::from_fn(|slot| {
            let Some(actor) = live[slot] else {
                return Position::default();
            };
            if locals.contains(&(slot as u8)) {
                self.corrections[slot].offset()
            } else {
                self.interpolate(slot, actor).unwrap_or_default()
            }
        })
    }
}
