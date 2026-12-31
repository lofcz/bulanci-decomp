use super::*;
use crate::arena::{
    combat::{aim_at, ordnance::GRENADE_RADIUS, predict_throw, Combat},
    map::Ramp,
    map_id, Phase, Projectile, HZ, SOLO,
};

fn castle(starts: &[Point]) -> Frame {
    let mut frame = Frame {
        map: map_id("castle").unwrap(),
        phase: Phase::Live,
        ..Frame::default()
    };
    for &pos in starts {
        assert!(frame.map().fits(pos), "invalid start {pos:?}");
        let mut player = Actor {
            id: frame.players.len() as u8,
            team: SOLO,
            connected: true,
            ..Actor::default()
        };
        player.spawn(pos, 0);
        frame.players.push(player);
    }
    frame
}

fn step(combat: &mut Combat, frame: &mut Frame, command: Command) -> Point {
    frame.tick += 1;
    frame.events.clear();
    let mut actor = frame.players[0].clone();
    Combat::predict(frame, &mut actor, command);
    combat.step(frame, &[command]);
    assert_eq!(frame.players[0], actor);
    assert!(frame.map().fits(actor.pos));
    let velocity = Point::new(actor.velocity.x, actor.velocity.y, 0);
    let speed = if frame.tick < actor.dash_until {
        tuning().movement.dash_speed
    } else {
        tuning().movement.run_speed
    };
    assert!(dot(velocity, velocity) <= i64::from(speed).pow(2));
    for other in &frame.players[1..] {
        assert!(
            horizontal_distance(actor.pos, other.pos) >= CONTACT.pow(2)
                || (actor.pos.z - other.pos.z).abs() >= HEIGHT,
            "{:?} overlaps {:?}",
            actor.pos,
            other.pos
        );
    }
    actor.pos
}

#[test]
fn air_strafing_and_short_aim_vectors_cannot_exceed_speed_limits() {
    let start = Point::new(260, 1232, 0);
    let physics = &tuning().movement;
    for top in [physics.walk_speed, physics.sniper_speed, physics.run_speed] {
        let mut frame = castle(&[start + Point::new(0, 0, HEIGHT)]);
        frame.players[0].velocity = Point::new(top, 2, 0);
        let strafe = Command {
            mx: 1,
            weapon: (top == physics.sniper_speed).then_some(Weapon::Sniper),
            walk: top == physics.walk_speed,
            ..Command::default()
        };
        step(&mut Combat::default(), &mut frame, strafe);
        let velocity = frame.players[0].velocity;
        let horizontal = velocity.x.pow(2) + velocity.y.pow(2);
        assert!(horizontal <= top.pow(2));
        assert!(horizontal >= (top - 2).pow(2));
    }

    let mut frame = castle(&[start]);
    let dash = Command {
        aim: start + Point::new(2, 1, HEIGHT / 2),
        dash: true,
        ..Command::default()
    };
    step(&mut Combat::default(), &mut frame, dash);
    let velocity = frame.players[0].velocity;
    assert!(dot(velocity, velocity) >= i64::from(tuning().movement.dash_speed - 2).pow(2));
    assert!((velocity.x - 2 * velocity.y).abs() <= 1);
}

#[test]
fn ramp_cannot_lift_one_player_into_another() {
    let base = Point::new(864, 1216, 32);
    let head = base + Point::new(0, 0, HEIGHT);
    let mut frame = castle(&[base, head]);
    let mut combat = Combat::default();
    let uphill = Command {
        mx: 1,
        ..Command::default()
    };
    for _ in 0..10 {
        let feet = step(&mut combat, &mut frame, uphill);
        assert_eq!(feet.z, base.z);
        assert_eq!(frame.players[1].pos, head);
    }
    frame.players.pop();
    for _ in 0..10 {
        step(&mut combat, &mut frame, uphill);
    }
    assert!(frame.players[0].pos.z > base.z);
}

