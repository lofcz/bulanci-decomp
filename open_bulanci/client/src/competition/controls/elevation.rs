use super::{aim_at, Actor, Frame, Point, Weapon, RADIUS};
use bulanci_core::arena::combat::{view_range, visible, LIGHT_RADIUS};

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
    let mut sample = |at: Point, radius: i32| {
        let vx = i64::from(at.x - eye.x);
        let vy = i64::from(at.y - eye.y);
        let ahead = vx * dx + vy * dy;
        let sideways = vx * dy - vy * dx;
        if ahead <= 0
            || ahead >= nearest
            || sideways * sideways > length2 * i64::from(radius).pow(2)
            || !visible(frame, eye, at)
        {
            return;
        }
        let axis = |v: i64| ((v * ahead + v.signum() * (length2 / 2)) / length2) as i32;
        aim = Point::new(eye.x + axis(dx), eye.y + axis(dy), at.z);
        nearest = ahead;
    };
    for player in &frame.players {
        if player.alive() && player.visible && !actor.allied(player) {
            sample(aim_at(player), RADIUS);
        }
    }
    for (i, lamp) in frame.map().lights.iter().enumerate() {
        if frame.broken_lights & (1 << i) == 0 {
            sample(lamp.pos, LIGHT_RADIUS);
        }
    }
    aim
}
