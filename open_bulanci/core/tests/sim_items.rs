use bulanci_core::engine::EngineSimulation;
use bulanci_core::{
    BonusKind, FrameInputs, GameEvent, Position, RoundRules, ShotKind, Weapon, NO_OWNER, RIGHT, UP,
};

fn two_players() -> EngineSimulation {
    let mut sim = EngineSimulation::new();
    sim.add_player(0, 0, 150, 100);
    sim.add_player(1, 1, 650, 400);
    sim.start_round(RoundRules::default(), 7240);
    sim
}

#[test]
fn bonus_codes_use_the_target_digit_and_a_separate_input_window_per_keyboard() {
    let mut sim = two_players();
    for (a, b) in [(1, 0), (3, 1), (3, 2), (1, 1)] {
        assert!(sim.press_bonus_key(0, a));
        assert!(sim.press_bonus_key(1, b));
        sim.tick_with_elapsed(&[], 399);
        assert!(!sim.player(0).unwrap().invulnerable);
        assert!(!sim.player(1).unwrap().invisible);
    }
    let bytes = serde_json::to_vec(&sim).unwrap();
    let mut replay: EngineSimulation = serde_json::from_slice(&bytes).unwrap();
    replay.validate().unwrap();
    sim.tick_with_elapsed(&[], 1);
    replay.tick_with_elapsed(&[], 1);
    assert_eq!(sim, replay);
    assert!(sim.player(0).unwrap().invulnerable);
    assert!(sim.player(1).unwrap().invisible);
    assert!(!sim.player(0).unwrap().invisible);
    assert!(!sim.player(1).unwrap().invulnerable);
}

#[test]
fn pause_resolves_pending_key_windows_without_aging_existing_effects() {
    let mut sim = two_players();
    sim.give_bonus(0, BonusKind::UnlimitedAmmo);
    sim.tick_with_elapsed(&[], 19_800);
    for key in [1, 3, 3, 1] {
        assert!(sim.press_bonus_key(0, key));
    }
    for key in [0, 1, 2] {
        assert!(sim.press_bonus_key(1, key));
    }
    sim.set_paused_slots(0b11);
    let frozen = (sim.state.tick, sim.elapsed_ms(), sim.state.round.clone());
    sim.tick_with_elapsed(&[], 399);
    assert!(sim.pause_timers_pending());
    assert!(!sim.player(1).unwrap().invisible);
    let mut restored: EngineSimulation =
        postcard::from_bytes(&postcard::to_allocvec(&sim).unwrap()).unwrap();
    restored.validate().unwrap();
    sim.tick_with_elapsed(&[], 1);
    restored.tick_with_elapsed(&[], 1);
    assert_eq!(sim, restored);
    assert!(sim.pause_timers_pending());
    assert!(sim.player(1).unwrap().invisible);
    assert!(sim.player(0).unwrap().unlimited_ammo);
    assert_eq!(
        (sim.state.tick, sim.elapsed_ms(), sim.state.round.clone()),
        frozen
    );
    sim.set_paused_slots(0);
    assert!(!sim.pause_timers_pending());
    assert!(sim.press_bonus_key(1, 1));
    sim.tick_with_elapsed(&[], 199);
    assert!(sim.player(0).unwrap().unlimited_ammo);
    sim.tick_with_elapsed(&[], 1);
    assert!(!sim.player(0).unwrap().unlimited_ammo);
    sim.tick_with_elapsed(&[], 200);
    assert!(!sim.player(0).unwrap().invulnerable);
    assert!(sim.player(1).unwrap().invisible);
}

#[test]
fn a_due_shot_precedes_invulnerability_expiry_and_the_round_countdown() {
    let mut sim = EngineSimulation::new();
    sim.add_player(0, 0, 150, 100);
    sim.add_player(1, 1, 650, 400);
    sim.start_round(
        RoundRules {
            limit: 25,
            ..Default::default()
        },
        7240,
    );
    let kind = BonusKind::Invulnerability;
    sim.give_bonus(0, kind);
    sim.tick_with_elapsed(&[], 19_950);
    sim.spawn_shot(100, 100, RIGHT, 1, 1);
    sim.tick_with_elapsed(&[], 49);
    assert_eq!(sim.state.bullets.len(), 1);
    sim.set_paused(true);
    sim.tick_with_elapsed(&[], 5_000);
    assert_eq!(sim.elapsed_ms(), 19_999);
    assert!(sim.player(0).unwrap().invulnerable);
    sim.set_paused(false);
    sim.tick_with_elapsed(&[], 1);
    assert_eq!(
        sim.state.events,
        [
            GameEvent::Hit {
                victim: 0,
                attacker: 1,
                flags: RIGHT,
            },
            GameEvent::BonusEnded { player: 0, kind },
            GameEvent::Countdown { seconds: 5 },
        ]
    );
    assert!(sim.player(0).unwrap().is_alive);
    sim.spawn_shot(150, 100, RIGHT, 1, 1);
    assert!(!sim.player(0).unwrap().is_alive);
    assert_eq!(sim.player(1).unwrap().kills, 1);
}

