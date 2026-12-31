use super::{Map, Material, Point, Ramp, Solid, SECTOR};
use anyhow::{ensure, Context, Result};
use serde::{Deserialize, Serialize};
use serde_json::Value;

pub use super::terrain::Terrain;

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct Surface {
    pub material: Material,
    pub tag: String,
    pub density: u16,
    pub friction: u16,
    pub restitution: u16,
    pub penetration: u16,
    pub absorption: u16,
    pub toughness: u16,
}

impl Surface {
    const PATH: &'static str = "materials/surfaces.json";

    fn profiles<'a>(read: impl FnOnce(&str) -> Option<&'a [u8]>) -> Result<Vec<Self>> {
        let bytes = read(Self::PATH).context(Self::PATH)?;
        let profiles: Vec<Self> = serde_json::from_slice(bytes).context(Self::PATH)?;
        Self::validate(&profiles).context(Self::PATH)?;
        Ok(profiles)
    }

    fn validate(profiles: &[Self]) -> Result<()> {
        let mut seen = std::collections::HashSet::new();
        for p in profiles {
            ensure!(
                seen.insert(p.material),
                "duplicate material {:?}",
                p.material
            );
            ensure!(
                !p.tag.trim().is_empty()
                    && p.density > 0
                    && p.friction <= 100
                    && p.restitution <= 100
                    && p.absorption <= 100
                    && p.penetration <= 300
                    && p.toughness > 0,
                "invalid material {:?}",
                p.material
            );
        }
        Ok(())
    }
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct Part {
    pub min: Point,
    pub max: Point,
    pub material: Material,
    pub tag: String,
    #[serde(default)]
    pub health: u16,
    #[serde(default)]
    pub mass_grams: u32,
    #[serde(default)]
    pub anchored: bool,
    #[serde(default)]
    pub mesh: String,
    #[serde(skip)]
    supports: Vec<u16>,
    #[serde(skip)]
    loads: Vec<u16>,
}

impl Part {
    pub fn mass(&self, map: &Map) -> u32 {
        if self.mass_grams != 0 {
            return self.mass_grams;
        }
        let size = self.max - self.min;
        let volume = i64::from(size.x) * i64::from(size.y) * i64::from(size.z);
        let density = i64::from(map.surface(self.material).density);
        let meter = i64::from(super::super::destruction::UNITS_PER_METER);
        (volume.saturating_mul(1000 * density) / meter.pow(3)).clamp(1, i64::from(u32::MAX)) as u32
    }

    fn overlaps(&self, low: Point, high: Point) -> bool {
        self.min.x < high.x && low.x < self.max.x && self.min.y < high.y && low.y < self.max.y
    }

    fn rests_on(&self, solid: &Solid) -> bool {
        let z = self.min.z;
        if solid.min.z >= z || solid.max.z < z || !self.overlaps(solid.min, solid.max) {
            return false;
        }
        let top = |p: Point| solid.top(p.x, p.y);
        top(self.min).max(top(self.max)) == z
    }

    pub fn supports(&self) -> &[u16] {
        &self.supports
    }

    pub fn loads(&self) -> &[u16] {
        &self.loads
    }

    pub fn hit_points(&self, map: &Map) -> u16 {
        if self.health == 0 {
            map.surface(self.material).toughness
        } else {
            self.health
        }
    }

    pub fn center(&self) -> Point {
        let span = self.max - self.min;
        self.min + Point::new(span.x / 2, span.y / 2, span.z / 2)
    }

    pub fn closest(&self, p: Point) -> Point {
        Point::new(
            p.x.clamp(self.min.x, self.max.x),
            p.y.clamp(self.min.y, self.max.y),
            p.z.clamp(self.min.z, self.max.z),
        )
    }

    pub(super) fn solid(&self) -> Solid {
        Solid {
            min: self.min,
            max: self.max,
            material: self.material,
            ramp: Ramp::Flat,
        }
    }
}

