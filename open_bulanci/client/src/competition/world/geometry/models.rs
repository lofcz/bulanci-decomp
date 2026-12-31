use super::{offset, Bounds, Builder, Chunk, Geometry, Vec3, Vertex, CELL};
use bulanci_core::arena::scenery::{self, MeshInstance};
use bytemuck::{Pod, Zeroable};
use std::collections::BTreeMap;
use std::mem::size_of;
use std::ops::Range;
use std::sync::{LazyLock, OnceLock};

mod lod;

pub(super) struct Model {
    name: &'static str,
    bounds: Bounds,
    vertices: Box<[Vertex]>,
    indices: Box<[u32]>,
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
pub(in super::super) struct Instance {
    origin: Vec3,
    size: Vec3,
    rotation: [f32; 2],
    tint: [u8; 4],
}

impl Instance {
    pub(super) fn lower(mut self, drop: i32) -> Self {
        self.origin[2] -= drop as f32;
        self
    }

    pub(super) const IDENTITY: Self = Self {
        origin: [0.; 3],
        size: [1.; 3],
        rotation: [1., 0.],
        tint: [255; 4],
    };

    pub fn format() -> wgpu::VertexBufferLayout<'static> {
        const ATTRIBUTES: [wgpu::VertexAttribute; 4] = wgpu::vertex_attr_array![
            5=>Float32x3,6=>Float32x3,7=>Float32x2,8=>Unorm8x4
        ];
        wgpu::VertexBufferLayout {
            array_stride: size_of::<Self>() as _,
            step_mode: wgpu::VertexStepMode::Instance,
            attributes: &ATTRIBUTES,
        }
    }

    fn sector(&self) -> (i32, i32) {
        let chunk = 2 * CELL;
        (
            (self.origin[0] as i32).div_euclid(chunk),
            (self.origin[1] as i32).div_euclid(chunk),
        )
    }

    pub(super) fn transform(&self, p: Vec3) -> Vec3 {
        let [x, y, z] = std::array::from_fn(|i| p[i] * self.size[i]);
        let [c, s] = self.rotation;
        offset(self.origin, [c * x - s * y, s * x + c * y, z])
    }
}

pub(super) struct Group {
    model: &'static Model,
    placements: Vec<(Instance, Option<u16>)>,
}

pub(in super::super) struct Batch {
    pub indices: Range<u32>,
    distant: Option<lod::Distant>,
    #[cfg(test)]
    pub instances: Range<u32>,
    pub chunks: Vec<Chunk>,
}

static MODELS: LazyLock<BTreeMap<&'static str, OnceLock<Model>>> = LazyLock::new(|| {
    scenery::meshes()
        .into_iter()
        .map(|name| (name, OnceLock::new()))
        .collect()
});

pub(super) fn model(name: &str) -> Option<&'static Model> {
    let (&id, slot) = MODELS.get_key_value(name)?;
    Some(slot.get_or_init(|| Model::decode(id, scenery::mesh(id).unwrap())))
}

impl Model {
    fn decode(name: &'static str, mesh: &scenery::Mesh) -> Self {
        let word = |data: &[u8]| u32::from_le_bytes(data.try_into().unwrap());
        let vertices = mesh
            .vertices
            .chunks_exact(scenery::VERTEX_BYTES)
            .map(|v| {
                let channel = |i: usize| f32::from_bits(word(&v[4 * i..4 * i + 4]));
                Vertex {
                    pos: [channel(0), channel(1), channel(2)],
                    normal: [channel(3), channel(4), channel(5)],
                    uv: [channel(6), channel(7)],
                    tint: v[32..36].try_into().unwrap(),
                    surface: word(&v[36..]),
                }
            })
            .collect();
        Self {
            name,
            vertices,
            bounds: Bounds {
                lo: mesh.lo,
                hi: mesh.hi,
            },
            indices: mesh.indices.chunks_exact(4).map(word).collect(),
        }
    }

    pub(super) fn fit(&'static self, mesh: &mut Builder, lo: Vec3, hi: Vec3, part: u16) {
        let size = std::array::from_fn(|i| {
            let span = self.bounds.hi[i] - self.bounds.lo[i];
            if span > f32::EPSILON {
                (hi[i] - lo[i]) / span
            } else {
                1.
            }
        });
        let origin = std::array::from_fn(|i| {
            (lo[i] + hi[i] - size[i] * (self.bounds.lo[i] + self.bounds.hi[i])) * 0.5
        });
        self.place(mesh, origin, size, 0., [255; 4], Some(part));
    }

    pub(super) fn instance(&'static self, mesh: &mut Builder, item: &MeshInstance) {
        let [r, g, b] = item.tint;
        let slot = item.light.unwrap_or(u8::MAX);
        self.place(
            mesh,
            item.origin,
            item.size,
            item.yaw,
            [r, g, b, slot],
            item.part,
        );
    }

    fn place(
        &'static self,
        mesh: &mut Builder,
        origin: Vec3,
        size: Vec3,
        yaw: f32,
        tint: [u8; 4],
        part: Option<u16>,
    ) {
        let (s, c) = yaw.sin_cos();
        mesh.groups
            .entry(self.name)
            .or_insert_with(|| Group {
                model: self,
                placements: Vec::new(),
            })
            .placements
            .push((
                Instance {
                    origin,
                    size,
                    rotation: [c, s],
                    tint,
                },
                part,
            ));
    }
}

