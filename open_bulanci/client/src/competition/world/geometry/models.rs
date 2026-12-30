use super::{offset, unit, vector, Builder, Vec3, Vertex};
use bulanci_core::arena::map::{Prop, PropKind};
use std::mem::size_of;
use std::sync::LazyLock;

pub(super) struct Model {
    vertices: Box<[Vertex]>,
    indices: Box<[u32]>,
}

macro_rules! models {
    ($($name:ident => $file:literal),* $(,)?) => {
        $(pub(super) static $name: LazyLock<Model> = LazyLock::new(|| {
            Model::decode(include_bytes!(concat!("../../../../../assets/studio/props/", $file, ".obms")))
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
    fn decode(bytes: &[u8]) -> Self {
        assert_eq!(&bytes[..4], b"OBMS");
        let word = |data: &[u8]| u32::from_le_bytes(data.try_into().unwrap());
        let count = word(&bytes[4..8]) as usize;
        let length = word(&bytes[8..12]) as usize;
        let (vertices, triangles) = bytes[12..].split_at(count * size_of::<Vertex>());
        assert_eq!(length * size_of::<u32>(), triangles.len());
        assert_eq!(length % 3, 0);
        let vertices = vertices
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
        let indices = triangles.chunks_exact(size_of::<u32>()).map(word).collect();
        Self { vertices, indices }
    }

    pub(super) fn place(
        &self,
        mesh: &mut Builder,
        origin: Vec3,
        size: Vec3,
        yaw: f32,
        dye: [u8; 3],
    ) {
        let start = mesh.vertices.len() as u32;
        let (s, c) = yaw.sin_cos();
        let rotate = |[x, y, z]: Vec3| [x * c - y * s, x * s + y * c, z];
        let inv = size.map(f32::recip);
        mesh.vertices
            .extend(self.vertices.iter().copied().map(|mut v| {
                let position = std::array::from_fn(|i| v.pos[i] * size[i]);
                let normal = std::array::from_fn(|i| v.normal[i] * inv[i]);
                v.pos = offset(origin, rotate(position));
                v.normal = unit(rotate(normal));
                if v.tint[3] == 0 {
                    for (channel, pigment) in v.tint.iter_mut().zip(dye) {
                        *channel = ((u16::from(*channel) * u16::from(pigment) + 127) / 255) as u8;
                    }
                    v.tint[3] = 255;
                }
                v
            }));
        mesh.indices.extend(self.indices.iter().map(|i| i + start));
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
    fn studio_meshes_have_complete_faces_and_unit_normals_after_resizing() {
        let mut mesh = Builder::default();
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
            let start = mesh.vertices.len();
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
            for v in &mesh.vertices[start..] {
                assert!(v.pos.into_iter().chain(v.uv).all(f32::is_finite));
                assert!((dot(v.normal, v.normal) - 1.).abs() < 1e-5);
                assert!(v.surface <= PAINT + 1);
                assert_eq!(v.tint[3], 255);
            }
        }
    }
}
