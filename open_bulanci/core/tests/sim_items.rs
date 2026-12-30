use bulanci_core::engine::EngineSimulation;
use bulanci_core::{
    BonusKind, FrameInputs, GameEvent, Position, RoundRules, ShotKind, Weapon, RIGHT,
};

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
