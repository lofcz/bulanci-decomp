use super::document::{Id, Kind};
use super::view::{Bounds, Vec3};
use anyhow::{Context, Result};
use bulanci_core::arena::{
    combat::{HEIGHT, RADIUS},
    map::Map,
    Point,
};
use serde_json::Value;

pub(super) const CELL: i32 = 32;

#[derive(Clone)]
pub(super) struct Issue {
    pub target: Id,
    pub message: String,
}

fn markers(map: &Map) -> impl Iterator<Item = (Id, Point)> + '_ {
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

pub(super) fn inspect(map: &Map, src: &Value) -> Vec<Issue> {
    let mut issues = Vec::new();
    let mut sorted: Vec<_> = (0..map.solids.len())
        .map(|i| {
            let id = Id(Kind::Solid, i);
            (id, id.bounds(src))
        })
        .collect();
    sorted.sort_unstable_by_key(|(_, b)| b.lo[0] as i32);
    for (i, &(target, b)) in sorted.iter().enumerate() {
        if target.follows_grid(src)
            && [b.lo[0], b.lo[1], b.hi[0], b.hi[1]]
                .iter()
                .any(|&v| v as i32 % CELL != 0)
        {
            issues.push(Issue {
                target,
                message: format!("{} needs a {CELL} unit grid", target.name(src)),
            });
        }
        let next = sorted[i + 1..]
            .iter()
            .take_while(|(_, v)| v.lo[0] < b.hi[0]);
        if let Some((other, _)) = next.into_iter().find(|(_, v)| occupied(&b, v)) {
            issues.push(Issue {
                target,
                message: format!("{} overlaps {}", target.name(src), other.name(src)),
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
    issues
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
