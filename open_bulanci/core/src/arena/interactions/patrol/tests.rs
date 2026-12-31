use super::*;
use crate::arena::{
    combat::Combat, map_id, Actor, Command, Event, Mode, Phase, Projectile, Smoke, SOLO,
};

fn scene() -> Frame {
    let mut frame = Frame {
        tick: 4,
        seed: 314,
        phase: Phase::Live,
        mode: Mode::Lives,
        map: map_id("retail_exitus").unwrap(),
        ..Frame::default()
    };
    super::super::tick(&mut frame);
    let [vampire] = frame.interactions.patrols.as_mut_slice() else {
        panic!("no vampire")
    };
    assert_eq!(vampire.id, FIRST);
    assert_eq!(vampire.opacity(4), 255);
    vampire.pos = Point::new(768, 672, 0);
    vampire.scan = frame.tick;
    vampire.turn = frame.tick + HZ * 8;
    vampire.facing = crate::RIGHT;
    frame
}

fn target(frame: &mut Frame, dir: u8) {
    let pos = frame.interactions.patrols[0].pos + vector(dir, 180);
    assert!(frame.terrain().fits(pos));
    let mut player = Actor {
        connected: true,
        id: 0,
        team: SOLO,
        ..Actor::default()
    };
    player.spawn(pos, 0);
    frame.players.push(player);
}

#[test]
fn cardinal_windup_fires_all_four_machine_gun_markers_at_players_only() {
    for dir in [crate::LEFT, crate::RIGHT, crate::UP, crate::DOWN] {
        let mut frame = scene();
        target(&mut frame, dir);
        let mut combat = Combat::default();
        let start = frame.tick;
        let mut bursts = Vec::new();
        for elapsed_ticks in 0..100 {
            frame.tick = start + elapsed_ticks;
            frame.events.clear();
            combat.step(&mut frame, &[Command::default()]);
            let v = frame.interactions.patrols[0];
            if elapsed_ticks < AIM_TIME {
                assert_eq!(v.action, Action::Aim);
                assert_eq!(v.facing, dir);
                assert_eq!(v.frame(frame.tick), WALK);
            }
            for event in &frame.events {
                if let Event::Shot {
                    player,
                    weapon,
                    from,
                    to,
                } = event
                {
                    assert_eq!((*player, *weapon), (WORLD, Weapon::MachineGun));
                    assert_eq!(direction(*to - *from), dir);
                    bursts.push((elapsed_ticks, v.frame(frame.tick)));
                }
            }
        }
        assert_eq!(bursts, [(35, 9), (43, 11), (52, 13), (60, 15)]);
        assert!(frame.players[0].hp < 100);
        assert!(frame.interactions.patrols[0].alive());
        assert_eq!(frame.players.len(), 1);
    }
}

#[test]
fn smoke_hides_players_and_open_ground_preserves_the_authored_walk_speed() {
    let mut frame = scene();
    target(&mut frame, crate::RIGHT);
    frame.smokes.push(Smoke {
        pos: Point::new(856, 672, 0),
        expires: frame.tick + combat::SMOKE_TICKS,
    });
    let start = frame.interactions.patrols[0].pos;
    let speed = frame.map().interactions.vampires.as_ref().unwrap().speed;
    for _ in 0..HZ {
        frame.tick += 1;
        super::super::tick(&mut frame);
        assert!(frame.events.is_empty());
    }
    assert_eq!(frame.interactions.patrols[0].pos.x - start.x, speed as i32);
    frame.smokes.clear();
    for _ in 0..HZ / 6 {
        frame.tick += 1;
        super::super::tick(&mut frame);
    }
    assert_eq!(frame.interactions.patrols[0].action, Action::Aim);
}

