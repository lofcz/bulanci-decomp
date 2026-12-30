use super::combat::{HEIGHT, RADIUS};
use super::Point;
use serde::Deserialize;
use std::sync::OnceLock;

mod acoustics;
mod collision;
mod navigation;
#[cfg(test)]
mod tests;
mod visibility;

pub use acoustics::Acoustics;
use navigation::{Area, Portal};

const SOURCES: &[&[u8]] = &[
    include_bytes!("../../../assets/arenas/mill.arena"),
    include_bytes!("../../../assets/arenas/grove.arena"),
    include_bytes!("../../../assets/arenas/fair.arena"),
    include_bytes!("../../../assets/arenas/castle.arena"),
];
const ARCHIVE: &[u8] = b"OBAR\x01\0";

pub const MAP_COUNT: u8 = SOURCES.len() as u8;
const SECTOR: i32 = 128;
const STEP: i32 = RADIUS / 2;
const NAV_INSET: i32 = 16;

#[derive(Debug, Copy, Clone, Deserialize, Eq, PartialEq, Hash)]
pub enum Theme {
    Mill,
    Grove,
    Fair,
    Castle,
}

#[derive(Debug, Copy, Clone, Deserialize, Eq, PartialEq, Hash)]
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

#[derive(Debug, Copy, Clone, Deserialize, Eq, PartialEq, Hash)]
pub enum PropKind {
    Pine,
    Mushroom,
    Spool,
    Pillow,
    Banner,
    Crown,
    Tower,
}

#[derive(Debug, Copy, Clone, Deserialize, Eq, PartialEq)]
pub struct Prop {
    pub pos: Point,
    pub kind: PropKind,
    pub size: i32,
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
    solids: Vec<u16>,
    areas: Vec<u16>,
}

#[derive(Debug, Deserialize)]
pub struct Map {
    pub id: u8,
    pub name: &'static str,
    pub theme: Theme,
    pub ground: Material,
    pub width: i32,
    pub height: i32,
    pub solids: Vec<Solid>,
    pub props: Vec<Prop>,
    pub lights: Vec<Light>,
    pub spawns: [Vec<Point>; 2],
    pub flags: [Point; 2],
    pub sites: [Point; 2],
    pub drops: Vec<Point>,
    pub loot: Vec<Point>,
    areas: Vec<Area>,
    portals: Vec<Portal>,
    #[serde(skip)]
    sectors: Vec<Sector>,
    #[serde(skip)]
    visibility: visibility::Visibility,
}

impl Map {
    pub fn get(id: u8) -> &'static Self {
        static MAPS: [OnceLock<Map>; SOURCES.len()] = [const { OnceLock::new() }; SOURCES.len()];
        MAPS[id as usize].get_or_init(|| {
            let bytes = SOURCES[id as usize]
                .strip_prefix(ARCHIVE)
                .expect("invalid arena version");
            let mut sections = bytes.splitn(2, |&byte| byte == 0);
            let mut map: Map =
                serde_json::from_slice(sections.next().unwrap()).expect("invalid arena geometry");
            let (mut steps, remainder) = sections
                .next()
                .expect("missing arena routes")
                .as_chunks::<4>();
            assert!(remainder.is_empty());
            for area in &mut map.areas {
                (area.exits, steps) = steps.split_at(area.run_count as usize);
            }
            assert!(steps.is_empty());
            assert_eq!(map.id, id);
            map.prepare();
            map
        })
    }

    fn prepare(&mut self) {
        self.visibility = visibility::Visibility::load(self.id, self.areas.len());
        let width = self.width / SECTOR;
        let height = self.height / SECTOR;
        self.sectors = vec![Sector::default(); (width * height) as usize];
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
        for (i, area) in self.areas.iter().enumerate() {
            for y in bins(area.top, area.bottom, height) {
                for x in bins(area.left, area.right, width) {
                    self.sectors[(x + y * width) as usize].areas.push(i as u16);
                }
            }
        }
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

    pub fn floor(&self, pos: Point) -> i32 {
        self.ground_at(pos, 0)
    }

    pub fn support(&self, pos: Point) -> i32 {
        self.ground_at(pos, RADIUS)
    }

    fn ground_at(&self, pos: Point, radius: i32) -> i32 {
        let mut height = 0;
        for solid in self.nearby(pos) {
            if solid.overlaps(pos, radius) && solid.min.z <= pos.z {
                let z = solid.top(pos.x, pos.y);
                if z <= pos.z {
                    height = height.max(z);
                }
            }
        }
        height
    }

    pub fn fits(&self, pos: Point) -> bool {
        pos.x >= RADIUS
            && pos.y >= RADIUS
            && pos.x + RADIUS <= self.width
            && pos.y + RADIUS <= self.height
            && pos.z >= 0
            && !self.nearby(pos).any(|solid| {
                solid.min.z < pos.z + HEIGHT
                    && solid.overlaps(pos, RADIUS)
                    && solid.top(pos.x, pos.y) > pos.z
            })
    }

    pub(super) fn ceiling(&self, feet: Point) -> i32 {
        self.nearby(feet)
            .filter(|s| s.min.z >= feet.z + HEIGHT && s.overlaps(feet, RADIUS))
            .map(|s| s.min.z)
            .min()
            .unwrap_or(i32::MAX)
    }

    fn step(&self, from: Point, dx: i32, dy: i32, grounded: bool) -> Option<Point> {
        if !grounded {
            let pos = from + Point::new(dx, dy, 0);
            return self.fits(pos).then_some(pos);
        }
        let mut pos = Point::new(from.x + dx, from.y + dy, from.z + STEP);
        let below = self.support(pos);
        pos.z = if below >= from.z - STEP {
            below
        } else {
            from.z
        };
        self.fits(pos).then_some(pos)
    }

    pub fn walk(&self, from: Point, dx: i32, dy: i32) -> Point {
        self.slide(from, dx, dy, true)
    }

    pub(super) fn slide(&self, from: Point, dx: i32, dy: i32, grounded: bool) -> Point {
        let steps = (dx.abs().max(dy.abs()) + STEP - 1) / STEP;
        let mut pos = from;
        let mut last = (0, 0);
        for i in 1..=steps {
            let next = (dx * i / steps, dy * i / steps);
            let (x, y) = (next.0 - last.0, next.1 - last.1);
            last = next;
            if let Some(full) = self.step(pos, x, y, grounded) {
                pos = full;
            } else {
                for (a, b) in [(x, 0), (0, y)] {
                    let length = a.abs() + b.abs();
                    for j in (1..=length).rev() {
                        if let Some(slide) =
                            self.step(pos, a.signum() * j, b.signum() * j, grounded)
                        {
                            pos = slide;
                            break;
                        }
                    }
                }
            }
        }
        pos
    }
}
