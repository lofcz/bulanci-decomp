use super::landmarks::Wall;
use super::{models, vector, Builder, Map, Material, Paint, Ramp, Solid};

impl Builder {
    pub(super) fn merchant(&mut self, s: &Solid) -> ([u8; 3], usize) {
        let wall = Wall::new(s);
        let unit = (s.max.y - s.min.y) / 2;
        let shop = (s.min.x / unit + 2 * s.min.y / unit).rem_euclid(5);
        let (model, palette, count, size, panels) = match shop {
            1 => (&models::CARP, [33, 173, 196], 3, 65., 8),
            2 => (&models::LOAF, [234, 136, 35], 3, 76., 10),
            3 => (&models::PEAR, [112, 181, 64], 5, 61., 8),
            4 => (&models::TEA, [164, 85, 180], 3, 64., 10),
            _ => (&models::STALL, [242, 65, 57], 0, 0., 12),
        };
        let altitude = s.min.z as f32;
        let scale = [wall.length, wall.depth, altitude];
        let base = wall.at(0., 0., 0.);
        if count == 0 {
            model.place(self, base, scale, 0., palette);
        } else {
            models::BOOTH.place(self, base, scale, 0., palette);
            let sign = wall.at(0., -wall.depth * 0.293, altitude * 1.253);
            model.place(self, sign, [size, size * 0.72, size], 0., palette);
            let tray = wall.length * 0.619;
            let unit = tray / count as f32;
            for k in 0..count {
                let x = (k as f32 + 0.5) * unit - tray * 0.5;
                let origin = wall.at(x, wall.depth * 0.079, altitude * 0.457);
                let height = unit * if k % 2 == 0 { 0.848 } else { 1.018 };
                model.place(
                    self,
                    origin,
                    [unit * 0.86, wall.depth * 0.29, height],
                    0.,
                    palette,
                );
            }
        }
        let planter = wall.at(-wall.length * 0.416, wall.depth, altitude);
        models::PLANTER.place(self, planter, [43., 63., 45.], 0., palette);
        let [x, y, _] = wall.at(0., wall.depth + 4., 0.);
        let panel = [
            [x - 64., y - 43., 0.38],
            [x + 64., y - 43., 0.38],
            [x + 64., y + 43., 0.38],
            [x - 64., y + 43., 0.38],
        ];
        let mut cloth = Paint::tile(Material::Canvas);
        cloth.color = palette;
        self.face(panel, cloth, 1.);
        for side in [-1., 1.] {
            for outer in [32., 38.] {
                let edge = y + outer * side;
                let stripe = Paint::solid([237, 201, 133]);
                self.face(
                    [
                        [x - 64., edge - 1., 0.68],
                        [x + 64., edge - 1., 0.68],
                        [x + 64., edge + 1., 0.68],
                        [x - 64., edge + 1., 0.68],
                    ],
                    stripe,
                    1.,
                );
            }
        }
        (palette, panels)
    }

    pub(super) fn arcade(&mut self, map: &Map, s: &Solid) {
        let wall = Wall::new(s);
        if s.min.z > 0 {
            self.colonnade(map, s, &wall);
        }
        if s.ramp != Ramp::Flat || s.min.z > 0 {
            self.mosaic(map, s, &wall);
        } else if wall.length >= 116.
            && wall.top >= 86.
            && !map.solids.iter().any(|roof| {
                roof.material == Material::Canvas
                    && roof.min.z == s.max.z
                    && roof.min.x == s.min.x
                    && roof.min.y == s.min.y
            })
        {
            self.planters(&wall);
        }
    }

