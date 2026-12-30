use super::{cross, delta, offset, unit, vector, Builder, Paint, Vec3, ENAMEL, LANTERN, UP};
use bulanci_core::arena::map::{Material, Prop, PropKind};
use std::f32::consts::TAU;

const BRASS: Paint = Paint::solid([174, 110, 53]);
const IRON: Paint = Paint::solid([62, 50, 59]);
const THREAD: [[u8; 3]; 5] = [
    [45, 154, 143],
    [204, 67, 55],
    [255, 207, 101],
    [127, 93, 179],
    [221, 110, 153],
];

impl Builder {
    pub(super) fn turn(
        &mut self,
        origin: Vec3,
        size: f32,
        sides: usize,
        profile: &[[f32; 3]],
        paint: Paint,
    ) {
        let start = self.vertices.len() as u32;
        for (row, &[z, r, shade]) in profile.iter().enumerate() {
            let [pz, pr, _] = profile[row.saturating_sub(1)];
            let [nz, nr, _] = profile[(row + 1).min(profile.len() - 1)];
            for column in 0..sides {
                let (s, c) = (TAU * column as f32 / sides as f32).sin_cos();
                let normal = unit([c * (nz - pz), s * (nz - pz), pr - nr]);
                let p = offset(origin, [r * c * size, r * s * size, z * size]);
                self.vertex(p, normal, paint.shade(shade));
                if paint.surface == ENAMEL {
                    self.vertices.last_mut().unwrap().uv = [r * c, r * s];
                }
                if row > 0 {
                    let i = start + ((row - 1) * sides + column) as u32;
                    let j = if column + 1 == sides {
                        i + 1 - sides as u32
                    } else {
                        i + 1
                    };
                    let upper = sides as u32;
                    self.indices
                        .extend([i, j, j + upper, i, j + upper, i + upper]);
                }
            }
        }
    }

    pub(super) fn lantern(&mut self, pos: Vec3, floor: f32, id: u32, color: [u8; 3]) {
        let base = floor - pos[2];
        if base < -13. {
            self.turn(
                pos,
                1.,
                10,
                &[
                    [base, 8.5, 0.48],
                    [base + 2., 8.5, 0.74],
                    [base + 4., 5., 1.],
                    [base + 6., 3., 0.86],
                    [-11., 1.85, 0.7],
                    [-8., 2.45, 0.9],
                ],
                IRON,
            );
            self.turn(
                pos,
                1.,
                10,
                &[
                    [base + 2., 7., 0.76],
                    [base + 3., 7.5, 1.],
                    [base + 4., 5., 0.94],
                    [base + 5., 3.5, 0.65],
                ],
                BRASS,
            );
        }
        self.turn(
            pos,
            1.,
            10,
            &[
                [-12., 0., 0.6],
                [-11., 3., 0.62],
                [-9., 7., 0.78],
                [-7., 8., 1.],
                [-6., 6., 0.68],
            ],
            BRASS,
        );
        self.turn(
            pos,
            1.,
            12,
            &[
                [-7., 2., 0.68],
                [-6., 6., 0.85],
                [0., 7., 1.],
                [6., 6., 0.87],
                [8., 2., 0.65],
            ],
            Paint {
                surface: LANTERN + id,
                color,
                period: 1.,
            },
        );
        self.turn(
            pos,
            1.,
            10,
            &[
                [6., 4., 0.4],
                [6.8, 8.5, 0.46],
                [8., 8.5, 1.],
                [12., 3., 0.9],
                [14., 2.5, 0.96],
                [15., 0., 1.],
            ],
            BRASS,
        );
        for p in [[-6., 0., 0.], [6., 0., 0.], [0., -6., 0.], [0., 6., 0.]] {
            let center = offset(pos, p);
            self.turn(center, 1., 4, &[[-7., 0.9, 0.86], [7., 1., 1.]], IRON);
        }
    }

    pub(super) fn prop(&mut self, prop: &Prop) {
        let p = vector(prop.pos);
        let h = prop.size as f32;
        let seed = (prop.pos.x * 47 + prop.pos.y * 59).unsigned_abs() as usize;
        let shade = Paint::solid(THREAD[seed % THREAD.len()]);
        match prop.kind {
            PropKind::Mushroom => self.mushroom(p, h),
            PropKind::Pine => self.pine(p, h, seed),
            PropKind::Spool => self.spool(p, h, shade),
            PropKind::Pillow => self.pillow(p, h, shade),
            PropKind::Banner => self.banner(p, h, shade),
        }
    }

    fn mushroom(&mut self, p: Vec3, h: f32) {
        self.turn(
            p,
            h,
            12,
            &[
                [0., 0.23, 0.47],
                [0.09, 0.246, 0.86],
                [0.38, 0.146, 0.67],
                [0.58, 0.18, 0.47],
                [0.56, 0.406, 0.73],
                [0.62, 0.484, 0.85],
            ],
            Paint::solid([245, 214, 174]),
        );
        self.turn(
            p,
            h,
            18,
            &[
                [0.58, 0.46, 0.33],
                [0.61, 0.51, 0.72],
                [0.68, 0.53, 0.91],
                [0.78, 0.476, 1.],
                [0.91, 0.33, 1.],
                [0.975, 0.18, 1.],
                [1., 0., 1.],
            ],
            Paint {
                surface: ENAMEL,
                color: [245, 26, 13],
                period: 1.,
            },
        );
    }

