use super::{Map, Material, Point, Ramp, Solid, SECTOR};
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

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
    pub mesh: String,
}

impl Part {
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
        static DEFAULTS: OnceLock<Vec<Surface>> = OnceLock::new();
        self.surfaces
            .iter()
            .find(|s| s.material == material)
            .or_else(|| {
                DEFAULTS
                    .get_or_init(|| {
                        serde_json::from_slice(include_bytes!(
                            "../../../../content/materials/surfaces.json"
                        ))
                        .unwrap()
                    })
                    .iter()
                    .find(|s| s.material == material)
            })
            .expect("missing physical material")
    }
}
