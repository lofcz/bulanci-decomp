use super::{aim_at, plane, Actor, Camera, Frame, Point, Weapon, HEIGHT, RADIUS};
use bulanci_core::arena::combat::{body_target, view_range, visible, LIGHT_RADIUS};
use bulanci_core::arena::interactions;

enum Target {
    Player,
    Landmark(Option<u16>),
}

impl Target {
    fn exposed(self, frame: &Frame, eye: Point, at: Point) -> Option<Point> {
        match self {
            Self::Player => body_target(frame, eye, at),
            Self::Landmark(part) => exposed(frame, eye, at, part).then_some(at),
        }
    }
}

pub(super) fn cursor(
    frame: &Frame,
    actor: &Actor,
    camera: Camera,
    cursor: [f32; 2],
    weapon: Weapon,
) -> Point {
    let eye = aim_at(actor);
    let mut height = eye.z;
    let mut vertical = cursor[1];
    let mut best = f32::MAX;
    let mut sample = |p: Point, r: f32, target: Target| {
        let [x, y] = camera.project(p);
        let d = (cursor[0] - x).powi(2) + (cursor[1] - y).powi(2);
        if d <= (camera.zoom * r).powi(2) && d < best && actor.flash_until <= frame.tick {
            let Some(point) = target.exposed(frame, eye, p) else {
                return;
            };
            best = d;
            height = point.z;
            let exposed_y = camera.project(point)[1];
            vertical = cursor[1] + exposed_y - cursor[1].clamp(y.min(exposed_y), y.max(exposed_y));
        }
    };
    for other in &frame.players {
        if !actor.allied(other)
            && other.visible
            && other.alive()
            && eye.distance_squared(aim_at(other)) <= i64::from(view_range(weapon)).pow(2)
        {
            sample(
                aim_at(other),
                (HEIGHT / 2 + RADIUS / 3) as f32,
                Target::Player,
            );
        }
    }
    for (i, lamp) in frame.map().lights.iter().enumerate() {
        if frame.broken_lights & (1 << i) == 0 {
            sample(lamp.pos, 10., Target::Landmark(None));
        }
    }

    landmarks(frame, |point, radius, part| {
        sample(point, radius as f32, Target::Landmark(part))
    });
    if best == f32::MAX && matches!(weapon, Weapon::Explosive | Weapon::Flash | Weapon::Smoke) {
        let start = plane(camera, cursor, actor.pos.z + 192);
        let end = plane(camera, cursor, 0);
        return frame.terrain().trace(start, end).map_or(end, |hit| hit.pos);
    }
    plane(camera, [cursor[0], vertical], height)
}

pub(super) fn exposed(frame: &Frame, from: Point, pos: Point, part: Option<u16>) -> bool {
    part.map_or_else(
        || visible(frame, from, pos),
        |id| interactions::exposed(frame, from, id),
    )
}

pub(super) fn landmarks(frame: &Frame, mut sample: impl FnMut(Point, i32, Option<u16>)) {
    for v in &frame.interactions.patrols {
        if v.alive() && v.opacity(frame.tick) > 0 {
            sample(v.center(), RADIUS, None);
        }
    }
    let map = frame.map();
    for track in &map.interactions.animations {
        let Some(id) = track.part.filter(|_| !track.on_break) else {
            continue;
        };
        if track
            .sample(
                frame.tick,
                frame.seed,
                &frame.interactions,
                &frame.destruction,
            )
            .is_none()
        {
            continue;
        }
        let part = &map.parts[usize::from(id)];
        let size = part.max - part.min;
        sample(
            part.center(),
            (size.x.min(size.y) / 2).min(RADIUS * 2),
            Some(id),
        );
    }
}

pub(super) fn along(frame: &Frame, actor: &Actor, dir: Point, weapon: Weapon) -> Point {
    along_view(frame, actor, dir, weapon, None)
}

pub(super) fn along_view(
    frame: &Frame,
    actor: &Actor,
    dir: Point,
    weapon: Weapon,
    camera: Option<Camera>,
) -> Point {
    let eye = aim_at(actor);
    let mut aim = eye + dir;
    if matches!(
        weapon,
        Weapon::Flash | Weapon::Smoke | Weapon::Explosive | Weapon::Mine | Weapon::Detonator
    ) {
        return aim;
    }
    let dx = i64::from(dir.x);
    let dy = i64::from(dir.y);
    let length2 = dx * dx + dy * dy;
    if length2 == 0 || actor.flash_until > frame.tick {
        return aim;
    }
    let mut nearest = i64::MAX;
    let shift = camera.map_or(0, |view| {
        (HEIGHT as f32 * 0.5 / view.pitch.tan()).abs().ceil() as i32
    });
    let project = |at: Point| {
        let origin = camera.map_or(eye, |view| plane(view, view.project(eye), at.z));
        let vx = i64::from(at.x - origin.x);
        let vy = i64::from(at.y - origin.y);
        let ahead = vx * dx + vy * dy;
        let sideways = vx * dy - vy * dx;
        (origin, ahead, sideways.abs())
    };
    let mut sample = |at: Point, radius: i32, target: Target| {
        if eye.distance_squared(at) > i64::from(view_range(weapon)).pow(2) {
            return;
        }
        let center = project(at);
        if center.2.pow(2) > length2 * i64::from(radius + shift).pow(2) {
            return;
        }
        let Some(point) = target.exposed(frame, eye, at) else {
            return;
        };
        let (origin, ahead, sideways) = if point.z != at.z && camera.is_some() {
            let exposed = project(point);
            if exposed.2 < center.2 {
                exposed
            } else {
                center
            }
        } else {
            center
        };
        if ahead <= 0 || ahead >= nearest || sideways.pow(2) > length2 * i64::from(radius).pow(2) {
            return;
        }
        let axis = |v: i64| ((v * ahead + v.signum() * (length2 / 2)) / length2) as i32;
        aim = Point::new(origin.x + axis(dx), origin.y + axis(dy), point.z);
        nearest = ahead;
    };
    for player in &frame.players {
        if player.alive() && player.visible && !actor.allied(player) {
            sample(aim_at(player), RADIUS, Target::Player);
        }
    }
    for (i, lamp) in frame.map().lights.iter().enumerate() {
        if frame.broken_lights & (1 << i) == 0 {
            sample(lamp.pos, LIGHT_RADIUS, Target::Landmark(None));
        }
    }
    landmarks(frame, |p, r, id| sample(p, r, Target::Landmark(id)));
    aim
}

#[cfg(test)]
mod tests {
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
}
