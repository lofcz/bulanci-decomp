use bulanci_core::engine::EngineSimulation;
use bulanci_core::{
    BonusKind, FrameInputs, GameEvent, MapObstacle, Position, RoundMode, RoundRules, ShotKind,
    ShotSprite, Weapon, WeaponMode, DOWN, LEFT, NO_OWNER, RIGHT, UP,
};

fn arena() -> EngineSimulation {
    let mut s = EngineSimulation::new();
    s.add_player(0, 0, 100, 100);
    s
}
fn steps(s: &mut EngineSimulation, n: usize) {
    for _ in 0..n {
        s.tick(&[]);
    }
}

#[test]
fn newly_equipped_and_repeated_weapon_cycles_start_on_different_frames() {
    let mut sim = arena();
    sim.give_weapon(0, Weapon::MachineGun);
    sim.fire_bullet(0);
    steps(&mut sim, 34);
    assert!(sim.player(0).unwrap().firing_since_ms.is_some());
    sim.tick(&[]);
    let p = sim.player(0).unwrap();
    assert!(p.firing_since_ms.is_none());
    assert_eq!(p.weapon_frame, 8);
    sim.fire_bullet(0);
    steps(&mut sim, 8);
    assert_eq!(sim.state.next_bullet_id, 4);
    sim.tick(&[]);
    assert_eq!(sim.state.next_bullet_id, 5);
}

#[test]
fn all_local_walk_steps_finish_before_the_keyboard_fires_at_a_crossing_target() {
    for count in 2..=4 {
        for (shooter, target) in [(0, count - 1), (count - 1, 0)] {
            let mut sim = EngineSimulation::new();
            for id in 0..count {
                let (x, y) = if id == shooter {
                    (100, 100)
                } else if id == target {
                    (185, 100)
                } else {
                    (400, 100 * i32::from(id))
                };
                sim.add_player(id, id, x, y);
            }
            let mut inputs = [None; 4];
            inputs[target as usize] = Some(FrameInputs {
                left: true,
                ..Default::default()
            });
            sim.tick(&inputs);
            inputs[target as usize] = None;
            inputs[shooter as usize] = Some(FrameInputs {
                shoot: true,
                ..Default::default()
            });
            sim.tick_with_elapsed(&inputs, 48);
            let victim = sim.player(target).unwrap();
            assert_eq!(victim.pos, Position::new(179, 100));
            assert!(!victim.is_alive);
            assert!(sim.state.bullets.is_empty());
            assert_eq!(sim.player(shooter).unwrap().kills, 1);
        }
    }
}

#[test]
fn simultaneous_point_blank_fire_still_resolves_in_ascending_slot_order() {
    let shot = Some(FrameInputs {
        shoot: true,
        ..Default::default()
    });
    for left in [0, 1] {
        let mut sim = EngineSimulation::new();
        sim.add_player(left, 0, 100, 100);
        sim.add_player(1 - left, 1, 175, 100);
        sim.player_mut(1 - left).unwrap().facing_dir = LEFT;
        sim.tick(&[shot, shot]);
        assert!(sim.player(0).unwrap().is_alive);
        assert_eq!(sim.player(0).unwrap().kills, 1);
        assert!(!sim.player(1).unwrap().is_alive);
        assert_eq!(sim.player(1).unwrap().ammo[0], 5);
    }
}

#[test]
fn held_fire_and_cycle_are_edges_and_cannot_interrupt_a_shot() {
    let mut s = arena();
    s.give_weapon(0, Weapon::MachineGun);
    let held = [Some(FrameInputs {
        shoot: true,
        next_weapon: true,
        ..Default::default()
    })];
    for _ in 0..100 {
        s.tick(&held);
    }
    let p = s.player(0).unwrap();
    assert_eq!(p.weapon, Weapon::MachineGun);
    assert_eq!(p.ammo[4], 3);
    assert_eq!(s.state.next_bullet_id, 4);
    s.tick(&[]);
    s.tick(&[Some(FrameInputs {
        next_weapon: true,
        ..Default::default()
    })]);
    assert_eq!(s.player(0).unwrap().weapon, Weapon::Pistol);
}