#[test]
fn dash_stops_at_body_contact_and_retains_tangential_velocity() {
    let start = Point::new(260, 1232, 0);
    let blocker = start + Point::new(40, 0, 0);
    let dash = Command {
        mx: 1,
        dash: true,
        ..Command::default()
    };
    let mut frame = castle(&[start, blocker]);
    let mut combat = Combat::default();
    let stop = step(&mut combat, &mut frame, dash);
    assert_eq!(stop.x, blocker.x - CONTACT);
    assert_eq!(frame.players[0].velocity, Point::default());
    for side in [-1, 1] {
        let blocker = blocker + Point::new(2, 16 * side, 0);
        let mut frame = castle(&[start, blocker]);
        let mut combat = Combat::default();
        for _ in 0..tuning().movement.dash_ticks {
            step(&mut combat, &mut frame, dash);
        }
        let end = frame.players[0].pos;
        assert!(end.x > blocker.x);
        assert!((end.y - start.y) * side < 0);
    }
}

#[test]
fn oblique_dash_cannot_cross_the_inside_of_a_corner_between_two_clear_endpoints() {
    let post = Point::new(176, 1168, 0);
    let extent = 16 + RADIUS;
    for x in [-1, 1] {
        for y in [-1, 1] {
            let from = post + Point::new(x * (extent + 1), y * (extent - 2), 0);
            let mut frame = castle(&[from]);
            let command = Command {
                mx: -x as i8,
                my: y as i8,
                dash: true,
                ..Command::default()
            };
            let pos = step(&mut Combat::default(), &mut frame, command);
            assert_eq!(pos.x, post.x + x * extent);
            assert!((pos.y - post.y) * y > extent);
            assert_eq!(frame.players[0].velocity.x, 0);
            assert_ne!(frame.players[0].velocity.y, 0);
        }
    }
}

#[test]
fn every_castle_ramp_is_traversable_in_both_directions_at_run_and_dash_speeds() {
    let map = &*castle(&[]).level();
    for solid in &map.solids {
        let (x, y) = match solid.ramp {
            Ramp::East => (1, 0),
            Ramp::West => (-1, 0),
            Ramp::South => (0, 1),
            Ramp::North => (0, -1),
            Ramp::Flat => continue,
        };
        let midpoint = scale(solid.min + solid.max, 1, 2);
        let run = dot(solid.max - solid.min, Point::new(x, y, 0)).unsigned_abs() as i32;
        for sign in [-1, 1] {
            let dir = Point::new(x * sign, y * sign, 0);
            let mut start = midpoint - scale(dir, i64::from(run / 2 - STEP), 1);
            start.z = solid.top(start.x, start.y) + STEP;
            start.z = map.support(start);
            for dash in [false, true] {
                let cmd = Command {
                    mx: dir.x as i8,
                    my: dir.y as i8,
                    dash,
                    ..Command::default()
                };
                let mut frame = castle(&[start]);
                let mut combat = Combat::default();
                let mut pos = start;
                while dot(pos - start, dir) < i64::from(run - 2 * STEP) {
                    let before = pos;
                    pos = step(&mut combat, &mut frame, cmd);
                    assert!(dot(pos - before, dir) > 0, "{solid:?} at {pos:?}");
                    assert_eq!(pos.z, map.support(pos));
                    assert!(
                        (pos.z - solid.top(pos.x, pos.y)).abs() <= STEP,
                        "{solid:?} at {pos:?}"
                    );
                }
            }
        }
    }
}

