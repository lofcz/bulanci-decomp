use super::{delta, models, vector, Builder, Map, Material, Paint, Ramp, Solid};
use std::f32::consts::{FRAC_PI_2, PI};

pub(super) const QUILT: Paint = Paint {
    surface: 16,
    color: [255; 3],
    period: 256.,
};
const RUNNER: u32 = 17;
pub(super) const ASHLAR: Paint = Paint {
    surface: 18,
    color: [255; 3],
    period: 128.,
};
const BRICK: Paint = Paint {
    surface: 19,
    ..ASHLAR
};
const GOLD: Paint = Paint::solid([230, 160, 63]);
const BLUE: Paint = Paint::solid([57, 52, 101]);

impl Builder {
    pub(super) fn fortification(&mut self, map: &Map, solid: &Solid) {
        let lo = vector(solid.min);
        let hi = vector(solid.max);
        let [w, d, h] = delta(hi, lo);
        let x = lo[0] + w * 0.5;
        let y = lo[1] + d * 0.5;
        if solid.ramp != Ramp::Flat || solid.material == Material::Carpet {
            self.gallery(solid);
            return;
        }
        let length = w.max(d);
        let width = w.min(d);
        let yaw = if w >= d { 0. } else { FRAC_PI_2 };
        match solid.material {
            Material::Canvas => {
                let fabric = [
                    [99, 127, 203],
                    [164, 87, 137],
                    [98, 173, 186],
                    [183, 136, 188],
                ];
                let dye = fabric[((x as usize / 16) * 5 + y as usize / 32) % fabric.len()];
                models::MATTRESS.place(self, [x, y, lo[2]], [length, width, h], yaw, dye);
            }
            Material::Timber if lo[2] > 0. && h > 32. => {
                models::DAIS.place(self, [x, y, lo[2]], [length, width, h], yaw, [255; 3]);
            }
            Material::Timber if lo[2] > 0. => {
                self.block(lo, hi, Paint::tile(Material::Timber), 2.);
                self.gilded_band(solid);
            }
            Material::Stone if lo[2] > 0. && h == 32. && width == 64. => {
                self.block(lo, hi, ASHLAR, 1.8);
                models::PORTAL.place(
                    self,
                    [x, y, lo[2] - 14.],
                    [length, width, 28.],
                    yaw,
                    [255; 3],
                );
            }
            Material::Stone | Material::Brick => {
                self.curtain_wall(map, solid);
            }
            _ => self.solid(solid, Material::Carpet),
        }
    }

    fn gallery(&mut self, solid: &Solid) {
        let lo = vector(solid.min);
        let hi = vector(solid.max);
        let [w, d, _] = delta(hi, lo);
        let start = self.vertices.len();
        if solid.ramp != Ramp::Flat {
            self.solid(solid, Material::Carpet);
        } else {
            self.block(lo, hi, Paint::tile(Material::Carpet).shade(0.94), 2.);
        }
        let transverse = match solid.ramp {
            Ramp::North | Ramp::South => false,
            Ramp::East | Ramp::West => true,
            Ramp::Flat => w > d,
        };
        for v in &mut self.vertices[start..] {
            if v.normal[2] <= 0. {
                v.surface = BRICK.surface;
            } else if w.min(d) <= 128. {
                v.surface = RUNNER;
                v.tint = [255; 4];
                let [across, down, _] = delta(v.pos, lo);
                v.uv = if transverse {
                    [down / d, across / d]
                } else {
                    [across / w, down / w]
                };
            }
        }
        if solid.ramp == Ramp::Flat {
            if w.min(d) > 128. {
                self.velvet_border(solid);
            }
            self.gilded_band(solid);
        }
    }

    fn velvet_border(&mut self, solid: &Solid) {
        let [x, y, _] = vector(solid.min);
        let [a, b, z] = vector(solid.max);
        let hem = Paint {
            surface: RUNNER,
            color: [255; 3],
            period: 128.,
        };
        let outer = [
            [x + 2., y + 2.],
            [a - 2., y + 2.],
            [a - 2., b - 2.],
            [x + 2., b - 2.],
        ];
        let inner = [
            [x + 22., y + 22.],
            [a - 22., y + 22.],
            [a - 22., b - 22.],
            [x + 22., b - 22.],
        ];
        for i in 0..4 {
            let j = (i + 1) % 4;
            let length = if i % 2 == 0 { a - x - 4. } else { b - y - 4. };
            let start = self.vertices.len();
            self.face(
                [outer[i], outer[j], inner[j], inner[i]].map(|[u, v]| [u, v, z + 0.125]),
                hem,
                1.,
            );
            for (vertex, [u, v]) in self.vertices[start..].iter_mut().zip([
                [0., 0.],
                [0., length],
                [20., length - 20.],
                [20., 20.],
            ]) {
                vertex.uv = [u / hem.period, v / hem.period];
            }
        }
    }

