use super::{EngineSimulation, PLAYER_SLOTS};
use crate::{BotState, MapObstacle, Weapon, DOWN, LEFT, RIGHT, UP};

impl BotState {
    fn leave_zone(&mut self, zone: usize, target: u8) {
        if self.aim_zones[zone] & target == 0 {
            return;
        }
        self.aim_zones[zone] &= !target;
        if self.active_zone.take().is_some() {
            self.target_dir = None;
            self.fire_ms = None;
        }
    }
}

impl EngineSimulation {
    pub fn add_training_bots(&mut self) {
        for id in 125..=127 {
            if self.player(id).is_none() {
                let color = self.rand_range(0, 7) as u8;
                self.spawn_player(id, color);
            }
        }
    }

    pub fn add_opponent(
        &mut self,
        color: i32,
        hits: i32,
        speed_percent: i32,
        weapon: i32,
    ) -> Option<u8> {
        let id = (36..40).find(|&slot| self.player(slot).is_none())?;
        let weapon = if weapon < 0 {
            [
                Weapon::Pistol,
                Weapon::Shotgun,
                Weapon::MachineGun,
                Weapon::RocketLauncher,
            ][self.rand_range(0, 3) as usize]
        } else {
            *Weapon::ALL.get(weapon as usize)?
        };
        let rolled_color = self.rand_range(0, 7) as u8;
        let color = if (0..8).contains(&color) {
            color as u8
        } else {
            rolled_color
        };
        self.spawn_player_with(id, color, |p| {
            p.speed_percent = speed_percent.clamp(40, 200);
            p.max_hits = hits.max(1);
            p.hits_remaining = p.max_hits;
            p.weapon = weapon;
        })
        .then_some(id)
    }

    pub fn add_vampires(&mut self) {
        for id in 32..36 {
            let team = self.rand_range(0, 7) as u8;
            if self.spawn_player(id, team) && id != 32 {
                self.player_mut(id).unwrap().is_alive = false;
            }
        }
    }

    pub(super) fn arm_bot_timers(&mut self, id: u8) {
        if id < 4 {
            return;
        }
        let now = self.elapsed_ms();
        let Some(i) = self.player_index(id) else {
            return;
        };
        let seconds = if id >= 125 {
            self.rand_range(5, 15)
        } else {
            self.rand_range(1, 10)
        };
        let bot = &mut self.state.players[i].bot;
        bot.movement_interval_ms = seconds as u64 * 1000;
        if id >= 125 {
            bot.teleport_ms = now + bot.movement_interval_ms;
        } else {
            bot.aim_ms = now + 2000;
            bot.wander_ms = now + bot.movement_interval_ms;
        }
    }

    pub(super) fn wander(&mut self, i: usize) {
        let p = &self.state.players[i];
        if p.firing_since_ms.is_some() {
            return;
        }
        if self.rand_range(0, 12) == 0 && self.state.players[i].walking {
            self.face(i, self.state.players[i].facing_dir, false);
            return;
        }
        let dir = self.rand_range(0, 3) as u8;
        if self.state.players[i].is_alive {
            self.face(i, dir, true);
        }
    }

    fn line_of_fire(&self, actor: MapObstacle, victim: MapObstacle, dir: u8) -> bool {
        let gap = if dir < UP {
            let (x1, x2) = if dir == LEFT {
                (victim.x2, actor.x1)
            } else {
                (actor.x2, victim.x1)
            };
            MapObstacle {
                x1,
                x2,
                y1: actor.y1.max(victim.y1),
                y2: actor.y2.min(victim.y2),
            }
        } else {
            let (y1, y2) = if dir == UP {
                (victim.y2, actor.y1)
            } else {
                (actor.y2, victim.y1)
            };
            MapObstacle {
                y1,
                y2,
                x1: actor.x1.max(victim.x1),
                x2: actor.x2.min(victim.x2),
            }
        };
        if gap.x1 >= gap.x2 || gap.y1 >= gap.y2 {
            return true;
        }
        let mut cover = gap;
        for (_, obstacle) in self.colliders(true) {
            if gap.overlaps(obstacle) {
                cover = cover.union(obstacle);
                let blocked_x = cover.x1 != gap.x1 && cover.x2 != gap.x2;
                let blocked_y = cover.y1 != gap.y1 && cover.y2 != gap.y2;
                if blocked_y || (dir >= UP && blocked_x) {
                    return false;
                }
            }
        }
        true
    }

