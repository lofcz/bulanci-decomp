use anyhow::{ensure, Result};
use serde::Deserialize;
use serde_json::{json, Value};
use std::cmp::Reverse;
use std::collections::{BTreeMap, BinaryHeap, HashSet};

#[path = "../../../../tools/map_builder/visibility.rs"]
pub mod visibility;

pub const HEADER: &[u8] = b"OBAR\x02\0";
pub const CELL: i32 = 32;
const REGION: i32 = 8;
const HALF: i32 = CELL / 2;
const MAX_REGIONS: usize = 8192;
const MAX_EXTENT: i32 = 16384;
type Pos = [i32; 3];
type Layer = Option<u16>;
type Area = (i32, i32, i32, i32, Layer, u16);
type Portal = (usize, usize, bool, i32, i32, i32);

#[derive(Deserialize)]
struct Solid(Pos, Pos, String, String);

impl Solid {
    fn height(&self, x: i32, y: i32) -> i32 {
        let [a, b, z] = self.0;
        let [c, d, top] = self.1;
        let (along, run) = match self.2.as_str() {
            "East" => (x - a, c - a),
            "West" => (c - x, c - a),
            "South" => (y - b, d - b),
            "North" => (d - y, d - b),
            _ => return top,
        };
        z + along * (top - z) / run
    }
}

#[derive(Deserialize)]
pub(super) struct Layout {
    width: i32,
    height: i32,
    solids: Vec<Solid>,
    walkable: Vec<u16>,
    spawns: [Vec<Pos>; 2],
    flags: [Pos; 2],
    sites: [Pos; 2],
    drops: Vec<Pos>,
    loot: Vec<Pos>,
}

pub(super) struct Floor {
    x: i32,
    y: i32,
    z: i32,
    layer: Layer,
    neighbors: Vec<usize>,
    area: usize,
}

fn center(n: i32) -> i32 {
    n * CELL + HALF
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LayoutIssue {
    OffGrid(usize),
    Overlap(usize, usize),
    UnreachablePlatform(usize),
    MissingFloor(Pos),
    UnreachableMarker(Pos),
}

impl std::fmt::Display for LayoutIssue {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::OffGrid(id) => write!(f, "platform {id} is off the {CELL} pixel grid"),
            Self::Overlap(id, other) => write!(f, "overlapping solids {id} and {other}"),
            Self::UnreachablePlatform(id) => write!(f, "unreachable walkable platform {id}"),
            Self::MissingFloor(p) => write!(f, "no floor for marker at {p:?}"),
            Self::UnreachableMarker(p) => write!(f, "unreachable marker at {p:?}"),
        }
    }
}

impl Layout {
    fn floors(&self) -> Result<Vec<Floor>> {
        self.inspect(|issue| anyhow::bail!("{issue}"))
    }

