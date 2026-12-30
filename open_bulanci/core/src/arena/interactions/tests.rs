use super::*;
use crate::arena::combat::{Combat, SUBPIXEL};
use crate::arena::{map_id, Command, Phase, SOLO};

fn scene(slug: &str) -> Frame {
    Frame {
        map: map_id(slug).unwrap(),
        phase: Phase::Live,
        tick: 100,
        seed: 414,
        ..Frame::default()
    }
}

fn add_player(frame: &mut Frame, pos: Point) {
    assert!(frame.terrain().fits(pos), "invalid start {pos:?}");
    let mut actor = Actor {
        connected: true,
        id: frame.players.len() as u8,
        team: SOLO,
        ..Actor::default()
    };
    actor.spawn(pos, 0);
    frame.players.push(actor);
}

#[test]
fn portal_crossings_predict_the_same_exit_and_keep_aim_without_phantom_steps() {
    let source = scene("retail_eight_bit");
    let portals = &source.map().interactions.portals;
    assert_eq!(portals.len(), 3);
    for portal in portals {
        let mut frame = source.clone();
        let start = Point::new(portal.min.x - 1, portal.landing.y, 0);
        add_player(&mut frame, start);
        frame.players[0].velocity.x = 4 * SUBPIXEL;
        let cmd = Command {
            mx: 1,
            aim: start + Point::new(298, 0, HEIGHT / 2),
            fire: true,
            ..Command::default()
        };
        let mut predicted = frame.players[0].clone();
        Combat::predict(&frame, &mut predicted, cmd);
        Combat::default().step(&mut frame, &[cmd]);
        let actual = &frame.players[0];
        assert_eq!(&predicted, actual);
        assert!(portal
            .exits
            .iter()
            .any(|&id| actual.pos == portals[usize::from(id)].landing));
        assert_eq!(actual.velocity, Point::default());
        assert_eq!(actual.remainder, Point::default());
        assert!(!frame.events.iter().any(|e| matches!(e, Event::Step { .. })));
        assert!(frame
            .events
            .iter()
            .any(|e| matches!(e, Event::Shot { from, to, .. }
            if *from == actual.pos + Point::new(0,0,HEIGHT/2) && to.x > from.x && to.y == from.y)));
        assert!(!teleport(&frame, &mut predicted, actual.pos));
    }
}

#[test]
fn portal_falls_back_to_free_exit_and_never_telefrags() {
    let mut frame = scene("retail_eight_bit");
    let portals = &frame.level().interactions.portals;
    let source = &portals[0];
    add_player(&mut frame, source.landing);
    let start = Point::new(source.min.x - 1, source.landing.y, 0);
    let mut first = frame.players[0].clone();
    assert!(teleport(&frame, &mut first, start));
    add_player(&mut frame, first.pos);
    let mut second = frame.players[0].clone();
    assert!(teleport(&frame, &mut second, start));
    assert_ne!(first.pos, second.pos);
    add_player(&mut frame, second.pos);
    let mut stuck = frame.players[0].clone();
    assert!(!teleport(&frame, &mut stuck, start));
    assert_eq!(stuck.pos, source.landing);
}

#[test]
fn pipe_contacts_reemit_a_real_bullet_after_two_seconds_at_the_paired_outlet() {
    let source = scene("retail_steel_works");
    let pipes = &source.map().interactions.pipes;
    assert_eq!(pipes.len(), 5);
    for pipe in pipes {
        let mut frame = source.clone();
        let muzzle = pipe.exit + Point::new(pipe.facing.x * 64, pipe.facing.y * 64, 0);
        add_player(&mut frame, muzzle - Point::new(0, 0, HEIGHT / 2));
        let fire = Command {
            fire: true,
            aim: pipe.exit,
            ..Command::default()
        };
        let mut combat = Combat::default();
        for tick in 0..30 {
            frame.tick += 1;
            frame.events.clear();
            combat.step(
                &mut frame,
                &[if tick == 0 { fire } else { Command::default() }],
            );
            if !frame.interactions.shots.is_empty() {
                break;
            }
        }
        let [shot] = frame.interactions.shots.as_slice() else {
            panic!("no delivery for {pipe:?} from {muzzle:?}");
        };
        let due = shot.due;
        assert_eq!(due, frame.tick + 2 * HZ);
        assert_eq!(shot.outlet, pipe.outlet);
        let output = &pipes[usize::from(pipe.outlet)];
        let checkpoint = postcard::to_allocvec(&frame).unwrap();
        frame = postcard::from_bytes(&checkpoint).unwrap();
        while frame.tick < due {
            frame.tick += 1;
            frame.events.clear();
            combat.step(&mut frame, &[Command::default()]);
            if frame.tick < due {
                assert!(frame.ordnance.is_empty());
            }
        }
        let [bullet] = frame.ordnance.as_slice() else {
            panic!("no shot at {output:?}")
        };
        assert_eq!(bullet.owner, 0);
        assert_eq!(bullet.weapon, Weapon::Pistol);
        assert_eq!(
            (bullet.velocity.x.signum(), bullet.velocity.y.signum()),
            (output.facing.x, output.facing.y)
        );
        assert!(frame
            .events
            .iter()
            .any(|e| matches!(e, Event::Shot{from, ..} if *from==output.exit)));
    }
}
