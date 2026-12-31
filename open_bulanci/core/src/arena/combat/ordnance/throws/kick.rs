use super::resting;
use crate::arena::{
    combat::{dot, motion::limit_speed, ordnance::GRENADE_RADIUS, scale, RADIUS, SUBPIXEL},
    content::tuning,
    destruction::Terrain,
    Frame, Point, Projectile, Weapon,
};

impl Projectile {
    pub(super) fn ready_to_detonate(self, tick: u32, stopped: bool) -> bool {
        let physics = &tuning().grenade;
        self.expires <= tick
            || (self.weapon == Weapon::Smoke
                && stopped
                && tick
                    >= self
                        .expires
                        .saturating_sub(physics.smoke_fuse_ticks - physics.fuse_ticks))
    }

    fn redirected(&self, map: Terrain<'_>, from: Point, path: Point) -> Option<Point> {
        let offset = self.pos - from;
        let gap = Point::new(offset.x, offset.y, 0);
        let horizontal = Point::new(path.x, path.y, 0);
        let length = dot(horizontal, horizontal);
        let along = dot(horizontal, gap);
        if along <= 0 {
            return None;
        }
        let foot = from + scale(path, along.min(length), length);
        let contact = Point::new(foot.x, foot.y, self.pos.z);
        let reach = RADIUS + GRENADE_RADIUS;
        if contact.distance_squared(self.pos) > i64::from(reach).pow(2)
            || (self.pos.z - GRENADE_RADIUS - foot.z).abs() > GRENADE_RADIUS
            || resting(map, self).is_none()
            || !map.clear(contact, self.pos)
        {
            return None;
        }
        let settings = tuning();
        let physics = &settings.grenade;
        let momentum = scale(
            gap,
            along * i64::from(SUBPIXEL) * physics.kick_percent,
            100 * dot(gap, gap),
        );

        let carry = i64::from(settings.movement.run_speed) * physics.carry_percent / 100;
        let mut velocity = limit_speed(momentum, physics.speed + carry as i32);
        let speed = dot(velocity, velocity).isqrt();
        if speed <= i64::from(physics.sleep_speed) {
            return None;
        }
        velocity.z = (speed * physics.kick_lift_percent / 100) as i32;
        Some(velocity)
    }

    pub(in crate::arena::combat) fn kicks(
        frame: &Frame,
        from: Point,
        to: Point,
    ) -> Vec<(usize, Point)> {
        let path = to - from;
        if path.x == 0 && path.y == 0 {
            return Vec::new();
        }
        let terrain = frame.terrain();
        frame
            .ordnance
            .iter()
            .enumerate()
            .filter_map(|(i, p)| {
                if p.velocity != Point::default()
                    || !matches!(p.weapon, Weapon::Flash | Weapon::Smoke | Weapon::Explosive)
                    || p.ready_to_detonate(frame.tick, true)
                {
                    return None;
                }
                p.redirected(terrain, from, path)
                    .map(|velocity| (i, velocity))
            })
            .collect()
    }
}
