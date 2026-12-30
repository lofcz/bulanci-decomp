use super::{ActorMessage, EngineSimulation, HitDispatch};
use crate::{GameEvent, Position, ShotKind, Weapon, WeaponMode};

const PISTOL: [(i32, i32); 4] = [(-19, 46), (77, 25), (17, -11), (32, 84)];
const SHOTGUN: [(i32, i32); 4] = [(-19, 47), (77, 33), (18, -11), (29, 84)];
const MACHINE_GUN: [(i32, i32); 4] = [(-19, 44), (77, 33), (19, -13), (28, 88)];
const ROCKET: [(i32, i32); 4] = [(-25, 40), (77, 27), (16, -17), (26, 84)];
const MINE: [(i32, i32); 4] = [(-3, 44), (27, 33), (4, 19), (23, 49)];

impl EngineSimulation {
    fn weapon_count(&self) -> usize {
        match self.state.round.rules.weapon_mode {
            WeaponMode::BasicWeapons => 2,
            WeaponMode::AllWeapons => Weapon::ALL.len(),
        }
    }

    pub(super) fn replace_weapon(&mut self, i: usize, weapon: Weapon) -> bool {
        if self.state.players[i].firing_since_ms.is_some() {
            self.finish_weapon(i);
        }
        let p = &mut self.state.players[i];
        let before = p.bounds();
        self.timers.replace_weapon(p.id);
        p.weapon = weapon;
        p.weapon_frame = 0;
        p.firing_since_ms = None;
        if p.is_bot() {
            p.ammo = Weapon::MAX_AMMO;
        }
        p.bounds() != before
    }

    pub(super) fn equip(&mut self, i: usize, weapon: Weapon) -> bool {
        if self.state.players[i].is_roaming() {
            return false;
        }
        let changed = self.replace_weapon(i, weapon);
        self.state.events.push(GameEvent::WeaponChanged {
            player: self.state.players[i].id,
            weapon,
        });
        changed
    }

    fn select_weapon(&mut self, i: usize, weapon: Weapon) {
        if self.equip(i, weapon) {
            self.collect_items(i);
        }
    }

    pub fn cycle_weapon(&mut self, id: u8) {
        let Some(i) = self.player_index(id) else {
            return;
        };
        let p = &self.state.players[i];
        if !p.is_alive || p.firing_since_ms.is_some() || p.is_roaming() {
            return;
        }
        let count = self.weapon_count();
        for offset in 1..count {
            let k = (p.weapon as usize + offset) % count;
            if k == 0 || p.ammo[k] > 0 {
                self.select_weapon(i, Weapon::ALL[k]);
                break;
            }
        }
    }

    pub(super) fn equip_best_available(&mut self, id: u8) {
        let Some(i) = self.player_index(id) else {
            return;
        };
        let p = &self.state.players[i];
        let next = (1..self.weapon_count())
            .rev()
            .find(|&k| p.ammo[k] > 0)
            .unwrap_or(0);
        if p.weapon != Weapon::ALL[next] {
            self.select_weapon(i, Weapon::ALL[next]);
        }
    }

    fn use_ammo(&mut self, i: usize) {
        let now = self.elapsed_ms();
        let p = &mut self.state.players[i];
        let k = p.weapon as usize;
        if p.unlimited_ammo || p.is_bot() || p.ammo[k] == 0 {
            return;
        }
        p.ammo[k] -= 1;
        if p.weapon == Weapon::Pistol && p.ammo[k] == 0 {
            p.reload_progress = 0;
            p.reload_started_ms = Some(now);
        }
    }

    fn muzzle(&self, i: usize, offsets: &[(i32, i32); 4]) -> Position {
        let actor = &self.state.players[i];
        let (x, y) = offsets[actor.facing_dir as usize];
        actor.bounds().origin().offset(x, y)
    }