    fn colonnade(&mut self, map: &Map, deck: &Solid, wall: &Wall) {
        let (along, across) = if wall.vertical { (1, 0) } else { (0, 1) };
        let lo = vector(deck.min);
        let hi = vector(deck.max);
        let supports = map.solids.iter().filter(|pier| {
            pier.material == Material::Stone
                && pier.max.z == deck.min.z
                && pier.min.x >= deck.min.x
                && pier.max.x <= deck.max.x
                && pier.min.y >= deck.min.y
                && pier.max.y <= deck.max.y
        });
        for side in [-1., 1.] {
            let mut piers = Vec::new();
            for pier in supports.clone() {
                let a = vector(pier.min);
                let b = vector(pier.max);
                if (side < 0. && a[across] == lo[across]) || (side > 0. && b[across] == hi[across])
                {
                    piers.push((a[along], b[along], b[across] - a[across]));
                }
            }
            piers.sort_by(|a, b| a.0.total_cmp(&b.0));
            for pair in piers.windows(2) {
                let left = pair[0].1;
                let right = pair[1].0;
                let depth = pair[0].2;
                let u = (left + right) * 0.5 - wall.center[along];
                let v = (wall.depth - depth) * 0.5 * side;
                let rise = (lo[2] - 34.).min(hi[2] - lo[2] - 1.);
                models::PORTAL.place(
                    self,
                    wall.at(u, v, lo[2] - rise),
                    [right - left, depth, rise * 1.86],
                    wall.yaw(),
                    [255; 3],
                );
            }
        }
    }

    fn mosaic(&mut self, map: &Map, s: &Solid, wall: &Wall) {
        let warm = !wall.vertical && wall.center[1] < map.height as f32 * 0.5;
        let enamel = Paint::solid(if warm { [195, 68, 34] } else { [24, 137, 156] });
        let ivory = Paint::solid([238, 206, 125]);
        let length = wall.length;
        let point = |u: f32, v: f32, offset: f32| {
            let [x, y, _] = wall.at(u - length * 0.5, v - wall.depth * 0.5, 0.);
            let slope = match s.ramp {
                Ramp::Flat => 1.,
                Ramp::West | Ramp::North => 1. - u / length,
                Ramp::South | Ramp::East => u / length,
            };
            let base = s.min.z as f32;
            [x, y, base + (wall.top - base) * slope + offset]
        };
        for edge in [9., wall.depth - 9.] {
            self.face(
                [
                    point(1., edge - 6., 0.38),
                    point(length - 1., edge - 6., 0.38),
                    point(length - 1., edge + 6., 0.38),
                    point(1., edge + 6., 0.38),
                ],
                enamel,
                1.,
            );
            let count = (length / 24.).round() as i32;
            for k in 0..count {
                let u = length * (k as f32 + 0.5) / count as f32;
                self.face(
                    [
                        point(u - 9., edge, 0.64),
                        point(u, edge - 5., 0.64),
                        point(u + 9., edge, 0.64),
                        point(u, edge + 5., 0.64),
                    ],
                    ivory,
                    1.,
                );
            }
        }
    }

    fn planters(&mut self, wall: &Wall) {
        let [x, y] = wall.center;
        let paint = Paint {
            surface: 0,
            period: 145.,
            color: [242, 198, 161],
        };
        let (w, d) = if wall.vertical {
            (wall.depth, wall.length)
        } else {
            (wall.length, wall.depth)
        };
        self.block(
            [x - w * 0.5 - 2., y - d * 0.5 - 2., wall.top + 0.75],
            [x + w * 0.5 + 2., y + d * 0.5 + 2., wall.top + 5.25],
            paint,
            1.,
        );
        let count = (wall.length / 189.).floor() as usize;
        for i in 0..count {
            let u = wall.length * ((i as f32 + 0.5) / count as f32 - 0.5);
            let origin = wall.at(u, -6., wall.top + 5.);
            let dye =
                [[234, 59, 61], [242, 181, 51], [179, 80, 209]][(i + (x + y) as usize / 16) % 3];
            models::PLANTER.place(self, origin, [78., 86., 56.], wall.yaw(), dye);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bulanci_core::arena::combat::HEIGHT;

    #[test]
    fn market_arch_stones_clear_players_and_stay_under_the_walkway() {
        let map = Map::get(2);
        let mut spans = 0;
        for deck in map
            .solids
            .iter()
            .filter(|s| s.material == Material::Stone && s.min.z > 0)
        {
            let mut mesh = Builder::default();
            mesh.colonnade(map, deck, &Wall::new(deck));
            let geometry = mesh.finish();
            for batch in geometry.models {
                for i in batch.instances {
                    for j in batch.indices.clone() {
                        let vertex = &geometry.vertices[geometry.indices[j as usize] as usize];
                        let z = geometry.instances[i as usize].transform(vertex.pos)[2];
                        assert!(
                            z > HEIGHT as f32 && z < deck.max.z as f32,
                            "arch block at {z} outside the opening under {deck:?}"
                        );
                    }
                    spans += 1;
                }
            }
        }
        assert!(spans > 0);
    }
}
