use super::landmarks::Wall;
use super::{models, vector, Builder, Map, Material, Paint, Ramp, Solid, Vec3};
use bulanci_core::arena::Point;
use std::f32::consts::TAU;

const RUSSET: [u8; 3] = [183, 65, 41];
const SPRUCE: [u8; 3] = [47, 118, 92];
const HEATHER: [u8; 3] = [123, 86, 151];
const HONEY: [u8; 3] = [216, 139, 48];

fn woodland_dye(map: &Map, p: Point) -> [u8; 3] {
    match (p.x < map.width / 2, p.y < map.height / 2) {
        (true, true) => RUSSET,
        (true, false) => SPRUCE,
        (false, true) => HEATHER,
        (false, false) => HONEY,
    }
}

fn cabin_wall(s: &Solid) -> bool {
    s.material == Material::Timber
        && s.ramp == Ramp::Flat
        && s.min.z == 0
        && s.max.z >= 80
        && (s.max.x - s.min.x).max(s.max.y - s.min.y) >= 96
}

impl Builder {
    pub(super) fn woodland(&mut self, map: &Map, s: &Solid) -> bool {
        if s.ramp != Ramp::Flat {
            return false;
        }
        let wall = Wall::new(s);
        if cabin_wall(s) {
            self.solid(s, map.ground);
            self.cabin(&wall, woodland_dye(map, s.min));
            return true;
        }
        if s.material == Material::Timber && s.min.z == 0 && wall.length >= 96. && wall.top <= 24. {
            models::LOGS.place(
                self,
                wall.at(0., 0., 0.),
                [wall.length, wall.depth, wall.top],
                wall.yaw(),
                [255; 3],
            );
            return true;
        }
        if s.material == Material::Stone && s.min.z == 0 && wall.length >= 64. && wall.top <= 65. {
            self.ruin(&wall);
        }
        if s.min.z > 0 && wall.depth >= 128. {
            if s.material == Material::Stone && wall.length > wall.depth * 2. {
                self.compass(wall.at(0., 0., wall.top), 49., [47, 115, 105]);
            }
            if s.material == Material::Timber {
                if wall.length == wall.depth {
                    self.compass(wall.at(0., 0., wall.top), 64., woodland_dye(map, s.min));
                }
                self.bridge_ropes(&wall);
            }
        }
        false
    }

    fn cabin(&mut self, wall: &Wall, dye: [u8; 3]) {
        let sections = (wall.length / 100.).round() as i32;
        let width = wall.length / sections as f32;
        for i in 0..sections {
            let u = (i as f32 + 0.5) * width - wall.length * 0.5;
            models::CABIN.place(
                self,
                wall.at(u, 0., 0.),
                [width, wall.depth, wall.top],
                wall.yaw(),
                dye,
            );
            let side = if i % 2 == 0 { 1. } else { -1. };
            let origin = wall.at(u, side * wall.depth * 0.5, wall.top * 0.198);
            models::SHUTTERS.place(
                self,
                origin,
                [width * 0.74, 30., wall.top * 0.674],
                wall.front(side),
                dye,
            );
            if i == 0 && !wall.vertical {
                let box_pos = wall.at(u, side * (wall.depth * 0.5 + 2.), wall.top * 0.246);
                models::PLANTER.place(
                    self,
                    box_pos,
                    [width * 0.618, 36., 29.],
                    wall.front(side),
                    [237, 76, 103],
                );
            }
        }
    }

    fn ruin(&mut self, wall: &Wall) {
        let count = (wall.length / 92.).round() as usize;
        let front = wall.depth * 0.5 + 4.;
        if wall.length >= 220. {
            models::OWL.place(
                self,
                wall.at(0., front, 0.),
                [wall.top, 42., wall.top],
                wall.yaw(),
                [255; 3],
            );
        }
        for i in 0..count {
            let s = if i % 2 == 0 { 1. } else { -1. };
            let u = wall.length * ((i as f32 + 0.5) / count as f32 - 0.5);
            let length = wall.top * if i % 2 == 0 { 0.78 } else { 0.61 };
            let root = wall.at(u, s * front, wall.top - length);
            models::IVY.place(
                self,
                root,
                [wall.length / count as f32, 72., length],
                wall.front(s),
                [255; 3],
            );
        }
        for side in [-1., 1.] {
            let foot = wall.at(side * wall.length * 0.4, front + 4., 0.);
            models::FERN.place(
                self,
                foot,
                [68., 77., 57.],
                wall.yaw() + side,
                [238, 69, 37],
            );
        }
    }

