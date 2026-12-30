use bulanci_core::engine::EngineSimulation;
use bulanci_core::{FrameInputs, MapObstacle, Position, ShotKind, Weapon, DOWN, LEFT, RIGHT, UP};

fn moving(dir: u8) -> FrameInputs {
    FrameInputs {
        left: dir == LEFT,
        right: dir == RIGHT,
        up: dir == UP,
        down: dir == DOWN,
        ..Default::default()
    }
}

#[test]
fn crossing_players_keep_their_relative_depth_when_tied_with_a_mine() {
    let mut sim = EngineSimulation::new();
    let inputs = [DOWN, UP, DOWN, UP].map(|dir| Some(moving(dir)));
    for (id, y) in [100, 115, 100, 115].into_iter().enumerate() {
        sim.add_player(id as u8, 0, id as i32 * 200 + 100, y);
    }
    sim.place_mine(400, 158);
    let order = |sim: &EngineSimulation| {
        let mine = sim.state.mines[0];
        let mut entries = vec![(mine.bounds().y2 - 14, mine.depth_order, 255)];
        entries.extend(
            sim.state
                .players
                .iter()
                .map(|p| (p.hitbox().y2, p.depth_order, p.id)),
        );
        entries.sort();
        entries.into_iter().map(|(_, _, id)| id).collect::<Vec<_>>()
    };
    assert_eq!(order(&sim), [0, 2, 255, 1, 3]);
    for _ in 0..4 {
        sim.tick(&inputs);
    }
    assert!(sim.state.players.iter().all(|p| p.hitbox().y2 == 142));
    assert_eq!(order(&sim), [2, 0, 255, 1, 3]);
    let bytes = postcard::to_allocvec(&sim).unwrap();
    let mut restored: EngineSimulation = postcard::from_bytes(&bytes).unwrap();
    restored.tick(&[]);
    assert_eq!(order(&restored), [2, 0, 255, 1, 3]);
    for _ in 0..3 {
        sim.tick(&inputs);
    }
    assert_eq!(order(&sim), [1, 3, 255, 2, 0]);
}

#[test]
fn one_walk_cycle_preserves_the_perpendicular_coordinate() {
    for (dir, dx, dy) in [(LEFT, -59, 0), (RIGHT, 59, 0), (UP, 0, -52), (DOWN, 0, 52)] {
        let mut sim = EngineSimulation::new();
        sim.add_player(0, 0, 350, 240);
        let mut swayed = false;
        for _ in 0..24 {
            sim.tick(&[Some(moving(dir))]);
            let p = sim.player(0).unwrap();
            assert_eq!(p.facing_dir, dir);
            swayed |= p.sway != 0;
            if dir < UP {
                assert_eq!(p.hitbox().y1, 234);
            } else {
                assert_eq!(p.hitbox().x1, 325);
            }
        }
        let p = sim.player(0).unwrap();
        assert_eq!(p.pos, Position::new(350 + dx, 240 + dy));
        assert_eq!((p.steps, p.walk_frame, p.sway), (8, 0, 0));
        assert!(swayed);
    }
}

#[test]
fn lethal_hits_bind_the_same_anchor_mid_stride_and_at_rest() {
    for facing in [LEFT, RIGHT, UP, DOWN] {
        let mut moving_actor = EngineSimulation::new();
        moving_actor.add_player(0, 0, 350, 240);
        let mut frames = [false; 8];
        for _ in 0..24 {
            moving_actor.tick(&[Some(moving(facing))]);
            let p = moving_actor.player(0).unwrap();
            if std::mem::replace(&mut frames[p.walk_frame as usize], true) {
                continue;
            }
            for direction in [LEFT, RIGHT, UP, DOWN] {
                let mut hit = moving_actor.clone();
                let mut resting = EngineSimulation::new();
                resting.add_player(0, 0, p.pos.x, p.pos.y);
                resting.player_mut(0).unwrap().facing_dir = facing;
                for sim in [&mut hit, &mut resting] {
                    assert!(sim.hit(0, bulanci_core::NO_OWNER, direction));
                    let fallen = sim.player(0).unwrap();
                    assert!(!fallen.walking);
                    assert_eq!((fallen.walk_frame, fallen.sway), (0, 0));
                }
                let actual = &hit.state.deaths[0];
                let expected = &resting.state.deaths[0];
                assert_eq!(
                    (actual.track, actual.pos, actual.collision),
                    (expected.track, expected.pos, expected.collision)
                );
            }
        }
        assert!(frames.into_iter().all(|seen| seen));
    }
}

