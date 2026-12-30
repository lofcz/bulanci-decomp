use super::{Map, Material, Point, Ramp, Solid, SECTOR};
use serde::{Deserialize, Serialize};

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
