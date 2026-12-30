use super::{delta, vector, Builder, Material, Paint, Ramp, Solid};

pub(super) const RUNNER: u32 = 17;
const BRICK: u32 = 19;
const GOLD: Paint = Paint::solid([230, 160, 63]);
const BLUE: Paint = Paint::solid([57, 52, 101]);

impl Builder {
    pub(super) fn runner(&mut self, solid: &Solid) {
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
                v.surface = BRICK;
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