    pub(super) fn inspect(
        &self,
        mut report: impl FnMut(LayoutIssue) -> Result<()>,
    ) -> Result<Vec<Floor>> {
        ensure!(
            [self.width, self.height]
                .iter()
                .all(|n| (128..=MAX_EXTENT).contains(n) && n % 128 == 0),
            "dimensions must be multiples of 128 in 128..={MAX_EXTENT}"
        );
        ensure!(self.solids.len() < u16::MAX as usize, "too many solids");
        let (width, height) = (self.width / CELL, self.height / CELL);
        let mut columns = vec![Vec::<u16>::new(); (width * height) as usize];
        let index = |x: i32, y: i32| (x + y * width) as usize;
        let walkable: HashSet<_> = self.walkable.iter().copied().collect();
        ensure!(
            walkable.len() == self.walkable.len()
                && walkable
                    .iter()
                    .all(|&id| usize::from(id) < self.solids.len()),
            "invalid walkable index"
        );
        let mut valid = true;
        'blocks: for (i, s) in self.solids.iter().enumerate() {
            let [x, y, z] = s.0;
            let [u, v, w] = s.1;
            ensure!(
                x >= 0
                    && y >= 0
                    && z >= 0
                    && x < u
                    && y < v
                    && z < w
                    && u <= self.width
                    && v <= self.height
                    && w <= 4096,
                "solid {i} outside map bounds"
            );
            if (walkable.contains(&(i as u16)) || s.2 != "Flat")
                && [x, y, u, v].iter().any(|n| n % CELL != 0)
            {
                report(LayoutIssue::OffGrid(i))?;
                valid = false;
            }
            ensure!(
                matches!(s.2.as_str(), "Flat" | "North" | "East" | "South" | "West")
                    && !s.3.is_empty(),
                "invalid solid {i}"
            );
            for row in y / CELL..=(v - 1) / CELL {
                for col in x / CELL..=(u - 1) / CELL {
                    let ids = &mut columns[index(col, row)];
                    for &other in ids.iter() {
                        let block = &self.solids[other as usize];
                        if (0..3).all(|axis| s.0[axis] < block.1[axis] && s.1[axis] > block.0[axis])
                        {
                            report(LayoutIssue::Overlap(i, usize::from(other)))?;
                            valid = false;
                            continue 'blocks;
                        }
                    }
                    ids.push(i as u16);
                }
            }
        }
        if !valid {
            return Ok(Vec::new());
        }
        let plane = |layer: Layer, x: i32, y: i32| {
            layer.map_or(0, |i| self.solids[i as usize].height(x, y))
        };
        let mut nodes = Vec::<Floor>::new();
        let mut cells = vec![0..0; columns.len()];
        for y in 0..height {
            for x in 0..width {
                let col = &columns[index(x, y)];
                let start = nodes.len();
                for layer in std::iter::once(None).chain(
                    col.iter()
                        .filter(|id| walkable.contains(id))
                        .copied()
                        .map(Some),
                ) {
                    let z = plane(layer, center(x), center(y));
                    if !col.iter().any(|&id| {
                        let solid = &self.solids[id as usize];
                        Some(id) != layer && solid.0[2] < z + CELL && solid.1[2] > z
                    }) {
                        nodes.push(Floor {
                            x,
                            y,
                            z,
                            layer,
                            neighbors: Vec::new(),
                            area: 0,
                        });
                    }
                }
                cells[index(x, y)] = start..nodes.len();
            }
        }
        for i in 0..nodes.len() {
            let Floor { x, y, layer, .. } = nodes[i];
            for (dx, dy) in [(1, 0), (0, 1)] {
                if x + dx >= width || y + dy >= height {
                    continue;
                }
                let ex = center(x) + dx * HALF;
                let ey = center(y) + dy * HALF;
                for j in cells[index(x + dx, y + dy)].clone() {
                    if plane(layer, ex, ey) == plane(nodes[j].layer, ex, ey) {
                        nodes[i].neighbors.push(j);
                        nodes[j].neighbors.push(i);
                    }
                }
            }
        }
        let find = |[x, y, z]: Pos| -> Option<usize> {
            if !(0..self.width).contains(&x) || !(0..self.height).contains(&y) {
                return None;
            }
            cells[index(x / CELL, y / CELL)]
                .clone()
                .find(|&i| nodes[i].z == z)
        };
        let Some(start) = self
            .flags
            .iter()
            .chain(&self.sites)
            .chain(self.spawns.iter().flatten())
            .find_map(|&p| find(p))
            .or_else(|| (!nodes.is_empty()).then_some(0))
        else {
            report(LayoutIssue::MissingFloor(self.flags[0]))?;
            return Ok(Vec::new());
        };
        let mut stack = vec![start];
        let mut connected = vec![false; nodes.len()];
        connected[start] = true;
        let mut reached = HashSet::new();
        while let Some(i) = stack.pop() {
            if let Some(deck) = nodes[i].layer {
                reached.insert(deck);
            }
            for &j in &nodes[i].neighbors {
                if !connected[j] {
                    connected[j] = true;
                    stack.push(j);
                }
            }
        }
        for &deck in &self.walkable {
            if !reached.contains(&deck) {
                report(LayoutIssue::UnreachablePlatform(usize::from(deck)))?;
            }
        }
        for &p in self
            .flags
            .iter()
            .chain(&self.sites)
            .chain(self.spawns.iter().flatten())
            .chain(&self.drops)
            .chain(&self.loot)
        {
            match find(p) {
                None => report(LayoutIssue::MissingFloor(p))?,
                Some(i) if !connected[i] => report(LayoutIssue::UnreachableMarker(p))?,
                _ => {}
            }
        }
        for (i, node) in nodes.iter_mut().enumerate() {
            if !connected[i] {
                node.area = usize::MAX;
            }
        }
        Ok(nodes)
    }
}

