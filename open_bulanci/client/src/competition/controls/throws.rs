use super::{Actor, Camera, Controls, Frame, Point, Weapon};
use crate::competition::world::{Decal, Finish, Scene};
use crate::gfx::{Canvas, Color};
use bulanci_core::arena::combat::{throw_preview, Combat};

#[cfg(all(test, not(target_arch = "wasm32")))]
mod render;

fn arc(scene: &mut Scene, camera: Camera, path: &[Point], tint: Color) {
    let zoom = camera.zoom;
    let width = (1.9 / zoom).clamp(0.7, 3.8);
    let mut distance = 0.;
    let spacing = 12.;
    for span in path.windows(2) {
        let [a, b] = [span[0], span[1]];
        let [x, y] = camera.project(a);
        let [u, v] = camera.project(b);
        let length = (u - x).hypot(v - y);
        if length < 0.1 {
            continue;
        }
        let axis = |p: i32, q: i32, t: f32| p + ((q - p) as f32 * t / length).round() as i32;
        let at = |t: f32| Point::new(axis(a.x, b.x, t), axis(a.y, b.y, t), axis(a.z, b.z, t));
        let mut start = 0.;
        while start < length {
            let phase = (distance + start) % spacing;
            let visible = phase < 7.;
            let end = (start + if visible { 7. - phase } else { spacing - phase }).min(length);
            if visible && end > start {
                scene.streak(at(start), at(end), width, tint);
            }
            start = end.max(start + 0.01);
        }
        distance += length;
    }
}

impl Controls {
    pub(super) fn trajectory(&self, canvas: &mut Canvas, frame: &Frame, actor: &Actor) {
        let Some(scene) = &mut canvas.world else {
            return;
        };
        let tint = match actor.weapon {
            Weapon::Flash => Color::new(255, 215, 95, 232),
            Weapon::Smoke => Color::new(110, 225, 255, 232),
            Weapon::Explosive => Color::new(255, 89, 65, 232),
            _ => return,
        };
        if actor.flash_until > frame.tick || actor.fire_ready > frame.tick + 1 {
            return;
        }
        let aim = self.target(frame, actor);
        let mut release = actor.clone();
        let mut cmd = self.pending();
        cmd.fire = false;
        cmd.aim = aim;
        Combat::predict(frame, &mut release, cmd);
        let Some(guide) = throw_preview(frame, &release, aim) else {
            return;
        };
        arc(scene, self.camera, &guide.path, tint);
        let width = (3.8 / self.camera.zoom).clamp(1.7, 6.);
        for &at in &guide.contacts {
            if at.distance_squared(guide.landing) > 14 * 14 {
                scene.streak(
                    at - Point::new(0, 0, 2),
                    at + Point::new(0, 0, 3),
                    width,
                    Color::WHITE,
                );
            }
        }
        if guide.normal.z > 0 {
            let normal = guide.normal;
            let surface =
                guide.landing - Point::new(normal.x.signum() * 2, normal.y.signum() * 2, 2);
            scene.decal(Decal {
                pos: surface,
                normal,
                radius: 20.,
                rotation: 0.,
                finish: Finish::Target,
                tint,
            });
        } else {
            let at = guide.landing;
            let cross = Point::new(0, 0, 5);
            scene.streak(at - cross, at + cross, width, tint);
        }
    }
}
