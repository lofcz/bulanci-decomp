use super::{offset, unit, Builder, Paint, Vec3, LANTERN};
use std::f32::consts::TAU;

const BRASS: Paint = Paint::solid([174, 110, 53]);
const IRON: Paint = Paint::solid([62, 50, 59]);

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
}
