use super::{castle::ASHLAR, models, Builder, Paint, Vec3, CELL};
use bulanci_core::arena::{
    map::{Map, Material, Theme},
    Point,
};
use std::f32::consts::TAU;

const CANAL: u32 = 21;
const WOODLAND: u32 = 22;
const HORIZON: f32 = 16384.;
struct Bank {
    start: [f32; 2],
    axis: [f32; 2],
    length: f32,
}

impl Bank {
    fn at(&self, u: f32, v: f32, z: f32) -> Vec3 {
        let [x, y] = self.axis;
        [
            self.start[0] + x * u - y * v,
            self.start[1] + y * u + x * v,
            z,
        ]
    }

    fn block(&self, mesh: &mut Builder, lo: Vec3, hi: Vec3, paint: Paint) {
        let a = self.at(lo[0], lo[1], lo[2]);
        let b = self.at(hi[0], hi[1], hi[2]);
        let min = std::array::from_fn(|i| a[i].min(b[i]));
        let max = std::array::from_fn(|i| a[i].max(b[i]));
        mesh.block(min, max, paint, 1.8);
    }

    fn sector(&self, u: f32, v: f32) -> (i32, i32) {
        let [x, y, _] = self.at(u, v, 0.);
        ((x as i32).div_euclid(CELL), (y as i32).div_euclid(CELL))
    }
}

pub(super) struct Variation(pub(super) u32);

impl Variation {
    fn next(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0
    }

    pub(super) fn range(&mut self, min: f32, max: f32) -> f32 {
        min + (max - min) * ((self.next() >> 8) as f32 / 16_777_216.)
    }
}

impl Builder {
    pub(super) fn outskirts(&mut self, map: &Map) {
        let w = map.width as f32;
        let h = map.height as f32;
        let mut rng = Variation(1 + u32::from(map.id));
        let borders = [
            Bank {
                start: [w, 0.],
                axis: [-1., 0.],
                length: w,
            },
            Bank {
                start: [w, h],
                axis: [0., -1.],
                length: h,
            },
            Bank {
                start: [0., h],
                axis: [1., 0.],
                length: w,
            },
            Bank {
                start: [0., 0.],
                axis: [0., 1.],
                length: h,
            },
        ];
        for edge in borders {
            let surface = match map.theme {
                Theme::Castle => Paint {
                    surface: CANAL,
                    color: [46, 59, 135],
                    period: 1.,
                },
                Theme::Mill => Paint {
                    surface: CANAL,
                    color: [55, 81, 123],
                    period: 1.,
                },
                Theme::Grove => Paint {
                    surface: WOODLAND,
                    color: [53, 116, 46],
                    period: 1.,
                },
                Theme::Fair => Paint {
                    surface: CANAL,
                    color: [55, 142, 147],
                    period: 1.,
                },
            };
            self.add(edge.sector(0., HORIZON), |mesh| {
                mesh.face(
                    [
                        edge.at(0., 0., -16.),
                        edge.at(edge.length, 0., -16.),
                        edge.at(edge.length + HORIZON, HORIZON, -16.),
                        edge.at(-HORIZON, HORIZON, -16.),
                    ],
                    surface,
                    1.,
                );
            });
            self.border(&edge, map.theme);
            if map.theme == Theme::Grove {
                self.forest(&edge, &mut rng);
            } else if map.theme == Theme::Castle {
                self.moat(&edge, &mut rng);
            } else {
                self.district(&edge, map.theme, &mut rng);
            }
        }
        if map.theme == Theme::Grove {
            self.meadow(map, &mut rng);
        }
    }

    fn border(&mut self, edge: &Bank, theme: Theme) {
        let (body, cap) = match theme {
            Theme::Mill => (Material::Brick, Material::Steel),
            Theme::Grove => (Material::Timber, Material::Timber),
            Theme::Fair => (Material::Stone, Material::Tile),
            Theme::Castle => (Material::Stone, Material::Steel),
        };
        let count = (edge.length / 116.).round();
        let stride = edge.length / count;
        for i in 0..count as usize {
            let at = i as f32 * stride;
            self.add(edge.sector(at, 0.), |m| {
                edge.block(m, [at, 0., -37.], [at + stride, 14., 8.], Paint::tile(body));
                edge.block(m, [at, 0., 8.], [at + stride, 15., 11.], Paint::tile(cap));
                edge.block(
                    m,
                    [at - 8., 0., -37.],
                    [at + 8., 17., 18.],
                    Paint::tile(body),
                );
                edge.block(m, [at - 9., 0., 18.], [at + 9., 18., 22.], Paint::tile(cap));
            });
        }
    }

