use super::{ActorMessage, EngineSimulation, SimTunables};
use crate::{
    Death, GameEvent, Player, RoundMode, RoundState, Weapon, DOWN, LEFT, NO_OWNER, RIGHT, UP,
};

const BLAST: u8 = 0x80;

impl Death {
    fn new(actor: &Player, track: u32, now: u64, tunables: SimTunables, depth_order: i64) -> Self {
        let (anchor_x, anchor_y, frames, frame_ms) = match track {
            0x100cc | 0x100cd => (71, 63, 31, 71),
            0x100ce | 0x100cf => (68, 66, 31, 71),
            0x100d0 | 0x100d1 => (64, 66, 31, 71),
            0x100d2 | 0x100d3 => (64, 58, 31, 71),
            0x100da => (34, 153, 15, 57),
            0x10127 => (39, 32, 33, 85),
            0x10128 => (39, 39, 36, 85),
            0x10129 => (70, 49, 33, 85),
            0x1012a => (67, 49, 36, 85),
            0x1012b => (36, 49, 36, 85),
            0x1012c => (16, 49, 33, 85),
            0x1012d => (17, 34, 36, 85),
            0x1012e => (17, 42, 33, 85),
            _ => unreachable!(),
        };
        Self {
            player_id: actor.id,
            depth_order,
            color: actor.color,
            track,
            frame: 0,
            started_ms: now,
            pos: actor.animation_anchor().offset(-anchor_x, -anchor_y),
            duration_ms: (frames as u64 - 1) * frame_ms,
            collision: (track != 0x100da).then(|| actor.hitbox_with(tunables)),
            collision_end_frame: if track < 0x10127 { 3 } else { frames * 3 / 4 },
        }
    }

    fn ends_at(self) -> u64 {
        self.started_ms.saturating_add(self.duration_ms)
    }

    fn frame_time(self) -> u64 {
        match self.track {
            0x100da => 57,
            0x100cc..=0x100d3 => 71,
            _ => 85,
        }
    }
}

fn death_track(facing: u8, direction: u8, blast: bool, vampire: bool) -> (u8, u32) {
    if blast || vampire {
        return (
            direction,
            0x100cc + 2 * ((direction as u32 + 1) & 3) + u32::from(vampire),
        );
    }
    let facing = match (facing, direction) {
        (LEFT | RIGHT, UP | DOWN) => UP,
        (UP | DOWN, LEFT | RIGHT) => RIGHT,
        (f, _) => f,
    };
    let track = match (facing, direction) {
        (LEFT, LEFT) => 0x10129,
        (LEFT, RIGHT) => 0x1012a,
        (RIGHT, LEFT) => 0x1012b,
        (RIGHT, RIGHT) => 0x1012c,
        (UP, UP) => 0x1012e,
        (UP, DOWN) => 0x1012d,
        (DOWN, UP) => 0x10128,
        (DOWN, DOWN) => 0x10127,
        _ => unreachable!(),
    };
    (facing, track)
}

