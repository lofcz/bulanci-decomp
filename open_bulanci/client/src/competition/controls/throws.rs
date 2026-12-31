use super::{Actor, Camera, Controls, Frame, Point, Weapon};
use crate::competition::world::{Decal, Finish, Scene};
use crate::gfx::{Canvas, Color};
use bulanci_core::arena::combat::{throw_preview, Combat, ThrowPreview, HEIGHT};

#[cfg(all(test, not(target_arch = "wasm32")))]
mod render;

fn arc(scene: &mut Scene, camera: Camera, path: &[Point], tint: Color) {
    let zoom = camera.zoom;
    let width = (2.3 / zoom).clamp(0.7, 3.8);
    let mut remaining = 7.;
    let mut visible = true;
    for span in path.windows(2) {
        let [a, b] = [span[0], span[1]];
        let [x, y] = camera.project(a);
        let [u, v] = camera.project(b);
        let length = (u - x).hypot(v - y);
        if length < 0.1 {
            continue;
        }
        let axis = |p: i32, q: i32, t: f32| p as f32 + (q - p) as f32 * t / length;
        let at = |t: f32| [axis(a.x, b.x, t), axis(a.y, b.y, t), axis(a.z, b.z, t)];
        let mut start = 0.;
        while start < length {
            let end = (start + remaining).min(length);
            if visible {
                scene.streak_f32(at(start), at(end), width, tint);
            }
            if length - start >= remaining {
                visible = !visible;
                remaining = if visible { 7. } else { 5. };
            } else {
                remaining -= length - start;
            }
            start = end;
        }
    }
}

impl Controls {
    fn throw_guide(&self, frame: &Frame, actor: &Actor) -> Option<ThrowPreview> {
        let mut next = frame.clone();
        next.tick += 1;
        let mut release = actor.clone();
        let mut cmd = self.pending();
        cmd.fire = false;
        cmd.aim = self.target(frame, actor);
        Combat::predict(&next, &mut release, cmd);
        throw_preview(frame, &release, release.aim)
    }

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
        let Some(guide) = self.throw_guide(frame, actor) else {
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
            let radius = 20.;
            scene.decal(Decal {
                pos: guide.surface(),
                normal: guide.normal,
                radius,
                rotation: 0.,
                finish: Finish::Target,
                tint,
            });
            let top = guide.landing + Point::new(0, 0, HEIGHT);
            let mut edge = self.camera.project(guide.landing);
            edge[1] += radius * self.camera.zoom;
            let [x, y] = self.camera.unproject(edge, top.z as f32);
            let near = Point::new(x.round() as i32, y.round() as i32, top.z);
            let terrain = frame.terrain();
            if !terrain.clear(guide.landing, near) && terrain.clear(guide.landing, top) {
                let pin = top - Point::new(0, 0, 4);
                scene.streak(guide.landing, pin, width * 0.4, Color { a: 145, ..tint });
                scene.streak(pin, top, width * 1.25, tint);
            }
        } else {
            let at = guide.landing;
            let cross = Point::new(0, 0, 5);
            scene.streak(at - cross, at + cross, width, tint);
        }
    }
}
