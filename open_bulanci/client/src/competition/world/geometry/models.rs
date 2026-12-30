use super::{
    offset, outskirts::Variation, vector, Bounds, Builder, Chunk, Geometry, Vec3, Vertex, CELL,
};
use bulanci_core::arena::map::{Prop, PropKind};
use bytemuck::{Pod, Zeroable};
use std::mem::size_of;
use std::ops::Range;
use std::sync::LazyLock;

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
    distant: Option<lod::Distant>,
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
    TOWER => "tower",
    DAIS => "dais",
    MATTRESS => "mattress",
    PENNANT => "pennant",
    CROWN => "crown",
    PORTAL => "portal",
    PARAPET => "parapet",
    WINDOW => "window",
    PINE => "pine",
    MUSHROOM => "mushroom",
    BELL_CAP => "mushroom_bell",
    BUTTON_CAP => "mushroom_button",
    STEM => "mushroom_stem",
    BERRIES => "berries",
    PILLOW => "pillow",
    SPOOL => "spool",
    BANNER => "banner",
    CRATE => "crate",
    MILL_WHEEL => "mill",
    STEAM => "steam",
    LOOM => "loom",
    CLOCK => "clock",
    SHUTTER => "shutter",
    FAN => "fan",
    STALL => "stall",
    BOOTH => "booth",
    CARP => "carp",
    TEA => "tea",
    PEAR => "pear",
    LOAF => "loaf",
    PLANTER => "planter",
    CABIN => "cabin",
    SHUTTERS => "shutters",
    OWL => "owl",
    IVY => "ivy",
    LOGS => "logs",
    HEARTH => "hearth",
    FERN => "fern",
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
        let indices = index..mesh.indices.len() as u32;
        let distant = self.distant(mesh);
        mesh.models.push(Batch {
            indices,
            distant,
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
    pub(super) fn berry_bush(&mut self, pos: Vec3, state: &mut Variation) {
        let berries = [[250, 22, 16], [219, 21, 33], [246, 78, 20], [121, 105, 243]];
        let tone = berries[state.range(0., berries.len() as f32) as usize];
        let span = state.range(27., 39.);
        let yaw = state.range(0., std::f32::consts::TAU);
        BERRIES.place(self, pos, [span, span, span], yaw, tone);
    }

    pub(super) fn mushroom(
        &mut self,
        root: Vec3,
        size: f32,
        height: f32,
        mut variation: Variation,
    ) {
        let yaw = variation.range(0., std::f32::consts::TAU);
        let caps = [&MUSHROOM, &BELL_CAP, &BUTTON_CAP];
        let cap = caps[variation.range(0., caps.len() as f32) as usize];
        let width = size * variation.range(0.86, 1.03);
        let depth = width * variation.range(0.94, 1.05);
        let dome = size * variation.range(0.51, 0.68);
        let rim = height - dome;
        let diameter = variation.range(34., 39.).min(size * 0.5);
        STEM.place(
            self,
            root,
            [diameter, diameter, rim + dome * 0.17],
            yaw,
            [255; 3],
        );
        cap.place(
            self,
            offset(root, [0., 0., rim]),
            [width, depth, dome],
            yaw,
            [255; 3],
        );
    }

    pub(super) fn pine(&mut self, root: Vec3, size: f32, height: f32, mut variation: Variation) {
        let tones = [[217, 252, 241], [255, 246, 147], [173, 223, 255], [255; 3]];
        let tone = tones[variation.range(0., tones.len() as f32) as usize];
        let width = size * variation.range(0.94, 1.05);
        let depth = size * variation.range(0.91, 1.05);
        let angle = variation.range(0., std::f32::consts::TAU);
        PINE.place(self, root, [width, depth, height], angle, tone);
        if variation.range(0., 1.) < 0.6 {
            let (s, c) = angle.sin_cos();
            self.berry_bush(offset(root, [c * 19., s * 19., 0.]), &mut variation);
        }
    }

    pub(super) fn prop(&mut self, prop: &Prop) {
        let seed = (prop.pos.x * 47 + prop.pos.y * 59 + prop.size * 3).unsigned_abs() as usize;
        let root = [prop.pos.x as f32, prop.pos.y as f32, 0.];
        let size = prop.size as f32;
        let height = size + prop.pos.z as f32;
        let model = match prop.kind {
            PropKind::Tower => {
                return TOWER.place(
                    self,
                    vector(prop.pos),
                    [size; 3],
                    0.,
                    [[255, 247, 255], [226, 193, 252], [160, 237, 251]][seed % 3],
                )
            }
            PropKind::Crown => {
                return CROWN.place(self, vector(prop.pos), [size; 3], 0., [119, 62, 203])
            }
            PropKind::Mushroom => return self.mushroom(root, size, height, Variation(seed as u32)),
            PropKind::Pine => return self.pine(root, size, height, Variation(seed as u32)),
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
    use super::super::{dot, PAVING};
    use super::*;
    use bulanci_core::arena::map::Map;

    #[test]
    fn mushroom_caps_share_a_grounded_stem_without_a_gap() {
        let mut mesh = Builder::default();
        let props = Map::get(1)
            .props
            .iter()
            .filter(|p| p.kind == PropKind::Mushroom);
        for prop in props {
            mesh.prop(prop);
            let stem = mesh.groups[STEM.name].placements.last().unwrap();
            let (model, cap) = mesh
                .groups
                .values()
                .filter(|group| group.model.name != STEM.name)
                .map(|group| (group.model, group.placements.last().unwrap()))
                .find(|(_, cap)| cap.origin[..2] == stem.origin[..2])
                .unwrap();
            assert_eq!(stem.origin[2], 0.);
            assert!(stem.transform(STEM.bounds.hi)[2] > cap.origin[2]);
            assert!(
                (cap.transform(model.bounds.hi)[2] - (prop.pos.z + prop.size) as f32).abs() < 0.001
            );
        }
        assert_eq!(mesh.groups.len(), 4);
    }

    #[test]
    fn distant_mushrooms_include_grounded_stems() {
        let mut mesh = Builder::default();
        mesh.outskirts(Map::get(1));
        let stems = &mesh.groups[STEM.name].placements;
        let caps: Vec<_> = [&MUSHROOM, &BELL_CAP, &BUTTON_CAP]
            .into_iter()
            .flat_map(|cap| &mesh.groups[cap.name].placements)
            .collect();
        assert_eq!(stems.len(), caps.len());
        for cap in caps {
            assert!(stems.iter().any(|stem| {
                stem.origin[..2] == cap.origin[..2]
                    && stem.origin[2] < cap.origin[2]
                    && stem.origin[2] + stem.size[2] > cap.origin[2]
            }));
        }
    }

    #[test]
    fn bridge_paving_aligns_with_the_world_grid_on_ramps_and_decks() {
        use super::super::{Material, Paint, Ramp};
        let mut covered = [[false; 2]; 2];
        for s in &Map::get(1).solids {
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
    fn studio_meshes_preserve_dye_masks_and_share_vertices_between_placements() {
        for model in [
            &PINE,
            &MUSHROOM,
            &BELL_CAP,
            &BUTTON_CAP,
            &STEM,
            &BERRIES,
            &PILLOW,
            &SPOOL,
            &BANNER,
            &CRATE,
            &MILL_WHEEL,
            &STEAM,
            &LOOM,
            &CLOCK,
            &SHUTTER,
            &FAN,
            &STALL,
            &BOOTH,
            &CARP,
            &TEA,
            &PEAR,
            &LOAF,
            &PLANTER,
            &CABIN,
            &SHUTTERS,
            &OWL,
            &IVY,
            &LOGS,
            &HEARTH,
            &FERN,
            &TIMBER,
            &BRICK,
            &STONE,
            &FLOWERS,
            &CROWN,
            &TOWER,
            &MATTRESS,
            &PENNANT,
            &DAIS,
            &PORTAL,
            &PARAPET,
            &WINDOW,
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
                assert!(v.surface < PAVING || matches!(v.surface, 20 | 23));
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