#[test]
fn reentering_a_code_refreshes_the_bonus_without_announcing_it_twice() {
    let mut sim = two_players();
    for first in [true, false] {
        for key in [0, 2, 1, 3] {
            assert!(sim.press_bonus_key(0, key));
        }
        for _ in 0..24 {
            sim.tick(&[]);
        }
        let bonus = GameEvent::Bonus {
            player: 0,
            kind: BonusKind::UnlimitedAmmo,
        };
        assert_eq!(sim.state.events.contains(&bonus), first);
        assert!(sim.player(0).unwrap().unlimited_ammo);
    }
    sim.tick_with_elapsed(&[], 19999);
    assert!(sim.player(0).unwrap().unlimited_ammo);
    sim.tick_with_elapsed(&[], 1);
    assert!(!sim.player(0).unwrap().unlimited_ammo);
}

#[test]
fn malformed_overlong_and_interrupted_codes_do_not_grant_bonuses() {
    let mut sim = two_players();
    assert!(!sim.press_bonus_key(2, 0));
    assert!(!sim.press_bonus_key(0, 4));
    for _ in 0..19 {
        assert!(sim.press_bonus_key(0, 3));
    }
    assert!(!sim.press_bonus_key(0, 1));
    sim.tick_with_elapsed(&[], 400);
    for key in [0, 3, 3, 1, 0] {
        assert!(sim.press_bonus_key(0, key));
    }
    sim.tick_with_elapsed(&[], 400);
    assert!(!sim.player(0).unwrap().invisible);
    for key in [1, 3, 3] {
        assert!(sim.press_bonus_key(0, key));
    }
    sim.remove_player(0);
    sim.add_player(0, 0, 150, 100);
    assert!(sim.press_bonus_key(0, 1));
    sim.tick_with_elapsed(&[], 400);
    assert!(!sim.player(1).unwrap().invisible);
    sim.set_paused(true);
    assert!(!sim.press_bonus_key(0, 1));
    sim.end_round();
    assert!(!sim.press_bonus_key(0, 1));
}

#[test]
fn saturated_pickup_slots_do_not_advance_the_level_random_sequence() {
    let mut sim = EngineSimulation::new();
    sim.set_seed(7240);
    for column in 0..7 {
        assert!(sim.place_pickup(Weapon::Mine, Position::new(100 * column, 50)));
    }
    let before = sim.clone();
    assert!(!sim.spawn_pickup(Weapon::RocketLauncher));
    assert_eq!(sim, before);
    assert!(sim.spawn_pickup(Weapon::Shotgun));
    assert_eq!(sim.state.pickups[0].slot, 100);
    let before = sim.clone();
    assert!(!sim.spawn_pickup(Weapon::Shotgun));
    assert_eq!(sim, before);
    sim.state.pickups.remove(4);
    assert!(sim.spawn_pickup(Weapon::MachineGun));
    assert_eq!(sim.state.pickups[4].slot, 104);
}

#[test]
fn respawn_collects_pickups_before_turning_to_the_rolled_direction() {
    let mut sim = EngineSimulation::new();
    sim.add_player(0, 0, 100, 100);
    assert!(sim.hit(0, NO_OWNER, RIGHT));
    assert!(sim.place_pickup(Weapon::Mine, Position::new(370, 250)));
    sim.set_seed(6592);
    assert!(sim.respawn(0));
    let actor = sim.player(0).unwrap();
    assert_eq!(actor.pos, Position::new(337, 251));
    assert_eq!(actor.facing_dir, UP);
    assert_eq!(actor.weapon, Weapon::Mine);
    assert_eq!(actor.ammo[Weapon::Mine as usize], 1);
    assert!(sim.state.pickups.is_empty());
}