    fn curtain_wall(&mut self, map: &Map, solid: &Solid) {
        let lo = vector(solid.min);
        let hi = vector(solid.max);
        let [w, d, h] = delta(hi, lo);
        let (x, y) = (lo[0] + w * 0.5, lo[1] + d * 0.5);
        let (length, width) = (w.max(d), w.min(d));
        let yaw = if w >= d { 0. } else { FRAC_PI_2 };
        let stone = if solid.material == Material::Stone {
            ASHLAR
        } else {
            BRICK
        };
        let parapet = length >= 96. && width <= 64. && h >= 64.;
        if parapet {
            self.block(lo, [hi[0], hi[1], hi[2] - 17.], stone, 2.);
            let count = (length / 43.).round() as i32;
            let step = length / count as f32;
            for i in 0..count {
                let u = (i as f32 + 0.5) * step;
                let base = if w >= d {
                    [lo[0] + u, y, hi[2] - 20.]
                } else {
                    [x, lo[1] + u, hi[2] - 20.]
                };
                models::PARAPET.place(self, base, [step, width, 20.], yaw, [255; 3]);
            }
        } else {
            self.block(lo, hi, stone, 2.);
            if h >= 72. {
                self.block(
                    [lo[0] - 1.5, lo[1] - 1.5, hi[2] - 9.],
                    [hi[0] + 1.5, hi[1] + 1.5, hi[2] - 4.],
                    BLUE,
                    1.,
                );
                self.block(
                    [lo[0] - 1.8, lo[1] - 1.8, hi[2] - 5.],
                    [hi[0] + 1.8, hi[1] + 1.8, hi[2] - 3.],
                    GOLD,
                    0.5,
                );
            }
        }
        if h >= 76. && length >= 64. {
            let top = if parapet { hi[2] - 20. } else { hi[2] - 10. };
            let height = ((top - lo[2]) * 0.47).min(39.);
            for (at, span, rotation) in [
                ([x, hi[1]], w, 0.),
                ([x, lo[1]], w, PI),
                ([hi[0], y], d, -FRAC_PI_2),
                ([lo[0], y], d, FRAC_PI_2),
            ] {
                if span < 64. || (parapet && span < length) {
                    continue;
                }
                let count = (span / 90.).round() as i32;
                let (s, c) = rotation.sin_cos();
                for i in 0..count {
                    let u = span * ((i as f32 + 0.5) / count as f32 - 0.5);
                    let origin = [at[0] + u * c, at[1] + u * s, top - height - 9.];
                    let pane_x = (origin[0] - 2. * s).round() as i32;
                    let pane_y = (origin[1] + 2. * c).round() as i32;
                    if map.solids.iter().any(|wall| {
                        (wall.min.x..wall.max.x).contains(&pane_x)
                            && (wall.min.y..wall.max.y).contains(&pane_y)
                            && wall.min.z < top as i32
                            && wall.top(pane_x, pane_y) > origin[2] as i32
                    }) {
                        continue;
                    }
                    let banner = (solid.material == Material::Brick
                        && h >= 112.
                        && span == 64.
                        && s.abs() < 0.5)
                        || (count > 3 && i % 4 == 1);
                    if banner {
                        let drop = ((top - lo[2]) * 0.57).min(62.);
                        let hooks = [origin[0], origin[1], top - drop - 2.];
                        let dye = if i % 8 == 1 {
                            [179, 67, 113]
                        } else {
                            [126, 64, 200]
                        };
                        models::PENNANT.place(self, hooks, [drop * 0.82, 24., drop], rotation, dye);
                        continue;
                    }
                    models::WINDOW.place(
                        self,
                        origin,
                        [height * 0.77, 20., height],
                        rotation,
                        [255; 3],
                    );
                }
            }
        }
    }

    fn gilded_band(&mut self, solid: &Solid) {
        let [x, y, z] = vector(solid.min);
        let [a, b, _] = vector(solid.max);
        self.block(
            [x - 0.5, y - 0.5, z + 1.],
            [a + 0.5, b + 0.5, z + 7.],
            BLUE,
            1.,
        );
        self.block(
            [x - 0.75, y - 0.75, z + 6.],
            [a + 0.75, b + 0.75, z + 8.],
            GOLD,
            0.45,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gate_windows_never_shine_through_neighboring_masonry() {
        let map = Map::get(3);
        let mut mesh = Builder::default();
        for solid in &map.solids {
            mesh.fortification(map, solid);
        }
        let geometry = mesh.finish();
        let mut panes = 0;
        for batch in geometry.models {
            if !batch
                .indices
                .clone()
                .any(|i| geometry.vertices[geometry.indices[i as usize] as usize].surface == 23)
            {
                continue;
            }
            for index in batch.instances {
                let [x, y, z] = geometry.instances[index as usize]
                    .transform([0., 0.105, 0.5])
                    .map(|v| v.round() as i32);
                assert!(
                    !map.solids
                        .iter()
                        .any(|wall| (wall.min.x..wall.max.x).contains(&x)
                            && (wall.min.y..wall.max.y).contains(&y)
                            && (wall.min.z..wall.top(x, y)).contains(&z)),
                    "buried window at {x},{y},{z}"
                );
                panes += 1;
            }
        }
        assert!(panes > 0);
    }

    #[test]
    fn castle_runners_span_the_walkable_surface_in_all_four_directions() {
        let mut directions = std::collections::HashSet::new();
        let map = Map::get(3);
        for solid in &map.solids {
            if solid.ramp == Ramp::Flat {
                continue;
            }
            directions.insert(solid.ramp);
            let mut mesh = Builder::default();
            mesh.fortification(map, solid);
            let mut edges = [0; 2];
            for v in mesh.vertices.iter().filter(|v| v.surface == RUNNER) {
                let [x, y, z] = v.pos;
                assert!(v.normal[2] > 0.9);
                assert_eq!(z, solid.top(x as i32, y as i32) as f32);
                assert!(matches!(v.uv[0], 0. | 1.));
                edges[v.uv[0] as usize] += 1;
            }
            assert_eq!(edges, [2, 2]);
        }
        assert_eq!(directions.len(), 4);
    }
}