#[test]
fn pistol_hits_cancel_the_burst_show_the_ghost_then_fade_in_a_new_body() {
    let mut frame = scene();
    target(&mut frame, crate::RIGHT);
    let mut combat = Combat::default();
    let target = frame.interactions.patrols[0].center();
    let fire = Command {
        aim: target,
        fire: true,
        ..Command::default()
    };
    for n in 0..AIM_TIME {
        frame.tick += 1;
        frame.events.clear();
        combat.step(
            &mut frame,
            &[if n == 0 { fire } else { Command::default() }],
        );
        if !frame.interactions.patrols[0].alive() {
            break;
        }
    }
    let fallen = frame.interactions.patrols[0];
    assert_eq!(fallen.action, Action::Fall);
    assert_eq!(fallen.facing, crate::LEFT);
    assert_eq!(fallen.frame(frame.tick), WALK + BURST);
    assert_eq!(frame.players[0].kills, 0);

    let restore = postcard::to_allocvec(&frame).unwrap();
    let mut replay: Frame = postcard::from_bytes(&restore).unwrap();
    let mut rewind = combat.clone();
    for _ in 0..HZ * 3 {
        for (engine, world) in [(&mut combat, &mut frame), (&mut rewind, &mut replay)] {
            world.tick += 1;
            world.events.clear();
            engine.step(world, &[Command::default()]);
        }
        assert_eq!(frame, replay);
        let v = frame.interactions.patrols[0];
        let age = frame.tick - fallen.start;
        assert!(frame.interactions.valid(frame.map(), 1, frame.tick));
        if age < 128 {
            assert_eq!(v.action, Action::Fall);
            assert!(frame.ordnance.is_empty());
        } else if age == 128 {
            assert!(v.alive());
            assert_eq!(v.opacity(frame.tick), 0);
            assert!(frame.terrain().fits(v.pos));
        } else if age == 158 {
            assert_eq!(v.opacity(frame.tick), 127);
        }
    }
}

#[test]
fn explosives_destroy_the_body_but_flash_and_smoke_do_not() {
    for weapon in [
        Weapon::Explosive,
        Weapon::Mine,
        Weapon::Flash,
        Weapon::Smoke,
    ] {
        let mut frame = scene();
        target(&mut frame, crate::RIGHT);
        frame.ordnance.push(Projectile {
            owner: 0,
            weapon,
            pos: Point::new(768, 632, 4),
            expires: frame.tick,
            ..Default::default()
        });
        Combat::default().step(&mut frame, &[Command::default()]);
        assert_eq!(
            frame.interactions.patrols[0].alive(),
            matches!(weapon, Weapon::Flash | Weapon::Smoke),
            "{weapon:?}"
        );
    }
}
#[test]
fn play_and_observer_smooth_a_patrol_without_blending_across_a_respawn() {
    let mut before = scene();
    target(&mut before, crate::RIGHT);
    let mut after = before.clone();
    after.tick += 6;
    after.interactions.patrols[0].pos.x += 10;
    for seat in [None, Some(0)] {
        let render = |snapshot: &Frame| {
            let mut view = snapshot.clone();
            crate::arena::net::interpolate(&mut view, &before, snapshot, 0.5, seat);
            view.interactions.patrols[0]
        };
        assert_eq!(render(&after).pos.x, 773);
        let mut wake = after.clone();
        wake.interactions.patrols[0].spawned = after.tick;
        wake.interactions.patrols[0].start = after.tick;
        assert_eq!(render(&wake).pos.x, if seat.is_none() { 768 } else { 778 });
    }
}

#[test]
fn respawn_clones_share_the_classic_four_slots_without_changing_the_roster() {
    let mut frame = scene();
    for _ in 0..64 {
        for v in &mut frame.interactions.patrols {
            v.hit(frame.tick, Point::new(-1, 0, 0));
        }
        frame.tick += HZ * 3;
        super::super::tick(&mut frame);
        assert!(frame.interactions.valid(frame.map(), 0, frame.tick));
        assert!(frame.players.is_empty());
    }
    let ids: Vec<_> = frame.interactions.patrols.iter().map(|v| v.id).collect();
    assert_eq!(ids, [32, 33, 34, 35]);
    frame.interactions.patrols[0].id = 0;
    assert!(!frame.interactions.valid(frame.map(), 0, frame.tick));
    frame.interactions.patrols[0].id = FIRST;
    frame.interactions.patrols[0].pos.x = frame.map().width;
    assert!(!frame.interactions.valid(frame.map(), 0, frame.tick));
}

