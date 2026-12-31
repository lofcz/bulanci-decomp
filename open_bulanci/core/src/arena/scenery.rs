use super::{content, Point};
use anyhow::{ensure, Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::LazyLock;

pub const VERTEX_BYTES: usize = 40;
pub const SURFACE_COUNT: u32 = 24;
pub const SPARK: u32 = 88;
pub const BREEZE: u32 = 89;
const HEADER_BYTES: usize = 12;
const FOLDERS: [&str; 2] = ["studio/props/", "meshes/"];
const MAX_VERTICES: usize = 1 << 20;
const MAX_INDICES: usize = 3 << 21;
const MAX_TRANSFORM: f32 = 65_536.;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MeshInstance {
    pub mesh: String,
    pub origin: [f32; 3],
    pub size: [f32; 3],
    pub yaw: f32,
    pub tint: [u8; 3],
    pub solid: Option<u16>,
    pub part: Option<u16>,
    pub light: Option<u8>,
    pub contact: i32,
    pub canopy: i32,
    pub canopy_z: i32,
    pub banner: bool,
    pub replace: bool,
}

impl Default for MeshInstance {
    fn default() -> Self {
        Self {
            mesh: String::new(),
            origin: [0.; 3],
            size: [1.; 3],
            yaw: 0.,
            tint: [255; 3],
            solid: None,
            part: None,
            light: None,
            contact: 0,
            canopy: 0,
            canopy_z: 0,
            banner: false,
            replace: false,
        }
    }
}

impl MeshInstance {
    pub fn new(mesh: impl Into<String>, origin: [f32; 3], size: [f32; 3]) -> Self {
        Self {
            mesh: mesh.into(),
            origin,
            size,
            ..Self::default()
        }
    }

    pub fn pos(&self) -> Point {
        let [x, y, z] = self.origin.map(|c| c.round() as i32);
        Point::new(x, y, z)
    }

    pub fn validate(&self) -> Result<()> {
        ensure!(valid_name(&self.mesh), "invalid mesh name {:?}", self.mesh);
        ensure!(
            valid_position(self.origin) && valid_size(self.size) && self.yaw.is_finite(),
            "invalid placement of {}",
            self.mesh
        );
        ensure!(
            (0..=65536).contains(&self.contact)
                && (0..=65536).contains(&self.canopy)
                && self.canopy_z.unsigned_abs() <= 65536,
            "invalid shadow or canopy size"
        );
        Ok(())
    }
}

fn valid_name(name: &str) -> bool {
    name.split('/').all(|segment| {
        !segment.is_empty()
            && segment
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.'))
            && segment != "."
            && segment != ".."
    })
}

fn valid_position(origin: [f32; 3]) -> bool {
    origin.iter().all(|n| n.abs() <= MAX_TRANSFORM)
}

fn valid_size<const N: usize>(size: [f32; N]) -> bool {
    size.iter().all(|&n| n > 0. && n <= MAX_TRANSFORM)
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u32)]
pub enum CutoutFx {
    #[default]
    None,
    Wind,
    Heat,
    Water,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Cutout {
    pub canopy: bool,
    pub roof: bool,
    pub fx: CutoutFx,
    pub cast_shadow: bool,
    pub origin: [f32; 3],
    pub size: [f32; 2],
    pub uv: [f32; 4],
    pub yaw: f32,
    pub tilt: f32,
    pub tint: [u8; 3],
    pub solid: Option<u16>,
    pub solids: Vec<u16>,
    pub vertices: Vec<[f32; 5]>,
    pub indices: Vec<u32>,
    pub part: Option<u16>,
}

impl Default for Cutout {
    fn default() -> Self {
        Self {
            canopy: false,
            roof: false,
            fx: CutoutFx::None,
            cast_shadow: true,
            origin: [0.; 3],
            size: [1.; 2],
            uv: [0., 0., 1., 1.],
            yaw: 0.,
            tilt: 0.,
            tint: [255; 3],
            solid: None,
            solids: Vec::new(),
            vertices: Vec::new(),
            indices: Vec::new(),
            part: None,
        }
    }
}

impl Cutout {
    pub fn overhead(&self) -> bool {
        self.roof || self.canopy || self.fx == CutoutFx::Wind
    }