    pub(super) fn clearing(&mut self, map: &Map, p: Point) {
        let [x, y, _] = vector(p);
        if map.floor(p) > 0 {
            return;
        }
        let near = |s: &&Solid| {
            let [a, b] = Wall::new(s).center;
            (x - a).abs() < 263. && (y - b).abs() < 240.
        };
        let mut lo = [x, y];
        let mut hi = lo;
        let mut cabin = false;
        let mut fire = false;
        for s in map.solids.iter().filter(near) {
            if cabin_wall(s) {
                cabin = true;
                lo[0] = lo[0].min(s.min.x as f32);
                lo[1] = lo[1].min(s.min.y as f32);
                hi[0] = hi[0].max(s.max.x as f32);
                hi[1] = hi[1].max(s.max.y as f32);
            } else if s.material == Material::Timber && s.max.z <= 24 && s.max.x - s.min.x >= 96 {
                fire = true;
            }
        }
        if cabin {
            let floor = Paint::tile(Material::Timber).shade(0.84);
            self.face(
                [
                    [lo[0] + 16., lo[1] + 16., 0.17],
                    [hi[0] - 16., lo[1] + 16., 0.17],
                    [hi[0] - 16., hi[1] - 16., 0.17],
                    [lo[0] + 16., hi[1] - 16., 0.17],
                ],
                floor,
                1.,
            );
            self.rug([x - 32., y - 32.], woodland_dye(map, p));
        } else if fire {
            let earth = Paint {
                color: [158, 119, 79],
                ..Paint::tile(Material::Sand)
            };
            let edge = std::array::from_fn::<_, 18, _>(|i| {
                let a = TAU * i as f32 / 18.;
                let r = [92., 79., 86.][i % 3];
                [x + a.cos() * r, y + a.sin() * r * 0.78, 0.17]
            });
            self.cap(&edge, [0., 0., 1.], earth);
            models::HEARTH.place(self, [x, y, 0.], [68., 68., 13.], 0., [255; 3]);
        } else {
            self.stone_circle(x, y);
        }
    }

    fn rug(&mut self, [x, y]: [f32; 2], dye: [u8; 3]) {
        let trim = Paint::solid([242, 185, 101]);
        let wool = Paint {
            color: dye,
            ..Paint::tile(Material::Canvas)
        };
        for (inset, z, color) in [(0., 0.26, wool), (6., 0.38, trim), (9., 0.52, wool)] {
            let w = 98. - inset;
            let h = 61. - inset;
            self.face(
                [
                    [x - w, y - h, z],
                    [x + w, y - h, z],
                    [x + w, y + h, z],
                    [x - w, y + h, z],
                ],
                color,
                1.,
            );
        }
        for u in [-51., 0., 51.] {
            for (r, z, shade) in [(21., 0.64, trim), (14., 0.76, wool)] {
                self.face(
                    [
                        [x + u - r, y, z],
                        [x + u, y - r * 1.35, z],
                        [x + u + r, y, z],
                        [x + u, y + r * 1.35, z],
                    ],
                    shade,
                    1.,
                );
            }
        }
    }

    fn stone_circle(&mut self, x: f32, y: f32) {
        let tile = Paint::tile(Material::Stone);
        for i in 0..15 {
            let a = TAU * i as f32 / 15.;
            let stone = |d: f32, r: f32| [x + (a + d).cos() * r, y + (a + d).sin() * r, 0.28];
            let outer = 86. + (i % 4) as f32 * 2.;
            self.face(
                [
                    stone(-0.2, 54.),
                    stone(-0.203, outer),
                    stone(0.203, outer),
                    stone(0.2, 54.),
                ],
                tile,
                1.,
            );
            if i % 4 == 0 {
                let mut pos = stone(0., outer);
                pos[2] = 0.;
                models::FERN.place(self, pos, [54.; 3], a, [115, 169, 223]);
            }
        }
    }

    fn bridge_ropes(&mut self, wall: &Wall) {
        let count = (wall.length / 48.).round() as i32;
        let width = wall.length / count as f32;
        for side in [-1., 1.] {
            let cord = |u: f32, h: f32| wall.at(u, side * (wall.depth * 0.5 + 0.9), wall.top - h);
            for i in 0..count {
                let a = width * i as f32 - wall.length * 0.5;
                let b = a + width;
                let rope = Paint::solid([221, 166, 92]);
                self.face(
                    [cord(a, 3.), cord(b, 8.), cord(b, 11.), cord(a, 6.)],
                    rope,
                    1.,
                );
                self.face(
                    [cord(a, 8.), cord(b, 3.), cord(b, 6.), cord(a, 11.)],
                    rope,
                    1.,
                );
            }
        }
    }

    fn compass(&mut self, [x, y, z]: Vec3, radius: f32, dye: [u8; 3]) {
        let gold = Paint::solid([235, 194, 109]);
        let dark = Paint::solid([65, 51, 48]);
        let color = Paint::solid(dye);
        let point =
            |a: f32, r: f32, d: f32| [x + a.cos() * radius * r, y + a.sin() * radius * r, z + d];
        for (r, d, p) in [(1., 0.125, dark), (0.96, 0.25, gold), (0.887, 0.375, color)] {
            let ring = std::array::from_fn::<_, 24, _>(|i| point(TAU * i as f32 / 24., r, d));
            self.cap(&ring, [0., 0., 1.], p);
        }
        for i in 0..8 {
            let a = TAU * i as f32 / 8.;
            let tip = point(a, if i % 2 == 0 { 0.87 } else { 0.48 }, 0.58);
            let center = point(a, 0., 0.58);
            let left = point(a - TAU / 16., 0.22, 0.58);
            let right = point(a + TAU / 16., 0.22, 0.58);
            self.cap(&[left, tip, center], [0., 0., 1.], gold);
            self.cap(&[center, tip, right], [0., 0., 1.], dark);
        }
    }
}