fn practice(opponents: &[Opponent], nest: bool) -> Frame {
    let map = map_id("retail_exitus").unwrap();
    let mut source = Map::source(map);
    if !nest {
        source["interactions"]["vampires"] = serde_json::Value::Null;
    }
    source["interactions"]["opponents"] = serde_json::to_value(opponents).unwrap();
    let mut frame = Frame {
        tick: 1,
        seed: 872,
        phase: Phase::Live,
        mode: Mode::Lives,
        map,
        playtest: Some(crate::arena::content::playtest(&source).unwrap()),
        ..Frame::default()
    };
    super::super::tick(&mut frame);
    let patrol = &mut frame.interactions.patrols[0];
    patrol.pos = Point::new(768, 672, 0);
    patrol.scan = frame.tick;
    patrol.turn = frame.tick + HZ * 8;
    patrol.facing = crate::RIGHT;
    frame
}

#[test]
fn authored_weapons_follow_classic_windup_and_fire_markers() {
    for (weapon, speed, shots) in [
        (Weapon::Pistol, 100, vec![12]),
        (Weapon::Shotgun, 40, vec![30]),
        (Weapon::MachineGun, 200, vec![11, 19, 28, 36]),
        (Weapon::Rocket, 80, vec![24]),
    ] {
        let config = Opponent {
            color: Some(3),
            weapon: Some(weapon),
            speed_percent: speed,
            hits: 3,
        };
        let mut frame = practice(&[config], false);
        target(&mut frame, crate::RIGHT);
        let mut combat = Combat::default();
        let start = frame.tick;
        let mut fired = Vec::new();
        for elapsed in 0..(HZ + HZ / 2) {
            frame.tick = start + elapsed;
            frame.events.clear();
            combat.step(&mut frame, &[Command::default()]);
            assert!(frame.interactions.valid(frame.map(), 1, frame.tick));
            for &event in &frame.events {
                if let Event::Shot {
                    player,
                    weapon: gun,
                    from,
                    to,
                } = event
                {
                    assert_eq!(
                        (player, gun, direction(to - from)),
                        (WORLD, weapon, crate::RIGHT)
                    );
                    fired.push(elapsed);
                }
            }
        }
        assert_eq!(fired, shots, "{weapon:?}");
        assert_eq!(frame.players.len(), 1);
        assert!(frame.players[0].hp < 100, "{weapon:?}");
    }
}

#[test]
fn patrols_keep_authored_durability_and_identity_across_respawns() {
    let source = vec![
        Opponent {
            color: None,
            weapon: None,
            speed_percent: 125,
            hits: 501
        };
        4
    ];
    let mut frame = practice(&source, true);
    let initial = frame.interactions.patrols.clone();
    assert_eq!(initial.len(), 5);
    assert!(initial[0].is_vampire());
    assert_eq!(initial, practice(&source, true).interactions.patrols);
    for _ in 1..501 {
        frame.interactions.patrols[1].hit(frame.tick, Point::new(-1, 0, 0));
    }
    assert_eq!(frame.interactions.patrols[1].hits, 1);
    assert!(frame.interactions.patrols[1].alive());
    for v in &mut frame.interactions.patrols[..2] {
        v.hit(frame.tick, Point::new(-1, 0, 0));
    }
    assert!(!frame.interactions.patrols[1].alive());
    frame.tick += HZ * 3;
    super::super::tick(&mut frame);
    let next = frame
        .interactions
        .patrols
        .iter()
        .find(|p| p.id == initial[1].id)
        .unwrap();
    assert!(next.alive());
    assert_eq!(
        (next.hits, next.color, next.weapon, next.spawned),
        (501, initial[1].color, initial[1].weapon, frame.tick)
    );
    assert!(frame.interactions.valid(frame.map(), 0, frame.tick));
    assert!(frame.players.is_empty());
}