    fn moat(&mut self, edge: &Bank, rng: &mut Variation) {
        let count = (edge.length / 441.).round() as i32;
        let span = edge.length / count as f32;
        let yaw = edge.axis[1].atan2(edge.axis[0]);
        for i in 0..count {
            let u = (i as f32 + 0.5) * span;
            let height = rng.range(28., 71.);
            let spire = rng.range(111., 176.);
            let crown = rng.range(88., 131.);
            let width = rng.range(96., 132.);
            self.add(edge.sector(u, 330.), |m| {
                edge.block(
                    m,
                    [u - span * 0.5, 310., -20.],
                    [u + span * 0.5, 355., height],
                    ASHLAR,
                );
                edge.block(m, [u - 61., 270., -20.], [u + 61., 389., crown], ASHLAR);
                models::TOWER.place(
                    m,
                    edge.at(u, 330., crown),
                    [width, width, spire],
                    yaw,
                    [214, 175, 254],
                );
                for du in [-32., 0., 32.] {
                    models::WINDOW.place(
                        m,
                        edge.at(u + du, 270., crown - 47.),
                        [20., 23., 32.],
                        yaw + TAU * 0.5,
                        [255; 3],
                    );
                }
                for k in 0..10 {
                    let delta = span * ((k as f32 + 0.5) * 0.1 - 0.5);
                    if delta.abs() > 61. {
                        models::PARAPET.place(
                            m,
                            edge.at(u + delta, 332.5, height - 3.),
                            [span * 0.1, 45., 21.],
                            yaw,
                            [255; 3],
                        );
                    }
                }
            });
        }
        for j in 0..10 {
            let u = 44. + 48. * j as f32;
            let v = rng.range(76., 157.);
            let width = rng.range(24., 48.);
            let height = rng.range(-8., 20.);
            self.add(edge.sector(u, v), |m| {
                edge.block(
                    m,
                    [u - width * 0.5, v, -20.],
                    [u + width * 0.5, v + 36., height],
                    ASHLAR,
                );
                if j % 3 == 0 {
                    models::PARAPET.place(
                        m,
                        edge.at(u, v + 18., height - 3.),
                        [width, 36., 21.],
                        yaw,
                        [255; 3],
                    );
                }
            });
        }
    }

    fn forest(&mut self, edge: &Bank, rng: &mut Variation) {
        let mut u = -42.;
        while u < edge.length + 72. {
            let distance = rng.range(84., 417.);
            let size = rng.range(0.65, 1.08) * (distance * 0.49 + 26.);
            let position = edge.at(u, distance, -16.);
            let mushroom = rng.range(0., 1.) > 0.86;
            let seed = Variation(rng.next());
            self.add(edge.sector(u, distance), |m| {
                if mushroom {
                    m.mushroom(position, size * 0.78, size, seed);
                } else {
                    m.pine(position, size, size, seed);
                }
            });
            u += rng.range(56., 122.);
        }
    }

    fn meadow(&mut self, map: &Map, rng: &mut Variation) {
        const BED: i32 = 198;
        for x in (0..map.width).step_by(BED as usize) {
            for y in (0..map.height).step_by(BED as usize) {
                let x = x + rng.range(14., BED as f32 - 14.) as i32;
                let y = y + rng.range(14., BED as f32 - 14.) as i32;
                if !map.fits(Point::new(x, y, 0)) {
                    continue;
                }
                let size = rng.range(9., 19.);
                self.add((x / CELL, y / CELL), |m| {
                    models::FLOWERS.place(
                        m,
                        [x as f32, y as f32, 0.],
                        [size; 3],
                        rng.range(0., TAU),
                        [255; 3],
                    );
                });
            }
        }
    }