pub(super) fn regions(nodes: &mut [Floor]) -> Result<(Vec<Area>, Vec<Portal>)> {
    let mut by_layer = BTreeMap::<Layer, usize>::new();
    let mut groups = Vec::<(Layer, BTreeMap<(i32, i32), usize>)>::new();
    for (i, node) in nodes
        .iter()
        .enumerate()
        .filter(|(_, n)| n.area != usize::MAX)
    {
        let key = *by_layer.entry(node.layer).or_insert_with(|| {
            groups.push((node.layer, BTreeMap::new()));
            groups.len() - 1
        });
        groups[key].1.insert((node.y, node.x), i);
    }
    let mut areas = Vec::new();
    for (layer, mut cells) in groups {
        while let Some((&(y, x), _)) = cells.first_key_value() {
            let (mut width, mut height) = (1, 1);
            let mut span = REGION - x % REGION;
            for row in y..y + REGION - y % REGION {
                span = (0..span)
                    .take_while(|dx| cells.contains_key(&(row, x + dx)))
                    .count() as i32;
                if span == 0 {
                    break;
                }
                if span * (row - y + 1) > width * height {
                    width = span;
                    height = row - y + 1;
                }
            }
            ensure!(
                areas.len() < MAX_REGIONS,
                "map too fragmented, over {MAX_REGIONS} navigation regions"
            );
            for row in y..y + height {
                for col in x..x + width {
                    nodes[cells.remove(&(row, col)).unwrap()].area = areas.len();
                }
            }
            areas.push((
                center(x),
                center(y),
                center(x + width - 1),
                center(y + height - 1),
                layer,
                0,
            ));
        }
    }
    ensure!(!areas.is_empty(), "no walkable space");
    let mut seams = BTreeMap::<(usize, usize, bool, i32), Vec<i32>>::new();
    for a in nodes.iter().filter(|n| n.area != usize::MAX) {
        for &i in &a.neighbors {
            let b = &nodes[i];
            if a.area == b.area || b.x < a.x || b.y < a.y {
                continue;
            }
            let east = b.x != a.x;
            let (edge, cross) = if east { (a.x, a.y) } else { (a.y, a.x) };
            seams
                .entry((a.area, b.area, east, edge))
                .or_default()
                .push(cross);
        }
    }

    fn spread(c: i32) -> i32 {
        let mut c = (c | (c << 8)) & 0x00ff00ff;
        c = (c | c << 4) & 0x0f0f0f0f;
        c = (c | c << 2) & 0x33333333;
        (c | c << 1) & 0x55555555
    }
    let mut order: Vec<_> = (0..areas.len()).collect();
    order.sort_by_key(|&i| {
        let (x, y, u, v, ..) = areas[i];
        spread((x + u) / 2) | (spread((y + v) / 2) << 1)
    });
    let mut ids = vec![0; areas.len()];
    let sorted = order
        .iter()
        .enumerate()
        .map(|(new, &old)| {
            ids[old] = new;
            areas[old]
        })
        .collect();
    let mut portals = Vec::new();
    for ((a, b, east, edge), mut line) in seams {
        line.sort_unstable();
        for run in line.chunk_by(|x, y| x + 1 == *y) {
            portals.push((
                ids[a],
                ids[b],
                east,
                (edge + 1) * CELL,
                center(run[0]),
                center(run[run.len() - 1]),
            ));
        }
    }
    ensure!(
        portals.len() < u16::MAX as usize,
        "too many navigation portals"
    );
    Ok((sorted, portals))
}

fn routes(areas: &mut [Area], portals: &[Portal]) -> Result<Vec<u8>> {
    let count = areas.len();
    let mut graph = vec![Vec::new(); count];
    for (i, &(a, b, east, edge, low, high)) in portals.iter().enumerate() {
        let middle = (low + high) / 2;
        let (x, y) = if east { (edge, middle) } else { (middle, edge) };
        let distance = |id: usize| {
            let (l, t, r, b, ..) = areas[id];
            ((x - (l + r) / 2).pow(2) + (y - (t + b) / 2).pow(2)).isqrt()
        };
        let cost = distance(a) + distance(b);
        graph[a].push((b, cost, i as u16));
        graph[b].push((a, cost, i as u16));
    }
    let mut out = Vec::new();
    let mut heap = BinaryHeap::new();
    let mut costs = vec![i32::MAX; count];
    let mut exits = vec![0u16; count];
    for (start, zone) in areas.iter_mut().enumerate() {
        costs.fill(i32::MAX);
        costs[start] = 0;
        heap.push(Reverse((0, start)));
        while let Some(Reverse((dist, i))) = heap.pop() {
            if dist != costs[i] {
                continue;
            }
            for &(j, weight, portal) in &graph[i] {
                let next = dist + weight;
                if next < costs[j] {
                    costs[j] = next;
                    exits[j] = if start == i { portal } else { exits[i] };
                    heap.push(Reverse((next, j)));
                }
            }
        }
        ensure!(!costs.contains(&i32::MAX), "unconnected region {start}");
        exits[start] = exits[(start + count - 1) % count];
        for (i, &via) in exits.iter().enumerate() {
            if exits.get(i + 1) != Some(&via) {
                out.extend((i as u16).to_le_bytes());
                out.extend(via.to_le_bytes());
                zone.5 += 1;
            }
        }
    }
    Ok(out)
}

