use super::{offset, vector, Bounds, Builder, Chunk, Geometry, Vec3, Vertex, CELL};
use bulanci_core::arena::map::{Prop, PropKind};
use bytemuck::{Pod, Zeroable};
use std::mem::size_of;
use std::ops::Range;
use std::sync::LazyLock;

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
    placements: Vec<Instance>,
}

pub(in super::super) struct Batch {
    pub indices: Range<u32>,
    pub instances: Range<u32>,
    pub chunks: Vec<Chunk>,
}

macro_rules! models {
    ($($name:ident => $file:literal),* $(,)?) => {
        $(pub(super) static $name: LazyLock<Model> = LazyLock::new(|| {
            Model::decode($file, include_bytes!(concat!("../../../../../assets/studio/props/", $file, ".obms")))
        });)*
    };
}

models!(
    PINE => "pine",
    MUSHROOM => "mushroom",
    PILLOW => "pillow",
    SPOOL => "spool",
    BANNER => "banner",
    CRATE => "crate",
    MILL_WHEEL => "mill",
    STALL => "stall",
    TIMBER => "timber",
    BRICK => "brick",
    STONE => "stone",
    FLOWERS => "flowers",
);

impl Model {
    fn decode(name: &'static str, bytes: &[u8]) -> Self {
        assert_eq!(&bytes[..4], b"OBMS");
        let word = |data: &[u8]| u32::from_le_bytes(data.try_into().unwrap());
        let count = word(&bytes[4..8]) as usize;
        let length = word(&bytes[8..12]) as usize;
        let (vertices, triangles) = bytes[12..].split_at(count * size_of::<Vertex>());
        assert_eq!(length * size_of::<u32>(), triangles.len());
        assert_eq!(length % 3, 0);
        let vertices: Box<[Vertex]> = vertices
            .chunks_exact(size_of::<Vertex>())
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
        let mut bounds = Bounds::default();
        for vertex in &vertices {
            bounds.include(vertex.pos);
        }
        let indices = triangles.chunks_exact(size_of::<u32>()).map(word).collect();
        Self {
            name,
            bounds,
            vertices,
            indices,
        }
    }

    pub(super) fn place(
        &'static self,
        mesh: &mut Builder,
        origin: Vec3,
        size: Vec3,
        yaw: f32,
        dye: [u8; 3],
    ) {
        let (s, c) = yaw.sin_cos();
        let [r, g, b] = dye;
        mesh.groups
            .entry(self.name)
            .or_insert_with(|| Group {
                model: self,
                placements: Vec::new(),
            })
            .placements
            .push(Instance {
                origin,
                size,
                rotation: [c, s],
                tint: [r, g, b, 255],
            });
    }
}

impl Group {
    pub(super) fn batch(mut self, mesh: &mut Geometry) {
        let start = mesh.vertices.len() as u32;
        let index = mesh.indices.len() as u32;
        let first = mesh.instances.len() as u32;
        mesh.vertices.extend_from_slice(&self.model.vertices);
        mesh.indices
            .extend(self.model.indices.iter().map(|i| i + start));
        self.placements.sort_by_key(Instance::sector);
        let mut chunks = Vec::new();
        for cell in self.placements.chunk_by(|x, y| x.sector() == y.sector()) {
            let mut bounds = Bounds::default();
            for item in cell {
                for corner in self.model.bounds.corners() {
                    bounds.include(item.transform(corner));
                }
            }
            let at = mesh.instances.len() as u32;
            mesh.instances.extend_from_slice(cell);
            chunks.push(bounds.chunk(at..mesh.instances.len() as u32));
        }
        mesh.models.push(Batch {
            indices: index..mesh.indices.len() as u32,
            instances: first..mesh.instances.len() as u32,
            chunks,
        });
    }
}

const THREAD: [[u8; 3]; 5] = [
    [45, 154, 143],
    [204, 67, 55],
    [255, 207, 101],
    [127, 93, 179],
    [221, 110, 153],
];

impl Builder {
    pub(super) fn prop(&mut self, prop: &Prop) {
        let seed = (prop.pos.x * 47 + prop.pos.y * 59 + prop.size * 3).unsigned_abs() as usize;
        let model = match prop.kind {
            PropKind::Mushroom => &MUSHROOM,
            PropKind::Pine => &PINE,
            PropKind::Pillow => &PILLOW,
            PropKind::Spool => &SPOOL,
            PropKind::Banner => &BANNER,
        };
        let angle = ((seed % 31) as f32 - 15.) * 0.044;
        model.place(
            self,
            vector(prop.pos),
            [prop.size as f32; 3],
            angle,
            THREAD[seed % THREAD.len()],
        );
    }
}

#[cfg(test)]
mod tests {
    use super::super::{dot, PAINT};
    use super::*;

    #[test]
    fn studio_meshes_preserve_dye_masks_and_share_vertices_between_placements() {
        for model in [
            &PINE,
            &MUSHROOM,
            &PILLOW,
            &SPOOL,
            &BANNER,
            &CRATE,
            &MILL_WHEEL,
            &STALL,
            &TIMBER,
            &BRICK,
            &STONE,
            &FLOWERS,
        ] {
            let mut mesh = Builder::default();
            model.place(
                &mut mesh,
                [10., 90., 22.],
                [192., 64., 96.],
                0.7,
                [215, 52, 84],
            );
            assert!(!model.indices.is_empty());
            assert!(model
                .indices
                .iter()
                .all(|i| (*i as usize) < model.vertices.len()));
            model.place(&mut mesh, [10., 980., 1.], [88.; 3], 1.9, [255; 3]);
            let geometry = mesh.finish();
            assert_eq!(geometry.models.len(), 1);
            assert_eq!(geometry.instances.len(), 3);
            assert_eq!(geometry.vertices.len(), model.vertices.len());
            assert_eq!(geometry.indices.len(), model.indices.len());
            for v in &geometry.vertices {
                assert!(v.pos.into_iter().chain(v.uv).all(f32::is_finite));
                assert!((dot(v.normal, v.normal) - 1.).abs() < 1e-3);
                assert!(v.surface <= PAINT + 1);
                assert!(matches!(v.tint[3], 0 | 255));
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