    pub fn validate(&self) -> Result<()> {
        ensure!(
            valid_position(self.origin)
                && valid_size(self.size)
                && self.yaw.is_finite()
                && self.tilt.is_finite(),
            "invalid cutout placement"
        );
        if !self.indices.is_empty() || !self.vertices.is_empty() {
            ensure!(
                (3..=MAX_VERTICES).contains(&self.vertices.len())
                    && (3..=MAX_INDICES).contains(&self.indices.len())
                    && self.indices.len() % 3 == 0,
                "invalid textured mesh dimensions"
            );
            ensure!(
                self.vertices
                    .iter()
                    .all(|&[x, y, z, u, v]| valid_position([x, y, z])
                        && (0.0..=1.0).contains(&u)
                        && (0.0..=1.0).contains(&v)),
                "invalid textured mesh vertex"
            );
            ensure!(
                self.indices
                    .iter()
                    .all(|&i| (i as usize) < self.vertices.len()),
                "index outside textured mesh"
            );
        }
        let [l, t, r, b] = self.uv;
        ensure!(
            self.uv.iter().all(|n| (0.0..=1.0).contains(n)) && l != r && t != b,
            "invalid sprite UV range"
        );
        Ok(())
    }

    pub fn covered_solids(&self) -> impl Iterator<Item = usize> + '_ {
        self.solid
            .into_iter()
            .chain(self.solids.iter().copied())
            .map(usize::from)
    }

    pub fn corners(&self) -> [[f32; 3]; 4] {
        let [x, y, z] = self.origin;
        let [w, h] = self.size;
        let (s, c) = self.yaw.sin_cos();
        let (q, r) = self.tilt.sin_cos();
        let point = |u: f32, v: f32| [x + c * u + s * q * v, y + s * u - c * q * v, z + r * v];
        [
            point(-w * 0.5, h),
            point(w * 0.5, h),
            point(w * 0.5, 0.),
            point(-w * 0.5, 0.),
        ]
    }
}

#[derive(Debug)]
pub struct Mesh<'a> {
    pub vertices: &'a [u8],
    pub indices: &'a [u8],
    pub animated: bool,
    pub lo: [f32; 3],
    pub hi: [f32; 3],
}

fn word(bytes: &[u8]) -> u32 {
    u32::from_le_bytes(bytes.try_into().unwrap())
}

impl<'a> Mesh<'a> {
    pub fn decode(bytes: &'a [u8]) -> Result<Self> {
        let header = bytes
            .get(..HEADER_BYTES)
            .context("incomplete OBMS header")?;
        ensure!(&header[..4] == b"OBMS", "expected OBMS mesh");
        let vertices = word(&header[4..8]) as usize;
        let indices = word(&header[8..]) as usize;

        ensure!(
            (3..=MAX_VERTICES).contains(&vertices)
                && (3..=MAX_INDICES).contains(&indices)
                && indices % 3 == 0,
            "invalid OBMS mesh dimensions"
        );
        ensure!(
            bytes.len() == HEADER_BYTES + vertices * VERTEX_BYTES + indices * 4,
            "OBMS length mismatch"
        );
        let (points, faces) = bytes[HEADER_BYTES..].split_at(vertices * VERTEX_BYTES);
        let mut lo = [f32::INFINITY; 3];
        let mut hi = [f32::NEG_INFINITY; 3];
        let mut animated = false;
        for v in points.chunks_exact(VERTEX_BYTES) {
            let channel = |i: usize| f32::from_bits(word(&v[4 * i..4 * i + 4]));
            ensure!(
                (0..8).all(|i| channel(i).abs() <= MAX_TRANSFORM),
                "invalid OBMS vertex"
            );
            ensure!(
                (3..6).any(|i| channel(i).abs() > 1e-6_f32),
                "invalid OBMS normal"
            );
            let surface = word(&v[36..40]);
            if surface >= SURFACE_COUNT {
                ensure!(
                    matches!(surface, SPARK | BREEZE),
                    "unavailable OBMS surface"
                );
                animated = true;
            }
            for i in 0..3 {
                lo[i] = lo[i].min(channel(i));
                hi[i] = hi[i].max(channel(i));
            }
        }
        ensure!(
            faces
                .chunks_exact(4)
                .all(|index| (word(index) as usize) < vertices),
            "OBMS index outside vertex buffer"
        );
        Ok(Self {
            vertices: points,
            indices: faces,
            animated,
            lo,
            hi,
        })
    }
}

static LIBRARY: LazyLock<BTreeMap<&'static str, Mesh<'static>>> = LazyLock::new(|| {
    let mut meshes = BTreeMap::new();
    for prefix in FOLDERS {
        for path in content::files(prefix) {
            let Some(name) = path
                .strip_prefix(prefix)
                .and_then(|p| p.strip_suffix(".obms"))
            else {
                continue;
            };
            if let Some(data) = content::read(path) {
                if let Ok(model) = Mesh::decode(data) {
                    meshes.insert(name, model);
                }
            }
        }
    }
    meshes
});