    pub fn fire_bullet(&mut self, owner_id: u8) {
        let Some(i) = self.player_index(owner_id) else {
            return;
        };
        let p = &self.state.players[i];
        if !p.is_alive || p.firing_since_ms.is_some() {
            return;
        }
        let weapon = p.weapon;
        let dir = p.facing_dir;
        if !p.is_bot() && p.ammo[weapon as usize] == 0 {
            self.state
                .events
                .push(GameEvent::Empty { player: owner_id });
            return;
        }
        let mut consume = matches!(
            weapon,
            Weapon::Pistol | Weapon::Shotgun | Weapon::MachineGun
        );
        if weapon == Weapon::Detonator {
            let (fired, total) = self.detonate_mines(owner_id);
            if fired == 0 {
                return;
            }
            consume = fired == total;
        }
        self.state.players[i].firing_since_ms = Some(self.elapsed_ms());
        self.state.events.push(GameEvent::Fired {
            player: owner_id,
            weapon,
        });
        if consume {
            self.use_ammo(i);
        }
        match weapon {
            Weapon::Pistol => self.launch(self.muzzle(i, &PISTOL), dir, owner_id, ShotKind::Bullet),
            Weapon::Shotgun => {
                self.launch(self.muzzle(i, &SHOTGUN), dir, owner_id, ShotKind::Buckshot)
            }
            _ => {}
        }
    }

    pub(super) fn finish_weapon(&mut self, i: usize) {
        let p = &mut self.state.players[i];
        p.firing_since_ms = None;
        p.weapon_frame = p.weapon.last_frame();
        if p.weapon != Weapon::Pistol && p.ammo[p.weapon as usize] == 0 {
            self.posted.push((p.id, ActorMessage::WeaponEmpty));
            if std::mem::take(&mut p.holds_shotgun) {
                self.spawn_pickup(Weapon::Shotgun);
            }
        }
        let p = &self.state.players[i];
        if p.is_roaming() {
            self.wander(i);
        } else if p.is_bot() {
            let id = p.id;
            if self.rand_range(0, 99) < 40 {
                self.teleport(id, -1, -1, false);
            }
        }
    }

    pub(super) fn advance_reload(&mut self, i: usize) {
        let Some(start) = self.state.players[i].reload_started_ms else {
            return;
        };
        let now = self.elapsed_ms();
        let step_ms = if self.state.round.rules.training
            || self.state.players.iter().filter(|p| !p.is_bot()).count() == 1
        {
            150
        } else {
            500
        };
        let p = &mut self.state.players[i];
        p.reload_progress = (now.saturating_sub(start) / step_ms).min(16) as u8;
        if p.reload_progress == 16 {
            p.ammo[0] = Weapon::Pistol.capacity();
            p.reload_started_ms = None;
            self.state.events.push(GameEvent::Reloaded { player: p.id });
        }
    }