#[test]
fn keyboard_can_fire_on_the_exact_frame_the_pistol_becomes_idle() {
    let mut sim = arena();
    sim.fire_bullet(0);
    let pistol = Weapon::Pistol;
    let deadline = pistol.frame_ms() * u64::from(pistol.last_frame());
    sim.tick_with_elapsed(&[], deadline as u32 - 2);
    let input = [Some(FrameInputs {
        shoot: true,
        ..Default::default()
    })];
    let mut early = sim.clone();
    early.tick_with_elapsed(&input, 1);
    assert_eq!(early.player(0).unwrap().ammo[0], 4);
    assert_eq!(early.state.next_bullet_id, 1);
    sim.tick_with_elapsed(&input, 2);
    assert_eq!(sim.player(0).unwrap().ammo[0], 3);
    assert_eq!(sim.state.next_bullet_id, 2);
}

#[test]
fn reload_finishes_before_keyboard_input_even_after_cycling_weapons() {
    let mut original = arena();
    original.add_player(1, 1, 500, 300);
    for shot in 0..5 {
        if shot != 0 {
            steps(&mut original, 15);
        }
        original.fire_bullet(0);
    }
    let deadline = original.elapsed_ms() + 8_000;
    steps(&mut original, 15);
    let mut cycled = original.clone();
    cycled.give_weapon(0, Weapon::Shotgun);
    cycled.cycle_weapon(0);
    for sim in [&mut original, &mut cycled] {
        assert_eq!(sim.player(0).unwrap().weapon, Weapon::Pistol);
        while sim.elapsed_ms() + u64::from(sim.next_tick_ms()) < deadline {
            sim.tick(&[]);
        }
        assert_eq!(sim.player(0).unwrap().reload_progress, 15);
        sim.tick(&[Some(FrameInputs {
            shoot: true,
            ..Default::default()
        })]);
        assert_eq!(sim.elapsed_ms(), deadline);
        assert_eq!(
            sim.state.events,
            [
                GameEvent::Reloaded { player: 0 },
                GameEvent::Fired {
                    player: 0,
                    weapon: Weapon::Pistol,
                },
            ]
        );
        assert_eq!(sim.player(0).unwrap().ammo[0], 4);
        assert_eq!(sim.state.bullets.len(), 1);
    }
}

#[test]
fn pistol_reload_has_sixteen_steps_and_respects_player_count() {
    for (count, ticks_per_step) in [(1, 9), (2, 30)] {
        let mut s = arena();
        if count == 2 {
            s.add_player(1, 1, 700, 400);
        }
        for i in 0..5 {
            s.fire_bullet(0);
            if i < 4 {
                steps(&mut s, 15);
            }
        }
        assert_eq!(s.player(0).unwrap().ammo[0], 0);
        steps(&mut s, ticks_per_step * 16 - 1);
        assert_eq!(s.player(0).unwrap().reload_progress, 15);
        assert_eq!(s.player(0).unwrap().ammo[0], 0);
        s.fire_bullet(0);
        assert!(s.state.events.contains(&GameEvent::Empty { player: 0 }));
        s.tick(&[]);
        assert_eq!(s.player(0).unwrap().ammo[0], 5);
        assert!(s.state.events.contains(&GameEvent::Reloaded { player: 0 }));
    }
}

#[test]
fn burst_fires_four_independent_rounds_on_markers() {
    let mut s = arena();
    s.set_seed(123);
    s.give_weapon(0, Weapon::MachineGun);
    s.fire_bullet(0);
    for (tick, count) in [
        (4, 0),
        (5, 1),
        (12, 1),
        (13, 2),
        (21, 2),
        (22, 3),
        (29, 3),
        (30, 4),
    ] {
        while s.state.tick < tick {
            s.tick(&[]);
        }
        assert_eq!(s.state.next_bullet_id, count);
    }
    assert!(s
        .state
        .bullets
        .iter()
        .all(|b| b.kind == ShotKind::Burst && b.velocity_y.abs() <= 4));
    assert_ne!(s.state.bullets[0].velocity_y, s.state.bullets[1].velocity_y);
    assert_eq!(s.player(0).unwrap().ammo[4], 3);
}

