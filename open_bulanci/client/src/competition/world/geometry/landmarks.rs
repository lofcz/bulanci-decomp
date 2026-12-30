use super::{delta, models, vector, Builder, Map, Material, Paint, Ramp, Solid, Theme, Vec3};
use std::f32::consts::{FRAC_PI_2, PI};

pub(super) struct Wall {
    pub(super) center: [f32; 2],
    pub(super) length: f32,
    pub(super) depth: f32,
    pub(super) top: f32,
    pub(super) vertical: bool,
}

impl Wall {
    pub(super) fn new(s: &Solid) -> Self {
        let [x, y, _] = vector(s.min);
        let [w, d, _] = delta(vector(s.max), vector(s.min));
        Self {
            center: [x + w * 0.5, y + d * 0.5],
            length: w.max(d),
            depth: w.min(d),
            top: s.max.z as f32,
            vertical: d > w,
        }
    }

    pub(super) fn at(&self, u: f32, v: f32, z: f32) -> Vec3 {
        let [x, y] = self.center;
        if self.vertical {
            [x - v, y + u, z]
        } else {
            [x + u, y + v, z]
        }
    }

    pub(super) fn yaw(&self) -> f32 {
        if self.vertical {
            FRAC_PI_2
        } else {
            0.
        }
    }

    pub(super) fn front(&self, side: f32) -> f32 {
        if side > 0. {
            self.yaw()
        } else {
            self.yaw() + PI
        }
    }
}

impl Builder {
    pub(super) fn bedding(&mut self, map: &Map, s: &Solid) -> bool {
        if s.material != Material::Canvas || s.min.z != 0 || s.ramp != Ramp::Flat {
            return false;
        }
        let bed = Wall::new(s);
        let dye = match map.theme {
            Theme::Mill => [119, 155, 183],
            Theme::Grove => [187, 123, 71],
            _ => [218, 106, 65],
        };
        models::MATTRESS.place(
            self,
            bed.at(0., 0., 0.),
            [bed.length, bed.depth, bed.top],
            bed.yaw(),
            dye,
        );
        true
    }

    pub(super) fn machinery(&mut self, map: &Map, s: &Solid) {
        let wall = Wall::new(s);
        let [x, y] = wall.center;
        let west = x < map.width as f32 * 0.5;
        let north = y < map.height as f32 * 0.5;
        let dye = if north { [61, 167, 186] } else { [210, 84, 60] };
        if s.material == Material::Steel {
            if wall.length >= 88. {
                for side in [-1., 1.] {
                    let p = wall.at(0., side * wall.depth * 0.5, 0.);
                    models::SHUTTER.place(
                        self,
                        p,
                        [wall.length - 4., 48., wall.top],
                        wall.front(side),
                        dye,
                    );
                }
            }
            return;
        }
        if wall.length < 90. {
            return;
        }
        if wall.depth <= 32.
            && wall.length >= 128.
            && (wall.vertical && west || !wall.vertical && !west)
        {
            let count = (wall.length / 128.).round() as usize;
            let span = wall.length / count as f32;
            for i in 0..count {
                let u = span * (i as f32 + 0.5) - wall.length * 0.5;
                let origin = wall.at(u, 0., wall.top + 0.9);
                models::STEAM.place(
                    self,
                    origin,
                    [span - 1., wall.depth, 15.],
                    wall.yaw(),
                    [255; 3],
                );
            }
        }
        let side = if wall.vertical && west { -1. } else { 1. };
        let front = wall.depth * 0.5 * side;
        let yaw = wall.front(side);
        if west && !wall.vertical && wall.length >= 160. {
            if wall.length >= 216. && north || wall.length < 216. && !north {
                models::LOOM.place(
                    self,
                    wall.at(0., front, 12.),
                    [wall.length - 18., 47., 69.],
                    yaw,
                    dye,
                );
            } else {
                let size = wall.top * 0.69;
                models::MILL_WHEEL.place(
                    self,
                    wall.at(-wall.length * 0.16, front - 3., 12.),
                    [size; 3],
                    yaw,
                    [255; 3],
                );
                models::CLOCK.place(
                    self,
                    wall.at(wall.length * 0.21, front, 25.),
                    [52.; 3],
                    yaw,
                    [255; 3],
                );
            }
        } else if wall.length >= 120. && (wall.vertical || wall.length > 160.) {
            let fan = if wall.length >= 176. {
                &models::FAN
            } else {
                &models::CLOCK
            };
            let count = if wall.length >= 216. { 2 } else { 1 };
            for i in 0..count {
                let u = (i as f32 - (count - 1) as f32 * 0.5) * 75.;
                fan.place(self, wall.at(u, front, 17.), [59., 34., 59.], yaw, [255; 3]);
            }
        }
    }