#[test]
fn turning_mid_stride_collects_at_the_old_facing_before_the_shot() {
    let mut sim = EngineSimulation::new();
    sim.add_player(0, 0, 400, 200);
    sim.add_player(1, 1, 100, 400);
    for _ in 0..13 {
        sim.tick_with_elapsed(&[Some(moving(RIGHT))], 20);
    }
    let actor = sim.player(0).unwrap();
    assert_eq!(actor.pos, Position::new(436, 200));
    assert_eq!((actor.bounds().x2, actor.bounds().y2), (475, 227));
    let pickup = Position::new(474, 229);
    assert!(sim.place_pickup(Weapon::MachineGun, pickup));
    for release_right in [false, true] {
        let mut turn = sim.clone();
        let input = Some(FrameInputs {
            right: !release_right,
            shoot: true,
            ..moving(UP)
        });
        turn.tick_with_elapsed(&[input], 20);
        let actor = turn.player(0).unwrap();
        assert_eq!(actor.facing_dir, UP);
        assert!(actor.bounds().x2 <= pickup.x);
        assert_eq!(actor.weapon, Weapon::MachineGun);
        assert_eq!(actor.ammo[Weapon::MachineGun as usize], 3);
        assert!(turn.state.pickups.is_empty());
        assert!(turn.state.bullets.is_empty());
        turn.tick_with_elapsed(&[input], 80);
        assert_eq!(turn.state.bullets.len(), 1);
        assert_eq!(turn.state.bullets[0].kind, ShotKind::Burst);
        assert_eq!(turn.state.bullets[0].facing_dir, UP);
    }
}

#[test]
fn last_key_edge_wins_and_releasing_an_old_direction_does_not_stop() {
    let mut sim = EngineSimulation::new();
    sim.add_player(0, 0, 200, 200);
    sim.tick(&[Some(moving(RIGHT))]);
    let both = FrameInputs {
        up: true,
        ..moving(RIGHT)
    };
    sim.tick(&[Some(both)]);
    for _ in 0..4 {
        sim.tick(&[Some(moving(UP))]);
    }
    let p = sim.player(0).unwrap();
    assert_eq!(p.pos, Position::new(200, 196));
    assert_eq!(p.facing_dir, UP);
    assert_eq!(p.body_origin(), Position::new(174, 165));
    sim.tick(&[None]);
    assert_eq!(
        sim.player(0).unwrap().body_origin(),
        Position::new(173, 165)
    );
    sim.tick(&[Some(both)]);
    sim.tick(&[Some(moving(RIGHT))]);
    assert!(!sim.player(0).unwrap().walking);
}

#[test]
fn simultaneous_movement_collisions_follow_draw_depth_in_either_slot_order() {
    for upper in [0, 1] {
        let mut sim = EngineSimulation::new();
        sim.add_player(upper, 0, 157, 170);
        sim.add_player(1 - upper, 1, 155, 230);
        sim.add_player(2, 2, 100, 200);
        let inputs = [None, None, Some(moving(RIGHT))];
        sim.tick(&inputs);
        sim.tick_with_elapsed(&inputs, 48);
        let actor = sim.player(2).unwrap();
        assert_eq!(actor.pos, Position::new(106, 200));
        assert_eq!(actor.hitbox().x2, sim.player(upper).unwrap().hitbox().x1);
    }
}

#[test]
fn collision_clips_motion_but_lets_a_player_leave_an_existing_overlap() {
    let mut sim = EngineSimulation::new();
    sim.add_player(0, 0, 100, 100);
    sim.add_player(1, 1, 160, 100);
    sim.add_obstacle(80, 90, 90, 130);
    for _ in 0..60 {
        sim.tick(&[Some(moving(RIGHT))]);
    }
    let p = sim.player(0).unwrap();
    assert_eq!(
        p.hitbox(),
        MapObstacle {
            x1: 84,
            y1: 94,
            x2: 135,
            y2: 131
        }
    );
    sim.remove_player(1);
    for _ in 0..30 {
        sim.tick(&[Some(moving(RIGHT))]);
    }
    assert!(sim.player(0).unwrap().pos.x > 160);
}