    fn pine(&mut self, p: Vec3, h: f32, seed: usize) {
        self.turn(
            p,
            h,
            7,
            &[[0., 0.085, 0.63], [0.36, 0.056, 1.]],
            Paint::tile(Material::Timber),
        );
        let foliage = if seed % 2 == 0 {
            [65, 156, 63]
        } else {
            [45, 133, 87]
        };
        for (tier, (bottom, width, tip)) in
            [(0.19, 0.34, 0.64), (0.41, 0.292, 0.84), (0.62, 0.204, 1.)]
                .into_iter()
                .enumerate()
        {
            let edge = |i: usize| {
                let (s, c) = (TAU * (i as f32 + tier as f32 * 0.53) / 14.).sin_cos();
                let notch = if i % 2 == 1 { 0. } else { 0.18 };
                let r = h * width * (1. - notch);
                offset(p, [c * r, s * r, h * (bottom + notch * 0.4)])
            };
            let tip = offset(p, [0., 0., tip * h]);
            for i in 0..14 {
                let paint = Paint::solid(foliage).shade(0.82 + tier as f32 * 0.09);
                self.face([edge(i), edge(i + 1), tip, tip], paint, 0.62);
            }
        }
    }

    fn spool(&mut self, p: Vec3, h: f32, thread: Paint) {
        let wood = Paint::tile(Material::Timber);
        for z in [0., 0.88] {
            self.turn(
                p,
                h,
                12,
                &[
                    [z, 0., 0.7],
                    [z, 0.40, 0.72],
                    [z + 0.03, 0.42, 0.86],
                    [z + 0.10, 0.42, 1.],
                    [z + 0.12, 0.40, 1.],
                    [z + 0.12, 0., 1.],
                ],
                wood,
            );
        }
        self.turn(p, h, 10, &[[1.001, 0.07, 1.], [1.002, 0., 1.]], IRON);
        let mut profile = vec![[0.12, 0.29, 0.5]];
        for i in 0..9 {
            let at = 0.125 + 0.083 * i as f32;
            profile.extend([[at, 0.33, 0.8], [at + 0.044, 0.346, 1.]]);
        }
        profile.push([0.88, 0.31, 0.58]);
        self.turn(p, h, 12, &profile, thread);
    }

    fn pillow(&mut self, p: Vec3, h: f32, cloth: Paint) {
        const STEPS: usize = 24;
        let ring = |i: usize, r: f32, z: f32| {
            let (s, c) = (TAU * i as f32 / STEPS as f32).sin_cos();
            let squash = (c.powi(4) + s.powi(4)).sqrt().sqrt().recip();
            let corner = (2. * s * c).powi(10) * r.powi(5);
            let radius = r * h * squash * (1. + corner * 0.24);
            offset(
                p,
                [
                    c * radius * 0.56,
                    s * radius * 0.46,
                    h * (z + 0.07 * corner),
                ],
            )
        };
        let profile = [
            (0., 0.),
            (0.6, 0.07),
            (0.81, 0.27),
            (0.86, 0.44),
            (1., 0.49),
            (1., 0.52),
            (0.86, 0.54),
            (0.84, 0.71),
            (0.64, 0.9),
            (0.29, 0.96),
            (0., 0.88),
        ];
        let at = |i, j: usize| {
            let (r, z) = profile[j];
            ring(i, r, z)
        };
        let start = self.vertices.len();
        for row in 0..profile.len() {
            let paint = match row {
                4 | 5 => Paint::solid([252, 238, 211]),
                3 | 6 => cloth.shade(0.75),
                _ => cloth,
            };
            for i in 0..STEPS {
                let n = if row == 0 {
                    [0., 0., -1.]
                } else if row == profile.len() - 1 {
                    UP
                } else {
                    let around = delta(at(i + 1, row), at(i + STEPS - 1, row));
                    let along = delta(at(i, row + 1), at(i, row - 1));
                    unit(cross(around, along))
                };
                self.vertex(at(i, row), n, paint);
                if row > 0 {
                    let a = (start + (row - 1) * STEPS + i) as u32;
                    let b = (start + (row - 1) * STEPS + (i + 1) % STEPS) as u32;
                    self.indices.extend([
                        a,
                        b,
                        b + STEPS as u32,
                        a,
                        b + STEPS as u32,
                        a + STEPS as u32,
                    ]);
                }
            }
        }
        self.turn(
            p,
            h,
            8,
            &[[0.88, 0.044, 0.6], [0.92, 0.068, 1.], [0.94, 0., 1.]],
            BRASS,
        );
    }

    fn banner(&mut self, p: Vec3, h: f32, cloth: Paint) {
        self.turn(
            p,
            h,
            7,
            &[[0., 0.032, 0.7], [0.97, 0.022, 1.]],
            Paint::tile(Material::Timber),
        );
        self.turn(
            p,
            h,
            8,
            &[[0.93, 0.044, 0.7], [0.966, 0.055, 1.], [1., 0., 1.]],
            BRASS,
        );
        let sample = |i: usize, t: f32| {
            let v = i as f32 / 12.;
            let hem = 0.06 * (v * 5.).sin() + 0.08 * v;
            offset(
                p,
                [
                    h * v * 0.49,
                    h * (v * 8.).sin() * 0.06,
                    h * (0.93 - hem - t * 0.31),
                ],
            )
        };
        for i in 0..12 {
            for (top, bottom, shade) in
                [(0., 0.095, BRASS), (0.095, 0.91, cloth), (0.91, 1., BRASS)]
            {
                let [a, b, c, d] = [
                    sample(i, bottom),
                    sample(i + 1, bottom),
                    sample(i + 1, top),
                    sample(i, top),
                ];
                self.face([a, b, c, d], shade, 0.87);
                self.face([b, a, d, c], shade, 0.87);
            }
        }
    }
}