#[test]
fn grenade_hull_catches_the_post_where_a_round_is_clear() {
    let mut frame = castle(&[Point::new(128, 1151, 0)]);
    let mut combat = Combat::default();
    let from = aim_at(&frame.players[0]);
    let aim = from + Point::new(300, 0, 0);
    assert!(frame.map().clear(from, aim));
    let landing = predict_throw(frame.map(), Weapon::Smoke, from, aim);
    let throw = Command {
        fire: true,
        weapon: Some(Weapon::Smoke),
        aim,
        ..Command::default()
    };
    step(&mut combat, &mut frame, throw);
    for _ in 0..2 {
        step(&mut combat, &mut frame, Command::default());
    }
    let bounce = frame.ordnance[0];
    assert_eq!(bounce.pos.x, 160 - GRENADE_RADIUS);
    assert!(bounce.velocity.x < 0);
    for _ in 0..3 * HZ {
        if frame.ordnance.is_empty() {
            break;
        }
        let p = frame.ordnance[0];
        assert!(p.pos.x <= bounce.pos.x);
        assert!(p.pos.z >= GRENADE_RADIUS);
        step(&mut combat, &mut frame, Command::default());
    }
    assert_eq!(frame.smokes[0].pos, landing);
    assert_eq!(landing.z, GRENADE_RADIUS);
}

fn grenade(pos: Point, velocity: Point) -> Projectile {
    Projectile {
        pos,
        velocity: scale(velocity, SUBPIXEL.into(), 1),
        weapon: Weapon::Explosive,
        expires: HZ,
        ..Projectile::default()
    }
}

#[test]
fn second_bounce_uses_only_the_time_left_after_both_contacts() {
    let mut frame = castle(&[Point::new(260, 1232, 0)]);
    let shot = grenade(Point::new(151, 1168, 9), Point::new(14, 0, -13));
    frame.ordnance.push(shot);
    step(&mut Combat::default(), &mut frame, Command::default());
    let bounced = frame.ordnance[0];
    assert!(bounced.velocity.x < 0 && bounced.velocity.z > 0);
    assert_eq!(bounced.pos, Point::new(157, 1168, GRENADE_RADIUS));
    assert!(bounced.remainder.x < 0 && bounced.remainder.z > 0);
}

#[test]
fn a_grazing_grenade_bounces_once_off_a_player_across_a_partition_edge() {
    let mut frame = castle(&[Point::new(200, 1252, 0), Point::new(270, 1232, 0)]);
    let shot = grenade(Point::new(255, 1212, 16), Point::new(0, 10, 0));
    frame.ordnance.push(shot);
    let mut combat = Combat::default();
    step(&mut combat, &mut frame, Command::default());
    let bounced = frame.ordnance[0];
    assert_eq!(
        bounced.pos.y,
        frame.players[1].pos.y - RADIUS - GRENADE_RADIUS
    );
    assert!(bounced.velocity.y < 0);
    step(&mut combat, &mut frame, Command::default());
    assert!(frame.ordnance[0].pos.y < bounced.pos.y);
    assert_eq!(frame.ordnance[0].velocity.y, bounced.velocity.y);
}

#[test]
fn moving_hull_catches_deck_undersides_and_ramp_lips_in_both_directions() {
    let map = &*castle(&[]).level();
    let up = Point::new(0, 0, 1);
    for z in [0, 64, 128] {
        let start = Point::new(1456, 1200, z + HEIGHT);
        let floor = map
            .trace_box::<GRENADE_RADIUS>(start, start - Point::new(0, 0, HEIGHT))
            .unwrap();
        assert_eq!(floor.pos.z, z + GRENADE_RADIUS);
        assert_eq!(floor.normal, up);
        if z < 128 {
            let ceiling = map
                .trace_box::<GRENADE_RADIUS>(start, start + Point::new(0, 0, HEIGHT))
                .unwrap();
            assert_eq!(ceiling.pos.z, z + 48 - GRENADE_RADIUS);
            assert_eq!(ceiling.normal, Point::new(0, 0, -1));
        }
    }
    for (x, dx) in [(864, -1), (2208, 1)] {
        let start = Point::new(x, 1216, 64);
        let end = Point::new(x, 1216, 0);
        let point = map.trace(start, end).unwrap();
        let hull = map.trace_box::<GRENADE_RADIUS>(start, end).unwrap();
        assert_eq!(hull.normal, Point::new(dx, 0, 3));
        assert_eq!(hull.pos.z, point.pos.z + GRENADE_RADIUS + 1);
    }
}
