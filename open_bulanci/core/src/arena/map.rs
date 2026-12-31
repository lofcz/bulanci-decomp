use super::combat::{HEIGHT, RADIUS};
use super::Point;
use anyhow::{Context, Result};
use serde::Deserialize;

mod acoustics;
mod collision;
pub mod materials;
mod navigation;
mod terrain;
#[cfg(test)]
mod tests;
mod validation;
mod visibility;

pub use acoustics::Acoustics;
use navigation::{Area, Portal};

pub const MAP_COUNT: u8 = include!(concat!(env!("OUT_DIR"), "/map_count"));
const SECTOR: i32 = 128;
const STEP: i32 = RADIUS / 2;
const NAV_INSET: i32 = 16;

#[derive(Debug, Copy, Clone, Deserialize, Default, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Lighting {
    pub ambient: [f32; 3],
    pub daylight: [f32; 3],
    pub sky: [f32; 3],
    pub haze: [f32; 3],
    pub sun: [f32; 2],
    pub lamps: f32,
}

impl Lighting {
    fn load<'a>(name: &str, read: impl FnOnce(&str) -> Option<&'a [u8]>) -> Result<Self> {
        let path = format!("lighting/{name}.json");
        let bytes = read(&path).with_context(|| format!("missing {path}"))?;
        let sky: Self = serde_json::from_slice(bytes).with_context(|| format!("read {path}"))?;
        anyhow::ensure!(
            [sky.ambient, sky.daylight, sky.sky, sky.haze]
                .into_iter()
                .flatten()
                .chain([sky.lamps])
                .all(|n| (0.0..=4.0).contains(&n))
                && sky.sun.iter().all(|n| (-4.0..=4.0).contains(n)),
            "invalid lighting in {path}"
        );
        Ok(sky)
    }
}

#[derive(Debug, Copy, Clone, Deserialize, serde::Serialize, Eq, PartialEq, Hash)]
pub enum Material {
    Brick,
    Timber,
    Tile,
    Steel,
    Canvas,
    Grass,
    Stone,
    Glass,
    Sand,
    Carpet,
}

#[derive(Debug, Copy, Clone, Deserialize, Eq, PartialEq, Hash)]
pub enum Ramp {
    Flat,
    East,
    West,
    South,
    North,
}

#[derive(Debug, Copy, Clone, Deserialize, Eq, PartialEq)]
pub struct Light {
    pub pos: Point,
    pub radius: i32,
    pub color: [u8; 3],
}

#[derive(Debug, Copy, Clone, Deserialize, Eq, PartialEq)]
pub struct Solid {
    pub min: Point,
    pub max: Point,
    pub ramp: Ramp,
    pub material: Material,
}

impl Solid {
    pub fn top(&self, x: i32, y: i32) -> i32 {
        let (along, run) = match self.ramp {
            Ramp::Flat => return self.max.z,
            Ramp::East => (x - self.min.x, self.max.x - self.min.x),
            Ramp::West => (self.max.x - x, self.max.x - self.min.x),
            Ramp::South => (y - self.min.y, self.max.y - self.min.y),
            Ramp::North => (self.max.y - y, self.max.y - self.min.y),
        };
        self.min.z + along.clamp(0, run) * (self.max.z - self.min.z) / run
    }

    fn overlaps(&self, pos: Point, radius: i32) -> bool {
        let far = (radius - 1).max(0);
        pos.x + far >= self.min.x
            && pos.x - radius < self.max.x
            && pos.y + far >= self.min.y
            && pos.y - radius < self.max.y
    }
}

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub struct Hit {
    pub pos: Point,
    pub normal: Point,
}

#[derive(Debug, Default, Clone)]
struct Sector {
    mines: Vec<u16>,
    parts: Vec<u16>,
    solids: Vec<u16>,
    areas: Vec<u16>,
}

#[derive(Debug, Copy, Clone, Deserialize)]
pub struct View {
    pub center: [f32; 3],
    pub pitch: f32,
    pub yaw: f32,
    pub zoom: f32,
    pub orbit: f32,
}

#[derive(Debug, Clone, Deserialize, Eq, PartialEq)]
pub struct Callout {
    pub name: String,
    pub min: Point,
    pub max: Point,
}

#[derive(Debug, Deserialize)]
pub struct Map {
    pub id: u8,
    #[serde(default)]
    pub slug: String,
    #[serde(default)]
    pub ground_texture: String,
    #[serde(default)]
    pub atlas: String,
    #[serde(default)]
    pub parts: Vec<materials::Part>,
    #[serde(default)]
    pub surfaces: Vec<materials::Surface>,
    #[serde(default)]
    pub scenery: Vec<super::scenery::MeshInstance>,
    #[serde(default)]
    pub cutouts: Vec<super::scenery::Cutout>,
    #[serde(default)]
    pub brushes: Vec<super::scenery::Brush>,
    #[serde(default)]
    pub interactions: super::interactions::Layout,
    #[serde(default)]
    pub zones: Vec<Callout>,
    pub name: String,
    #[serde(default)]
    pub short_name: String,
    #[serde(default)]
    pub preview: Option<View>,
    pub theme: String,
    #[serde(skip)]
    pub lighting: Lighting,
    pub ground: Material,
    pub width: i32,
    pub height: i32,
    pub solids: Vec<Solid>,
    #[serde(default)]
    pub walkable: Vec<u16>,
    pub lights: Vec<Light>,
    pub spawns: [Vec<Point>; 2],
    pub flags: [Point; 2],
    pub sites: [Point; 2],
    pub drops: Vec<Point>,
    pub loot: Vec<Point>,
    #[serde(skip)]
    areas: Vec<Area>,
    #[serde(skip)]
    portals: Vec<Portal>,
    #[serde(skip)]
    sectors: Vec<Sector>,
    #[serde(skip)]
    pub(super) mine_clusters: Vec<Option<usize>>,
    #[serde(skip)]
    visibility: visibility::Visibility,
}

