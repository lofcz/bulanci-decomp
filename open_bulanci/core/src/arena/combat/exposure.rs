use super::*;
use crate::arena::{map_id, net::perspective, Mode, Phase, SOLO};

fn scene(map: &str, a: Point, b: Point) -> Frame {
    let mut frame = Frame {
        map: map_id(map).unwrap(),
        mode: Mode::Lives,
        tick: 60,
        phase: Phase::Live,
        ..Default::default()
    };
    for pos in [a, b] {
        assert!(frame.terrain().fits(pos), "{map} {pos:?}");
        assert_eq!(frame.terrain().support(pos), pos.z);
        let mut p = Actor {
            id: frame.players.len() as u8,
            connected: true,
            visible: true,
            team: SOLO,
            ..Default::default()
        };
        p.spawn(pos, 0);
        p.weapon = Weapon::Sniper;
        frame.players.push(p);
    }
    frame
}

#[test]
fn scoped_hits_at_a_visible_head_or_feet_are_also_visible_on_the_wire() {
    for (slug, a, b, dz) in [
        (
            "castle",
            Point::new(1664, 1314, 0),
            Point::new(1664, 1056, 64),
            -14,
        ),
        (
            "castle",
            Point::new(1392, 336, 48),
            Point::new(1359, 303, 0),
            14,
        ),
        (
            "castle",
            Point::new(840, 1152, 24),
            Point::new(840, 1316, 0),
            14,
        ),
        (
            "castle",
            Point::new(1726, 58, 112),
            Point::new(1984, 316, 157),
            14,
        ),
        (
            "rooftops",
            Point::new(1996, 1560, 106),
            Point::new(1996, 1302, 0),
            -14,
        ),
        (
            "rooftops",
            Point::new(3436, 360, 44),
            Point::new(3403, 360, 0),
            14,
        ),
        ("mill", Point::new(192, 800, 0), Point::new(96, 704, 63), 14),
    ] {
        let mut frame = scene(slug, a, b);
        let eye = aim_at(&frame.players[0]);
        let center = aim_at(&frame.players[1]);
        let point = center + Point::new(0, 0, dz);
        assert!(!visible(&frame, eye, center));
        assert!(visible(&frame, eye, point));
        assert_eq!(body_target(&frame, eye, center), Some(point));
        let personal = perspective(&frame, 0).0;
        let fire = Command {
            aim: point,
            scoped: true,
            fire: true,
            ..Default::default()
        };
        Combat::default().step(&mut frame, &[fire, Command::default()]);
        assert!(!frame.players[1].alive(), "{slug} {a:?} {b:?}");
        assert!(personal.players[1].visible, "{slug} {a:?} {b:?}");
    }
}

#[test]
fn a_fast_peek_under_the_bridge_rewinds_only_a_visible_target() {
    let low = Point::new(1664, 1314, 0);
    let high = Point::new(1664, 1056, 64);
    for (rewind, blind, hit) in [(0, false, false), (5, false, true), (5, true, false)] {
        let mut frame = scene("castle", low, high);
        let mut combat = Combat::default();
        if blind {
            frame.players[0].flash_until = frame.tick + 1;
        }
        let aim = high + Point::new(0, 0, 2);
        combat.step(&mut frame, &[]);
        assert_eq!(perspective(&frame, 0).0.players[1].visible, !blind);
        for i in 1..=4 {
            let dash = Command {
                mx: -1,
                dash: i == 1,
                ..Default::default()
            };
            frame.tick += 1;
            let mut prediction = frame.players[1].clone();
            Combat::predict(&frame, &mut prediction, dash);
            combat.step(&mut frame, &[Command::default(), dash]);
            assert_eq!(prediction, frame.players[1]);
        }
        assert!(high.x - frame.players[1].pos.x > RADIUS);
        frame.tick += 1;
        combat.step(
            &mut frame,
            &[Command {
                aim,
                scoped: true,
                fire: true,
                rewind,
                ..Default::default()
            }],
        );
        assert_eq!(
            !frame.players[1].alive(),
            hit,
            "{rewind} {blind} {:?}",
            frame.events
        );
    }
}

#[test]
fn the_deck_separates_players_and_smoke_stops_partial_body_contacts() {
    let under = Point::new(1456, 1200, 0);
    for z in [64, 128] {
        let above = Point::new(1456, 1200, z);
        for (a, b) in [(under, above), (above, under)] {
            let mut frame = scene("castle", a, b);
            let eye = aim_at(&frame.players[0]);
            let aim = aim_at(&frame.players[1]);
            assert_eq!(body_target(&frame, eye, aim), None);
            assert!(!perspective(&frame, 0).0.players[1].visible);
            Combat::default().step(
                &mut frame,
                &[Command {
                    aim,
                    scoped: true,
                    fire: true,
                    ..Default::default()
                }],
            );
            assert!(frame.players[1].alive());
        }
    }
    let low = Point::new(1664, 1314, 0);
    let mut frame = scene("castle", low, Point::new(1664, 1056, 64));
    frame.smokes.push(Smoke {
        pos: low,
        expires: frame.tick + HZ,
    });
    assert!(!perspective(&frame, 0).0.players[1].visible);
}