#[test]
fn each_buckshot_volley_keeps_one_draw_order_as_the_pellets_spread() {
    let mut sim = EngineSimulation::new();
    for direction in [LEFT, RIGHT, UP, DOWN] {
        sim.spawn_shot(400, 250, direction, NO_OWNER, 2);
    }
    for step in 0..=4 {
        assert_eq!(sim.state.bullets.len(), 20);
        let mut orders = Vec::new();
        for volley in sim.state.bullets.chunks_exact(5) {
            let first = volley[0];
            assert!(volley.iter().all(|b| b.depth_order == first.depth_order));
            assert!(!orders.contains(&first.depth_order));
            orders.push(first.depth_order);
            if step > 0 {
                assert_eq!(first.depth_order > 0, first.facing_dir == UP);
            }
        }
        sim.tick_with_elapsed(&[], 50);
    }
}

#[test]
fn delayed_flight_resolves_the_third_step_before_scoring_the_round() {
    for (owner, mode) in [(0, RoundMode::ScoreLimit), (1, RoundMode::TimeLimit)] {
        let mut sim = arena();
        sim.add_player(1, 0, 285, 100);
        sim.start_round(
            RoundRules {
                mode,
                limit: 1,
                ..Default::default()
            },
            7240,
        );
        sim.spawn_shot(150, 100, RIGHT, owner, 1);
        let mut delayed = sim.clone();
        sim.tick_with_elapsed(&[], 149);
        assert!(sim.player(1).unwrap().is_alive);
        assert_eq!(sim.state.bullets[0].step, 2);
        assert_eq!(sim.state.bullets[0].next_step_ms, 150);
        sim.tick_with_elapsed(&[], 1);
        delayed.tick_with_elapsed(&[], 150);
        assert_eq!(delayed.state.events, sim.state.events);
        assert_eq!(delayed.state.players, sim.state.players);
        assert!(delayed.state.bullets.is_empty());
        assert_eq!(delayed.state.deaths[0].started_ms, 150);
        assert_eq!(delayed.player(1).unwrap().deaths, 1);
        assert_eq!(delayed.player(owner).unwrap().kills, 1);
        if owner == 0 {
            assert_eq!(delayed.state.round.winner, Some(0));
        } else {
            assert_eq!(delayed.player(1).unwrap().score, 0);
            assert!(!delayed.state.round.finished);
        }
    }
}

#[test]
fn delayed_buckshot_resolves_all_pellets_before_the_next_flight_step() {
    let mut sim = arena();
    sim.set_script_obstacle(1, 20, Some(Position::new(220, 90).rect(1, 1)), false);
    sim.set_script_obstacle(2, 21, Some(Position::new(175, 109).rect(1, 1)), false);
    sim.spawn_shot(150, 100, RIGHT, 0, 2);
    let mut contacts = Vec::new();
    sim.tick_with_hits(&[], 150, |sim, event| {
        if let GameEvent::Hit { victim, .. } = event {
            contacts.push(victim);
            if victim == 21 {
                sim.set_script_obstacle(1, 20, None, false);
                sim.spawn_shot(50, 300, RIGHT, NO_OWNER, 1);
            }
        }
        Ok::<_, ()>(true)
    })
    .unwrap();
    assert_eq!(contacts, [21]);
    let shots = &sim.state.bullets;
    assert_eq!(shots.len(), 5);
    for (pellet, shot) in shots[..4].iter().enumerate() {
        assert_eq!(shot.pellet as usize, pellet);
        assert_eq!(shot.step, 3);
        assert_eq!(shot.pos.x, 270);
        assert_eq!(shot.depth_order, shots[0].depth_order);
    }
    assert_eq!(shots[4].step, 0);
    assert_eq!(shots[4].pos, Position::new(50, 300));
    assert!(shots.iter().all(|shot| shot.next_step_ms == 200));
}