#[test]
fn pickup_checks_follow_actor_bounds_changes_and_descending_slot_order() {
    let mut sim = EngineSimulation::new();
    sim.add_player(0, 0, 100, 100);
    let pos = Position::new(100, 100);
    assert!(sim.place_pickup(Weapon::Shotgun, pos));
    assert!(sim.place_pickup(Weapon::MachineGun, pos));
    assert!(sim.place_pickup(Weapon::Mine, pos));
    sim.place_bonus(BonusKind::Invisibility, pos);
    for _ in 0..120 {
        sim.tick(&[]);
    }
    assert_eq!(sim.state.pickups.len(), 3);
    assert!(!sim.player(0).unwrap().invisible);
    let right = [Some(FrameInputs {
        right: true,
        ..Default::default()
    })];
    for _ in 0..4 {
        sim.tick(&right);
    }
    let collected = sim
        .state
        .events
        .iter()
        .filter_map(|e| match *e {
            GameEvent::Pickup { weapon, .. } => Some(weapon),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(
        collected,
        [Weapon::Mine, Weapon::MachineGun, Weapon::Shotgun]
    );
    let actor = sim.player(0).unwrap();
    assert!(actor.invisible);
    assert_eq!(actor.facing_dir, RIGHT);
    assert_eq!(actor.weapon, Weapon::Shotgun);
    assert_eq!(actor.ammo, [5, 4, 1, 0, 4, 0]);
}

#[test]
fn cycling_to_a_longer_weapon_collects_the_pickup_at_its_tip() {
    let mut sim = two_players();
    sim.give_weapon(0, Weapon::Shotgun);
    sim.cycle_weapon(0);
    assert_eq!(sim.player(0).unwrap().bounds().x2, 187);
    assert!(sim.place_pickup(Weapon::MachineGun, Position::new(190, 100)));
    sim.tick(&[Some(FrameInputs {
        next_weapon: true,
        ..Default::default()
    })]);
    let actor = sim.player(0).unwrap();
    assert_eq!(actor.pos, Position::new(150, 100));
    assert_eq!(actor.weapon, Weapon::MachineGun);
    assert!(sim.state.pickups.is_empty());
    sim.tick(&[Some(FrameInputs {
        shoot: true,
        ..Default::default()
    })]);
    assert_eq!(sim.player(0).unwrap().ammo[Weapon::MachineGun as usize], 3);
    assert_eq!(sim.player(0).unwrap().ammo[Weapon::Shotgun as usize], 4);
}

#[test]
fn a_pickup_that_extends_the_barrel_rechecks_higher_slots_before_firing() {
    let mut sim = two_players();
    assert!(sim.place_pickup(Weapon::Shotgun, Position::new(187, 100)));
    assert!(sim.place_pickup(Weapon::MachineGun, Position::new(198, 100)));
    for frame in 0..4 {
        sim.tick(&[Some(FrameInputs {
            right: true,
            shoot: frame == 3,
            ..Default::default()
        })]);
    }
    let actor = sim.player(0).unwrap();
    assert_eq!(actor.pos, Position::new(157, 100));
    assert_eq!(actor.weapon, Weapon::MachineGun);
    assert!(sim.state.pickups.is_empty());
    assert_eq!(actor.ammo[Weapon::MachineGun as usize], 3);
    assert_eq!(actor.ammo[Weapon::Shotgun as usize], 4);
    assert!(sim.state.bullets.is_empty());
}

#[test]
fn movement_acquires_a_new_weapon_before_the_same_poll_fire_command() {
    let mut sim = EngineSimulation::new();
    sim.add_player(0, 0, 100, 100);
    let pos = Position::new(sim.player(0).unwrap().bounds().x2, 100);
    assert!(sim.place_pickup(Weapon::Shotgun, pos));
    for frame in 0..4 {
        sim.tick(&[Some(FrameInputs {
            right: true,
            shoot: frame == 3,
            ..Default::default()
        })]);
    }
    assert_eq!(sim.state.bullets.len(), 5);
    assert!(sim
        .state
        .bullets
        .iter()
        .all(|b| b.kind == ShotKind::Buckshot));
    assert_eq!(sim.player(0).unwrap().ammo, [5, 3, 0, 0, 0, 0]);
}

#[test]
fn training_intro_counts_toward_the_first_bonus_only() {
    let mut sim = EngineSimulation::new();
    sim.add_player(0, 0, 100, 400);
    sim.start_round(RoundRules::training(), 7240);
    sim.advance_level_intro(2380);
    sim.advance_level_intro(5000);
    assert_eq!(sim.elapsed_ms(), 0);
    assert_eq!(sim.state.tick, 0);
    assert_eq!(sim.state.round.remaining_seconds, 150);
    assert_eq!(sim.state.round.next_pickup_ms, 10000);
    assert_eq!(sim.state.round.next_bonus_ms, 17620);
    for bot in 125..=127 {
        sim.remove_player(bot);
    }
    for _ in 0..880 {
        sim.tick_with_elapsed(&[], 20);
    }
    assert!(sim.state.bonuses.is_empty());
    sim.tick_with_elapsed(&[], 20);
    assert_eq!(sim.state.bonuses[0].spawned_ms, 17620);
    for _ in 0..500 {
        sim.tick_with_elapsed(&[], 20);
    }
    assert!(sim.state.bonuses.is_empty());
    assert_eq!(sim.state.round.next_bonus_ms, 52620);
    let mut multiplayer = two_players();
    let before = multiplayer.clone();
    multiplayer.advance_level_intro(5000);
    assert_eq!(multiplayer, before);
}

#[test]
fn delayed_training_poll_drains_weapon_rolls_before_starting_the_bonus_lifetime() {
    let mut delayed = EngineSimulation::new();
    delayed.add_player(0, 0, 100, 400);
    delayed.start_round(RoundRules::training(), 7240);
    for bot in 125..=127 {
        delayed.remove_player(bot);
    }
    delayed.set_seed(6592);
    let mut regular = delayed.clone();
    for delta in [10_000, 10_000, 10_005] {
        regular.tick_with_elapsed(&[], delta);
    }
    delayed.tick_with_elapsed(&[], 30_005);
    assert_eq!(delayed.state.round.next_pickup_ms, 40_000);
    assert_eq!(delayed.state.rng_state, regular.state.rng_state);
    assert_eq!(delayed.state.bonuses, regular.state.bonuses);
    assert_eq!(delayed.state.bonuses.len(), 1);
    assert!(!delayed.state.pickups.is_empty());
    for item in &mut regular.state.pickups {
        item.spawned_ms = delayed.elapsed_ms();
    }
    assert_eq!(delayed.state.pickups, regular.state.pickups);
    delayed.tick_with_elapsed(&[], 9_999);
    assert_eq!(delayed.state.bonuses.len(), 1);
    delayed.tick_with_elapsed(&[], 1);
    assert!(delayed.state.bonuses.is_empty());
    assert_eq!(delayed.state.round.next_bonus_ms, 65_005);
}

#[test]
fn training_resolves_the_minute_weapon_roll_before_the_bonus_roll() {
    let mut sim = EngineSimulation::new();
    sim.add_player(0, 0, 100, 400);
    sim.start_round(RoundRules::training(), 7240);
    for bot in 125..=127 {
        sim.remove_player(bot);
    }
    for _ in 0..3599 {
        sim.tick(&[]);
    }
    assert_eq!(sim.state.round.next_pickup_ms, 60000);
    assert_eq!(sim.state.round.next_bonus_ms, 60000);
    assert!(sim.state.bonuses.is_empty());
    sim.state.pickups.clear();
    let mut rejected = sim.clone();
    sim.set_seed(6592);
    sim.tick(&[]);
    assert_eq!(sim.state.pickups.len(), 1);
    assert_eq!(sim.state.bonuses.len(), 1);
    assert_eq!(sim.state.pickups[0].weapon, Weapon::MachineGun);
    assert_eq!(sim.state.pickups[0].pos, Position::new(701, 205));
    assert_eq!(sim.state.bonuses[0].kind, BonusKind::Invulnerability);
    assert_eq!(sim.state.bonuses[0].pos, Position::new(306, 147));
    rejected.set_seed(2);
    rejected.tick(&[]);
    assert!(rejected.state.pickups.is_empty());
    assert_eq!(rejected.state.bonuses.len(), 1);
    assert_eq!(rejected.state.bonuses[0].kind, BonusKind::UnlimitedAmmo);
}

#[test]
fn periodic_weapon_spawn_uses_the_previous_deadline_after_a_late_poll() {
    let mut sim = EngineSimulation::new();
    sim.add_player(0, 0, 150, 100);
    sim.add_player(1, 1, 650, 400);
    sim.start_round(RoundRules::default(), 7240);
    for _ in 0..313 {
        sim.tick_with_elapsed(&[], 16);
    }
    assert_eq!(sim.elapsed_ms(), 5008);
    assert_eq!(sim.state.round.next_pickup_ms, 10000);
    for _ in 313..625 {
        sim.tick_with_elapsed(&[], 16);
    }
    assert_eq!(sim.elapsed_ms(), 10000);
    assert_eq!(sim.state.round.next_pickup_ms, 15000);
}
