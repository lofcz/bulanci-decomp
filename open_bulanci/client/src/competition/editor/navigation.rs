use super::audit::{markers, CELL};
use super::document::{Document, Id, Kind};
use super::view::Vec3;
use anyhow::{ensure, Context, Result};
use bulanci_core::arena::{
    combat::{HEIGHT, RADIUS},
    content::{navigation_planes, NavigationPlane},
    destruction::{State, Terrain},
    map::Map,
    Point,
};
use serde_json::json;

pub(super) fn surface(map: &Map, plane: &NavigationPlane, x: i32, y: i32) -> Point {
    Point::new(
        x,
        y,
        plane
            .solid
            .map_or(0, |i| map.solids[usize::from(i)].top(x, y)),
    )
}

pub(super) fn at(p: Vec3) -> Point {
    Point::new(
        p[0].round() as i32,
        p[1].round() as i32,
        p[2].round() as i32,
    )
}

fn nearest(map: &Map, planes: &[NavigationPlane], want: Point, taken: &[Point]) -> Result<Point> {
    let damage = State::default();
    let terrain = Terrain::new(map, &damage);
    let mut best = None;
    let mut distance = i64::MAX;
    let range = |a: i32, b: i32| (a + CELL / 2..b).step_by(CELL as usize);
    for plane in planes {
        let [x, y] = plane.min;
        let [u, v] = plane.max;
        let dx = i64::from(want.x) - i64::from(want.x.clamp(x, u));
        let dy = i64::from(want.y) - i64::from(want.y.clamp(y, v));
        if dx * dx + dy * dy >= distance {
            continue;
        }
        for y in range(y, v) {
            for x in range(x, u) {
                let p = surface(map, plane, x, y);
                let d = p.distance_squared(want);
                if d >= distance || !terrain.fits(p) || terrain.floor(p) != p.z {
                    continue;
                }
                if taken.iter().any(|q| {
                    (q.x - x).abs() < RADIUS * 2
                        && (q.y - y).abs() < RADIUS * 2
                        && (q.z - p.z).abs() < HEIGHT
                }) {
                    continue;
                }
                distance = d;
                best = Some(p);
            }
        }
    }
    best.context("No free walkable floor")
}

impl Document {
    pub fn planes(&self) -> Result<&[NavigationPlane]> {
        if let Some(planes) = self.planes.get() {
            return Ok(planes);
        }
        let planes = navigation_planes(&self.source)?;
        Ok(self.planes.get_or_init(|| planes))
    }

    pub fn landing(&self, requested: Vec3, skip: Option<Id>, avoid_pins: bool) -> Result<Point> {
        let map = &self.full;
        let mut occupied = Vec::new();
        if avoid_pins {
            for (id, pos) in markers(map) {
                if Some(id) != skip {
                    occupied.push(pos);
                }
            }
        }
        nearest(map, self.planes()?, at(requested), &occupied)
    }

    pub fn fit_pins(&mut self) -> Result<usize> {
        let map = &self.full;
        let blocked = |id| self.issues.iter().any(|issue| issue.target == id);
        let mut occupied = Vec::new();
        let mut moves = Vec::new();
        for (id, p) in markers(map) {
            if blocked(id) {
                moves.push((id, p));
            } else {
                occupied.push(p);
            }
        }
        ensure!(!moves.is_empty(), "No blocked markers on this map");
        let planes = self.planes()?;
        for (_, wanted) in &mut moves {
            *wanted = nearest(map, planes, *wanted, &occupied)?;
            occupied.push(*wanted);
        }
        self.edit("Fit markers", |src, selection| {
            selection.clear();
            for &(id, p) in &moves {
                id.0.items(src)?[id.1] = json!([p.x, p.y, p.z]);
                selection.push(id);
            }
            Ok(())
        })?;
        Ok(moves.len())
    }

    pub fn set_pin(&mut self, kind: Kind, point: Vec3) -> Result<()> {
        let replace = if kind.fixed() {
            let active = self.active().filter(|id| id.0 == kind);
            Some(active.context("Select a marker from the scene first")?)
        } else {
            None
        };
        let landing = self.landing(point, replace, true)?;
        self.edit("Place marker", |src, selection| {
            let value = json!([landing.x, landing.y, landing.z]);
            let id = if let Some(id) = replace {
                kind.items(src)?[id.1] = value;
                id
            } else {
                super::document::insert(src, kind, value)?
            };
            *selection = vec![id];
            Ok(())
        })
    }
}
