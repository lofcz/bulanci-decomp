use super::super::{delta, dot, unit, vector, Uniforms, Vec3, Vector, LAMPS};
use super::{rays, Occlusion, BURST, LAMP, WIDTH};
use crate::competition::world::Scene;

const SQUASH: f32 = 0.74;

fn projection([x, y, z]: Vec3) -> Vec3 {
    [x, y, z * SQUASH]
}

pub(super) fn directions(side: usize) -> Vec<Vec3> {
    rays(side)
        .into_iter()
        .map(|d| unit(projection(d)))
        .collect()
}

#[derive(Clone, Copy, PartialEq)]
pub(super) struct Caster {
    offset: Vec3,
    radius: f32,
    distance: f32,
}

impl Caster {
    fn new([x, y, z, reach]: Vector, center: Vec3, radius: f32) -> Option<Self> {
        let path = delta(center, [x, y, z]);
        let d2 = dot(path, path);
        if d2 >= reach * reach || radius < 2. {
            return None;
        }
        let offset = projection(path);
        if dot(offset, offset) <= radius * radius {
            return None;
        }
        Some(Self {
            offset,
            radius,
            distance: d2.sqrt(),
        })
    }

    fn rasterize(&self, reach: f32, rays: &[Vec3], texels: &mut [[u8; 4]]) {
        let depth = (self.distance * 255. / reach).round() as u8;
        let d2 = dot(self.offset, self.offset);
        let penumbra = (1.4 + self.distance * 0.035).min(self.radius);
        let inner = d2 - (self.radius - penumbra).powi(2);
        let outer = d2 - (self.radius + penumbra).powi(2);
        let fade = 255. / (inner - outer);
        for (&ray, texel) in rays.iter().zip(texels) {
            let at = dot(ray, self.offset);
            let projected = at * at;
            if at <= 0. || projected <= outer || texel[0] <= depth {
                continue;
            }
            let coverage = ((projected - outer) * fade).round() as u8;
            if coverage > texel[2] || (coverage == texel[2] && depth < texel[1]) {
                texel[1] = depth;
                texel[2] = coverage;
            }
        }
    }
}

#[derive(Default)]
pub(super) struct Emitter {
    pub texels: Vec<[u8; 4]>,
    previous: Vec<Caster>,
    dirty: bool,
}

impl Emitter {
    pub fn reset(&mut self, depths: &[u8]) {
        self.texels.clear();
        self.texels.extend(depths.iter().map(|&d| [d, 255, 0, 0]));
        self.previous.clear();
        self.dirty = true;
    }

    fn project(&mut self, light: Vector, rays: &[Vec3], casters: &[Caster]) -> bool {
        if self.previous == casters {
            return std::mem::take(&mut self.dirty);
        }
        if !self.previous.is_empty() {
            for texel in &mut self.texels {
                texel[1] = 255;
                texel[2] = 0;
            }
        }
        for caster in casters {
            caster.rasterize(light[3], rays, &mut self.texels);
        }
        self.previous.clear();
        self.previous.extend_from_slice(casters);
        self.dirty = false;
        true
    }
}

impl Occlusion {
    pub(super) fn project(
        &mut self,
        queue: &wgpu::Queue,
        uniforms: &Uniforms,
        scene: &Scene,
    ) -> u128 {
        let mut active = 0_u128;
        for &handle in uniforms.tiles.iter().flatten().filter(|&&id| id > 0) {
            active |= 1 << (handle - 1);
        }
        let mut dirty = 0;
        while active != 0 {
            let index = active.trailing_zeros() as usize;
            active &= active - 1;
            let source = uniforms.lights[index].origin;
            let nearby = &mut self.nearby;
            nearby.clear();
            nearby.extend(scene.shadows.iter().filter_map(|s| {
                let mut center = vector(s.foot);
                let radius = s.radius * 0.62;
                center[2] += radius / SQUASH;
                Caster::new(source, center, radius)
            }));
            nearby.extend(scene.fragments.iter().filter_map(|piece| {
                let [x, y, z] = piece.half;
                let area = (x * y).max((y * z).max(z * x));
                let radius = area.sqrt() * 0.72 * (piece.life * 6.).min(1.);
                Caster::new(source, piece.pos, radius)
            }));
            let (tile, base, side, rays) = if index < LAMPS {
                (index, 0, LAMP, &self.lamp_rays)
            } else {
                (index - LAMPS, WIDTH, BURST, &self.flash_rays)
            };
            let emitter = &mut self.emitters[index];
            if emitter.project(source, rays, nearby) {
                Self::write(&self.view, queue, tile, base, side, &emitter.texels);
                dirty |= 1_u128 << index;
            }
        }
        dirty
    }
}
