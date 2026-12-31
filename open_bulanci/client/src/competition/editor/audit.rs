use super::document::{Id, Kind};
use super::view::{Bounds, Vec3};
use anyhow::{Context, Result};
use bulanci_core::arena::{
    combat::{HEIGHT, RADIUS},
    map::Map,
    Point,
};
use serde_json::Value;

pub(super) use bulanci_core::arena::content::NAVIGATION_CELL as CELL;

#[derive(Clone)]
pub(super) struct Issue {
    pub target: Id,
    pub message: String,
}

pub(super) fn markers(map: &Map) -> impl Iterator<Item = (Id, Point)> + '_ {
    [
        (Kind::Flag, &map.flags[..]),
        (Kind::Site, &map.sites[..]),
        (Kind::Blue, &map.spawns[0][..]),
        (Kind::Red, &map.spawns[1][..]),
        (Kind::Loot, &map.loot[..]),
        (Kind::Drop, &map.drops[..]),
    ]
    .into_iter()
    .flat_map(|(kind, points)| {
        points
            .iter()
            .enumerate()
            .map(move |(i, &point)| (Id(kind, i), point))
    })
}

fn occupied(b: &Bounds, other: &Bounds) -> bool {
    (0..3).all(|axis| b.lo[axis] < other.hi[axis] && other.lo[axis] < b.hi[axis])
}

pub(super) fn changed(old: &Value, next: &Value) -> bool {
    [
        "width", "height", "solids", "walkable", "spawns", "flags", "sites", "loot", "drops",
    ]
    .iter()
    .any(|key| old[key] != next[key])
}

pub(super) fn inspect(map: &Map, src: &Value) -> Result<Vec<Issue>> {
    use bulanci_core::arena::content::{validate_layout, LayoutIssue::*};
    let mut issues = Vec::new();
    let mut markers_by_pos = std::collections::HashMap::new();
    let mut reported = std::collections::HashSet::new();
    let name = |i| Id(Kind::Solid, i).name(src);
    for issue in validate_layout(src)? {
        let (i, message) = match issue {
            OffGrid(i) => (i, format!("{} needs a {CELL} unit grid", name(i))),
            Overlap(i, j) => (i, format!("{} overlaps {}", name(i), name(j))),
            UnreachablePlatform(i) => (i, format!("{} needs a path to the blue flag", name(i))),
            MissingFloor(p) => {
                markers_by_pos.insert(p, "has no navigation floor");
                continue;
            }
            UnreachableMarker(p) => {
                markers_by_pos.insert(p, "needs a path to the blue flag");
                continue;
            }
        };
        if reported.insert(i) {
            issues.push(Issue {
                target: Id(Kind::Solid, i),
                message,
            });
        }
    }
    let mut landings = std::collections::HashSet::new();
    for (target, p) in markers(map) {
        let reason = if !(0..map.width).contains(&p.x)
            || !(0..map.height).contains(&p.y)
            || !(0..=4096).contains(&p.z)
        {
            "lies outside the map"
        } else if target.0 == Kind::Drop && !landings.insert(p) {
            "duplicates a landing point"
        } else if !map.fits(p) {
            "needs clearance"
        } else if map.floor(p) != p.z {
            "has no floor"
        } else if let Some(reason) = markers_by_pos.get(&[p.x, p.y, p.z]) {
            *reason
        } else {
            continue;
        };
        issues.push(Issue {
            target,
            message: format!(
                "{} {reason} at {} / {} / {}",
                target.name(src),
                p.x,
                p.y,
                p.z
            ),
        });
    }
    Ok(issues)
}

fn zone(point: Point) -> Bounds {
    let mut b = Bounds::point([point.x as f32, point.y as f32, point.z as f32]);
    b.hi[2] += HEIGHT as f32;
    for axis in 0..2 {
        b.lo[axis] -= RADIUS as f32;
        b.hi[axis] += RADIUS as f32;
    }
    b
}

pub(super) fn clone_offset(src: &Value, active: &[Id], grid: i32) -> Result<Vec3> {
    let shapes: Vec<_> = active
        .iter()
        .filter(|id| matches!(id.0, Kind::Solid | Kind::Part))
        .map(|id| id.bounds(src))
        .collect();
    if shapes.is_empty() {
        return Ok([grid as f32, grid as f32, 0.]);
    }
    let grid = if active.iter().any(|id| id.follows_grid(src)) {
        grid.max(CELL)
    } else {
        grid
    };
    let map = Map::preview(src)?;
    let blocked: Vec<_> = [Kind::Solid, Kind::Part]
        .into_iter()
        .flat_map(|k| (0..k.list(src).len()).map(move |i| Id(k, i).bounds(src)))
        .chain(markers(&map).map(|(_, p)| zone(p)))
        .collect();
    let fits = |delta: Vec3| {
        shapes.iter().all(|b| {
            let shifted = b.translate(delta);
            shifted.lo[0] >= 0.
                && shifted.hi[0] <= map.width as f32
                && shifted.lo[1] >= 0.
                && shifted.hi[1] <= map.height as f32
                && !blocked.iter().any(|other| occupied(&shifted, other))
        })
    };
    let axes = [
        [1, 1],
        [1, 0],
        [0, 1],
        [-1, 0],
        [0, -1],
        [1, -1],
        [-1, 1],
        [-1, -1],
    ];
    let limit = (map.width.max(map.height) / grid).min(256);
    (1..=limit)
        .flat_map(|step| {
            axes.into_iter()
                .map(move |[x, y]| [(x * step * grid) as f32, (y * step * grid) as f32, 0.])
        })
        .find(|delta| fits(*delta))
        .context("No free space nearby for a copy")
}
