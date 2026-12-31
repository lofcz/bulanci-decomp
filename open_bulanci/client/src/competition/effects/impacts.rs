use super::super::world::Finish;
use super::{center, offset, scaled, tint, unit, Brush, View};
use bulanci_core::arena::{
    destruction::{Fragment, Impact},
    Frame, Point,
};

const INCANDESCENT: [u8; 3] = [255, 237, 157];

fn around(axis: [f32; 3], angle: f32) -> [f32; 4] {
    let (s, c) = (angle * 0.5).sin_cos();
    [axis[0] * s, axis[1] * s, axis[2] * s, c]
}

impl View<'_> {
    pub(super) fn impact(&mut self, frame: &Frame, hit: Impact, seed: f32, age: u32) {
        if hit.broken
            && hit
                .part
                .is_some_and(|id| !frame.destruction.shattered(usize::from(id)))
        {
            return;
        }
        let spark = hit.pos + scaled(hit.normal, 2.);
        let (finish, pigment) = Finish::for_material(hit.material);
        let power = (f32::from(hit.energy) / 34.).sqrt().clamp(0.55, 2.);
        let brittle = finish == Finish::Fracture;
        let hard = brittle || finish == Finish::Dent;
        if age < 5 && hard {
            let glow = 1. - unit(age, 5);
            let ink = if brittle {
                [159, 231, 255]
            } else {
                INCANDESCENT
            };
            self.glow(spark, 30. * power, ink, glow);
            if hit.broken || hit.energy > 48 {
                self.scene.light(spark, ink, 91. * power, glow * 0.92);
            }
        }
        if self.camera.zoom < 0.24 {
            return;
        }
        let t = age as f32;
        let outward = scaled(hit.normal, 7.);
        if age < 18 && !hard {
            let dust = 1. - unit(age, 18);
            let center =
                spark + scaled(outward, 12. * (1. - dust)) + Point::new(0, 0, (t * 0.68) as i32);
            let factor = if hit.broken { 1.8 } else { 1. };
            let size = factor * power * (11. + t * 1.3);
            let powder = pigment.map(|value| value.saturating_add(32));
            self.dab(
                Brush::Dust,
                center,
                size,
                size * 0.91,
                tint(powder, dust * 0.56),
            );
        }
        let foliage = hit
            .part
            .filter(|_| hit.broken && finish == Finish::Leaves)
            .and_then(|id| frame.map().parts.get(usize::from(id)));
        let count = if let Some(part) = foliage {
            let span = part.max - part.min;
            ((span.x + span.y) / 13).clamp(6, 32) as u32
        } else if hard {
            8
        } else if hit.broken {
            6
        } else {
            3
        };
        let [nx, ny, nz] = center(outward).map(|c| c / 7.);
        let terrain = frame.terrain();
        for i in 0..count {
            let a = seed + i as f32 * 2.39;
            let (s, c) = a.sin_cos();
            let speed = power * (0.78 + 0.36 * (a * 1.67).cos()) * if hard { 2.8 } else { 1.68 };
            let lift = 1.27 + (a * 3.125).sin();
            let start = foliage.map_or(spark, |part| {
                let [w, h, z] = center(part.max - part.min);
                let radius = (a * 3.1).cos() * 0.16 + 0.29;
                offset(
                    part.center() - Point::new(0, 0, (part.min.z - hit.pos.z).max(0)),
                    w * c * radius,
                    h * s * radius,
                    z * 0.4 * (a * 1.72).sin(),
                )
            });
            let at = |time: f32| {
                let along = time * speed;
                offset(
                    start,
                    (c + nx * 1.26) * along,
                    (s + ny * 1.26) * along,
                    (nz * speed + lift - 0.09 * time) * time,
                )
            };
            let pos = at(t + 0.68);
            if !terrain.clear(start, pos) {
                continue;
            }
            if hard {
                let fade = 1. - unit(age, 11 + i % 6);
                if fade <= 0. {
                    continue;
                }
                let color = if brittle {
                    [169, 225, 249]
                } else {
                    [255, 128, 33]
                };
                self.scene
                    .streak(at((t - 1.42).max(0.)), pos, 1.48, tint(color, fade));
                self.dab(Brush::Chip, pos, 2.1, 2.1, tint(INCANDESCENT, fade));
            } else if finish == Finish::Rip {
                self.tumble(
                    Brush::Feather,
                    pos,
                    [6., 7.],
                    tint(pigment, 1. - unit(age, 28)),
                    a + t * (0.13 + 0.18 * c),
                );
            } else {
                let half = match finish {
                    Finish::Splinter => [2.7, 0.82, 0.55],
                    Finish::Leaves => [5.6, 3.7, 0.55],
                    _ => [1.4, 1.11, 0.82],
                };
                self.scene.fragment(Fragment {
                    id: seed.to_bits().rotate_left(11) ^ i,
                    pos: center(pos),
                    rotation: around([0.6 * c, 0.6 * s, 0.8], a + t * (s + 2.) * 0.16),
                    half: half.map(|v| v * power),
                    material: hit.material,
                    life: 1. - unit(age, 28),
                });
            }
        }
    }

    pub(super) fn spray(
        &mut self,
        frame: &Frame,
        pos: Point,
        incoming: Point,
        seed: f32,
        age: u32,
        damage: u8,
    ) {
        if age >= 17 || self.camera.zoom < 0.24 {
            return;
        }
        let energy = f32::from(damage).sqrt();
        let [dx, dy, _] = center(scaled(incoming, 7. + energy * 3.));
        let axis = dy.atan2(dx);
        let terrain = frame.terrain();
        let count = 3 + usize::from(damage) / 13;
        for i in 0..count {
            let a = seed + i as f32 * 2.39;
            let turn = axis + a.sin() * 1.08;
            let (s, c) = turn.sin_cos();
            let speed = (1.34 + energy * 0.25) * (1. + 0.58 * (a * 1.67).cos());
            let life = 9 + i as u32 % 8;
            let t = unit(age + 1, life);
            if t >= 1. {
                continue;
            }
            let at = |time: f32| {
                let drift = speed * time * life as f32 * (1. - time * 0.42);
                let rise = time * (1. - time) * (12. + energy * 2. + 6. * c);
                offset(pos, c * drift, s * drift, rise - 16. * time * time)
            };
            let end = at(t);
            if !terrain.clear(pos, end) {
                continue;
            }
            let size = 1.6 + 1.6 * c.abs() + 0.1 * energy;
            let ink = tint([171, 12, 22], 1. - t * t * 0.78);
            self.scene
                .droplet(at((t - 0.21).max(0.)), end, size * 1.35, ink);
        }
    }
}