pub fn meshes() -> Vec<&'static str> {
    LIBRARY.keys().copied().collect()
}

pub fn mesh(name: &str) -> Option<&'static Mesh<'static>> {
    LIBRARY.get(name)
}

pub fn bounds(name: &str) -> Option<([f32; 3], [f32; 3])> {
    mesh(name).map(|model| (model.lo, model.hi))
}

fn unlit_color() -> [u8; 3] {
    [255; 3]
}
fn up() -> [f32; 3] {
    [0., 0., 1.]
}
fn unit() -> f32 {
    1.
}
fn flat_color() -> u32 {
    10
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Brush {
    #[serde(flatten)]
    pub shape: Shape,
    #[serde(default = "flat_color")]
    pub surface: u32,
    #[serde(default = "unlit_color")]
    pub tint: [u8; 3],
    #[serde(default = "unit")]
    pub period: f32,
    #[serde(default)]
    pub solid: Option<u16>,
    #[serde(default)]
    pub part: Option<u16>,
    #[serde(default)]
    pub light: Option<u8>,
    #[serde(default)]
    pub replace: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "shape", rename_all = "snake_case")]
pub enum Shape {
    Ground,
    Clip,
    Lathe {
        origin: [f32; 3],
        profile: Vec<[f32; 3]>,
        sides: u8,
    },
    Block {
        lo: [f32; 3],
        hi: [f32; 3],
        edge: f32,
    },
    Quad {
        points: [[f32; 3]; 4],
        #[serde(default = "unit")]
        shade: f32,
    },
    Cap {
        points: Vec<[f32; 3]>,
        #[serde(default = "up")]
        normal: [f32; 3],
    },
    Runner,
}

