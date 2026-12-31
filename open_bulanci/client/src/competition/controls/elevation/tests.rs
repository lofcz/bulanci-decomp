use super::super::{aim, Camera};
use super::*;
use bulanci_core::arena::{
    combat::{Combat, SMOKE_TICKS},
    map_id, Command, Phase, Smoke, SOLO,
};

fn view(slug: &str, at: Point) -> Frame {
    let mut frame = Frame {
        map: map_id(slug).unwrap(),
        phase: Phase::Live,
        tick: 60,
        ..Frame::default()
    };
    let mut player = Actor {
        connected: true,
        team: SOLO,
        ..Default::default()
    };
    player.spawn(at, frame.tick);
    frame.players.push(player);
    frame
}

fn both(frame: &Frame, target: Point, height: i32) {
    let player = &frame.players[0];
    let camera = Camera {
        center: [target.x as f32, target.y as f32, target.z as f32],
        zoom: 2.,
        ..Default::default()
    };
    let cursor = camera.project(target);
    let direction = target - player.pos;
    let flat = Point::new(direction.x, direction.y, 0);
    let mouse = aim(frame, player, camera, cursor, Weapon::Pistol);
    let stick = along(frame, player, flat, Weapon::Pistol);
    assert_eq!((mouse.z, stick.z), (height, height), "{mouse:?} {stick:?}");
}

#[test]
fn throwable_cursor_and_stick_resolve_the_visible_floor_of_each_bridge_passage() {
    use bulanci_core::arena::{
        combat::{throw_preview, throw_range},
        Event,
    };
    for z in [0, 64, 128] {
        for weapon in [Weapon::Flash, Weapon::Smoke, Weapon::Explosive] {
            let mut frame = view("castle", Point::new(1456, 1200, z));
            frame.players[0].weapon = weapon;
            let actor = &frame.players[0];
            let range = 28;
            let point = actor.pos + Point::new(range, 0, 0);
            let camera = Camera {
                center: [1456., 1200., z as f32],
                zoom: 1.75,
                ..Default::default()
            };
            let mouse = cursor(&frame, actor, camera, camera.project(point), weapon);
            let pull = (range - 2 * RADIUS) as f32 / (throw_range() - 2 * RADIUS) as f32;
            let stick = super::super::sticks::target(&frame, actor, camera, weapon, (1., 0.), pull);
            assert_eq!(mouse, point);
            assert_eq!(stick, point);
            let guide = throw_preview(&frame, actor, mouse).unwrap();
            assert_eq!(guide.surface().z, z);
            assert_eq!(guide.landing.y, actor.pos.y);
            let mut combat = Combat::default();
            let cmd = Command {
                aim: stick,
                fire: true,
                ..Default::default()
            };
            frame.tick += 1;
            combat.step(&mut frame, &[cmd]);
            for _ in 0..guide.ticks {
                frame.events.clear();
                frame.tick += 1;
                combat.step(&mut frame, &[]);
            }
            assert!(
                frame.events.iter().any(
                    |e| matches!(e,Event::Blast{pos,weapon:w} if *pos==guide.landing && *w==weapon)
                ),
                "{z} {weapon:?} {:?}",
                frame.events
            );
        }
    }
}

#[test]
fn a_shoulder_is_available_to_the_player_without_dragging_the_aim_across_cover() {
    let mut frame = view("castle", Point::new(976, 2352, 0));
    let mut other = frame.players[0].clone();
    other.id = 1;
    other.spawn(Point::new(1015, 2077, 0), 0);
    let center = aim_at(&other);
    frame.players.push(other);
    let player = &frame.players[0];
    let eye = aim_at(player);
    let exposed = body_target(&frame, eye, center).unwrap();
    assert_ne!(center, exposed);
    for yaw in [0., 0.6, 1.9, 3.2] {
        let camera = Camera {
            center: [eye.x as f32, eye.y as f32, eye.z as f32],
            yaw,
            ..Camera::default()
        };
        for point in [center, exposed] {
            let at = camera.project(point);
            let [x, y] = camera.project(eye);
            assert_eq!(cursor(&frame, player, camera, at, Weapon::Sniper), point);
            let stick = super::super::sticks::target(
                &frame,
                player,
                camera,
                Weapon::Sniper,
                (at[0] - x, at[1] - y),
                1.,
            );
            assert!(stick.distance_squared(point) <= 2, "{point:?} {stick:?}");
        }
    }
}