#[test]
fn five_pellets_spread_but_only_the_blocked_ones_are_removed() {
    let mut s = arena();
    s.give_weapon(0, Weapon::Shotgun);
    s.fire_bullet(0);
    steps(&mut s, 6);
    let ys = s.state.bullets.iter().map(|b| b.pos.y).collect::<Vec<_>>();
    assert_eq!(ys, [92, 97, 102, 107, 112]);
    s.add_obstacle(260, 90, 261, 97);
    steps(&mut s, 3);
    assert!(!s.state.bullets.iter().any(|b| b.pellet == 0));
    assert!(s.state.bullets.iter().any(|b| b.pellet == 4));
    assert_eq!(s.player(0).unwrap().ammo[1], 3);
}

#[test]
fn script_shot_sprite_controls_both_spawn_and_swept_hitboxes() {
    let sprite = ShotSprite {
        resource: 57,
        width: 15,
        height: 18,
    };
    for (offset, hit_tick) in [(65, 0), (90, 3)] {
        let mut sim = arena();
        sim.add_player(1, 1, 125 + offset, 100);
        sim.spawn_shot_ex(155, 80, RIGHT, 0, 1, Some(sprite));
        if hit_tick > 0 {
            let shot = sim.state.bullets[0];
            assert_eq!(shot.sprite, Some(sprite));
            assert_eq!(shot.bounds().y2, 98);
        }
        steps(&mut sim, hit_tick);
        assert_eq!(sim.player(0).unwrap().kills, 1);
        assert!(sim.state.bullets.is_empty());
        let mut stock = arena();
        stock.add_player(1, 1, 125 + offset, 100);
        stock.spawn_shot(155, 80, RIGHT, 0, 1);
        steps(&mut stock, 6);
        assert_eq!(stock.player(0).unwrap().kills, 0);
    }
}

#[test]
fn a_shot_straddling_two_players_hits_the_first_at_draw_depth() {
    for (second_y, victim) in [(190, 2), (200, 2), (210, 1)] {
        let mut sim = arena();
        sim.add_player(2, 2, 351, second_y);
        sim.add_player(1, 1, 300, 200);
        sim.spawn_shot(325, 210, RIGHT, 0, 1);
        assert!(sim.state.bullets.is_empty());
        assert!(!sim.player(victim).unwrap().is_alive);
        assert!(sim.player(3 - victim).unwrap().is_alive);
        assert_eq!(sim.player(0).unwrap().kills, 1);
    }
}

#[test]
fn death_and_destination_colliders_can_intercept_a_shot_before_a_live_player() {
    for (y, shielded) in [(190, true), (200, false), (210, false)] {
        let mut sim = arena();
        sim.add_player(1, 1, 300, 200);
        sim.add_player(2, 2, 351, y);
        assert!(sim.hit(2, 0, RIGHT));
        sim.spawn_shot(325, 210, RIGHT, 0, 1);
        assert!(sim.state.bullets.is_empty());
        assert_eq!(sim.player(1).unwrap().is_alive, shielded, "death at {y}");
    }
    for (y, shielded) in [(192, true), (193, true), (194, false)] {
        let mut sim = arena();
        sim.add_player(1, 1, 300, 200);
        assert!(sim.teleport(0, 326, y, false));
        sim.spawn_shot(325, 210, RIGHT, 0, 1);
        assert!(sim.state.bullets.is_empty());
        assert_eq!(sim.player(1).unwrap().is_alive, shielded, "portal at {y}");
    }
}

#[test]
fn a_thin_script_wall_stops_a_swept_shot_unless_marked_fire_through() {
    for fire_through in [false, true] {
        let mut s = arena();
        s.add_player(1, 1, 200, 100);
        s.set_script_obstacle(
            999,
            20,
            Some(MapObstacle {
                x1: 169,
                y1: 90,
                x2: 170,
                y2: 130,
            }),
            fire_through,
        );
        s.fire_bullet(0);
        steps(&mut s, 3);
        assert_eq!(s.player(1).unwrap().is_alive, !fire_through);
        assert_eq!(s.player(0).unwrap().kills, fire_through as i32);
        assert!(s.state.bullets.is_empty());
        assert!(s.state.events.contains(&GameEvent::Hit {
            victim: if fire_through { 1 } else { 20 },
            attacker: 0,
            flags: RIGHT
        }));
    }
}