    pub(super) fn advance_weapon<E>(
        &mut self,
        i: usize,
        hits: &mut HitDispatch<'_, E>,
    ) -> Result<(), E> {
        let now = self.elapsed_ms();
        let p = &mut self.state.players[i];
        let Some(start) = p.firing_since_ms else {
            return Ok(());
        };
        let id = p.id;
        let dir = p.facing_dir;
        let weapon = p.weapon;
        let age = now.saturating_sub(start);
        if p.weapon_frame == weapon.last_frame() {
            if age >= weapon.frame_ms() {
                p.firing_since_ms = Some(start + weapon.frame_ms());
                p.weapon_frame = 0;
            }
            return Ok(());
        }
        let frame = age / weapon.frame_ms();
        if frame >= u64::from(weapon.last_frame()) {
            self.finish_weapon(i);
            return Ok(());
        }
        let frame = frame as u8;
        if p.weapon_frame == frame {
            return Ok(());
        }
        p.weapon_frame = frame;
        let marker = match (weapon, frame) {
            (Weapon::MachineGun, 1 | 3 | 5 | 7) => {
                self.launch_burst(self.muzzle(i, &MACHINE_GUN), dir, id, hits)?;
                frame / 2
            }
            (Weapon::RocketLauncher, 2) => {
                self.use_ammo(i);
                self.launch(self.muzzle(i, &ROCKET), dir, id, ShotKind::Rocket);
                0
            }
            (Weapon::Mine, 2) => {
                self.plant_mine(self.muzzle(i, &MINE), id);
                self.use_ammo(i);
                if id >= 4 {
                    self.teleport(id, -1, -1, false);
                }
                0
            }
            _ => return Ok(()),
        };
        self.state.events.push(GameEvent::WeaponMarker {
            player: id,
            weapon,
            marker,
        });
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::RIGHT;

    #[test]
    fn replacing_an_empty_burst_posts_weapon_selection_unless_the_pickup_refills_it() {
        for (pickup, rounds, selected) in [
            (Weapon::Mine, 1, Weapon::RocketLauncher),
            (Weapon::Mine, 2, Weapon::Mine),
            (Weapon::MachineGun, 1, Weapon::MachineGun),
        ] {
            let mut sim = EngineSimulation::new();
            sim.add_player(0, 0, 100, 100);
            sim.give_weapon(0, Weapon::RocketLauncher);
            sim.give_weapon(0, Weapon::MachineGun);
            sim.player_mut(0).unwrap().ammo[Weapon::MachineGun as usize] = rounds;
            sim.fire_bullet(0);
            assert!(sim.place_pickup(pickup, Position::new(100, 100)));
            sim.collect_items(0);
            assert_eq!(sim.player(0).unwrap().weapon, pickup);
            assert!(sim.player(0).unwrap().firing_since_ms.is_none());
            sim.tick_with_elapsed(&[], 71);
            assert_eq!(sim.player(0).unwrap().weapon, selected);
            assert!(sim.state.bullets.is_empty());
        }
    }

    #[test]
    fn only_a_running_weapon_triggers_the_bots_end_action_when_replaced() {
        for firing in [true, false] {
            let mut sim = EngineSimulation::new();
            sim.add_player(125, 0, 100, 100);
            if firing {
                sim.fire_bullet(125);
            }
            sim.set_seed(1);
            assert!(sim.place_pickup(Weapon::Mine, Position::new(100, 100)));
            sim.collect_items(0);
            assert_eq!(sim.player(125).unwrap().weapon, Weapon::Mine);
            assert_eq!(sim.state.teleports.len(), usize::from(firing));
            if firing {
                assert_eq!(sim.state.teleports[0].player_id, 125);
            } else {
                assert_eq!(sim.state.rng_state, 1);
            }
        }
    }

    #[test]
    fn a_point_blank_burst_releases_the_shared_shotgun_before_rolling_drift() {
        let mut sim = EngineSimulation::new();
        sim.state.round.rules.weapon_mode = WeaponMode::BasicWeapons;
        sim.add_player(0, 0, 175, 100);
        sim.add_player(1, 1, 700, 400);
        sim.add_player(32, 2, 100, 100);
        sim.give_weapon(0, Weapon::Shotgun);
        sim.set_seed(7240);
        let mut expected = sim.clone();
        assert!(expected.hit(0, 32, RIGHT));
        expected.rand_range(-4, 4);
        sim.fire_bullet(32);
        sim.tick_with_elapsed(&[], 71);
        assert!(!sim.player(0).unwrap().is_alive);
        assert_eq!(sim.player(32).unwrap().kills, 1);
        assert!(sim.state.bullets.is_empty());
        assert_eq!(sim.state.pickups.len(), 1);
        assert_eq!(sim.state.pickups[0].weapon, Weapon::Shotgun);
        assert_eq!(sim.state.pickups[0].pos, expected.state.pickups[0].pos);
        assert_eq!(sim.state.rng_state, expected.state.rng_state);
    }

    #[test]
    fn a_burst_hitting_script_cover_runs_the_callback_before_rolling_drift() {
        let mut sim = EngineSimulation::new();
        sim.add_player(0, 0, 100, 100);
        sim.give_weapon(0, Weapon::MachineGun);
        sim.set_script_obstacle(1, 20, Some(Position::new(150, 100).rect(1, 10)), false);
        sim.set_seed(7240);
        let mut expected = sim.clone();
        let script_roll = expected.rand_range(0, 32767);
        expected.rand_range(-4, 4);
        let mut rolls = Vec::new();
        sim.fire_bullet(0);
        sim.tick_with_hits(&[], 71, |sim, event| {
            if matches!(event, GameEvent::Hit { victim: 20, .. }) {
                rolls.push(sim.rand_range(0, 32767));
                sim.set_script_obstacle(1, 20, None, false);
            }
            Ok::<_, ()>(false)
        })
        .unwrap();
        assert_eq!(rolls, [script_roll]);
        assert_eq!(sim.state.rng_state, expected.state.rng_state);
        assert!(sim.state.bullets.is_empty());
        sim.tick_with_elapsed(&[], 71);
        sim.tick_with_elapsed(&[], 71);
        assert_eq!(sim.state.bullets.len(), 1);
        assert_eq!(sim.state.bullets[0].velocity_y, expected.rand_range(-4, 4));
        assert_eq!(sim.state.rng_state, expected.state.rng_state);
    }
}
