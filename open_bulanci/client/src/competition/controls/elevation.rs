use super::{aim_at, plane, Actor, Camera, Frame, Point, Weapon, HEIGHT, RADIUS};
use bulanci_core::arena::combat::{view_range, visible, LIGHT_RADIUS};
use bulanci_core::arena::interactions;

pub(super) fn cursor(
    frame: &Frame,
    actor: &Actor,
    camera: Camera,
    cursor: [f32; 2],
    weapon: Weapon,
) -> Point {
    let eye = aim_at(actor);
    let mut height = eye.z;
    let mut best = f32::MAX;
    let mut sample = |p: Point, r: f32, part| {
        let [x, y] = camera.project(p);
        let d = (cursor[0] - x).powi(2) + (cursor[1] - y).powi(2);
        if d <= (camera.zoom * r).powi(2)
            && d < best
            && actor.flash_until <= frame.tick
            && exposed(frame, eye, p, part)
        {
            best = d;
            height = p.z;
        }
    };
    for other in &frame.players {
        if !actor.allied(other) && other.visible && other.alive() {
            sample(aim_at(other), (HEIGHT / 2 + RADIUS / 3) as f32, None);
        }
    }
    for (i, lamp) in frame.map().lights.iter().enumerate() {
        if frame.broken_lights & (1 << i) == 0 {
            sample(lamp.pos, 10., None);
        }
    }

    landmarks(frame, |point, radius, part| {
        sample(point, radius as f32, part)
    });
    if best == f32::MAX && matches!(weapon, Weapon::Explosive | Weapon::Flash | Weapon::Smoke) {
        let start = plane(camera, cursor, actor.pos.z + 192);
        let end = plane(camera, cursor, 0);
        return frame.terrain().trace(start, end).map_or(end, |hit| hit.pos);
    }
    plane(camera, cursor, height)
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
    let mut nearest = length2.isqrt() * i64::from(view_range(weapon));
    let mut sample = |at: Point, radius: i32, part| {
        let vx = i64::from(at.x - eye.x);
        let vy = i64::from(at.y - eye.y);
        let ahead = vx * dx + vy * dy;
        let sideways = vx * dy - vy * dx;
        if ahead <= 0
            || ahead >= nearest
            || sideways * sideways > length2 * i64::from(radius).pow(2)
            || !exposed(frame, eye, at, part)
        {
            return;
        }
        let axis = |v: i64| ((v * ahead + v.signum() * (length2 / 2)) / length2) as i32;
        aim = Point::new(eye.x + axis(dx), eye.y + axis(dy), at.z);
        nearest = ahead;
    };
    for player in &frame.players {
        if player.alive() && player.visible && !actor.allied(player) {
            sample(aim_at(player), RADIUS, None);
        }
    }
    for (i, lamp) in frame.map().lights.iter().enumerate() {
        if frame.broken_lights & (1 << i) == 0 {
            sample(lamp.pos, LIGHT_RADIUS, None);
        }
    }
    landmarks(frame, sample);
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