#[test]
fn hitting_slotless_cover_notifies_only_the_script_shooter_before_the_next_shot() {
    for owner in [8, 0, NO_OWNER] {
        let mut sim = arena();
        sim.add_player(1, 1, 200, 100);
        sim.set_script_obstacle(
            999,
            NO_OWNER,
            Some(Position::new(169, 90).rect(1, 40)),
            false,
        );
        sim.spawn_shot(150, 94, RIGHT, owner, 1);
        sim.spawn_shot(150, 94, RIGHT, 0, 1);
        let mut calls = Vec::new();
        sim.tick_with_hits(&[], 50, |sim, event| {
            calls.push(event);
            if matches!(
                event,
                GameEvent::HitSuccess {
                    victim: NO_OWNER,
                    ..
                }
            ) {
                sim.set_script_obstacle(999, NO_OWNER, None, false);
            }
            Ok::<_, ()>(true)
        })
        .unwrap();
        if owner == 8 {
            assert_eq!(
                calls,
                [GameEvent::HitSuccess {
                    attacker: 8,
                    victim: NO_OWNER
                }]
            );
            assert!(!sim.player(1).unwrap().is_alive);
            assert_eq!(sim.player(0).unwrap().kills, 1);
        } else {
            assert!(calls.is_empty());
            assert!(sim.player(1).unwrap().is_alive);
            assert_eq!(sim.player(0).unwrap().kills, 0);
        }
    }
}

#[test]
fn destroying_a_wall_opens_the_path_for_a_second_shot_in_the_same_tick() {
    let mut sim = arena();
    sim.add_player(1, 1, 200, 100);
    sim.set_script_obstacle(999, 20, Some(Position::new(169, 90).rect(1, 40)), false);
    for _ in 0..2 {
        sim.spawn_shot(150, 94, RIGHT, 8, 1);
    }
    let mut calls = Vec::new();
    sim.tick_with_hits(&[], 50, |sim, event| {
        calls.push(event);
        if matches!(event, GameEvent::Hit { victim: 20, .. }) {
            sim.set_script_obstacle(999, 20, None, false);
            return Ok::<_, ()>(false);
        }
        Ok(true)
    })
    .unwrap();
    assert_eq!(
        calls,
        [
            GameEvent::Hit {
                victim: 20,
                attacker: 8,
                flags: RIGHT
            },
            GameEvent::HitSuccess {
                attacker: 8,
                victim: 1
            },
        ]
    );
    assert!(!sim.player(1).unwrap().is_alive);
    assert!(sim.state.bullets.is_empty());
}

#[test]
fn a_blast_ray_continues_if_the_wall_breaks_before_its_fourth_hit() {
    for break_after in 1..=4 {
        let mut sim = arena();
        sim.add_player(1, 1, 389, 200);
        sim.set_script_obstacle(999, 20, Some(Position::new(322, 198).rect(1, 4)), false);
        sim.explode(Position::new(250, 158).rect(101, 84), 0);
        let mut hits = 0;
        sim.tick_with_hits(&[], 142, |sim, event| {
            assert_eq!(
                event,
                GameEvent::Hit {
                    victim: 20,
                    attacker: 0,
                    flags: 0x80 | RIGHT
                }
            );
            hits += 1;
            if hits == break_after {
                sim.set_script_obstacle(999, 20, None, false);
            }
            Ok::<_, ()>(hits != break_after)
        })
        .unwrap();
        assert_eq!(hits, break_after);
        assert_eq!(sim.player(1).unwrap().is_alive, break_after == 4);
    }
}

#[test]
fn script_errors_stop_simulation_before_the_next_impact() {
    let mut sim = arena();
    sim.set_script_obstacle(999, 20, Some(Position::new(169, 90).rect(1, 40)), false);
    for _ in 0..2 {
        sim.spawn_shot(150, 94, RIGHT, 0, 1);
    }
    let result = sim.tick_with_hits(&[], 50, |_, _| Err("Hit failed"));
    assert_eq!(result, Err("Hit failed"));
    assert_eq!(sim.state.events.len(), 1);
}