    fn aim_zones(&self, i: usize) -> [u8; 4] {
        let t = self.tunables;
        let actor = self.state.players[i].hitbox_with(t);
        let zones = [
            MapObstacle {
                x1: 0,
                x2: actor.x1,
                ..actor
            },
            MapObstacle {
                x1: actor.x2,
                x2: t.arena_w - 1,
                ..actor
            },
            MapObstacle {
                y1: 0,
                y2: actor.y1,
                ..actor
            },
            MapObstacle {
                y1: actor.y2,
                y2: t.arena_h,
                ..actor
            },
        ];
        let mut occupants = [0; 4];
        for p in &self.state.players {
            if !p.is_bot() && p.is_alive && !p.invisible {
                let target = p.hitbox_with(t);
                for (mask, zone) in occupants.iter_mut().zip(zones) {
                    if zone.overlaps(target) {
                        *mask |= 1 << p.id;
                    }
                }
            }
        }
        occupants
    }

    fn aim_at_zone(&mut self, i: usize, dir: u8) -> bool {
        let mask = self.state.players[i].bot.aim_zones[dir as usize];
        if mask == 0 {
            return false;
        }
        let actor = self.state.players[i].hitbox_with(self.tunables);
        let clear = self.state.players.iter().any(|target| {
            !target.is_bot()
                && mask & (1 << target.id) != 0
                && self.line_of_fire(actor, target.hitbox_with(self.tunables), dir)
        });
        if clear && self.face(i, dir, false) {
            let delay = if self.state.players[i].is_roaming() {
                20000 / self.state.players[i].speed_percent.max(1) as u64
            } else {
                self.rand_range(0, 3) as u64 * 500
            };
            self.state.players[i].bot.target_dir = Some(dir);
            self.state.players[i].bot.fire_ms = Some(self.elapsed_ms() + delay);
        }
        clear
    }

    pub(super) fn prime_aim_zones(&mut self) {
        for i in 0..self.state.players.len() {
            if self.state.players[i].is_bot() {
                self.state.players[i].bot.aim_zones = self.aim_zones(i);
            }
        }
    }

    pub(super) fn retest_bot_targets(&mut self) {
        for i in (0..self.state.players.len()).rev() {
            let bot = &self.state.players[i];
            if bot.is_bot() {
                self.refresh_aim_zones(i, [DOWN, UP, RIGHT, LEFT]);
            }
        }
    }

    pub(super) fn remove_aim_target(&mut self, id: u8) {
        if id >= PLAYER_SLOTS as u8 {
            return;
        }
        for actor in self.state.players.iter_mut().filter(|p| p.is_bot()) {
            for zone in 0..actor.bot.aim_zones.len() {
                actor.bot.leave_zone(zone, 1 << id);
            }
        }
    }

    pub(super) fn set_invisibility(&mut self, i: usize, invisible: bool) {
        let player = &mut self.state.players[i];
        player.invisible = invisible;
        if player.is_bot() {
            return;
        }
        let id = player.id;
        if invisible {
            self.remove_aim_target(id);
        } else {
            self.retest_bot_targets();
        }
    }

    pub(super) fn refresh_aim_zones(&mut self, i: usize, order: [u8; 4]) {
        let visible = self.state.players[i].is_alive;
        let current = self.aim_zones(i);
        let previous = self.state.players[i].bot.aim_zones;
        if current == previous {
            return;
        }
        for dir in order {
            let zone = dir as usize;
            let mut changed = previous[zone] ^ current[zone];
            while changed != 0 {
                let bit = 1 << changed.ilog2();
                changed ^= bit;
                let bot = &mut self.state.players[i].bot;
                if current[zone] & bit == 0 {
                    bot.leave_zone(zone, bit);
                } else {
                    bot.aim_zones[zone] |= bit;
                    if visible && bot.active_zone.is_none() {
                        bot.active_zone = Some(dir);
                        self.aim_at_zone(i, dir);
                    }
                }
            }
        }
    }