#[test]
fn random_teleport_checks_the_initial_destination_portal_before_placement() {
    let mut random = EngineSimulation::new();
    random.add_player(0, 0, 500, 300);
    random.set_seed(30);
    let mut explicit = random.clone();
    assert!(explicit.teleport(0, 57, 1, false));
    assert_eq!(explicit.state.rng_state, 30);
    assert!(random.teleport(0, -1, -1, false));
    assert_eq!(random.state.teleports[0].destination, Position::new(78, 1));
    assert_eq!(random.state.rng_state, 0x0d708a42);
    let mut blocked = EngineSimulation::new();
    blocked.add_player(0, 0, 500, 300);
    blocked.add_obstacle(0, 0, 800, 515);
    assert!(!blocked.teleport(0, -1, -1, false));
    assert!(blocked.state.teleports.is_empty());
    assert!(blocked.state.events.is_empty());
}

#[test]
fn teleport_reserves_the_destination_and_moves_only_at_the_authored_marker() {
    let mut sim = EngineSimulation::new();
    sim.add_player(0, 0, 100, 100);
    sim.add_player(1, 1, 400, 300);
    sim.add_obstacle(210, 180, 240, 240);
    assert!(!sim.teleport(0, 210, 180, false));
    assert!(sim.teleport(0, 300, 150, false));
    assert!(!sim.teleport(1, 300, 150, false));
    assert!(!sim.teleport(0, 500, 350, true));
    for _ in 0..12 {
        sim.tick(&[]);
    }
    assert_eq!(sim.player(0).unwrap().pos, Position::new(100, 100));
    sim.tick(&[]);
    assert_eq!(
        sim.player(0).unwrap().hitbox().origin(),
        Position::new(300, 150)
    );
    for _ in 13..30 {
        sim.tick(&[]);
    }
    assert!(sim.state.teleports.is_empty());
    assert!(sim.teleport(0, 210, 180, true));
}

#[test]
fn newly_inserted_actor_rejects_its_initial_body_while_seeking_a_spawn() {
    let mut sim = EngineSimulation::new();
    sim.set_seed(33);
    assert!(sim.spawn_player(0, 2));
    let actor = sim.player(0).unwrap();
    assert_eq!(actor.pos, Position::new(256, 311));
    assert_eq!(actor.facing_dir, UP);
}

#[test]
fn crowded_training_corridors_keep_the_recorded_spawn_sequence() {
    let mut sim = EngineSimulation::new();
    sim.add_player(0, 0, 124, 235);
    sim.start_round(bulanci_core::RoundRules::training(), 6592);
    sim.begin_level_setup(100004, 6592);
    for [left, top, right, bottom] in [
        [230, 153, 234, 305],
        [517, 150, 522, 304],
        [476, 147, 480, 304],
        [282, 153, 286, 302],
        [0, 147, 135, 317],
        [607, 158, 800, 320],
        [2, 0, 800, 164],
        [0, 285, 800, 515],
    ] {
        sim.add_obstacle(left, top, right, bottom);
    }
    sim.insert_players();
    sim.prepare_level_start(false);
    sim.finish_level_setup();
    let actual = sim
        .state
        .players
        .iter()
        .map(|p| (p.id, p.pos, p.facing_dir))
        .collect::<Vec<_>>();
    assert_eq!(
        actual,
        [
            (0, Position::new(563, 209), DOWN),
            (125, Position::new(406, 224), DOWN),
            (126, Position::new(388, 173), DOWN),
            (127, Position::new(190, 186), LEFT),
        ]
    );
}

#[test]
fn blocked_map_has_no_random_spawn_and_does_not_hang() {
    let mut sim = EngineSimulation::new();
    sim.add_obstacle(0, 0, 800, 515);
    assert!(!sim.spawn_player(0, 0));
    assert!(sim.state.players.is_empty());
    assert!(!sim.spawn_pickup(Weapon::Shotgun));
    sim.set_obstacle_bounds(0, 0, 0, 749, 515);
    assert!(sim.spawn_player(0, 0));
    assert_eq!(sim.player(0).unwrap().hitbox().x1, 749);
}