#[test]
fn mouse_and_stick_obey_the_screen_direction_across_oblique_exposed_targets() {
    for (slug, a, b) in [
        (
            "castle",
            Point::new(1664, 1314, 0),
            Point::new(1664, 1056, 64),
        ),
        (
            "castle",
            Point::new(1392, 336, 48),
            Point::new(1359, 303, 0),
        ),
        (
            "rooftops",
            Point::new(1996, 1560, 106),
            Point::new(1996, 1302, 0),
        ),
        ("mill", Point::new(192, 800, 0), Point::new(96, 704, 63)),
    ] {
        let mut frame = view(slug, a);
        let player = &mut frame.players[0];
        player.weapon = Weapon::Sniper;
        let mut other = player.clone();
        other.id = 1;
        other.spawn(b, 0);
        frame.players.push(other);
        let frame = bulanci_core::arena::net::perspective(&frame, 0).0;
        let actor = &frame.players[0];
        let eye = aim_at(actor);
        let center = aim_at(&frame.players[1]);
        let exposed = body_target(&frame, eye, center).unwrap();
        let weapon = Weapon::Sniper;
        assert_ne!(center.z, exposed.z);
        for yaw in [0., 0.74, 2.1, 3.8, 5.5] {
            let camera = Camera {
                center: [eye.x as f32, eye.y as f32, eye.z as f32],
                yaw,
                ..Camera::default()
            };
            let [x, y] = camera.project(eye);
            for point in [center, exposed] {
                let at = camera.project(point);
                let mouse = cursor(&frame, actor, camera, at, weapon);
                let stick = super::super::sticks::target(
                    &frame,
                    actor,
                    camera,
                    weapon,
                    (at[0] - x, at[1] - y),
                    1.,
                );
                for aim in [mouse, stick] {
                    assert_eq!(
                        aim.z, exposed.z,
                        "{slug} {point:?} yaw {yaw} mouse {mouse:?} stick {stick:?}"
                    );
                    let mut duel = frame.clone();
                    Combat::default().step(
                        &mut duel,
                        &[Command {
                            aim,
                            scoped: true,
                            fire: true,
                            ..Default::default()
                        }],
                    );
                    assert!(
                        !duel.players[1].alive(),
                        "{slug} {point:?} yaw {yaw} mouse {mouse:?} stick {stick:?} {:?}",
                        duel.events
                    );
                }
            }
        }
    }
}

#[test]
fn vampire_elevation_tracks_visible_patrols_without_leaking_hidden_or_fallen_bodies() {
    let mut frame = view("retail_exitus", Point::new(768, 672, 58));
    Combat::default().step(&mut frame, &[Command::default()]);
    let v = &mut frame.interactions.patrols[0];
    v.pos = Point::new(948, 672, 0);
    let target = v.center();
    let flat = aim_at(&frame.players[0]).z;
    both(&frame, target, target.z);
    frame.smokes.push(Smoke {
        pos: Point::new(846, 672, 0),
        expires: frame.tick + SMOKE_TICKS / 2,
    });
    both(&frame, target, flat);
    frame.smokes.clear();
    frame.interactions.patrols[0].action = interactions::patrol::Action::Fall;
    both(&frame, target, flat);
}

#[test]
fn cursor_and_direction_reach_elevated_targets_until_the_hit_resolves() {
    let mut frame = view("retail_bedtime_story", Point::new(600, 680, 0));
    let map = frame.level();
    let body = map.parts.iter().position(|p| p.tag == "nestling").unwrap();
    let branch = usize::from(map.parts[body].supports()[0]);
    let target = map.parts[body].center();
    let flat = aim_at(&frame.players[0]).z;
    both(&frame, target, target.z);
    let mut combat = Combat::default();
    for n in 0..45 {
        frame.tick += 1;
        combat.step(
            &mut frame,
            &[Command {
                aim: target,
                fire: n == 0,
                ..Default::default()
            }],
        );
        if frame.destruction.broken(body) {
            break;
        }
    }
    assert!(frame.destruction.broken(body));
    assert!(!frame.destruction.broken(branch));
    both(&frame, target, flat);
}
