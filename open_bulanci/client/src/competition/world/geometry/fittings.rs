use super::{models, outskirts::Variation, vector, Builder, Paint, Vec3};
use bulanci_core::arena::map::{Map, Material, PropKind, Ramp, Solid, Theme};
use bulanci_core::arena::Point;
use std::f32::consts::PI;

impl Builder {
    pub(super) fn crate_stack(&mut self, s: &Solid) -> bool {
        if s.material != Material::Timber || s.min.z != 0 || s.ramp != Ramp::Flat || s.max.z > 64 {
            return false;
        }
        let [x, y, _] = vector(s.min);
        let [x1, y1, h] = vector(s.max);
        let columns = ((x1 - x) / 56.).round().max(1.);
        let rows = ((y1 - y) / 56.).round().max(1.);
        let width = (x1 - x) / columns;
        let depth = (y1 - y) / rows;
        for i in 0..columns as usize {
            for j in 0..rows as usize {
                let center = [
                    x + (i as f32 + 0.5) * width,
                    y + (j as f32 + 0.5) * depth,
                    0.,
                ];
                models::CRATE.place(self, center, [width, depth, h], 0., [255; 3]);
            }
        }
        true
    }

    pub(super) fn tree_footing(map: &Map, solid: &Solid) -> bool {
        if map.theme != Theme::Grove
            || solid.min.z > 0
            || !matches!(solid.material, Material::Timber | Material::Sand)
        {
            return false;
        }
        let x = (solid.min.x + solid.max.x) / 2;
        let y = (solid.min.y + solid.max.y) / 2;
        let p = Point::new(x, y, solid.max.z);
        map.props
            .iter()
            .any(|tree| tree.pos == p && matches!(tree.kind, PropKind::Mushroom | PropKind::Pine))
    }

    pub(super) fn fittings(&mut self, map: &Map, s: &Solid) {
        self.trim(s);
        match (s.material, map.theme) {
            (_, Theme::Grove) if s.ramp != Ramp::Flat => self.ramp_berries(s),
            (Material::Brick, Theme::Mill) if s.max.x - s.min.x >= 160 && s.max.z >= 84 => {
                let x = (s.min.x + s.max.x) as f32 * 0.5;
                let size = 0.76 * s.max.z as f32;
                let wheel = [x, s.max.y as f32 - 3., (s.max.z as f32 - size) * 0.5];
                models::MILL_WHEEL.place(self, wheel, [size; 3], 0., [255; 3]);
            }
            (Material::Canvas, Theme::Fair) if s.min.z > 0 => self.awning(map, s),
            (Material::Steel, Theme::Mill) if s.ramp != Ramp::Flat || s.min.z > 0 => {
                self.walkway(s)
            }
            _ => {}
        }
    }

    fn ramp_berries(&mut self, s: &Solid) {
        let [x, y, _] = vector(s.min);
        let [end_x, end_y, _] = vector(s.max);
        let mut variation = Variation((s.min.x * 47 + s.min.y * 59).unsigned_abs());
        for side in [-1., 1.] {
            let step = variation.range(3., 37.);
            let margin = variation.range(9., 16.);
            let across = |a: f32, b: f32| if side < 0. { a - margin } else { b + margin };
            let p = match s.ramp {
                Ramp::East => [x + step, across(y, end_y), 0.],
                Ramp::West => [end_x - step, across(y, end_y), 0.],
                Ramp::South => [across(x, end_x), y + step, 0.],
                Ramp::North => [across(x, end_x), end_y - step, 0.],
                Ramp::Flat => return,
            };
            self.berry_bush(p, &mut variation);
        }
    }

    fn trim(&mut self, s: &Solid) {
        if s.min.z != 0 || s.ramp != Ramp::Flat || s.max.z < 36 {
            return;
        }
        let panel = match s.material {
            Material::Brick => &models::BRICK,
            Material::Stone => &models::STONE,
            Material::Timber if s.max.z > 64 => &models::TIMBER,
            _ => return,
        };
        let width = (s.max.x - s.min.x) as f32;
        let depth = (s.max.y - s.min.y) as f32;
        let length = width.max(depth);
        let breadth = width.min(depth);
        let count = (length / 109.).round().max(1.);
        let segment = length / count;
        let size = [segment, breadth, s.max.z as f32];
        for i in 0..count as usize {
            let t = segment * (i as f32 + 0.5);
            let (dx, dy, yaw) = if width >= depth {
                (t, breadth * 0.5, 0.)
            } else {
                (breadth * 0.5, t, PI * 0.5)
            };
            let origin = [s.min.x as f32 + dx, s.min.y as f32 + dy, 0.];
            panel.place(self, origin, size, yaw, [255; 3]);
        }
    }