pub fn compile(source: &Value) -> Result<Vec<u8>> {
    let layout = Layout::deserialize(source)?;
    let (mut areas, portals) = regions(&mut layout.floors()?)?;
    let steps = routes(&mut areas, &portals)?;
    let table = json!({"areas":areas,"portals":portals});
    let mut bytes = HEADER.to_vec();
    let geometry = serde_json::to_vec(&table)?;
    bytes.extend((geometry.len() as u32).to_le_bytes());
    bytes.extend(geometry);
    bytes.extend(steps);
    let bounds = json!({"width":layout.width,"height":layout.height,"solids":source["solids"],"areas":table["areas"]});
    bytes.extend(visibility::sets(&bounds));
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::super::{navigation_planes, NavigationPlane};
    use super::*;

    #[test]
    fn editor_diagnostics_include_each_disconnected_platform_and_marker() -> Result<()> {
        let mut source = json!({
            "width":256,"height":128,
            "solids":[
                [[96,0,0],[128,128,64],"Flat","Brick"],
                [[160,32,96],[224,96,112],"Flat","Timber"]
            ],
            "walkable":[1],"spawns":[[[16,16,0]],[[176,16,0]]],
            "sites":[[16,16,0],[112,16,0]], "flags":[[16,16,0],[240,112,0]],
            "drops":[],"loot":[]
        });
        assert_eq!(
            super::super::validate_layout(&source)?,
            vec![
                LayoutIssue::UnreachablePlatform(1),
                LayoutIssue::UnreachableMarker([240, 112, 0]),
                LayoutIssue::MissingFloor([112, 16, 0]),
                LayoutIssue::UnreachableMarker([176, 16, 0])
            ]
        );
        assert!(compile(&source).is_err());
        assert_eq!(
            navigation_planes(&source)?,
            [NavigationPlane {
                min: [0, 0],
                max: [96, 128],
                solid: None
            }]
        );
        source["solids"] = json!([[[85, 33, 0], [108, 64, 32], "Flat", "Brick"]]);
        source["walkable"] = json!([]);
        assert!(super::super::validate_layout(&source)?.is_empty());
        assert!(compile(&source).is_ok());
        source["flags"][0] = json!([96, 48, 0]);
        assert!(compile(&source).is_err());
        let planes = navigation_planes(&source)?;
        assert!(planes
            .iter()
            .all(|p| p.max[0] <= 64 || p.min[0] >= 128 || p.max[1] <= 32 || p.min[1] >= 64));
        assert_eq!(
            planes
                .iter()
                .map(|p| (p.max[0] - p.min[0]) * (p.max[1] - p.min[1]))
                .sum::<i32>(),
            256 * 128 - 2 * CELL * CELL
        );
        Ok(())
    }

    #[test]
    fn exact_collision_footprints_exclude_every_touched_navigation_cell() {
        let mut layout = Layout {
            width: 128,
            height: 128,
            solids: vec![
                Solid([31, 33, 0], [42, 48, 64], "Flat".into(), "Timber".into()),
                Solid([42, 35, 0], [46, 65, 24], "Flat".into(), "Glass".into()),
            ],
            walkable: vec![],
            spawns: [vec![], vec![]],
            sites: [[16, 16, 0]; 2],
            flags: [[16, 16, 0]; 2],
            drops: vec![],
            loot: vec![],
        };
        let floor = layout.floors().unwrap();
        assert_eq!(floor.len(), 13);
        assert!(floor
            .iter()
            .all(|f| !matches!((f.x, f.y), (0, 1) | (1, 1) | (1, 2))));
        layout.walkable.push(0);
        assert!(layout.floors().is_err());
        layout.walkable.clear();
        layout.solids[1].0[0] -= 1;
        assert!(layout.floors().is_err());
    }
}
