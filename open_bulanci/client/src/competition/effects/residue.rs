use super::super::world::{Decal, Finish};
use super::history::{Cue, Mark};
use super::{offset, scaled, tint, unit, View};
use bulanci_core::arena::{destruction::Impact, Frame, Point, Weapon, HZ};
use std::collections::VecDeque;

const KEEP: u32 = 6 * HZ;
const LIMIT: usize = 16384;
const BERRY: [u8; 3] = [174, 14, 24];

struct Scar {
    tick: u32,
    round: u16,
    cover: Option<u16>,
    ink: Decal,
    delay: u32,
}

#[derive(Default)]
pub(super) struct Residue(VecDeque<Scar>);

impl Residue {
    pub fn prune(&mut self, since: u32) {
        while self.0.front().is_some_and(|scar| scar.tick < since) {
            self.0.pop_front();
        }
    }

    pub fn observe(&mut self, frame: &Frame, mark: Mark) {
        let age_seed = mark.seed();
        let mut stamp = |ink, cover, delay| {
            if self.0.len() >= LIMIT {
                self.0.pop_front();
            }
            self.0.push_back(Scar {
                tick: mark.tick,
                round: mark.round,
                cover,
                ink,
                delay,
            });
        };
        let terrain = frame.terrain();
        let mut settle = |origin: Point, offset: Point, radius: f32, finish, ink, delay| {
            let to = origin + offset;
            let below = Point {
                z: terrain.floor(to) - 1,
                ..to
            };
            let Some(hit) = terrain.trace(origin, below) else {
                return;
            };
            let cover = terrain.breach(origin, below).map(|id| id as u16);
            let normal = if hit.normal == Point::default() {
                Point::new(0, 0, 1)
            } else {
                hit.normal
            };
            stamp(
                Decal {
                    pos: hit.pos,
                    normal,
                    radius,
                    rotation: age_seed + radius * 0.17,
                    finish,
                    tint: ink,
                },
                cover,
                delay,
            );
        };
        match mark.cue {
            Cue::Impact(Impact {
                pos,
                normal,
                material,
                energy,
                part,
                broken: false,
            }) => {
                let (finish, color) = Finish::for_material(material);
                let caliber = f32::from(energy).sqrt();
                let radius = match finish {
                    Finish::Fracture => 9. + caliber * 1.6,
                    Finish::Splinter | Finish::Rip => 5. + caliber * 0.91,
                    _ => 2.8 + caliber * 0.53,
                };
                stamp(
                    Decal {
                        pos,
                        normal,
                        radius,
                        rotation: age_seed,
                        finish,
                        tint: tint(color, 0.96),
                    },
                    part,
                    0,
                );
            }
            Cue::Blast(weapon, bomb) if !matches!(weapon, Weapon::Flash | Weapon::Smoke) => {
                let radius = if bomb {
                    87.
                } else {
                    match weapon {
                        Weapon::Mine => 35.,
                        Weapon::Rocket => 50.,
                        _ => 57.,
                    }
                };
                settle(
                    mark.pos,
                    Point::default(),
                    radius,
                    Finish::Scorch,
                    tint([34, 19, 21], 0.84),
                    0,
                );
            }
            Cue::Hurt(_, damage, direction) => {
                let amount = f32::from(damage).sqrt();
                let spray = scaled(direction, 6. + 2.8 * amount);
                let flow = Point { z: 0, ..spray };
                settle(
                    mark.pos,
                    flow,
                    5. + 0.93 * amount,
                    Finish::Blood,
                    tint(BERRY, 0.83),
                    7,
                );
                for i in 0..3 {
                    let (s, c) = (age_seed + 2.4 * i as f32).sin_cos();
                    let reach = amount + 2.5 * i as f32;
                    let shift = offset(flow, c * reach, s * reach, 0.);
                    settle(
                        mark.pos,
                        shift,
                        3. + amount * 0.17,
                        Finish::Blood,
                        tint(BERRY, 0.89),
                        8 + i,
                    );
                }
            }
            Cue::Death { .. } => {
                let origin = mark.pos + Point::new(0, 0, 10);
                settle(
                    origin,
                    Point::default(),
                    28.,
                    Finish::Blood,
                    tint([148, 9, 20], 0.94),
                    1,
                );
            }
            _ => {}
        }
    }

    pub fn draw(&self, view: &mut View<'_>, frame: &Frame) {
        let start = frame.tick.saturating_sub(KEEP);
        let first = self.0.partition_point(|s| s.tick < start);
        let end = self.0.partition_point(|s| s.tick <= frame.tick);
        let mut budget = 768;
        for scar in self.0.range(first..end).rev() {
            if scar.round != frame.round
                || scar
                    .cover
                    .is_some_and(|id| frame.destruction.broken(id as usize))
            {
                continue;
            }
            let age = frame.tick - scar.tick;
            let mut ink = scar.ink;
            if age < scar.delay
                || ink.radius * view.camera.zoom < 1.3
                || !view.near(ink.pos, ink.radius)
            {
                continue;
            }
            let fade = unit(KEEP - age, HZ);
            ink.tint.a = (f32::from(ink.tint.a) * fade).round() as u8;
            if ink.finish == Finish::Blood {
                ink.radius *= 0.42 + 0.58 * unit(age - scar.delay, 12).sqrt();
            }
            view.scene.decal(ink);
            budget -= 1;
            if budget == 0 {
                break;
            }
        }
    }
}

impl Mark {
    pub fn seed(self) -> f32 {
        (self.tick % HZ) as f32 + (self.pos.x * 3 + self.pos.y) as f32 * 0.17
    }
}