    fn awning(&mut self, map: &Map, s: &Solid) {
        let [left, back, _] = vector(s.min);
        let [right, front, z] = vector(s.max);
        let lamp = map.lights.iter().min_by_key(|l| {
            let x = (s.min.x + s.max.x) / 2;
            l.pos.distance_squared(Point::new(x, s.max.y, s.min.z))
        });
        let mut stripe = Paint::tile(Material::Canvas);
        stripe.color = if lamp.is_some_and(|l| l.color[2] > l.color[0]) {
            [54, 203, 220]
        } else {
            [242, 65, 57]
        };
        let origin = [(left + right) * 0.5, (back + front) * 0.5, 0.];
        let size = [right - left, front - back, s.min.z as f32];
        models::STALL.place(self, origin, size, 0., stripe.color);
        let panels = ((right - left) / 16.).round() as usize;
        let width = (right - left) / panels as f32;
        for i in 0..panels {
            let paint = if i % 2 == 0 {
                stripe
            } else {
                Paint::tile(Material::Canvas)
            };
            let point = |u: f32| -> (Vec3, Vec3, Vec3) {
                let x = left + (i as f32 + u) * width;
                let arch = (PI * u).sin();
                let top = z + 1.5 + arch * 1.4;
                (
                    [x, back, top + 9.],
                    [x, front + 4., top],
                    [x, front + 3., z - 11. - arch * 6.],
                )
            };
            for step in 0..5 {
                let (a, b, c) = point(step as f32 / 5.);
                let (d, e, f) = point((step + 1) as f32 / 5.);
                self.face([a, d, e, b], paint, 0.86);
                self.face([f, c, b, e], paint, 0.73);
            }
        }
        for x in [left, right] {
            self.turn(
                [x, front + 3., z],
                1.,
                7,
                &[
                    [-16., 2., 0.85],
                    [-15., 3., 1.],
                    [2., 2., 0.81],
                    [3., 0., 1.],
                ],
                Paint::solid([211, 151, 47]),
            );
        }
    }

    fn walkway(&mut self, s: &Solid) {
        let [x, y, z] = vector(s.min);
        let [x1, y1, h] = vector(s.max);
        let horizontal = x1 - x >= y1 - y;
        let (length, width) = if horizontal {
            (x1 - x, y1 - y)
        } else {
            (y1 - y, x1 - x)
        };
        if width < 44. {
            return;
        }
        let hazard = Paint::solid([237, 169, 50]);
        let rail = Paint::solid([58, 60, 74]);
        let vertex = |u: f32, v: f32, offset: f32| {
            let t = match s.ramp {
                Ramp::Flat => 1.,
                Ramp::East | Ramp::South => u / length,
                Ramp::West | Ramp::North => 1. - u / length,
            };
            let altitude = z + t * (h - z) + offset;
            if horizontal {
                [x + u, y + v, altitude]
            } else {
                [x1 - v, y + u, altitude]
            }
        };
        for edge in [4., width - 12.] {
            self.face(
                [
                    vertex(2., edge, 0.5),
                    vertex(length - 2., edge, 0.5),
                    vertex(length - 2., edge + 8., 0.5),
                    vertex(2., edge + 8., 0.5),
                ],
                rail,
                1.,
            );
            let mut u = 6.;
            while u + 20. < length {
                self.face(
                    [
                        vertex(u, edge + 0.4, 0.8),
                        vertex(u + 10., edge + 0.4, 0.8),
                        vertex(u + 16., edge + 7.6, 0.8),
                        vertex(u + 6., edge + 7.6, 0.8),
                    ],
                    hazard,
                    0.9,
                );
                u += 23.;
            }
        }
        if s.ramp != Ramp::Flat {
            let mut u = 16.;
            while u + 12. < length {
                self.face(
                    [
                        vertex(u, 17., 0.5),
                        vertex(u + 2., 17., 0.5),
                        vertex(u + 2., width - 17., 0.5),
                        vertex(u, width - 17., 0.5),
                    ],
                    Paint::solid([122, 125, 132]),
                    0.42,
                );
                u += 26.;
            }
        }
    }
}