    pub(super) fn transfer_plate(&mut self, map: &Map, s: &Solid) {
        let wall = Wall::new(s);
        if s.ramp != Ramp::Flat || wall.depth < 120. {
            return;
        }
        let [cx, cy] = wall.center;
        if wall.length < 2. * wall.depth {
            let north = cy < map.height as f32 * 0.5;
            let site = map.sites[usize::from(!north)];
            let dye = if north { [32, 118, 146] } else { [172, 62, 54] };
            self.route_sign(
                [cx, cy, wall.top],
                [site.x as f32, site.y as f32],
                north,
                dye,
            );
            return;
        }
        let stamp = |u: f32, v: f32, z: f32| wall.at(u, v, wall.top + z);
        let paint = Paint::solid([246, 185, 69]);
        let rim = Paint::solid([63, 68, 85]);
        let plate = Paint::solid([113, 129, 159]);
        for (r, offset, tint) in [(47., 0.125, rim), (43., 0.25, paint), (39., 0.375, plate)] {
            let corners = std::array::from_fn::<_, 12, _>(|i| {
                let a = PI * i as f32 / 6.;
                [cx + r * a.cos(), cy + r * a.sin(), wall.top + offset]
            });
            self.cap(&corners, [0., 0., 1.], tint);
        }
        for i in 0..8 {
            let a = PI * i as f32 / 4.;
            let bolt =
                |r: f32, w: f32| stamp(r * a.cos() - w * a.sin(), r * a.sin() + w * a.cos(), 0.5);
            self.face(
                [bolt(22., -5.), bolt(30., -5.), bolt(30., 5.), bolt(22., 5.)],
                rim,
                1.,
            );
        }
        let ring = std::array::from_fn::<_, 16, _>(|i| {
            let a = PI * i as f32 / 8.;
            [cx + 24. * a.cos(), cy + 24. * a.sin(), wall.top + 0.625]
        });
        self.cap(&ring, [0., 0., 1.], rim);
        let hole = std::array::from_fn::<_, 8, _>(|i| {
            let a = PI * i as f32 / 4.;
            [cx + 11. * a.cos(), cy + 11. * a.sin(), wall.top + 0.75]
        });
        self.cap(&hole, [0., 0., 1.], paint);
    }

    fn route_sign(&mut self, [x, y, z]: Vec3, [tx, ty]: [f32; 2], north: bool, dye: [u8; 3]) {
        let panel = [
            [-53., -26.],
            [-45., -34.],
            [42., -34.],
            [53., -23.],
            [53., 23.],
            [42., 34.],
            [-45., 34.],
            [-53., 26.],
        ];
        for (size, level, color) in [(1., 0.35, [55, 61, 83]), (0.94, 0.6, dye)] {
            self.cap(
                &panel.map(|[u, v]| [x + size * u, y + size * v, z + level]),
                [0., 0., 1.],
                Paint::solid(color),
            );
        }
        let ink = Paint::solid([248, 230, 177]);
        let mut stroke = |[a, b]: [f32; 2], [c, d]: [f32; 2]| {
            let (s, t) = (d - b).atan2(c - a).sin_cos();
            let point = |u: f32, v: f32, k: f32| [x + u - s * k, y + v + t * k, z + 0.9];
            self.face(
                [
                    point(a, b, -4.),
                    point(c, d, -4.),
                    point(c, d, 4.),
                    point(a, b, 4.),
                ],
                ink,
                1.,
            );
        };
        let letter: &[[f32; 2]] = if north {
            &[[-37., 21.], [-26., -19.], [-20., -19.], [-9., 21.]]
        } else {
            &[
                [-36., -18.],
                [-17., -18.],
                [-12., -12.],
                [-12., -6.],
                [-18., 0.],
                [-10., 6.],
                [-10., 13.],
                [-16., 19.],
                [-36., 19.],
                [-36., -22.],
            ]
        };
        for pair in letter.windows(2) {
            stroke(pair[0], pair[1]);
        }
        if north {
            stroke([-31., 6.], [-15., 6.]);
        } else {
            stroke([-36., 0.], [-18., 0.]);
        }
        let (s, c) = (ty - y).atan2(tx - x).sin_cos();
        let arrow = |u: f32, v: f32| [20. + u * c - v * s, u * s + v * c];
        stroke(arrow(-15., 0.), arrow(17., 0.));
        for v in [-16., 16.] {
            stroke(arrow(2., v), arrow(18., 0.));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn warehouse_markings_stay_below_feet_and_contact_shadows() {
        let map = Map::get(0);
        let mut center = false;
        for deck in map
            .solids
            .iter()
            .filter(|s| s.material == Material::Steel && s.ramp == Ramp::Flat && s.min.z > 0)
        {
            let mut mesh = Builder::default();
            mesh.transfer_plate(map, deck);
            for vertex in mesh.vertices {
                let offset = vertex.pos[2] - deck.max.z as f32;
                assert!(
                    offset > 0. && offset < 1.,
                    "paint at {offset} above the deck"
                );
                center = true;
            }
        }
        assert!(center);
    }
}
