use crate::{FrameInputs, GameEvent, Position, WorldState};
use serde::{Deserialize, Serialize};
use timers::ActorTimer;

mod bots;
mod damage;
mod geometry;
mod items;
pub mod model;
mod movement;
mod projectiles;
mod timers;
mod weapons;
mod world;

const MAX_ACTORS: usize = 15;
pub(crate) const PLAYER_SLOTS: usize = 4;
pub const MAX_LOCAL_PLAYERS: usize = 3;

pub const TICK_RATE: u64 = 60;
pub const ROUND_END_SOUND_MS: u64 = 721;
pub const PLAYER_WIDTH: i32 = 51;
pub const PLAYER_HEIGHT: i32 = 37;
pub const BULLET_SPEED: i32 = 40;
pub const PLAYER_SPEED: i32 = 4;
pub const ARENA_WIDTH: i32 = 800;
pub const ARENA_HEIGHT: i32 = 515;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct SimTunables {
    pub player_speed: i32,
    pub player_w: i32,
    pub player_h: i32,
    pub bullet_speed: i32,
    pub arena_w: i32,
    pub arena_h: i32,
}

impl Default for SimTunables {
    fn default() -> Self {
        Self {
            player_speed: PLAYER_SPEED,
            player_w: PLAYER_WIDTH,
            player_h: PLAYER_HEIGHT,
            bullet_speed: BULLET_SPEED,
            arena_w: ARENA_WIDTH,
            arena_h: ARENA_HEIGHT,
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
enum ActorMessage {
    WeaponEmpty,
    Respawn,
    BotBlocked,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
struct BonusKeys {
    digits: Vec<u8>,
    deadline_ms: u64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct EngineSimulation {
    pub state: WorldState,
    pub pending_spawn_points: Vec<Position>,
    pub tunables: SimTunables,
    preparing_level: bool,
    #[serde(skip)]
    animating_round_end: bool,
    #[serde(skip)]
    pub(crate) mine_views: std::collections::BTreeMap<i64, (Position, crate::SceneOrder)>,
    clock_ms: u64,
    depth_sequence: i64,
    timers: timers::TimerOrder,
    posted: Vec<(u8, ActorMessage)>,
    bonus_keys: [BonusKeys; PLAYER_SLOTS],
}

pub(crate) enum LevelEvent {
    Animate,
    TraceActor(u8),
    Impact(usize, GameEvent),
    InsertByDepth(usize),
}

impl GameEvent {
    pub(crate) fn fires_at_muzzle(self) -> bool {
        matches!(
            self,
            Self::Fired {
                weapon: crate::Weapon::Pistol | crate::Weapon::Shotgun,
                ..
            }
        )
    }

    pub(crate) fn adds_entity(self) -> bool {
        matches!(
            self,
            Self::Explosion { .. } | Self::Teleport { .. } | Self::WeaponMarker { .. }
        )
    }

    pub(crate) fn zone_actor(self) -> Option<u8> {
        match self {
            Self::Respawn { player }
            | Self::Bonus {
                player,
                kind: crate::BonusKind::Invisibility,
            }
            | Self::BonusEnded {
                player,
                kind: crate::BonusKind::Invisibility,
            } => Some(player),
            _ => None,
        }
    }
}

struct HitDispatch<'a, E> {
    next_event: usize,
    callback: &'a mut dyn FnMut(&mut EngineSimulation, LevelEvent) -> Result<bool, E>,
}

impl<E> HitDispatch<'_, E> {
    fn trace_actor(&mut self, sim: &mut EngineSimulation, slot: u8) -> Result<(), E> {
        (self.callback)(sim, LevelEvent::TraceActor(slot))?;
        Ok(())
    }

    fn dispatch(&mut self, sim: &mut EngineSimulation) -> Result<bool, E> {
        let mut target_present = true;
        let mut muzzle_shot = None;
        let first = self.next_event;
        while let Some(&event) = sim.state.events.get(self.next_event) {
            let index = self.next_event;
            self.next_event += 1;
            match event {
                GameEvent::Hit { victim, .. } if sim.player(victim).is_none() => {
                    let present = (self.callback)(sim, LevelEvent::Impact(index, event))?;
                    if self.next_event == first + 1 {
                        target_present = present;
                    }
                }
                GameEvent::HitSuccess { attacker, .. } if sim.player(attacker).is_none() => {
                    (self.callback)(sim, LevelEvent::Impact(index, event))?;
                }
                GameEvent::Death { .. } => {
                    (self.callback)(sim, LevelEvent::Impact(index, event))?;
                }
                _ if event.fires_at_muzzle() => muzzle_shot = Some(index),
                _ if event.adds_entity() => {
                    (self.callback)(sim, LevelEvent::InsertByDepth(index))?;
                }
                _ => {
                    if let Some(slot) = event.zone_actor() {
                        self.trace_actor(sim, slot)?;
                    }
                }
            }
        }
        if let Some(index) = muzzle_shot {
            (self.callback)(sim, LevelEvent::InsertByDepth(index))?;
        }
        Ok(target_present)
    }
}

impl EngineSimulation {
    pub(crate) fn depth_sequence(&self) -> i64 {
        self.depth_sequence
    }

    pub fn closing_animation(&self) -> Self {
        Self {
            animating_round_end: true,
            bonus_keys: Default::default(),
            ..self.clone()
        }
    }

    pub fn next_tick_ms(&self) -> u32 {
        Self::tick_ms_after(self.state.tick)
    }

    pub(crate) fn tick_ms_after(tick: u64) -> u32 {
        let phase = tick % TICK_RATE;
        let elapsed = (phase + 1) * 1000 / TICK_RATE - phase * 1000 / TICK_RATE;
        elapsed as u32
    }

    pub fn tick(&mut self, inputs: &[Option<FrameInputs>]) -> Vec<i32> {
        self.tick_with_elapsed(inputs, self.next_tick_ms())
    }

    pub fn tick_with_elapsed(&mut self, inputs: &[Option<FrameInputs>], delta_ms: u32) -> Vec<i32> {
        let Ok(expired) = self.tick_with_hits(inputs, delta_ms, |_, _| {
            Ok::<_, std::convert::Infallible>(true)
        });
        expired
    }

    pub fn tick_with_hits<E>(
        &mut self,
        inputs: &[Option<FrameInputs>],
        delta_ms: u32,
        mut callback: impl FnMut(&mut Self, GameEvent) -> Result<bool, E>,
    ) -> Result<Vec<i32>, E> {
        self.tick_with_level(inputs, delta_ms, |sim, event| match event {
            LevelEvent::Animate
            | LevelEvent::TraceActor(_)
            | LevelEvent::InsertByDepth(_)
            | LevelEvent::Impact(_, GameEvent::Death { .. }) => Ok(true),
            LevelEvent::Impact(_, event) => callback(sim, event),
        })
    }

    fn advance_actions(&mut self, index: usize) {
        if self.state.players[index].is_bot() {
            self.advance_bot(index);
        } else {
            self.advance_reload(index);
        }
    }

    fn walk_and_trace<E>(&mut self, index: usize, hits: &mut HitDispatch<'_, E>) -> Result<(), E> {
        if self.advance_walk(index) {
            let slot = self.state.players[index].id;
            hits.trace_actor(self, slot)?;
        }
        Ok(())
    }

    fn poll_player_controls<E>(
        &mut self,
        inputs: &[Option<FrameInputs>],
        hits: &mut HitDispatch<'_, E>,
    ) -> Result<(), E> {
        for id in 0..PLAYER_SLOTS as u8 {
            if self.timers.before_level.contains(&ActorTimer::Movement(id)) {
                continue;
            }
            if let Some(index) = self.player_index(id) {
                self.walk_and_trace(index, hits)?;
            }
        }
        if self.animating_round_end {
            return Ok(());
        }
        for id in 0..PLAYER_SLOTS as u8 {
            if let Some(index) = self.player_index(id) {
                let input = inputs
                    .get(id as usize)
                    .copied()
                    .flatten()
                    .unwrap_or_default();
                self.controls(index, input);
                hits.dispatch(self)?;
            }
        }
        self.resolve_bonus_keys(self.clock_ms);
        hits.dispatch(self).map(drop)
    }

    pub(crate) fn tick_with_level<E>(
        &mut self,
        inputs: &[Option<FrameInputs>],
        delta_ms: u32,
        mut callback: impl FnMut(&mut Self, LevelEvent) -> Result<bool, E>,
    ) -> Result<Vec<i32>, E> {
        self.state.events.clear();
        if self.state.round.finished && !self.animating_round_end {
            return Ok(Vec::new());
        }
        if self.state.round.paused {
            self.advance_pause_timers(delta_ms);
            return Ok(Vec::new());
        }
        let mut hits = HitDispatch {
            next_event: 0,
            callback: &mut callback,
        };
        let mut next = 0;
        while let Some(&(id, message)) = self.posted.get(next) {
            next += 1;
            match message {
                ActorMessage::WeaponEmpty => self.equip_best_available(id),
                ActorMessage::Respawn => self.respawn_actor(id),
                ActorMessage::BotBlocked => {
                    if let Some(i) = self.player_index(id) {
                        self.wander(i);
                    }
                }
            }
            hits.dispatch(self)?;
        }
        self.posted.clear();
        let before = self.clock_ms;
        self.clock_ms = self.clock_ms.saturating_add(u64::from(delta_ms));
        self.state.tick += 1;
        self.advance_deaths();
        self.advance_explosions(&mut hits)?;
        for slot in (0..self.timers.before_level.len()).rev() {
            let Some(&timer) = self.timers.before_level.get(slot) else {
                continue;
            };
            let Some(index) = self.player_index(timer.player_id()) else {
                continue;
            };
            match timer {
                ActorTimer::Actions(_) => self.advance_actions(index),
                ActorTimer::Movement(_) => self.walk_and_trace(index, &mut hits)?,
                ActorTimer::Weapon(_) => self.advance_weapon(index, &mut hits)?,
            }
            hits.dispatch(self)?;
        }
        self.update_items();
        hits.dispatch(self)?;
        (hits.callback)(self, LevelEvent::Animate)?;
        hits.dispatch(self)?;
        self.advance_teleports(&mut hits)?;
        self.advance_bullets(&mut hits)?;
        let mut pending_controls = Some(inputs);
        for id in self.timers.actor_ids(&self.state.players) {
            if id < PLAYER_SLOTS as u8 {
                if let Some(inputs) = pending_controls.take() {
                    self.poll_player_controls(inputs, &mut hits)?;
                }
            }
            if id >= PLAYER_SLOTS as u8
                && !self.timers.before_level.contains(&ActorTimer::Movement(id))
            {
                if let Some(index) = self.player_index(id) {
                    self.walk_and_trace(index, &mut hits)?;
                }
            }
            let Some(index) = self.player_index(id) else {
                continue;
            };
            if !self.timers.before_level.contains(&ActorTimer::Actions(id)) {
                self.advance_actions(index);
            }
            if !self.timers.before_level.contains(&ActorTimer::Weapon(id)) {
                self.advance_weapon(index, &mut hits)?;
            }
            hits.dispatch(self)?;
        }
        self.advance_mines();
        hits.dispatch(self)?;
        self.check_round(before);
        let mut expired = Vec::new();
        for timer in &mut self.state.timers {
            if timer.remaining_ticks > 0 {
                timer.remaining_ticks -= 1;
                if timer.remaining_ticks == 0 {
                    expired.push(timer.slot_id);
                }
            }
        }
        Ok(expired)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Position, RIGHT};

    #[test]
    fn animation_impacts_clear_obstacles_before_actor_timers() {
        let mut sim = EngineSimulation::new();
        sim.add_player(0, 0, 100, 100);
        sim.add_player(125, 1, 200, 100);
        sim.set_script_obstacle(1, 20, Some(Position::new(150, 90).rect(1, 40)), false);
        let mut impacts = Vec::new();
        sim.tick_with_level(&[], 20, |sim, event| {
            match event {
                LevelEvent::Animate => {
                    assert_eq!(sim.elapsed_ms(), 20);
                    sim.spawn_shot(150, 94, RIGHT, 8, 1);
                }
                LevelEvent::TraceActor(_) | LevelEvent::InsertByDepth(_) => {}
                LevelEvent::Impact(_, event) => {
                    impacts.push(event);
                    sim.set_script_obstacle(1, 20, None, false);
                }
            }
            Ok::<_, ()>(false)
        })
        .unwrap();
        assert_eq!(
            impacts,
            [GameEvent::Hit {
                victim: 20,
                attacker: 8,
                flags: RIGHT,
            }]
        );
        assert_eq!(sim.player(125).unwrap().bot.target_dir, Some(crate::LEFT));
    }

    #[test]
    fn test_player_movement_and_bounds() {
        let mut sim = EngineSimulation::new();
        sim.add_player(1, 0, 100, 100);
        let right = [
            None,
            Some(FrameInputs {
                right: true,
                ..FrameInputs::default()
            }),
        ];
        for _ in 0..3 {
            sim.tick(&right);
        }
        assert_eq!(sim.state.players[0].pos, Position::new(100, 100));
        sim.tick(&right);
        assert_eq!(sim.state.players[0].pos, Position::new(107, 100));
        for _ in 0..400 {
            sim.tick(&right);
        }
        assert_eq!(sim.state.players[0].hitbox().x2, ARENA_WIDTH);
    }

    #[test]
    fn test_player_collision_with_obstacle() {
        let mut sim = EngineSimulation::new();
        sim.add_player(1, 0, 100, 100);
        sim.add_obstacle(128, 80, 200, 120);
        let right = [
            None,
            Some(FrameInputs {
                right: true,
                ..FrameInputs::default()
            }),
        ];
        for _ in 0..60 {
            sim.tick(&right);
        }
        assert_eq!(sim.state.players[0].pos.x, 102);
        assert_eq!(sim.state.players[0].hitbox().x2, 128);
    }

    #[test]
    fn test_bullet_collision_and_hit() {
        let mut sim = EngineSimulation::new();
        sim.add_player(1, 0, 100, 100);
        sim.add_player(2, 1, 200, 100);
        sim.state.players[0].facing_dir = RIGHT;
        sim.fire_bullet(1);
        assert_eq!(sim.state.bullets.len(), 1);
        assert_eq!(sim.state.bullets[0].pos, Position::new(150, 94));
        for _ in 0..2 {
            sim.tick(&[]);
        }
        assert!(sim.state.players[1].is_alive);
        sim.tick(&[]);
        assert!(!sim.state.players[1].is_alive);
        assert!(sim.state.bullets.is_empty());
        assert_eq!(sim.state.players[0].score, 1);
    }
}