impl EngineSimulation {
    pub fn hit(&mut self, victim: u8, attacker: u8, flags: u8) -> bool {
        if victim == NO_OWNER {
            if attacker != NO_OWNER && self.player(attacker).is_none() {
                self.state
                    .events
                    .push(GameEvent::HitSuccess { attacker, victim });
            }
            return false;
        }
        self.state.events.push(GameEvent::Hit {
            victim,
            attacker,
            flags,
        });
        let Some(index) = self.player_index(victim) else {
            return false;
        };
        let weapon = self.player(attacker).map(|p| p.weapon);
        let now = self.elapsed_ms();
        let teleporting = self.state.teleports.iter().any(|t| t.player_id == victim);
        let p = &mut self.state.players[index];
        if !p.is_alive || p.invulnerable {
            return false;
        }
        if p.is_roaming() && p.hits_remaining > 1 {
            p.hits_remaining -= 1;
            return false;
        }
        let vampire = p.is_vampire();
        let death_order = self.next_depth_order();
        let ghost_order = vampire.then(|| self.next_depth_order());
        let p = &mut self.state.players[index];
        let flags = if vampire { flags | BLAST } else { flags };
        let (facing, track) = death_track(p.facing_dir, flags & 3, flags & BLAST != 0, vampire);
        if !teleporting {
            p.stop_walking();
        }
        let turn = !teleporting && p.facing_dir != facing;
        if turn || (!p.is_bot() && p.weapon != Weapon::Pistol) {
            p.firing_since_ms = None;
            p.weapon_frame = 0;
        }
        if turn {
            p.facing_dir = facing;
        }
        p.hits_remaining = p.max_hits;
        p.deaths = p.deaths.saturating_add(1);
        p.is_alive = false;
        p.fade_started_ms = None;
        p.opacity = 100;
        p.ammo[1..].fill(0);
        let release_shotgun = std::mem::take(&mut p.holds_shotgun);
        let death = Death::new(p, track, now, self.tunables, death_order);
        let rules = self.state.round.rules;
        if !p.is_bot() && rules.mode == RoundMode::DeathLimit && p.deaths as u32 >= rules.limit {
            self.state.round.elimination_order.push(victim);
            p.respawn_ms = None;
        } else {
            p.respawn_ms = Some(death.ends_at());
        }
        self.state.deaths.push(death);
        if let Some(order) = ghost_order {
            self.state
                .deaths
                .push(Death::new(p, 0x100da, now, self.tunables, order));
        }
        if teleporting {
            p.stop_walking();
        }
        if !p.is_bot() {
            p.weapon = Weapon::Pistol;
        }
        self.remove_aim_target(victim);
        self.state.teleports.retain(|t| t.player_id != victim);
        self.state.events.push(GameEvent::Death {
            victim,
            attacker,
            flags,
            weapon,
        });
        if attacker != NO_OWNER {
            if let Some(owner) = self.player_mut(attacker) {
                owner.kills = owner.kills.saturating_add(1);
                if let Some(count) = owner.kills_by_victim.get_mut(victim as usize) {
                    *count = count.saturating_add(1);
                }
            }
            self.state
                .events
                .push(GameEvent::HitSuccess { attacker, victim });
        }
        if release_shotgun {
            self.spawn_pickup(Weapon::Shotgun);
        }
        self.update_scores();
        true
    }

    pub fn respawn(&mut self, id: u8) -> bool {
        let Some(index) = self.player_index(id) else {
            return false;
        };
        if self.state.round.elimination_order.contains(&id) {
            return false;
        }
        let facing = self.rand_range(0, 3) as u8;
        let weapon = if self.state.players[index].is_bot() && self.rand_range(0, 100) < 10 {
            Weapon::Shotgun
        } else {
            Weapon::Pistol
        };
        let Some(pos) = self.spawn_position(index) else {
            return false;
        };
        let now = self.elapsed_ms();
        let p = &mut self.state.players[index];
        p.respawn_ms = None;
        p.is_alive = true;
        if p.is_vampire() {
            p.opacity = 0;
            p.fade_started_ms = Some(now);
        }
        self.state.deaths.retain(|d| d.player_id != id);
        if id >= 125 && self.replace_weapon(index, weapon) {
            self.collect_items(index);
        }
        self.move_player_to(index, pos);
        self.collect_items(index);
        if self.state.players[index].is_bot() {
            self.refresh_aim_zones(index, [LEFT, RIGHT, UP, DOWN]);
        }
        self.face(index, facing, false);
        if id >= 125 {
            self.arm_bot_timers(id);
        }
        if !self.state.players[index].is_bot() {
            self.retest_bot_targets();
        }
        self.state.events.push(GameEvent::Respawn { player: id });
        self.trigger_contact_mines();
        true
    }

    pub(super) fn respawn_actor(&mut self, id: u8) {
        self.respawn_player(id, false);
    }

    fn respawn_player(&mut self, id: u8, extra_vampire: bool) {
        let Some(p) = self.player(id) else {
            return;
        };
        let vampire = p.is_vampire();
        let interrupted_death = self.state.deaths.iter().any(|death| death.player_id == id);
        if !self.respawn(id) {
            return;
        }
        if interrupted_death {
            self.posted.push((id, ActorMessage::Respawn));
        }
        if !extra_vampire && vampire && self.rand_range(0, 2) == 0 {
            let count = self
                .state
                .players
                .iter()
                .filter(|p| p.is_vampire() && p.is_alive)
                .count();
            if count < 4 {
                self.respawn_player(32 + count as u8, true);
            }
        }
    }