#[test]
fn launcher_and_explosion_apply_damage_only_on_their_markers() {
    let mut s = arena();
    s.add_player(1, 1, 300, 100);
    s.give_weapon(0, Weapon::RocketLauncher);
    s.fire_bullet(0);
    steps(&mut s, 8);
    assert!(s.state.bullets.is_empty());
    assert_eq!(s.player(0).unwrap().ammo[5], 2);
    s.tick(&[]);
    assert_eq!(s.state.bullets[0].kind, ShotKind::Rocket);
    assert_eq!(s.player(0).unwrap().ammo[5], 1);
    steps(&mut s, 9);
    assert_eq!(s.state.explosions.len(), 1);
    assert!(s.player(1).unwrap().is_alive);
    steps(&mut s, 8);
    assert!(s.player(1).unwrap().is_alive);
    s.tick(&[]);
    assert!(!s.player(1).unwrap().is_alive);
    assert_eq!(s.player(0).unwrap().kills, 1);
}

#[test]
fn persistent_script_colliders_receive_all_four_hits_from_each_blast_probe() {
    let mut sim = arena();
    let target = Position::new(450, 225).rect(60, 42);
    sim.set_script_obstacle(72, 10, Some(target), false);
    sim.explode(target, 0);
    steps(&mut sim, 9);
    let hits: Vec<_> = sim
        .state
        .events
        .iter()
        .filter_map(|event| match event {
            GameEvent::Hit {
                victim: 10,
                attacker: 0,
                flags,
            } => Some(*flags),
            _ => None,
        })
        .collect();
    let directions = [128, 131, 130, 129, 128, 131, 130, 129, 128];
    assert_eq!(
        hits,
        directions
            .into_iter()
            .flat_map(|flag| [flag; 4])
            .collect::<Vec<_>>()
    );
    assert_eq!(sim.player(0).unwrap().kills, 0);
}

#[test]
fn delayed_mine_arms_and_triggers_on_hidden_targets() {
    let mut s = arena();
    s.give_weapon(0, Weapon::Mine);
    s.fire_bullet(0);
    steps(&mut s, 8);
    assert!(s.state.mines.is_empty());
    s.tick(&[]);
    assert_eq!(s.state.mines[0].pos, Position::new(100, 102));
    assert_eq!(s.player(0).unwrap().ammo[2], 0);
    s.give_bonus(0, BonusKind::Invisibility);
    steps(&mut s, 119);
    assert_eq!(s.state.mines.len(), 1);
    assert_eq!(s.player(0).unwrap().weapon, Weapon::Pistol);
    s.tick(&[]);
    assert!(s.state.mines.is_empty());
    steps(&mut s, 9);
    assert!(!s.player(0).unwrap().is_alive);
}

#[test]
fn detonator_reads_the_mine_arm_timer_before_the_keyboard_edge() {
    let mut sim = arena();
    sim.give_weapon(0, Weapon::Mine);
    sim.fire_bullet(0);
    steps(&mut sim, 9);
    let armed_at = sim.state.mines[0].placed_ms + 2_000;
    sim.player_mut(0).unwrap().pos = Position::new(360, 285);
    steps(&mut sim, 119);
    sim.give_weapon(0, Weapon::Detonator);
    let input = [Some(FrameInputs {
        shoot: true,
        ..Default::default()
    })];
    let remaining = (armed_at - sim.elapsed_ms()) as u32;
    let mut early = sim.clone();
    early.tick_with_elapsed(&input, remaining - 1);
    assert!(!early.state.mines[0].armed);
    assert!(early.state.explosions.is_empty());
    assert_eq!(early.player(0).unwrap().ammo[Weapon::Detonator as usize], 1);
    sim.tick_with_elapsed(&input, remaining);
    assert!(sim.state.mines.is_empty());
    assert_eq!(sim.state.explosions.len(), 1);
    assert_eq!(sim.state.explosions[0].owner_id, 0);
    assert_eq!(sim.state.explosions[0].started_ms, armed_at);
    assert_eq!(sim.player(0).unwrap().ammo[Weapon::Detonator as usize], 0);
}

