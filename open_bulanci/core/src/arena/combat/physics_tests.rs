use super::*;
use crate::arena::{combat::Combat, map::Ramp, map_id, Phase, SOLO};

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
        DASH_SPEED
    } else {
        RUN_SPEED
    };
    assert!(dot(velocity, velocity) <= i64::from(speed * SUBPIXEL).pow(2));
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
        for _ in 0..DASH_TICKS {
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
    let map = castle(&[]).map();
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