    pub(super) fn advance_deaths(&mut self) {
        let now = self.elapsed_ms();
        self.state.deaths.retain_mut(|death| {
            if now >= death.ends_at() {
                if self.state.players.iter().any(|player| {
                    player.id == death.player_id && player.respawn_ms == Some(death.ends_at())
                }) {
                    self.posted.push((death.player_id, ActorMessage::Respawn));
                }
                return false;
            }
            let age = now.saturating_sub(death.started_ms);
            death.frame = (age / death.frame_time()) as u8;
            if death.frame >= death.collision_end_frame {
                death.collision = None;
            }
            true
        });
        if (self.state.game_started || self.animating_round_end)
            && self.state.level_id == 0x10144
            && now >= self.state.round.next_vampire_ms
        {
            self.state.round.next_vampire_ms += RoundState::VAMPIRE_INTERVAL_MS;
            if let Some(player) = self
                .state
                .players
                .iter()
                .find(|p| p.is_vampire() && p.respawn_ms.is_some_and(|time| time > now))
            {
                self.posted.push((player.id, ActorMessage::Respawn));
            }
        }
        for p in &mut self.state.players {
            if let Some(start) = p.fade_started_ms {
                p.opacity = ((now.saturating_sub(start) / 100).min(10) * 10) as u8;
                if p.opacity == 100 {
                    p.fade_started_ms = None;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Position;

    #[test]
    fn respawn_checks_the_source_only_when_equipping_changes_the_actor_bounds() {
        for (actor, seed, collected) in [
            (125, 7240, true),
            (125, 1, false),
            (36, 7240, false),
            (0, 7240, false),
        ] {
            let mut sim = EngineSimulation::new();
            sim.add_player(actor, 0, 200, 100);
            assert!(sim.hit(actor, NO_OWNER, RIGHT));
            assert!(sim.place_pickup(Weapon::MachineGun, Position::new(200, 100)));
            let destination = Position::new(540, 300);
            sim.pending_spawn_points.push(destination);
            sim.set_seed(seed);
            assert!(sim.respawn(actor));
            let player = sim.player(actor).unwrap();
            assert_eq!(player.pos, destination);
            assert_eq!(sim.state.pickups.is_empty(), collected);
            assert_eq!(
                player.weapon,
                if collected {
                    Weapon::MachineGun
                } else {
                    Weapon::Pistol
                }
            );
        }
    }

    #[test]
    fn respawning_bot_collects_with_its_new_weapon_before_collecting_at_the_destination() {
        let mut sim = EngineSimulation::new();
        sim.add_player(125, 0, 200, 100);
        assert!(sim.hit(125, NO_OWNER, RIGHT));
        let tip = sim.player(125).unwrap().bounds().x2;
        assert!(sim.place_pickup(Weapon::MachineGun, Position::new(tip, 100)));
        let destination = Position::new(540, 300);
        assert!(sim.place_pickup(Weapon::RocketLauncher, destination));
        sim.pending_spawn_points.push(destination);
        sim.set_seed(7240);
        assert!(sim.respawn(125));
        let collected: Vec<_> = sim
            .state
            .events
            .iter()
            .filter_map(|event| match event {
                GameEvent::Pickup { weapon, .. } => Some(*weapon),
                _ => None,
            })
            .collect();
        assert_eq!(collected, [Weapon::MachineGun, Weapon::RocketLauncher]);
        assert!(sim.state.pickups.is_empty());
        let player = sim.player(125).unwrap();
        assert_eq!(player.pos, destination);
        assert_eq!(player.weapon, Weapon::RocketLauncher);
        assert_eq!(player.ammo, Weapon::MAX_AMMO);
    }

    #[test]
    fn a_failed_respawn_cannot_take_a_pickup_or_change_the_dead_actors_weapon() {
        let mut sim = EngineSimulation::new();
        sim.add_player(125, 0, 200, 100);
        assert!(sim.hit(125, NO_OWNER, RIGHT));
        assert!(sim.place_pickup(Weapon::MachineGun, Position::new(200, 100)));
        sim.add_obstacle(0, 0, 800, 515);
        sim.set_seed(7240);
        let actor = sim.player(125).unwrap().clone();
        assert!(!sim.respawn(125));
        assert_eq!(sim.player(125), Some(&actor));
        assert_eq!(sim.state.pickups.len(), 1);
    }
}
