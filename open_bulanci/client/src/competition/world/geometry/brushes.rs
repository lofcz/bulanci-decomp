use super::{cross, delta, midpoint, unit, Builder, Map, Paint, Vertex};
use bulanci_core::arena::scenery::{Brush, Cutout, CutoutFx, Shape};

const GROUND_TEXTURE: u32 = 128;
const SPRITE_ATLAS: u32 = 129;
const CANOPY: u32 = 1 << 8;
const ROOF: u32 = 1 << 9;

impl From<&Brush> for Paint {
    fn from(brush: &Brush) -> Self {
        Self {
            surface: brush.surface,
            color: brush.tint,
            period: brush.period,
        }
    }
}

impl Builder {
    pub(super) fn floor(&mut self, map: &Map) {
        let w = map.width as f32;
        let h = map.height as f32;
        let mut paint = map
            .brushes
            .iter()
            .find(|brush| matches!(brush.shape, Shape::Ground))
            .map(Paint::from)
            .unwrap_or_else(|| Paint::tile(map.ground));
        let textured = !map.ground_texture.is_empty();
        if textured {
            paint = Paint {
                surface: GROUND_TEXTURE,
                color: [255; 3],
                period: 1.,
            };
        }
        self.add(
            [-(super::CELL as f32), -(super::CELL as f32), 0.],
            None,
            true,
            |m| {
                m.block(
                    [0., 0., -48.],
                    [w, h, 0.],
                    paint,
                    if textured { 0. } else { 1. },
                );
                if textured {
                    for v in m
                        .vertices
                        .iter_mut()
                        .filter(|v| v.surface == GROUND_TEXTURE)
                    {
                        v.uv = [v.pos[0] / w, v.pos[1] / h];
                    }
                }
            },
        );
    }

    pub(super) fn brush(&mut self, brush: &Brush, map: &Map) {
        let solid = brush.solid.and_then(|i| map.solids.get(i as usize));
        let origin = match &brush.shape {
            Shape::Ground | Shape::Clip => return,
            Shape::Lathe { origin, .. } => *origin,
            Shape::Runner => match solid {
                Some(s) => midpoint(s),
                None => return,
            },
            Shape::Block { lo, .. } => *lo,
            Shape::Quad { points, .. } => points[0],
            Shape::Cap { points, .. } if points.len() >= 3 => points[0],
            Shape::Cap { .. } => return,
        };
        let paint = Paint::from(brush);
        self.add(
            solid.map(midpoint).unwrap_or(origin),
            brush.part,
            true,
            |m| match &brush.shape {
                Shape::Ground | Shape::Clip => (),
                Shape::Lathe {
                    origin,
                    profile,
                    sides,
                } => m.turn(*origin, 1., usize::from(*sides), profile, paint),
                Shape::Runner => m.runner(solid.unwrap()),
                Shape::Block { lo, hi, edge } => m.block(*lo, *hi, paint, *edge),
                Shape::Quad { points, shade } => m.face(*points, paint, *shade),
                Shape::Cap { points, normal } => m.cap(points, unit(*normal), paint),
            },
        );
    }

    pub(super) fn image(&mut self, image: &Cutout) {
        let shadows = image.cast_shadow && image.tilt.cos().abs() > 0.05;
        if !image.overhead() {
            self.add(image.origin, image.part, shadows, |m| m.cutout(image));
            return;
        }
        let first = self.vertices.len();
        self.cutout(image);
        let mut bounds = super::Bounds::default();
        for v in &self.vertices[first..] {
            bounds.include(v.pos);
        }
        let start = self.overlay_indices.len() as u32;
        self.overlay_indices.append(&mut self.indices);
        let range = start..self.overlay_indices.len() as u32;
        self.overlays.push(bounds.chunk(range, image.part, shadows));
    }

    pub(super) fn cutout(&mut self, image: &Cutout) {
        let [r, g, b] = image.tint;
        let cover = if image.roof {
            ROOF
        } else if image.overhead() {
            CANOPY
        } else {
            0
        };
        let surface = SPRITE_ATLAS + image.fx as u32 + cover;
        let tint = |height: f32| {
            [
                r,
                g,
                b,
                if image.fx == CutoutFx::Wind {
                    (255. * height).round() as u8
                } else {
                    255
                },
            ]
        };
        if image.vertices.is_empty() {
            let points = image.corners();
            let normal = unit(cross(
                delta(points[1], points[0]),
                delta(points[3], points[0]),
            ));
            let [l, t, right, bottom] = image.uv;
            let uv = [[l, t], [right, t], [right, bottom], [l, bottom]];
            let i = self.vertices.len() as u32;
            for (corner, (pos, uv)) in points.into_iter().zip(uv).enumerate() {
                self.vertices.push(Vertex {
                    pos,
                    normal,
                    uv,
                    tint: tint(if corner < 2 { 1. } else { 0. }),
                    surface,
                });
            }
            self.indices.extend([i, i + 1, i + 2, i, i + 2, i + 3]);
            return;
        }

        let base = self.vertices.len();
        let [lo, hi] = image
            .vertices
            .iter()
            .fold([f32::INFINITY, f32::NEG_INFINITY], |[lo, hi], p| {
                [lo.min(p[2]), hi.max(p[2])]
            });
        self.vertices
            .extend(image.vertices.iter().map(|&[x, y, z, u, v]| Vertex {
                pos: [x, y, z],
                normal: [0.; 3],
                uv: [u, v],
                tint: tint(if hi > lo {
                    (z - lo) / (hi - lo)
                } else {
                    (v - image.uv[3]) / (image.uv[1] - image.uv[3])
                }),
                surface,
            }));
        let vertices = &mut self.vertices[base..];
        for &[a, b, c] in image.indices.as_chunks::<3>().0 {
            let [p, q, r] = [a, b, c].map(|i| vertices[i as usize].pos);
            let area = cross(delta(q, p), delta(r, p));
            for i in [a, b, c] {
                let v = &mut vertices[i as usize];
                v.normal = super::offset(v.normal, area);
                self.indices.push(base as u32 + i);
            }
        }
        let grounded = image.fx == CutoutFx::None && !image.cast_shadow && lo == 0.;
        for v in vertices {
            if grounded && v.pos[2] == 0. {
                v.tint[3] = 0;
                v.normal = super::UP;
                continue;
            }
            v.normal = if v.normal == [0.; 3] {
                super::UP
            } else {
                unit(v.normal)
            };
        }
    }
}
