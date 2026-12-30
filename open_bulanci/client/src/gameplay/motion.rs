use crate::arena::{PlayerFrame, PlayerFrames};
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
    frame: PlayerFrame,
    deaths: i32,
    color: u8,
}

impl Pose {
    fn follows(self, previous: Self) -> bool {
        self.deaths == previous.deaths
            && self.color == previous.color
            && continuous(difference(self.frame.position, previous.frame.position))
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
                frame: PlayerFrame::capture(player),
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
        } else if before.frame.position != now.frame.position {
            let residual = self.offset();
            let delta = difference(before.frame.position, now.frame.position)
                .offset(residual.x, residual.y);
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

    pub fn age_corrections(&mut self, elapsed: Duration) {
        for correction in &mut self.corrections {
            correction.remaining = correction.remaining.saturating_sub(elapsed);
        }
    }

    pub fn advance(&mut self, elapsed: Duration, delay: u64) {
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

    fn interpolate(&self, slot: usize, current: Pose) -> Option<PlayerFrame> {
        let time = self.render_tick?;
        let first = self.samples.front()?.tick;
        let index = (time.floor() as u64).saturating_sub(first) as usize;
        let mut history = self.samples.iter().skip(index);
        let sample = history.find(|sample| sample.poses[slot].is_some())?;
        let from = sample.poses[slot]?;
        let to = history.next().unwrap_or(sample).poses[slot]?;
        if current.deaths != to.deaths || current.color != to.color {
            return None;
        }
        let step = scaled(
            difference(to.frame.position, from.frame.position),
            (time - sample.tick as f64).clamp(0.0, 1.0),
        );
        Some(from.frame.shifted(step))
    }

    pub fn frames(&self, peer: &Predictor, locals: &[u8]) -> PlayerFrames {
        if peer.phase() != Phase::Playing || peer.countdown().is_some() {
            return Default::default();
        }
        let live = positions(peer.world());
        let teleports = peer.predicted_teleport_mask();
        std::array::from_fn(|slot| {
            let actor = live[slot]?;
            if locals.contains(&(slot as u8)) {
                Some(actor.frame.shifted(self.corrections[slot].offset()))
            } else if teleports & (1 << slot) != 0 {
                None
            } else {
                self.interpolate(slot, actor)
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bulanci_core::engine::EngineSimulation;

    fn pose(x: i32) -> Pose {
        Pose {
            frame: PlayerFrame::capture(&bulanci_core::Player {
                pos: Position::new(x, 100),
                ..Default::default()
            }),
            color: 2,
            deaths: 0,
        }
    }

    #[test]
    fn repeated_corrections_retain_only_the_unconsumed_error_of_the_same_player() {
        let mut motion = Motion::default();
        motion.corrections[1].correct(pose(100), pose(84));
        motion.age_corrections(SMOOTHING_TIME / 4);
        assert_eq!(motion.corrections[1].offset().x, 12);
        motion.corrections[1].correct(pose(84), pose(80));
        assert_eq!(motion.corrections[1].offset().x, 16);
        motion.age_corrections(SMOOTHING_TIME / 2);
        motion.corrections[1].correct(pose(80), pose(80));
        motion.age_corrections(SMOOTHING_TIME / 2);
        assert_eq!(motion.corrections[1].offset(), Position::default());
        for actor in [
            Pose {
                color: 5,
                ..pose(96)
            },
            Pose {
                deaths: 1,
                ..pose(96)
            },
            pose(100 + PLAYER_WIDTH + 1),
        ] {
            motion.corrections[1].correct(pose(104), pose(100));
            motion.corrections[1].correct(pose(100), actor);
            assert_eq!(motion.corrections[1].offset(), Position::default());
        }
    }

    #[test]
    fn an_interrupted_stream_holds_the_latest_confirmed_position_even_at_maximum_lead() {
        let mut motion = Motion::default();
        for tick in 1..=4 {
            motion.samples.push_back(Sample {
                tick,
                poses: [Some(pose(4 * tick as i32)); SLOTS],
            });
        }
        let rendered = |motion: &Motion, x| motion.interpolate(0, pose(x)).unwrap().position.x;
        motion.advance(Duration::ZERO, 2);
        assert_eq!(rendered(&motion, 16), 8);
        motion.advance(Duration::from_secs_f64(0.5 / TICK_RATE as f64), 2);
        assert_eq!(rendered(&motion, 16), 10);
        let mut last = 10;
        for delay in [1, 6, 6, 2, 1, 1] {
            motion.advance(Duration::from_millis(9), delay);
            let visible = rendered(&motion, 16);
            assert!((last..=16).contains(&visible));
            last = visible;
        }
        assert_eq!(last, 16);
        assert_eq!(rendered(&motion, 16 + 2 * PLAYER_WIDTH), 16);
        motion.advance(Duration::from_secs(2), MAX_INTERPOLATION);
        assert_eq!(rendered(&motion, 16 + 3 * PLAYER_WIDTH), 16);
    }

    #[test]
    fn fractional_motion_moves_the_whole_pose_until_the_turn_tick() {
        use bulanci_core::{Weapon, RIGHT, UP};

        let mut sim = EngineSimulation::new();
        sim.add_player(0, 0, 140, 180);
        let player = sim.player_mut(0).unwrap();
        player.facing_dir = RIGHT;
        player.walk_frame = 3;
        player.sway = 2;
        player.weapon = Weapon::RocketLauncher;
        player.weapon_frame = 2;
        let mut halfway = player.clone();
        halfway.pos = player.pos.offset(3, -2);
        let mut motion = Motion::default();
        motion.samples.push_back(Sample {
            tick: 7,
            poses: positions(&sim.state),
        });
        let player = sim.player_mut(0).unwrap();
        player.pos = player.pos.offset(6, -4);
        player.facing_dir = UP;
        player.walk_frame = 0;
        player.sway = 0;
        player.weapon = Weapon::Pistol;
        player.weapon_frame = 0;
        player.depth_order += 1;
        let poses = positions(&sim.state);
        let current = poses[0].unwrap();
        motion.samples.push_back(Sample { tick: 8, poses });
        motion.render_tick = Some(7.5);
        assert_eq!(
            motion.interpolate(0, current),
            Some(PlayerFrame::capture(&halfway))
        );
        motion.render_tick = Some(8.0);
        assert_eq!(motion.interpolate(0, current), Some(current.frame));
    }

    #[test]
    fn a_portal_or_respawn_breaks_only_that_players_motion_history() {
        let mut sim = EngineSimulation::new();
        sim.add_player(0, 0, 130, 130);
        sim.add_player(2, 2, 350, 130);
        assert!(sim.teleport(2, 400, 200, true));
        let sample = positions(&sim.state);
        assert!(sample[0].is_some());
        assert!(sample[2].is_none());
        sim.state.events.clear();
        assert!(positions(&sim.state)[2].is_none());
        sim.state.teleports.clear();
        assert!(positions(&sim.state)[2].is_some());
        sim.state.events.push(GameEvent::Respawn { player: 0 });
        let sample = positions(&sim.state);
        assert!(sample[0].is_none());
        assert!(sample[2].is_some());
    }
}