#[test]
fn remote_detonation_walks_owned_mines_in_depth_order_with_stable_ties() {
    let mut sim = arena();
    for (x, y) in [(290, 160), (460, 120), (610, 160)] {
        sim.player_mut(0).unwrap().pos = Position::new(x, y);
        sim.give_weapon(0, Weapon::Mine);
        sim.fire_bullet(0);
        steps(&mut sim, 9);
    }
    sim.player_mut(0).unwrap().pos = Position::new(100, 400);
    steps(&mut sim, 120);
    assert_eq!(sim.state.mines.len(), 3);
    sim.give_weapon(0, Weapon::Detonator);
    sim.fire_bullet(0);
    assert!(sim.state.mines.is_empty());
    assert_eq!(sim.player(0).unwrap().ammo[Weapon::Detonator as usize], 0);
    let blasts: Vec<_> = sim
        .state
        .explosions
        .iter()
        .map(|blast| (blast.owner_id, blast.pos))
        .collect();
    assert_eq!(
        blasts,
        [
            (0, Position::new(425, 89)),
            (0, Position::new(255, 129)),
            (0, Position::new(575, 129)),
        ]
    );
}

#[test]
fn a_blast_triggers_nearby_mines_in_reverse_depth_order() {
    let mut sim = arena();
    sim.add_obstacle(260, 180, 270, 190);
    for (x, y) in [(310, 200), (350, 290), (390, 200), (700, 200)] {
        sim.place_mine(x, y);
    }
    steps(&mut sim, 120);
    sim.explode(Position::new(300, 200).rect(101, 84), 0);
    sim.tick_with_elapsed(&[], 142);
    assert_eq!(sim.state.mines.len(), 1);
    assert_eq!(sim.state.mines[0].pos, Position::new(685, 180));
    let blasts: Vec<_> = sim.state.explosions.iter().skip(1).map(|e| e.pos).collect();
    assert_eq!(
        blasts,
        [
            Position::new(300, 237),
            Position::new(340, 147),
            Position::new(260, 147),
        ]
    );
}

#[test]
fn detonator_waits_for_the_last_owned_mine_and_leaves_script_mines_alone() {
    let mut sim = arena();
    sim.place_mine(540, 80);
    for (destination, wait) in [(Position::new(360, 285), 120), (Position::new(700, 300), 0)] {
        sim.give_weapon(0, Weapon::Mine);
        sim.fire_bullet(0);
        steps(&mut sim, 9);
        sim.player_mut(0).unwrap().pos = destination;
        steps(&mut sim, wait);
    }
    sim.give_weapon(0, Weapon::Detonator);
    sim.fire_bullet(0);
    assert_eq!(sim.state.mines.len(), 2);
    assert_eq!(sim.state.explosions.len(), 1);
    assert_eq!(sim.player(0).unwrap().ammo[3], 1);
    steps(&mut sim, 120);
    sim.fire_bullet(0);
    assert_eq!(sim.state.mines.len(), 1);
    assert_eq!(sim.state.mines[0].owner_id, bulanci_core::NO_OWNER);
    assert_eq!(sim.player(0).unwrap().ammo[3], 0);
    steps(&mut sim, 22);
    assert_eq!(sim.player(0).unwrap().weapon, Weapon::Detonator);
    sim.tick(&[]);
    assert_eq!(sim.player(0).unwrap().weapon, Weapon::Pistol);
}

#[test]
fn basic_mode_has_one_shared_shotgun_returned_on_death() {
    let mut s = arena();
    s.add_player(1, 1, 600, 300);
    s.start_round(
        RoundRules {
            weapon_mode: WeaponMode::BasicWeapons,
            ..Default::default()
        },
        99,
    );
    assert_eq!(s.state.pickups[0].slot, 100);
    let pos = s.state.pickups[0].pos;
    s.player_mut(0).unwrap().pos = pos;
    s.tick(&[Some(FrameInputs {
        left: true,
        ..Default::default()
    })]);
    assert!(s.state.pickups.is_empty());
    assert_eq!(s.player(0).unwrap().weapon, Weapon::Shotgun);
    s.hit(0, 1, RIGHT);
    assert_eq!(s.state.pickups[0].weapon, Weapon::Shotgun);
}
