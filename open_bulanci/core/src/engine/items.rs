use super::{BonusKeys, EngineSimulation, MAX_LOCAL_PLAYERS};
use crate::{
    Bonus, BonusKind, GameEvent, MapObstacle, Pickup, Position, RoundRules, RoundState, Weapon,
    WeaponMode,
};

impl Weapon {
    pub fn pickup_track(self) -> u32 {
        [0, 0x100b3, 0x1010c, 0, 0x100de, 0x100db][self as usize]
    }

    pub fn pickup_size(self) -> (i32, i32) {
        [(0, 0), (52, 24), (25, 26), (0, 0), (52, 22), (52, 31)][self as usize]
    }
}

impl RoundRules {
    pub(super) fn weapon_interval_ms(self) -> u64 {
        if self.training {
            10_000
        } else {
            5_000
        }
    }
}

impl BonusKind {
    const ALL: [Self; 4] = [
        Self::Invisibility,
        Self::Invulnerability,
        Self::UnlimitedAmmo,
        Self::Time,
    ];

    pub fn track(self) -> u32 {
        [0x10125, 0x10126, 0x100dd, 0x100dc][self as usize]
    }

    pub fn dimensions(self) -> (i32, i32) {
        [(19, 18), (20, 38), (22, 15), (15, 34)][self as usize]
    }
}

impl Bonus {
    pub(super) const DELAY_MS: u64 = 25_000;
    pub(super) const FRAME_COUNTS: [u8; BonusKind::ALL.len()] = [20, 23, 20, 10];
    const EFFECT_MS: u64 = 20_000;
    const TIME_SECONDS: u32 = 15;
    const LIFETIME_MS: u64 = 10_000;
    const FRAME_MS: u64 = 71;

    pub fn bounds(self) -> MapObstacle {
        let (w, h) = self.kind.dimensions();
        self.pos.rect(w, h)
    }

    pub fn frame(self, round: &RoundState, now_ms: u64) -> u8 {
        let index = self.kind as usize;
        let frames = u64::from(Self::FRAME_COUNTS[index]);
        let elapsed = now_ms
            .saturating_sub(self.spawned_ms)
            .min(Self::LIFETIME_MS);
        ((u64::from(round.bonus_frames[index]) + elapsed / Self::FRAME_MS) % frames) as u8
    }

    fn detach(self, round: &mut RoundState, now_ms: u64) {
        round.bonus_frames[self.kind as usize] = self.frame(round, now_ms);
        round.next_bonus_ms = now_ms + Self::DELAY_MS;
    }
}

impl BonusKeys {
    const TIMEOUT_MS: u64 = 400;
    const CAPACITY: usize = 19;

    pub(super) fn valid(&self, now: u64) -> bool {
        if self.digits.is_empty() {
            return self.deadline_ms == 0;
        }
        self.digits.len() <= Self::CAPACITY
            && self.digits.iter().all(|d| (1..=4).contains(d))
            && (now + 1..=now + Self::TIMEOUT_MS).contains(&self.deadline_ms)
    }

    fn take_bonus(&mut self, now: u64) -> Option<(u8, BonusKind)> {
        if self.digits.is_empty() || self.deadline_ms > now {
            return None;
        }
        let bonus = match self.digits.as_slice() {
            [slot, 4, 4, 2] => Some((slot - 1, BonusKind::Invisibility)),
            [slot, 2, 3, 2] => Some((slot - 1, BonusKind::Invulnerability)),
            [slot, 3, 2, 4] => Some((slot - 1, BonusKind::UnlimitedAmmo)),
            _ => None,
        };
        self.digits.clear();
        self.deadline_ms = 0;
        bonus
    }
}

impl Pickup {
    pub fn bounds(self) -> MapObstacle {
        let (w, h) = self.weapon.pickup_size();
        self.pos.rect(w, h)
    }
}

impl EngineSimulation {
    pub const BONUS_KEY_CAPACITY: usize = BonusKeys::CAPACITY;

