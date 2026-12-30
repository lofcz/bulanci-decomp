use bulanci_core::engine::{EngineSimulation, TICK_RATE};
use bulanci_core::{BonusKind, GameEvent, RoundRules, Weapon, LEFT, RIGHT};

fn arena() -> EngineSimulation {
    let mut sim = EngineSimulation::new();
    sim.add_player(0, 0, 100, 100);
    sim.add_player(1, 1, 600, 300);
    sim
}

#[test]
fn weapon_cues_follow_animation_markers_not_trigger_presses() {
    for (weapon, expected) in [
        (Weapon::MachineGun, vec![(5, 0), (13, 1), (22, 2), (30, 3)]),
        (Weapon::RocketLauncher, vec![(9, 0)]),
        (Weapon::Mine, vec![(9, 0)]),
        (Weapon::Pistol, vec![]),
        (Weapon::Shotgun, vec![]),
    ] {
        let mut sim = arena();
        sim.give_weapon(0, weapon);
        sim.fire_bullet(0);
        assert!(sim
            .state
            .events
            .contains(&GameEvent::Fired { player: 0, weapon }));
        let mut markers = Vec::new();
        for tick in 1..=60 {
            sim.tick(&[]);
            for event in &sim.state.events {
                if let GameEvent::WeaponMarker {
                    player,
                    weapon: kind,
                    marker,
                } = *event
                {
                    assert_eq!((player, kind), (0, weapon));
                    markers.push((tick, marker));
                }
            }
        }
        assert_eq!(markers, expected, "{weapon:?}");
    }
}

#[test]
fn hit_cues_capture_weapon_at_impact_before_self_kill_resets_inventory() {
    let mut sim = arena();
    sim.give_weapon(0, Weapon::Shotgun);
    sim.hit(0, 0, LEFT);
    assert_eq!(sim.player(0).unwrap().weapon, Weapon::Pistol);
    assert!(sim.state.events.contains(&GameEvent::Death {
        victim: 0,
        attacker: 0,
        flags: LEFT,
        weapon: Some(Weapon::Shotgun)
    }));
    sim.hit(1, 72, RIGHT);
    assert!(sim.state.events.contains(&GameEvent::Death {
        victim: 1,
        attacker: 72,
        flags: RIGHT,
        weapon: None
    }));
}

#[test]
fn repeated_bonus_only_expires_after_the_final_extension() {
    let mut sim = arena();
    for kind in BonusKind::TIMED {
        sim.give_bonus(0, kind);
    }
    let mut expirations = Vec::new();
    for tick in 1..=22 * TICK_RATE {
        sim.tick(&[]);
        if tick == TICK_RATE {
            sim.give_bonus(0, BonusKind::UnlimitedAmmo);
        }
        for event in &sim.state.events {
            if let GameEvent::BonusEnded { player: 0, kind } = *event {
                expirations.push((tick, kind));
            }
        }
    }
    assert_eq!(
        expirations,
        [
            (20 * TICK_RATE, BonusKind::Invisibility),
            (20 * TICK_RATE, BonusKind::Invulnerability),
            (21 * TICK_RATE, BonusKind::UnlimitedAmmo),
        ]
    );
}

#[test]
fn countdown_cues_stop_at_one_and_freeze_with_the_match() {
    let mut sim = arena();
    sim.start_round(
        RoundRules {
            limit: 7,
            ..Default::default()
        },
        4,
    );
    let mut countdown = Vec::new();
    for tick in 0..8 * TICK_RATE {
        sim.set_paused((2 * TICK_RATE..3 * TICK_RATE).contains(&tick));
        sim.tick(&[]);
        for event in &sim.state.events {
            if let GameEvent::Countdown { seconds } = *event {
                countdown.push((sim.state.tick, seconds));
            }
        }
    }
    assert_eq!(
        countdown,
        [(120, 5), (180, 4), (240, 3), (300, 2), (360, 1)]
    );
    assert!(sim.state.round.finished);
    assert!(sim
        .state
        .events
        .contains(&GameEvent::RoundComplete { winner: None }));
}

#[test]
fn training_opponent_and_local_slots_select_the_original_voice_triplets() {
    let mut sim = arena();
    for (slot, index) in [
        (0, 0),
        (1, 1),
        (2, 2),
        (3, 3),
        (36, 3),
        (37, 1),
        (38, 2),
        (39, 3),
        (125, 1),
        (126, 2),
        (127, 3),
    ] {
        sim.add_player(slot, 0, 0, 0);
        assert_eq!(sim.player(slot).unwrap().quip_index(), index);
    }
}
