use bulanci_core::engine::EngineSimulation;
use bulanci_core::{FrameInputs, MapObstacle, Position, Weapon, DOWN, LEFT, RIGHT, UP};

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