impl Map {
    pub(in crate::arena) fn landing(
        &self,
        state: &super::super::destruction::State,
        body: &Part,
    ) -> i32 {
        let mut floor = 0;
        for row in body.min.y / SECTOR..=(body.max.y - 1) / SECTOR {
            for col in body.min.x / SECTOR..=(body.max.x - 1) / SECTOR {
                let sector = &self.sectors[(row * (self.width / SECTOR) + col) as usize];
                for &id in &sector.solids {
                    let solid = &self.solids[usize::from(id)];
                    if solid.min.z < body.min.z && body.overlaps(solid.min, solid.max) {
                        let top = |p: Point| solid.top(p.x, p.y);
                        floor = floor.max(top(body.min).max(top(body.max)).min(body.min.z));
                    }
                }
                for &id in &sector.parts {
                    let part = &self.parts[usize::from(id)];
                    if part.max.z <= body.min.z
                        && part.max.z > floor
                        && body.overlaps(part.min, part.max)
                        && !state.broken(usize::from(id))
                    {
                        floor = part.max.z;
                    }
                }
            }
        }
        floor
    }

    pub(super) fn resolve_surfaces<'a>(
        &mut self,
        read: impl FnOnce(&str) -> Option<&'a [u8]>,
    ) -> Result<()> {
        let mut profiles = Surface::profiles(read)?;
        Surface::validate(&self.surfaces)?;
        for local in self.surfaces.drain(..) {
            match profiles.iter_mut().find(|p| p.material == local.material) {
                Some(shared) => *shared = local,
                None => profiles.push(local),
            }
        }
        self.surfaces = profiles;
        Ok(())
    }

    pub fn source_for_export(mut source: Value) -> Result<Value> {
        if let Some(local) = source.get_mut("surfaces") {
            let shared = Surface::profiles(super::super::content::read)?;
            let mut profiles: Vec<Surface> = serde_json::from_value(local.take())?;
            Surface::validate(&profiles)?;
            profiles.retain(|p| !shared.contains(p));
            if profiles.is_empty() {
                source
                    .as_object_mut()
                    .context("missing map source")?
                    .remove("surfaces");
            } else {
                *local = serde_json::to_value(profiles)?;
            }
        }
        Ok(source)
    }

    pub(super) fn index_supports(&mut self) {
        let mut tops = std::collections::BTreeMap::<i32, Vec<u16>>::new();
        for (index, part) in self.parts.iter().enumerate() {
            tops.entry(part.max.z).or_default().push(index as u16);
        }
        for index in 0..self.parts.len() {
            let part = &self.parts[index];
            if part.anchored || part.min.z == 0 {
                continue;
            }
            let Some(below) = tops.get(&part.min.z) else {
                continue;
            };
            if self.solids.iter().any(|solid| part.rests_on(solid)) {
                continue;
            }
            for &id in below {
                let base = &self.parts[usize::from(id)];
                if self.parts[index].overlaps(base.min, base.max) {
                    self.parts[usize::from(id)].loads.push(index as u16);
                    self.parts[index].supports.push(id);
                }
            }
        }
    }

    pub(in crate::arena) fn parts_near(&self, p: Point) -> impl Iterator<Item = u16> + '_ {
        self.bin(p.x, p.y).parts.iter().copied()
    }

    pub(in crate::arena) fn parts_within(&self, center: Point, range: i32) -> Vec<u16> {
        let bins = |start: i32, bound: i32| {
            (start - range).max(0) / SECTOR..=(start + range).min(bound - 1) / SECTOR
        };
        let mut ids = Vec::new();
        for row in bins(center.y, self.height) {
            for col in bins(center.x, self.width) {
                let index = row * (self.width / SECTOR) + col;
                ids.extend_from_slice(&self.sectors[index as usize].parts);
            }
        }
        ids.sort_unstable();
        ids.dedup();
        ids
    }

    pub fn surface(&self, material: Material) -> &Surface {
        self.surfaces
            .iter()
            .find(|s| s.material == material)
            .expect("missing physical material")
    }
}
