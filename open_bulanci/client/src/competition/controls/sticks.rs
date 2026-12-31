use super::*;
use bulanci_core::arena::combat::throw_range;

pub(super) fn throwable(weapon: Weapon) -> bool {
    matches!(weapon, Weapon::Flash | Weapon::Smoke | Weapon::Explosive)
}

fn heading(camera: Camera, x: f32, y: f32) -> [f32; 2] {
    let (s, c) = camera.yaw.sin_cos();
    let y = y / camera.pitch.sin().max(f32::EPSILON);
    let length = x.hypot(y).max(f32::EPSILON);
    [(x * c - y * s) / length, (x * s + y * c) / length]
}

pub(super) fn movement(camera: Camera, x: i8, y: i8) -> (i8, i8) {
    let [x, y] = heading(camera, x.into(), y.into());
    let axis = |n: f32| (n * i16::MAX as f32).round() as i16;
    Command::direction(axis(x), axis(y))
}

pub(super) fn target(
    frame: &Frame,
    actor: &Actor,
    camera: Camera,
    weapon: Weapon,
    (x, y): (f32, f32),
    pull: f32,
) -> Point {
    let [x, y] = heading(camera, x, y);
    let delta =
        |length: f32| Point::new((x * length).round() as i32, (y * length).round() as i32, 0);
    if throwable(weapon) {
        let far = throw_range();
        let near = (RADIUS * 2).min(far);
        let point = actor.pos + delta(near as f32 + pull * (far - near) as f32);
        return aim(frame, actor, camera, camera.project(point), weapon);
    }
    let range = if weapon == Weapon::Sniper {
        SNIPER_RANGE as f32
    } else {
        260.
    };
    elevation::along_view(frame, actor, delta(range), weapon, Some(camera))
}

impl Controls {
    pub(super) fn stick_reticle(&mut self, actor: &Actor) {
        let weapon = select(actor, &self.command);
        let scoped = self.steering && weapon == Weapon::Sniper && self.scoped;
        let aim = if scoped {
            self.sight.cover.unwrap_or(self.command.aim)
        } else {
            self.command.aim
        };
        let target = self.camera.project(aim);
        if throwable(weapon) {
            self.reticle = target;
            return;
        }
        let [x, y] = self.camera.project(aim_at(actor));
        let (dx, dy) = (target[0] - x, target[1] - y);
        let distance = dx.hypot(dy).max(1.);
        let range = if scoped {
            if (target[0] - 400.).abs() <= 132. && (target[1] - 300.).abs() <= 124. {
                self.reticle = target;
                return;
            }
            let at_center = ((400. - x) * dx + (300. - y) * dy) / distance;
            at_center.max(120.)
        } else {
            138.
        };
        let fraction = (range / distance).min(1.);
        self.reticle = [x + dx * fraction, y + dy * fraction];
    }

    pub(super) fn track_scope(&mut self, frame: &Frame, eye: Point, dt: Duration, blend: f32) {
        let aim = self.command.aim;
        self.camera.zoom += ((self.zoom * 2.35).min(4.5) - self.camera.zoom) * blend;
        if self.sight.pan_along(frame, &mut self.camera, eye, aim, dt) {
            self.keep_in_view(frame, eye, Some(self.sight.cover.unwrap_or(aim)));
        }
    }

    pub(super) fn track_throw(&mut self, frame: &Frame, eye: Point, blend: f32) {
        self.sight.reset();
        let delta = self.command.aim - eye;
        let x = delta.x as f32;
        let y = delta.y as f32;
        let zoom = self
            .zoom
            .min(398. / x.abs().max(1.))
            .min(308. / y.abs().max(1.));
        self.camera.zoom += (zoom.max(ZOOM_LIMITS[0]) - self.camera.zoom) * blend;
        let midpoint = [eye.x as f32 + x * 0.5, eye.y as f32 + y * 0.5, eye.z as f32];
        for (axis, target) in self.camera.center.iter_mut().zip(midpoint) {
            *axis += (target - *axis) * blend;
        }
        self.keep_in_view(frame, eye, None);
    }
}