impl Group {
    pub(super) fn batch(mut self, mesh: &mut Geometry) {
        let start = mesh.vertices.len() as u32;
        let index = mesh.indices.len() as u32;
        #[cfg(test)]
        let first = mesh.instances.len() as u32;
        mesh.vertices.extend_from_slice(&self.model.vertices);
        mesh.indices
            .extend(self.model.indices.iter().map(|i| i + start));
        self.placements
            .sort_by_key(|(item, part)| (*part, item.sector()));
        let mut chunks = Vec::new();
        for cell in self
            .placements
            .chunk_by(|(x, a), (y, b)| a == b && x.sector() == y.sector())
        {
            let mut bounds = Bounds::default();
            let at = mesh.instances.len() as u32;
            for (item, _) in cell {
                for corner in self.model.bounds.corners() {
                    bounds.include(item.transform(corner));
                }
                mesh.instances.push(*item);
            }
            chunks.push(bounds.chunk(at..mesh.instances.len() as u32, cell[0].1, true));
        }
        let indices = index..mesh.indices.len() as u32;
        let distant = self.distant(mesh);
        mesh.models.push(Batch {
            indices,
            distant,
            #[cfg(test)]
            instances: first..mesh.instances.len() as u32,
            chunks,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::super::{dot, PAVING};
    use super::*;

    #[test]
    fn mushroom_caps_share_a_grounded_stem_without_a_gap() {
        let map = super::super::map_by_slug("grove");
        let mut styles = std::collections::BTreeSet::new();
        let mut distant = 0;
        for stem in map.scenery.iter().filter(|p| p.mesh == "mushroom_stem") {
            let cap = map
                .scenery
                .iter()
                .find(|p| {
                    p.origin[..2] == stem.origin[..2]
                        && p.origin[2] > stem.origin[2]
                        && p.mesh.starts_with("mushroom")
                })
                .unwrap();
            let top =
                |p: &MeshInstance| p.origin[2] + p.size[2] * model(&p.mesh).unwrap().bounds.hi[2];
            assert!(top(stem) > cap.origin[2]);
            if stem.canopy > 0 {
                assert_eq!(stem.origin[2], 0.);
                assert!((top(cap) - (stem.canopy_z + stem.canopy) as f32).abs() < 0.001);
                styles.insert(&cap.mesh);
            } else {
                distant += 1;
            }
        }
        assert_eq!(styles.len(), 3);
        assert!(distant > 0);
    }

    #[test]
    fn bridge_paving_aligns_with_the_world_grid_on_ramps_and_decks() {
        use super::super::{Material, Paint, Ramp};
        let mut covered = [[false; 2]; 2];
        for s in &super::super::map_by_slug("grove").solids {
            if !matches!(s.material, Material::Stone | Material::Timber)
                || (s.min.z == 0 && s.ramp == Ramp::Flat)
            {
                continue;
            }
            let mut mesh = Builder::default();
            mesh.solid(s, Material::Grass);
            let tile = Paint::tile(s.material);
            let stone = s.material == Material::Stone;
            let surface: Vec<_> = mesh.vertices.iter().filter(|v| v.normal[2] > 0.9).collect();
            assert_eq!(surface.len(), 4);
            for v in surface {
                assert_eq!(v.surface, if stone { PAVING } else { tile.surface });
                assert_eq!(v.uv, [v.pos[0] / tile.period, v.pos[1] / tile.period]);
                assert_eq!(v.pos[2], s.top(v.pos[0] as i32, v.pos[1] as i32) as f32);
            }
            covered[usize::from(stone)][usize::from(s.ramp == Ramp::Flat)] = true;
            let mut market = Builder::default();
            market.solid(s, Material::Sand);
            assert!(market.vertices.iter().all(|v| v.surface != PAVING));
        }
        assert_eq!(covered, [[true; 2]; 2]);
    }

    #[test]
    fn studio_meshes_preserve_dye_masks_and_wind_weights_between_placements() {
        for name in scenery::meshes() {
            let model = model(name).unwrap();
            let mut mesh = Builder::default();
            let mut item = MeshInstance::new(name, [10., 90., 22.], [192., 64., 96.]);
            item.yaw = 0.7;
            item.tint = [215, 52, 84];
            item.light = Some(42);
            model.instance(&mut mesh, &item);
            assert!(!model.indices.is_empty());
            assert!(model
                .indices
                .iter()
                .all(|i| (*i as usize) < model.vertices.len()));
            model.place(&mut mesh, [10., 980., 1.], [88.; 3], 1.9, [255; 4], None);
            let geometry = mesh.finish();
            assert_eq!(geometry.models.len(), 1);
            assert_eq!(geometry.instances.len(), 3);
            assert_eq!(geometry.instances[1].tint, [215, 52, 84, 42]);
            assert_eq!(geometry.instances[2].tint, [255; 4]);
            assert_eq!(geometry.vertices.len(), model.vertices.len());
            assert_eq!(geometry.indices.len(), model.indices.len());
            let packed = scenery::mesh(name).unwrap().vertices;
            for (v, source) in geometry
                .vertices
                .iter()
                .zip(packed.chunks_exact(scenery::VERTEX_BYTES))
            {
                assert!(v.pos.into_iter().chain(v.uv).all(f32::is_finite));
                assert!((dot(v.normal, v.normal) - 1.).abs() < 1e-3);
                assert!(
                    v.surface < scenery::SURFACE_COUNT
                        || matches!(v.surface, scenery::SPARK | scenery::BREEZE)
                );
                assert_eq!(v.tint, source[32..36], "{name} lost its vertex weights");
                if v.surface != scenery::BREEZE {
                    assert!(matches!(v.tint[3], 0 | 255));
                }
            }
            for cell in &geometry.models[0].chunks {
                for i in cell.range.clone() {
                    for v in &geometry.vertices {
                        let point = geometry.instances[i as usize].transform(v.pos);
                        for k in 0..3 {
                            assert!((point[k] - cell.center[k]).abs() <= cell.half[k] + 0.001);
                        }
                    }
                }
            }
        }
    }
}