    pub(crate) fn item_placements(&self) -> impl Iterator<Item = (i64, u64)> + '_ {
        self.state
            .pickups
            .iter()
            .map(|p| (p.depth_order, p.spawned_ms))
            .chain(
                self.state
                    .bonuses
                    .iter()
                    .map(|b| (b.depth_order, b.spawned_ms)),
            )
    }

    pub fn pause_timers_pending(&self) -> bool {
        self.bonus_keys.iter().any(|keys| !keys.digits.is_empty())
            || self
                .state
                .players
                .iter()
                .any(|p| p.bonus_runs_during_pause.contains(&true))
    }

    pub fn press_bonus_key(&mut self, source: u8, key: u8) -> bool {
        if !self.state.game_started
            || self.state.round.finished
            || self.state.round.paused
            || key > 3
            || self.player(source).is_none()
        {
            return false;
        }
        let Some(keys) = self.bonus_keys.get_mut(source as usize) else {
            return false;
        };
        if keys.digits.len() >= BonusKeys::CAPACITY {
            return false;
        }
        keys.digits.push(key + 1);
        keys.deadline_ms = self.clock_ms + BonusKeys::TIMEOUT_MS;
        true
    }

    pub fn give_weapon(&mut self, id: u8, weapon: Weapon) {
        let Some(i) = self.player_index(id) else {
            return;
        };
        if self.apply_pickup(i, weapon) {
            self.collect_items(i);
        }
    }

    fn apply_pickup(&mut self, i: usize, weapon: Weapon) -> bool {
        let p = &mut self.state.players[i];
        let id = p.id;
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
        let bounds_changed = self.equip(i, weapon);
        self.state
            .events
            .push(GameEvent::Pickup { player: id, weapon });
        bounds_changed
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

    fn insert_pickup(&mut self, slot: u8, weapon: Weapon, pos: Position, depth_order: i64) {
        self.state.pickups.push(Pickup {
            depth_order,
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
        let order = self.next_depth_order();
        self.insert_pickup(slot, weapon, pos, order);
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
        let inserted = self.next_depth_order();
        let order = self.moved_depth_order(inserted, 0, pos.y);
        self.insert_pickup(slot, weapon, pos, order);
        true
    }

    pub fn place_bonus(&mut self, kind: BonusKind, pos: Position) {
        let now = self.elapsed_ms();
        let previous = std::mem::replace(&mut self.state.round.bonus_last_y[kind as usize], pos.y);
        let inserted = self.next_depth_order();
        let depth_order = self.moved_depth_order(inserted, previous, pos.y);
        self.state.bonuses.push(Bonus {
            depth_order,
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
        if kind != BonusKind::Time {
            let until = &mut p.bonus_until_ms[kind as usize];
            let active = *until != 0;
            *until = now + Bonus::EFFECT_MS;
            if active {
                return;
            }
            p.bonus_runs_during_pause[kind as usize] = self.state.round.paused;
        }
        match kind {
            BonusKind::Invisibility => self.set_invisibility(i, true),
            BonusKind::Invulnerability => p.invulnerable = true,
            BonusKind::UnlimitedAmmo => p.unlimited_ammo = true,
            BonusKind::Time => {
                let remaining = &mut self.state.round.remaining_seconds;
                *remaining = if usize::from(id) < MAX_LOCAL_PLAYERS {
                    remaining.saturating_add(Bonus::TIME_SECONDS)
                } else {
                    remaining.saturating_sub(Bonus::TIME_SECONDS).max(1)
                };
            }
        }
        self.state
            .events
            .push(GameEvent::Bonus { player: id, kind });
    }

    fn spawn_random_weapon(&mut self) {
        const SPAWN_THRESHOLD: i32 = 80;
        const PICKUP_WEIGHT: i32 = 25;
        const ROLLS: i32 = PICKUP_WEIGHT * (Weapon::ALL.len() as i32 - 1);
        if self.rand_range(0, 100) >= SPAWN_THRESHOLD {
            return;
        }
        let roll = self.rand_range(0, ROLLS - 1) / PICKUP_WEIGHT;
        let mut kind = Weapon::Shotgun as usize + roll as usize;
        if kind >= Weapon::Detonator as usize {
            kind += 1;
        }
        if let Some(&weapon) = Weapon::ALL.get(kind) {
            let duplicate_shotgun = weapon == Weapon::Shotgun && self.pickup_slot(weapon).is_none();
            self.spawn_pickup(if duplicate_shotgun {
                Weapon::MachineGun
            } else {
                weapon
            });
        }
    }

    pub(super) fn resolve_bonus_keys(&mut self, now: u64) {
        for i in 0..self.bonus_keys.len() {
            if let Some((id, kind)) = self.bonus_keys[i].take_bonus(now) {
                self.give_bonus(id, kind);
            }
        }
    }

    pub(super) fn advance_pause_timers(&mut self, elapsed: u32) {
        let elapsed = u64::from(elapsed);
        self.expire_bonuses(elapsed);
        self.resolve_bonus_keys(self.clock_ms + elapsed);
        for keys in &mut self.bonus_keys {
            keys.deadline_ms = keys.deadline_ms.saturating_sub(elapsed);
        }
    }

    pub(super) fn expire_bonuses(&mut self, paused_ms: u64) {
        let now = self.elapsed_ms();
        for i in 0..self.state.players.len() {
            for kind in BonusKind::TIMED {
                let p = &mut self.state.players[i];
                let until = &mut p.bonus_until_ms[kind as usize];
                if *until == 0 {
                    continue;
                }
                if self.state.round.paused {
                    if !p.bonus_runs_during_pause[kind as usize] {
                        continue;
                    }
                    *until = until.saturating_sub(paused_ms);
                }
                if *until <= now {
                    *until = 0;
                    p.bonus_runs_during_pause[kind as usize] = false;
                    let player = p.id;
                    match kind {
                        BonusKind::Invisibility => self.set_invisibility(i, false),
                        BonusKind::Invulnerability => p.invulnerable = false,
                        BonusKind::UnlimitedAmmo => p.unlimited_ammo = false,
                        BonusKind::Time => unreachable!(),
                    }
                    self.state
                        .events
                        .push(GameEvent::BonusEnded { player, kind });
                }
            }
        }
    }

    pub(super) fn update_items(&mut self, before_ms: u64) {
        let now = self.elapsed_ms();
        let round = &mut self.state.round;
        self.state.bonuses.retain(|bonus| {
            if now.saturating_sub(bonus.spawned_ms) < Bonus::LIFETIME_MS {
                return true;
            }
            bonus.detach(round, now);
            false
        });
        if !self.state.game_started && !self.animating_round_end {
            return;
        }
        let rules = self.state.round.rules;
        if rules.weapon_mode == WeaponMode::AllWeapons {
            let mut deadline = self.state.round.next_pickup_ms.max(before_ms);
            while deadline <= now {
                deadline += rules.weapon_interval_ms();
                self.spawn_random_weapon();
            }
            self.state.round.next_pickup_ms = deadline;
        }
        if rules.training && now >= self.state.round.next_bonus_ms && self.state.bonuses.is_empty()
        {
            const ROLLS: usize = u8::MAX as usize + 1;
            const WEIGHT: usize = ROLLS / BonusKind::ALL.len();
            let roll = self.rand_range(0, u8::MAX.into()) as usize;
            let kind = BonusKind::ALL[roll / WEIGHT];
            let (w, h) = kind.dimensions();
            if let Some(pos) = self.safe_position(w, h) {
                self.place_bonus(kind, pos);
            }
            self.state.round.next_bonus_ms = now + Bonus::DELAY_MS;
        }
    }

    pub(super) fn collect_items(&mut self, i: usize) {
        if !self.state.players[i].is_alive {
            return;
        }
        let id = self.state.players[i].id;
        let mut index = self.state.pickups.len();
        while index > 0 {
            index -= 1;
            if self.state.players[i]
                .bounds()
                .overlaps(self.state.pickups[index].bounds())
            {
                let item = self.state.pickups.remove(index);
                if self.apply_pickup(i, item.weapon) {
                    index = self.state.pickups.len();
                }
            }
        }
        for index in (0..self.state.bonuses.len()).rev() {
            if self.state.players[i]
                .bounds()
                .overlaps(self.state.bonuses[index].bounds())
            {
                let item = self.state.bonuses.remove(index);
                item.detach(&mut self.state.round, self.clock_ms);
                self.give_bonus(id, item.kind);
                self.state.events.push(GameEvent::BonusPickup {
                    player: id,
                    kind: item.kind,
                });
            }
        }
    }
}

#[test]
fn bonus_key_deadlines_follow_weapon_input_and_expire_the_old_effect_first() {
    use crate::FrameInputs;

    let kind = BonusKind::UnlimitedAmmo;
    for (elapsed, expired) in [(19_599, false), (19_600, true)] {
        let mut sim = EngineSimulation::new();
        sim.add_player(0, 0, 100, 100);
        sim.add_player(1, 1, 600, 400);
        sim.start_round(RoundRules::default(), 7240);
        sim.give_bonus(0, kind);
        sim.tick_with_elapsed(&[], elapsed);
        for key in [0, 2, 1, 3] {
            assert!(sim.press_bonus_key(0, key));
        }
        let input = Some(FrameInputs {
            shoot: true,
            ..Default::default()
        });
        sim.tick_with_elapsed(&[input], 400);
        let player = sim.player(0).unwrap();
        assert!(player.unlimited_ammo);
        assert_eq!(
            player.ammo[0],
            Weapon::Pistol.capacity() - u8::from(expired)
        );
        assert_eq!(
            player.bonus_until_ms[kind as usize],
            sim.elapsed_ms() + Bonus::EFFECT_MS
        );
        let shot = GameEvent::Fired {
            player: 0,
            weapon: Weapon::Pistol,
        };
        if expired {
            assert_eq!(
                sim.state.events,
                [
                    GameEvent::BonusEnded { player: 0, kind },
                    shot,
                    GameEvent::Bonus { player: 0, kind }
                ]
            );
        } else {
            assert_eq!(sim.state.events, [shot]);
        }
    }
}

#[test]
fn restored_bonus_frames_stay_within_their_animation() {
    let mut sim = EngineSimulation::new();
    for (index, count) in Bonus::FRAME_COUNTS.into_iter().enumerate() {
        sim.state.round.bonus_frames[index] = count - 1;
        assert!(sim.validate().is_ok());
        sim.state.round.bonus_frames[index] = count;
        assert!(sim.validate().is_err());
        sim.state.round.bonus_frames[index] = 0;
    }
}

#[test]
fn collected_and_expired_bonuses_resume_their_own_frames_after_restore() -> anyhow::Result<()> {
    let mut sim = EngineSimulation::new();
    sim.add_player(0, 0, 100, 100);
    sim.place_bonus(BonusKind::Invisibility, Position::new(100, 100));
    sim.tick_with_elapsed(&[], 400);
    sim.collect_items(0);
    assert!(sim.state.bonuses.is_empty());
    assert!(sim.player(0).unwrap().invisible);
    assert_eq!(sim.state.round.next_bonus_ms, 25_400);

    sim.tick_with_elapsed(&[], 25_000);
    let pos = Position::new(300, 100);
    sim.place_bonus(BonusKind::Invulnerability, pos);
    sim.tick_with_elapsed(&[], 9_999);
    assert_eq!(sim.state.bonuses.len(), 1);
    sim.tick_with_elapsed(&[], 1);
    assert!(sim.state.bonuses.is_empty());
    assert_eq!(sim.state.round.next_bonus_ms, 60_400);

    let mut restored: EngineSimulation = postcard::from_bytes(&postcard::to_allocvec(&sim)?)?;
    restored.tick_with_elapsed(&[], 25_000);
    restored.place_bonus(BonusKind::Invisibility, pos);
    restored.place_bonus(BonusKind::Invulnerability, pos);
    restored.place_bonus(BonusKind::Time, pos);
    let frames = |sim: &EngineSimulation| {
        sim.state
            .bonuses
            .iter()
            .map(|b| b.frame(&sim.state.round, sim.elapsed_ms()))
            .collect::<Vec<_>>()
    };
    assert_eq!(frames(&restored), [5, 2, 0]);
    restored.tick_with_elapsed(&[], 70);
    assert_eq!(frames(&restored), [5, 2, 0]);
    restored.tick_with_elapsed(&[], 1);
    assert_eq!(frames(&restored), [6, 3, 1]);
    Ok(())
}