impl Map {
    pub fn callout(&self, p: Point) -> Option<&str> {
        self.zones
            .iter()
            .filter(|z| {
                p.x >= z.min.x
                    && p.x < z.max.x
                    && p.y >= z.min.y
                    && p.y < z.max.y
                    && p.z >= z.min.z
                    && p.z < z.max.z
            })
            .min_by_key(|z| {
                let size = z.max - z.min;
                i64::from(size.x) * i64::from(size.y) * i64::from(size.z)
            })
            .map(|z| z.name.as_str())
    }

    pub fn title(&self) -> &str {
        if self.short_name.trim().is_empty() {
            &self.name
        } else {
            &self.short_name
        }
    }

    pub fn count() -> u8 {
        super::content::map_count()
    }
    pub fn get(id: u8) -> &'static Self {
        super::content::map(id)
    }
    pub fn source(id: u8) -> serde_json::Value {
        let mut source = super::content::source(id);
        source["surfaces"] = serde_json::json!(&Self::get(id).surfaces);
        source
    }
    pub fn preview(source: &serde_json::Value) -> Result<Self> {
        let mut map: Self = serde_json::from_value(source.clone())?;
        map.configure(super::content::read)?;
        map.prepare();
        Ok(map)
    }
    fn configure<'a>(&mut self, read: impl Fn(&str) -> Option<&'a [u8]>) -> Result<()> {
        self.lighting = Lighting::load(&self.theme, &read)?;
        self.resolve_surfaces(read)?;
        self.check_shape()
    }
    pub(super) fn load<'a>(
        source: &[u8],
        routes: &[u8],
        read: impl Fn(&str) -> Option<&'a [u8]>,
    ) -> Result<Self> {
        #[derive(Deserialize)]
        struct Navigation {
            areas: Vec<Area>,
            portals: Vec<Portal>,
        }
        let mut map: Self = serde_json::from_slice(source)?;
        map.configure(read)?;
        let bytes = routes
            .strip_prefix(super::content::bake::HEADER)
            .context("invalid arena navigation header")?;
        let size = u32::from_le_bytes(
            bytes
                .first_chunk::<4>()
                .context("missing navigation size")?
                .to_owned(),
        ) as usize;
        let (part, mut payload) = bytes[4..]
            .split_at_checked(size)
            .context("missing navigation table")?;
        let table: Navigation = serde_json::from_slice(part)?;
        map.areas = table.areas;
        map.portals = table.portals;
        map.decode_navigation(&mut payload)?;
        map.visibility = visibility::Visibility::load(payload, map.areas.len())?;
        map.prepare();
        map.validate()?;
        Ok(map)
    }

    fn prepare(&mut self) {
        let width = self.width / SECTOR;
        let height = self.height / SECTOR;
        self.sectors = vec![Sector::default(); (width * height) as usize];
        for (i, p) in self.interactions.mines.iter().enumerate() {
            let slot = p.x / SECTOR + p.y / SECTOR * width;
            self.sectors[slot as usize].mines.push(i as u16);
        }
        let bins = |lo: i32, hi: i32, count: i32| {
            0.max((lo - NAV_INSET) / SECTOR)..=(count - 1).min((hi + NAV_INSET) / SECTOR)
        };
        for (i, solid) in self.solids.iter().enumerate() {
            for y in bins(solid.min.y, solid.max.y, height) {
                for x in bins(solid.min.x, solid.max.x, width) {
                    self.sectors[(x + y * width) as usize].solids.push(i as u16);
                }
            }
        }
        for (i, part) in self.parts.iter().enumerate() {
            for y in bins(part.min.y, part.max.y, height) {
                for x in bins(part.min.x, part.max.x, width) {
                    self.sectors[(x + y * width) as usize].parts.push(i as u16);
                }
            }
        }
        for (i, area) in self.areas.iter().enumerate() {
            for y in bins(area.top, area.bottom, height) {
                for x in bins(area.left, area.right, width) {
                    self.sectors[(x + y * width) as usize].areas.push(i as u16);
                }
            }
        }
        self.mine_clusters = self
            .interactions
            .mines
            .iter()
            .map(|&point| self.cluster(super::Projectile::map_mine(0, point, 0).pos))
            .collect();
    }

    pub(super) fn mine_indices(&self, pos: Point, radius: i32) -> impl Iterator<Item = usize> + '_ {
        let radius = radius.max(0);
        let bins = |v: i32, limit: i32| {
            v.saturating_sub(radius).max(0) / SECTOR
                ..=v.saturating_add(radius).min(limit - 1) / SECTOR
        };
        let cols = bins(pos.x, self.width);
        let rows = (!self.interactions.mines.is_empty())
            .then(|| bins(pos.y, self.height))
            .into_iter()
            .flatten();
        rows.flat_map(move |y| {
            cols.clone().flat_map(move |x| {
                self.sectors[(x + y * (self.width / SECTOR)) as usize]
                    .mines
                    .iter()
                    .map(|&i| usize::from(i))
            })
        })
    }

    fn bin(&self, x: i32, y: i32) -> &Sector {
        let col = x.clamp(0, self.width - 1) / SECTOR;
        let row = y.clamp(0, self.height - 1) / SECTOR;
        &self.sectors[(col + row * (self.width / SECTOR)) as usize]
    }

    fn nearby(&self, pos: Point) -> impl Iterator<Item = &Solid> {
        self.bin(pos.x, pos.y)
            .solids
            .iter()
            .map(|&id| &self.solids[id as usize])
    }
}