    fn district(&mut self, edge: &Bank, theme: Theme, rng: &mut Variation) {
        let building = if theme == Theme::Mill {
            Material::Brick
        } else {
            Material::Stone
        };
        let mut u = -92.;
        while u < edge.length + 52. {
            let width = rng.range(118., 199.);
            let near = rng.range(115., 163.);
            let height = rng.range(44., 92.);
            let far = near + rng.range(132., 235.);
            let end = u + width;
            self.add(edge.sector(u, near), |m| {
                edge.block(
                    m,
                    [u - 14., near - 38., -46.],
                    [end + 10., far + 10., -3.],
                    Paint::tile(Material::Stone),
                );
                edge.block(m, [u, near, -5.], [end, far, height], Paint::tile(building));
                let pane = Paint::solid(if theme == Theme::Mill {
                    [245, 171, 94]
                } else {
                    [64, 113, 145]
                });
                for k in 0..4 {
                    let x = u + (k as f32 + 0.5) * width / 4.;
                    edge.block(
                        m,
                        [x - 9., near - 2., height - 34.],
                        [x + 9., near + 1., height - 12.],
                        pane,
                    );
                }
                edge.roof(
                    m,
                    theme,
                    [u - 5., near - 7., height],
                    [end + 5., far + 6., height + 35.],
                    rng,
                );
            });
            u = end + rng.range(14., 48.);
        }
    }
}

impl Bank {
    fn roof(&self, mesh: &mut Builder, theme: Theme, lo: Vec3, hi: Vec3, rng: &mut Variation) {
        let [left, back, z] = lo;
        let [right, front, tip] = hi;
        let u = (left + right) * 0.5;
        let v = (back + front) * 0.5;
        let mut tile = Paint::tile(Material::Tile);
        tile.color = match theme {
            Theme::Mill => [113, 103, 116],
            _ if rng.range(0., 1.) > 0.45 => [113, 188, 190],
            _ => [236, 113, 80],
        };
        let ridge = (front - back) * 0.21;
        let a = self.at(left, back, z);
        let b = self.at(right, back, z);
        let c = self.at(right, front, z);
        let d = self.at(left, front, z);
        let e = self.at(u, v - ridge, tip);
        let f = self.at(u, v + ridge, tip);
        mesh.face([a, b, e, e], tile, 0.84);
        mesh.face([b, c, f, e], tile, 0.84);
        mesh.face([c, d, f, f], tile, 0.84);
        mesh.face([d, a, e, f], tile, 0.84);
        if theme == Theme::Mill {
            self.block(
                mesh,
                [u - 13., v - 13., z],
                [u + 13., v + 13., tip + 38.],
                Paint::tile(Material::Brick),
            );
            self.block(
                mesh,
                [u - 17., v - 17., tip + 34.],
                [u + 17., v + 17., tip + 41.],
                Paint::tile(Material::Steel),
            );
        } else {
            models::BANNER.place(
                mesh,
                self.at(u, v, tip),
                [56.; 3],
                rng.range(-0.3, 1.),
                tile.color,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bulanci_core::arena::map::MAP_COUNT;

    #[test]
    fn waterfront_roofs_and_banners_never_intrude_on_the_play_area() {
        for id in 0..MAP_COUNT {
            let map = Map::get(id);
            if map.theme == Theme::Grove {
                continue;
            }
            let mut scenery = Builder::default();
            scenery.outskirts(map);
            let mut sides = [false; 4];
            let mut check = |p: Vec3| {
                let [x, y, z] = p;
                if z < 32. {
                    return;
                }
                let exterior = [x < 0., x > map.width as f32, y < 0., y > map.height as f32];
                assert!(
                    exterior.into_iter().any(|side| side),
                    "{} {:?}",
                    map.name,
                    p
                );
                for (active, on_side) in sides.iter_mut().zip(exterior) {
                    *active |= on_side;
                }
            };
            let geometry = scenery.finish();
            for i in geometry.terrain {
                check(geometry.vertices[geometry.indices[i as usize] as usize].pos);
            }
            for model in geometry.models {
                for i in model.instances {
                    for j in model.indices.clone() {
                        let point = geometry.vertices[geometry.indices[j as usize] as usize].pos;
                        check(geometry.instances[i as usize].transform(point));
                    }
                }
            }
            assert!(sides.into_iter().all(|side| side));
        }
    }
}