impl Brush {
    pub fn validate(&self) -> Result<()> {
        ensure!(
            self.surface < SURFACE_COUNT && self.period > 0. && self.period.is_finite(),
            "invalid brush material"
        );
        match &self.shape {
            Shape::Clip => ensure!(
                self.replace && self.solid.is_some() && self.part.is_none(),
                "clip brush requires a collision solid"
            ),
            Shape::Ground => ensure!(
                self.solid.is_none() && self.part.is_none(),
                "ground cannot be bound to a solid or a part"
            ),
            Shape::Block { lo, hi, edge } => ensure!(
                valid_position(*lo)
                    && valid_position(*hi)
                    && (0..3).all(|i| lo[i] < hi[i])
                    && *edge >= 0.
                    && edge.is_finite(),
                "invalid brush box"
            ),
            Shape::Quad { points, shade } => ensure!(
                points.iter().copied().all(valid_position) && shade.is_finite(),
                "invalid four-sided face"
            ),
            Shape::Cap { points, normal } => ensure!(
                (3..=1024).contains(&points.len())
                    && points.iter().copied().all(valid_position)
                    && valid_position(*normal)
                    && normal.iter().any(|n| n.abs() > 1e-6),
                "invalid brush cap"
            ),
            Shape::Runner => ensure!(self.solid.is_some(), "runner needs a linked solid"),
            Shape::Lathe {
                origin,
                profile,
                sides,
            } => ensure!(
                valid_position(*origin)
                    && (3..=64).contains(sides)
                    && (2..=64).contains(&profile.len())
                    && profile
                        .iter()
                        .all(|&row| valid_position(row) && row[1] >= 0. && row[2] >= 0.),
                "invalid lathe profile"
            ),
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::FRAC_PI_2;

    #[test]
    fn registry_decodes_every_packed_mesh_and_reports_local_extents() {
        let names = meshes();
        assert!(!names.is_empty());
        assert!(names.windows(2).all(|pair| pair[0] < pair[1]));
        for folder in FOLDERS {
            for path in content::files(folder) {
                let Some(name) = path[folder.len()..].strip_suffix(".obms") else {
                    continue;
                };
                let mesh = Mesh::decode(content::read(path).unwrap())
                    .unwrap_or_else(|e| panic!("{path}: {e}"));
                assert!(mesh.lo.iter().zip(mesh.hi).all(|(&lo, hi)| lo <= hi));
                assert!(names.contains(&name));
                assert!(bounds(name).is_some());
            }
        }
        assert!(bounds("../outside").is_none());
    }

    #[test]
    fn truncated_non_finite_and_non_indexed_data_are_rejected() {
        let mut bytes = b"OBMS".to_vec();
        bytes.extend(3u32.to_le_bytes());
        bytes.extend(3u32.to_le_bytes());
        for pos in [[0f32, 0., 0.], [1., 0., 0.], [0., 1., 0.]] {
            for value in pos.into_iter().chain([0., 0., 1., 0., 0.]) {
                bytes.extend(value.to_le_bytes());
            }
            bytes.extend([255; 4]);
            bytes.extend(10u32.to_le_bytes());
        }
        for i in [0u32, 1, 2] {
            bytes.extend(i.to_le_bytes());
        }
        let decoded = Mesh::decode(&bytes).unwrap();
        assert_eq!(decoded.hi, [1., 1., 0.]);
        assert!(!decoded.animated);
        for len in 0..bytes.len() {
            assert!(Mesh::decode(&bytes[..len]).is_err());
        }
        let mut bad_index = bytes.clone();
        let start = bad_index.len() - 4;
        bad_index[start..].copy_from_slice(&3u32.to_le_bytes());
        assert!(Mesh::decode(&bad_index).is_err());
        let mut material = bytes.clone();
        let start = HEADER_BYTES + VERTEX_BYTES - 4;
        for surface in [SURFACE_COUNT, SPARK - 1, BREEZE + 1] {
            material[start..start + 4].copy_from_slice(&surface.to_le_bytes());
            assert!(Mesh::decode(&material).is_err());
        }
        for surface in [SPARK, BREEZE] {
            material[start..start + 4].copy_from_slice(&surface.to_le_bytes());
            assert!(Mesh::decode(&material).unwrap().animated);
        }
        bytes[HEADER_BYTES..HEADER_BYTES + 4].copy_from_slice(&f32::NAN.to_le_bytes());
        assert!(Mesh::decode(&bytes).is_err());
    }

    #[test]
    fn cutouts_pivot_around_their_lower_edge_and_can_cover_several_solids() {
        let mut cutout = Cutout {
            origin: [12., 10., 2.],
            size: [8., 6.],
            solid: Some(1),
            solids: vec![4, 7],
            ..Cutout::default()
        };
        assert_eq!(cutout.corners()[0], [8., 10., 8.]);
        assert!(cutout.covered_solids().eq([1, 4, 7]));
        cutout.tilt = FRAC_PI_2;
        assert!(cutout.corners()[0]
            .into_iter()
            .zip([8., 4., 2.])
            .all(|(a, b)| (a - b).abs() < 0.00001));
        cutout.yaw = FRAC_PI_2;
        assert!(cutout.corners()[0]
            .into_iter()
            .zip([18., 6., 2.])
            .all(|(a, b)| (a - b).abs() < 0.00001));
        cutout.vertices = vec![[1., 2., 3., 0., 0.]; 3];
        cutout.indices = vec![0, 1, 3];
        assert!(cutout.validate().is_err());
        cutout.indices[2] = 2;
        assert!(cutout.validate().is_ok());
    }

    #[test]
    fn authored_scenery_uses_valid_brushes_and_registered_meshes() {
        use crate::arena::map::Map;
        let sources = content::files("scene/");
        assert!(!sources.is_empty());
        for path in sources {
            let Some(name) = path
                .strip_prefix("scene/")
                .and_then(|file| file.strip_suffix(".json"))
            else {
                continue;
            };
            let data = content::read(path).unwrap();
            if let Some(slug) = name.strip_suffix(".zones") {
                let id = crate::arena::map_id(slug).unwrap();
                let authored: serde_json::Value = serde_json::from_slice(data).unwrap();
                assert_eq!(Map::source(id)["zones"], authored, "{slug}");
            } else if let Some(slug) = name.strip_suffix(".brushes") {
                let id = crate::arena::map_id(slug).unwrap();
                let brushes: Vec<Brush> = serde_json::from_slice(data).unwrap();
                for brush in &brushes {
                    brush
                        .validate()
                        .unwrap_or_else(|e| panic!("{path} {brush:?}: {e}"));
                }
                assert!(Map::get(id).brushes == brushes, "stale brushes in {slug}");
            } else {
                let id = crate::arena::map_id(name).unwrap();
                let scenery: Vec<MeshInstance> = serde_json::from_slice(data).unwrap();
                for item in &scenery {
                    item.validate()
                        .unwrap_or_else(|e| panic!("{path} {item:?}: {e}"));
                    assert!(
                        mesh(&item.mesh).is_some(),
                        "{path} missing asset {}",
                        item.mesh
                    );
                }
                assert!(Map::get(id).scenery == scenery, "stale scenery in {name}");
            }
        }
    }
}
