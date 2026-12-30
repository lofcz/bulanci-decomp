use super::EngineSimulation;
use crate::{Bonus, BonusKind, GameEvent, MapObstacle, Pickup, Position, Weapon, WeaponMode};

impl Weapon {
    pub fn pickup_track(self) -> u32 {
        [0, 0x100b3, 0x1010c, 0, 0x100de, 0x100db][self as usize]
    }

    pub fn pickup_size(self) -> (i32, i32) {
        [(0, 0), (52, 24), (25, 26), (0, 0), (52, 22), (52, 31)][self as usize]
    }
}

impl BonusKind {
    pub fn track(self) -> u32 {
        [0x10125, 0x10126, 0x100dd, 0x100dc][self as usize]
    }

    pub fn dimensions(self) -> (i32, i32) {
        [(19, 18), (20, 38), (22, 15), (15, 34)][self as usize]
    }
}

impl Pickup {
    pub fn bounds(self) -> MapObstacle {
        let (w, h) = self.weapon.pickup_size();
        self.pos.rect(w, h)
    }
}

impl Bonus {
    pub fn bounds(self) -> MapObstacle {
        let (w, h) = self.kind.dimensions();
        self.pos.rect(w, h)
    }
}

impl EngineSimulation {
    pub fn give_weapon(&mut self, id: u8, weapon: Weapon) {
        let Some(i) = self.player_index(id) else {
            return;
        };
        let p = &mut self.state.players[i];
        let k = weapon as usize;
        if weapon == Weapon::Mine {
            p.ammo[k] = (p.ammo[k] + 1).min(weapon.capacity());
        } else {
            p.ammo[k] = weapon.capacity();
        }
        if weapon == Weapon::Shotgun
            && self.state.round.rules.weapon_mode == WeaponMode::BasicWeapons
        {
            p.holds_shotgun = true;
        }
        self.equip(i, weapon);
        self.state
            .events
            .push(GameEvent::Pickup { player: id, weapon });
    }

    fn pickup_slot(&self, weapon: Weapon) -> Option<u8> {
        if weapon.pickup_track() == 0 {
            return None;
        }
        let mut slots = if weapon == Weapon::Shotgun {
            100..101
        } else {
            101..108
        };
        slots.find(|&slot| !self.state.pickups.iter().any(|p| p.slot == slot))
    }

    fn insert_pickup(&mut self, slot: u8, weapon: Weapon, pos: Position) {
        self.state.pickups.push(Pickup {
            weapon,
            slot,
            pos,
            spawned_ms: self.elapsed_ms(),
        });
        self.state.pickups.sort_by_key(|p| p.slot);
    }

    pub fn place_pickup(&mut self, weapon: Weapon, pos: Position) -> bool {
        let Some(slot) = self.pickup_slot(weapon) else {
            return false;
        };
        self.insert_pickup(slot, weapon, pos);
        true
    }

    pub fn spawn_pickup(&mut self, weapon: Weapon) -> bool {
        let Some(slot) = self.pickup_slot(weapon) else {
            return false;
        };
        let (w, h) = weapon.pickup_size();
        let Some(pos) = self.safe_position(w, h) else {
            return false;
        };
        self.insert_pickup(slot, weapon, pos);
        true
    }

    pub fn place_bonus(&mut self, kind: BonusKind, pos: Position) {
        let now = self.elapsed_ms();
        self.state.bonuses.push(Bonus {
            kind,
            pos,
            spawned_ms: now,
        });
    }

    pub fn give_bonus(&mut self, id: u8, kind: BonusKind) {
        let now = self.elapsed_ms();
        let Some(i) = self.player_index(id) else {
            return;
        };
        let p = &mut self.state.players[i];
        match kind {
            BonusKind::Invisibility => p.invisible = true,
            BonusKind::Invulnerability => p.invulnerable = true,
            BonusKind::UnlimitedAmmo => p.unlimited_ammo = true,
            BonusKind::Time => {
                let remaining = &mut self.state.round.remaining_seconds;
                *remaining = if id < 3 {
                    remaining.saturating_add(15)
                } else {
                    remaining.saturating_sub(15).max(1)
                };
            }
        }
        if kind != BonusKind::Time {
            p.bonus_until_ms[kind as usize] = now + 20000;
        }
        self.state
            .events
            .push(GameEvent::Bonus { player: id, kind });
    }

    pub(super) fn update_items(&mut self) {
        let now = self.elapsed_ms();
        for p in &mut self.state.players {
            for (i, until) in p.bonus_until_ms.iter_mut().enumerate() {
                if *until != 0 && *until <= now {
                    *until = 0;
                    let kind = BonusKind::TIMED[i];
                    match kind {
                        BonusKind::Invisibility => p.invisible = false,
                        BonusKind::Invulnerability => p.invulnerable = false,
                        BonusKind::UnlimitedAmmo => p.unlimited_ammo = false,
                        BonusKind::Time => unreachable!(),
                    }
                    self.state
                        .events
                        .push(GameEvent::BonusEnded { player: p.id, kind });
                }
            }
        }
        let count = self.state.bonuses.len();
        self.state
            .bonuses
            .retain(|b| now.saturating_sub(b.spawned_ms) < 10000);
        if count != self.state.bonuses.len() {
            self.state.round.next_bonus_ms = now + 25000;
        }
        if !self.state.game_started {
            return;
        }
        let rules = self.state.round.rules;
        if rules.training && now >= self.state.round.next_bonus_ms && self.state.bonuses.is_empty()
        {
            let kind = [
                BonusKind::Invisibility,
                BonusKind::Invulnerability,
                BonusKind::UnlimitedAmmo,
                BonusKind::Time,
            ][(self.rand_range(0, 255) / 64) as usize];
            let (w, h) = kind.dimensions();
            if let Some(pos) = self.safe_position(w, h) {
                self.place_bonus(kind, pos);
            }
            self.state.round.next_bonus_ms = now + 25000;
        }
        if rules.weapon_mode == WeaponMode::AllWeapons && now >= self.state.round.next_pickup_ms {
            self.state.round.next_pickup_ms += if rules.training { 10000 } else { 5000 };
            if self.rand_range(0, 100) < 80 {
                let mut weapon = match self.rand_range(0, 124) / 25 {
                    0 => Weapon::Shotgun,
                    1 => Weapon::Mine,
                    2 => Weapon::MachineGun,
                    3 => Weapon::RocketLauncher,
                    _ => return,
                };
                if weapon == Weapon::Shotgun && self.state.pickups.iter().any(|p| p.slot == 100) {
                    weapon = Weapon::MachineGun;
                }
                self.spawn_pickup(weapon);
            }
        }
    }

    pub(super) fn collect_items(&mut self, i: usize) {
        if !self.state.players[i].is_alive {
            return;
        }
        let id = self.state.players[i].id;
        for index in (0..self.state.pickups.len()).rev() {
            if self.state.players[i]
                .bounds()
                .overlaps(self.state.pickups[index].bounds())
            {
                let item = self.state.pickups.remove(index);
                self.give_weapon(id, item.weapon);
            }
        }
        for index in (0..self.state.bonuses.len()).rev() {
            if self.state.players[i]
                .bounds()
                .overlaps(self.state.bonuses[index].bounds())
            {
                let item = self.state.bonuses.remove(index);
                self.give_bonus(id, item.kind);
                self.state.round.next_bonus_ms = self.elapsed_ms() + 25000;
            }
        }
    }
}