    pub(super) fn advance_bot(&mut self, i: usize) {
        let now = self.elapsed_ms();
        let p = &self.state.players[i];
        if !p.is_bot() {
            return;
        }
        let id = p.id;
        let roaming = p.is_roaming();
        let visible = p.is_alive;
        self.refresh_aim_zones(i, [DOWN, UP, RIGHT, LEFT]);
        if roaming && now >= self.state.players[i].bot.aim_ms {
            self.state.players[i].bot.aim_ms += 2000;
            for dir in [LEFT, RIGHT, UP, DOWN] {
                if self.aim_at_zone(i, dir) {
                    break;
                }
            }
        }
        let p = &mut self.state.players[i];
        let idle = p.firing_since_ms.is_none();
        if roaming && now >= p.bot.wander_ms {
            p.bot.wander_ms = p.bot.wander_ms.saturating_add(p.bot.movement_interval_ms);
            if idle {
                self.wander(i);
                self.arm_bot_timers(id);
            }
        } else if !roaming && visible && now >= p.bot.teleport_ms {
            p.bot.teleport_ms = p.bot.teleport_ms.saturating_add(p.bot.movement_interval_ms);
            if idle {
                self.teleport(id, -1, -1, false);
            }
        }
        if self.state.players[i]
            .bot
            .fire_ms
            .is_some_and(|time| time <= now)
        {
            self.state.players[i].bot.fire_ms = None;
            self.fire_bullet(id);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{BonusKind, Position};

    #[test]
    fn a_live_opponent_checks_aim_before_rolling_its_facing() {
        for (seed, x, y, facing, first_shot) in
            [(27711, 594, 431, LEFT, 250), (6592, 727, 205, RIGHT, 2250)]
        {
            let mut sim = EngineSimulation::new();
            sim.add_player(0, 0, x - 127, y);
            sim.add_player(1, 1, 100, 100);
            sim.set_seed(seed);
            let id = sim.add_opponent(2, 1, 80, Weapon::Pistol as i32).unwrap();
            let guard = sim.player(id).unwrap();
            assert_eq!(guard.pos, Position::new(x, y));
            assert_eq!(guard.bot.active_zone, Some(LEFT));
            assert_eq!(guard.facing_dir, facing);
            assert_eq!(guard.bot.fire_ms, (facing == LEFT).then_some(250));
            for _ in 1..first_shot / 10 {
                sim.tick_with_elapsed(&[], 10);
            }
            assert_eq!(sim.state.next_bullet_id, 0);
            sim.tick_with_elapsed(&[], 10);
            assert_eq!(sim.state.bullets.len(), 1);
            assert_eq!(sim.state.bullets[0].owner_id, id);
            assert_eq!(sim.state.bullets[0].facing_dir, LEFT);
            for _ in 0..10 {
                sim.tick_with_elapsed(&[], 10);
            }
            assert!(!sim.player(0).unwrap().is_alive);
            assert_eq!(sim.player(id).unwrap().kills_by_victim, [1, 0, 0, 0]);
        }
    }

    #[test]
    fn a_training_guard_uses_its_starting_weapon_for_the_first_pickup_check() {
        for (weapon, collected) in [(Weapon::Pistol, false), (Weapon::Shotgun, true)] {
            let mut sim = EngineSimulation::new();
            sim.state.round.rules = crate::RoundRules::training();
            sim.add_player(0, 0, 100, 100);
            for id in 125..=127 {
                sim.add_player(id, 1, 200 + i32::from(id - 125) * 100, 300);
            }
            assert!(sim.place_pickup(Weapon::Mine, Position::new(652, 205)));
            sim.set_seed(6592);
            let id = sim.add_opponent(2, 1, 100, weapon as i32).unwrap();
            let guard = sim.player(id).unwrap();
            assert_eq!(guard.pos, Position::new(727, 205));
            assert_eq!(guard.facing_dir, RIGHT);
            assert_eq!(guard.weapon, weapon);
            assert_eq!(guard.ammo[Weapon::Mine as usize], u8::from(collected));
            assert_eq!(sim.state.pickups.is_empty(), collected);
        }
    }

    #[test]
    fn a_turn_during_a_burst_stops_the_walk_started_by_the_weapon_callback() {
        for victim in [0, 3] {
            let mut sim = EngineSimulation::new();
            sim.add_player(0, 0, 350, 380);
            sim.add_player(3, 3, 620, 450);
            sim.add_player(32, 2, 100, 100);
            let index = sim.player_index(32).unwrap();
            assert!(sim.face(index, RIGHT, true));
            sim.fire_bullet(32);
            for _ in 0..2 {
                sim.tick_with_elapsed(&[], 71);
            }
            assert!(sim.teleport(victim, 100, 180, false));
            for delta in [71, 71, 70] {
                sim.tick_with_elapsed(&[], delta);
            }
            let bot = sim.player(32).unwrap();
            assert_eq!(bot.steps, 3);
            assert_ne!(bot.sway, 0);
            let position = bot.pos;
            let wander_ms = bot.bot.wander_ms;
            let mut expected = sim.clone();
            expected.rand_range(0, 12);
            expected.rand_range(0, 3);
            sim.tick_with_elapsed(&[], 1);
            assert_eq!(sim.state.rng_state, expected.state.rng_state);
            let bot = sim.player(32).unwrap();
            assert_eq!(bot.facing_dir, DOWN);
            assert!(!bot.walking);
            assert_eq!((bot.steps, bot.walk_frame, bot.sway), (0, 0, 0));
            assert_eq!((bot.velocity_x, bot.velocity_y), (0, 0));
            assert_eq!(bot.bot.wander_ms, wander_ms);
            assert_eq!(bot.bot.fire_ms, Some(855));
            assert_eq!((bot.firing_since_ms, bot.weapon_frame), (None, 0));
            for _ in 0..10 {
                sim.tick_with_elapsed(&[], 50);
                assert_eq!(sim.player(32).unwrap().pos, position);
            }
            assert_eq!(sim.state.next_bullet_id, 2);
            assert_eq!(sim.player(32).unwrap().firing_since_ms, Some(855));
            sim.tick_with_elapsed(&[], 71);
            let shot = sim.state.bullets.last().unwrap();
            assert_eq!((shot.owner_id, shot.facing_dir), (32, DOWN));
            sim.tick_with_elapsed(&[], 50);
            assert!(!sim.player(victim).unwrap().is_alive);
            assert_eq!(sim.player(32).unwrap().kills_by_victim[victim as usize], 1);
        }
    }

    #[test]
    fn invisibility_immediately_frees_a_guard_to_target_another_arrival() {
        let mut sim = EngineSimulation::new();
        sim.add_player(0, 0, 100, 100);
        sim.add_player(1, 1, 350, 350);
        sim.add_player(36, 2, 600, 100);
        sim.tick_with_elapsed(&[], 20);
        assert_eq!(sim.player(36).unwrap().bot.fire_ms, Some(220));
        sim.give_bonus(0, BonusKind::Invisibility);
        let guard = &sim.player(36).unwrap().bot;
        assert_eq!(guard.aim_zones[LEFT as usize], 0);
        assert_eq!(guard.active_zone, None);
        assert_eq!(guard.fire_ms, None);
        assert!(sim.teleport(1, 260, 94, false));
        sim.tick_with_elapsed(&[], 213);
        assert_eq!(sim.player(36).unwrap().bot.fire_ms, Some(433));
        sim.tick_with_elapsed(&[], 200);
        for _ in 0..8 {
            sim.tick_with_elapsed(&[], 50);
        }
        assert!(sim.player(0).unwrap().is_alive);
        assert!(!sim.player(1).unwrap().is_alive);
        assert_eq!(sim.player(36).unwrap().kills_by_victim, [0, 1, 0, 0]);
    }

    #[test]
    fn invisibility_expiry_arms_reactions_in_reverse_zone_order_for_the_next_poll() {
        let mut sim = EngineSimulation::new();
        sim.add_player(0, 0, 400, 200);
        sim.give_bonus(0, BonusKind::Invisibility);
        sim.tick_with_elapsed(&[], 19_999);
        sim.add_player(125, 1, 100, 200);
        sim.add_player(126, 2, 700, 200);
        sim.set_seed(13);
        sim.tick_with_elapsed(&[], 1);
        assert!(!sim.player(0).unwrap().invisible);
        assert!(sim.state.bullets.is_empty());
        assert_eq!(sim.player(126).unwrap().bot.fire_ms, Some(20_000));
        sim.tick_with_elapsed(&[], 1);
        assert_eq!(sim.state.bullets.len(), 1);
        assert_eq!(sim.state.bullets[0].owner_id, 126);
        assert_eq!(sim.player(125).unwrap().bot.fire_ms, Some(20_500));
        for _ in 0..8 {
            sim.tick_with_elapsed(&[], 50);
        }
        assert!(!sim.player(0).unwrap().is_alive);
        assert_eq!(sim.player(126).unwrap().kills, 1);
        assert_eq!(sim.player(125).unwrap().bot.fire_ms, None);
    }
}
