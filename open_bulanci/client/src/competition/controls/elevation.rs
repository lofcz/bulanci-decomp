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
    let range2 = i64::from(view_range(weapon)).pow(2);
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
            vertical = cursor[1];
            if point.z != p.z {
                let exposed_y = camera.project(point)[1];
                vertical += exposed_y - cursor[1].clamp(y.min(exposed_y), y.max(exposed_y));
            }
        }
    };
    for other in &frame.players {
        if !actor.allied(other)
            && other.visible
            && other.alive()
            && eye.distance_squared(aim_at(other)) <= range2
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
        let terrain = frame.terrain();
        let start = plane(camera, cursor, actor.pos.z + 192);
        let end = plane(camera, cursor, 0);
        let landing = |from| terrain.trace(from, end).map_or(end, |hit| hit.pos);
        let top = landing(start);
        let above = Point::new(0, 0, 1);
        if top.z > eye.z
            && terrain
                .trace(eye, top + above)
                .is_some_and(|hit| hit.normal.z < 0)
        {
            let below = landing(plane(camera, cursor, eye.z));
            if terrain.clear(eye, below + above) {
                return below;
            }
        }
        return top;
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
    let range = view_range(weapon);
    let screen = camera.map(|view| (view, view.project(eye)));
    let shift = camera.map_or(0, |view| {
        (HEIGHT as f32 * 0.5 / view.pitch.tan())
            .abs()
            .ceil()
            .min(range as f32) as i32
    });
    let depth_margin = i64::from(shift) * (length2.isqrt() + 1);
    let project = |at: Point| {
        let origin = match screen {
            Some((view, cursor)) if at.z != eye.z => plane(view, cursor, at.z),
            _ => eye,
        };
        let vx = i64::from(at.x - origin.x);
        let vy = i64::from(at.y - origin.y);
        let ahead = vx * dx + vy * dy;
        let sideways = vx * dy - vy * dx;
        (origin, ahead, sideways.abs())
    };
    let mut sample = |at: Point, radius: i32, target: Target| {
        if eye.distance_squared(at) > i64::from(range).pow(2) {
            return;
        }
        let center = project(at);
        let (_, depth, offset) = center;
        if depth <= -depth_margin
            || depth >= nearest.saturating_add(depth_margin)
            || offset.pow(2) > length2 * i64::from(radius + shift).pow(2)
        {
            return;
        }
        let Some(point) = target.exposed(frame, eye, at) else {
            return;
        };
        let (origin, ahead, sideways) = if point.z != at.z && camera.is_some() {
            let exposed = project(point);
            if exposed.2 < offset {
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
mod tests;
