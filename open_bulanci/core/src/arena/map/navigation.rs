use super::{Map, Point, NAV_INSET};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub(super) struct Area {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
    layer: Option<u16>,
    pub run_count: u16,
    #[serde(skip)]
    pub exits: Vec<[u8; 4]>,
}

impl Area {
    fn project(&self, map: &Map, x: i32, y: i32) -> Point {
        let x = x.clamp(self.left, self.right);
        let y = y.clamp(self.top, self.bottom);
        let z = self.layer.map_or(0, |i| map.solids[i as usize].top(x, y));
        Point::new(x, y, z)
    }

    fn exit_to(&self, goal: u16) -> usize {
        let index = self
            .exits
            .partition_point(|entry| u16::from_le_bytes([entry[0], entry[1]]) < goal);
        let [_, _, lo, hi] = self.exits[index];
        u16::from_le_bytes([lo, hi]) as usize
    }
}

#[derive(Debug, Deserialize)]
pub(super) struct Portal {
    pub a: u16,
    pub b: u16,
    east: bool,
    edge: i32,
    low: i32,
    high: i32,
}

impl Portal {
    fn neighbor(&self, area: u16) -> u16 {
        if self.a == area {
            self.b
        } else {
            self.a
        }
    }

    pub(super) fn endpoints(&self, map: &Map, area: u16, forward: bool) -> (Point, Point) {
        let line = self.edge
            + if area == self.a {
                -NAV_INSET
            } else {
                NAV_INSET
            };
        let region = &map.areas[area as usize];
        let point = |across| {
            if self.east {
                region.project(map, line, across)
            } else {
                region.project(map, across, line)
            }
        };
        if self.east == forward {
            (point(self.high), point(self.low))
        } else {
            (point(self.low), point(self.high))
        }
    }
}

fn turn(a: Point, b: Point, c: Point) -> i32 {
    (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x)
}

fn straighten(from: Point, corridor: &[(Point, Point)], to: Point) -> Vec<Point> {
    let mut route = Vec::new();
    let mut apex = from;
    let mut left = (apex, 0);
    let mut right = (apex, 0);
    let mut next = 0;
    while next < corridor.len() {
        let (l, r) = corridor[next];
        next += 1;
        if turn(apex, right.0, r) >= 0 {
            if right.0 == apex || turn(apex, left.0, r) <= 0 {
                right = (r, next);
            } else {
                (apex, next) = left;
                route.push(apex);
                right = left;
                continue;
            }
        }
        if turn(apex, left.0, l) <= 0 {
            if left.0 == apex || turn(apex, right.0, l) >= 0 {
                left = (l, next);
            } else {
                (apex, next) = right;
                route.push(apex);
                left = right;
            }
        }
    }
    if route.last() != Some(&to) {
        route.push(to);
    }
    route
}

impl Map {
    pub(super) fn decode_navigation(&mut self, payload: &mut &[u8]) -> anyhow::Result<()> {
        use anyhow::{ensure, Context};
        let count = self.areas.len();
        ensure!(
            (1..=8192).contains(&count) && self.portals.len() < u16::MAX as usize,
            "invalid navigation size"
        );
        for portal in &self.portals {
            ensure!(
                portal.a != portal.b
                    && usize::from(portal.a) < count
                    && usize::from(portal.b) < count,
                "invalid portal index"
            );
            let (side, span) = if portal.east {
                (self.width, self.height)
            } else {
                (self.height, self.width)
            };
            ensure!(
                (0..side).contains(&portal.edge)
                    && portal.low >= 0
                    && portal.high >= portal.low
                    && portal.high < span,
                "invalid portal geometry"
            );
        }
        for (i, area) in self.areas.iter_mut().enumerate() {
            ensure!(
                area.left >= 0
                    && area.top >= 0
                    && area.right >= area.left
                    && area.bottom >= area.top
                    && area.right < self.width
                    && area.bottom < self.height,
                "invalid navigation area"
            );
            ensure!(
                area.layer
                    .is_none_or(|layer| usize::from(layer) < self.solids.len()),
                "invalid deck"
            );
            let (raw, rest) = payload
                .split_at_checked(usize::from(area.run_count) * 4)
                .context("incomplete navigation routes")?;
            *payload = rest;
            area.exits = raw.as_chunks::<4>().0.to_vec();
            let mut first = 0;
            for &[a, b, c, d] in &area.exits {
                let last = usize::from(u16::from_le_bytes([a, b]));
                ensure!(first <= last && last < count, "invalid route interval");
                if first != i || last != i {
                    let p = self
                        .portals
                        .get(usize::from(u16::from_le_bytes([c, d])))
                        .context("missing exit")?;
                    ensure!(
                        usize::from(p.a) == i || usize::from(p.b) == i,
                        "disconnected exit"
                    );
                }
                first = last + 1;
            }
            ensure!(first == count, "incomplete navigation region");
        }
        Ok(())
    }

    pub fn walkable_surfaces(&self) -> impl Iterator<Item = (Point, Point)> + '_ {
        self.areas.iter().map(|area| {
            (
                area.project(self, area.left, area.top),
                area.project(self, area.right, area.bottom),
            )
        })
    }

    fn area_near(&self, pos: Point) -> Option<(u16, Point)> {
        self.bin(pos.x, pos.y)
            .areas
            .iter()
            .map(|&index| {
                let area = &self.areas[index as usize];
                (index, area.project(self, pos.x, pos.y))
            })
            .min_by_key(|&(_, point)| pos.distance_squared(point))
    }

    pub fn route(&self, from: Point, to: Point) -> Vec<Point> {
        let (Some((start, entry)), Some((goal, exit))) = (self.area_near(from), self.area_near(to))
        else {
            return Vec::new();
        };
        if start == goal && from == entry && to == exit {
            return vec![to];
        }
        let mut corridor = Vec::new();
        let mut at = start;
        while at != goal {
            if corridor.len() > self.areas.len() * 2 {
                return Vec::new();
            }
            let portal = &self.portals[self.areas[at as usize].exit_to(goal)];
            let forward = portal.a == at;
            corridor.push(portal.endpoints(self, at, forward));
            at = portal.neighbor(at);
            corridor.push(portal.endpoints(self, at, forward));
        }
        corridor.push((exit, exit));
        let mut path = straighten(entry, &corridor, exit);
        let direct = |a: Point, b: Point| self.walk(a, b.x - a.x, b.y - a.y) == b;
        if from != entry && !direct(from, path[0]) {
            path.insert(0, entry);
        }
        if to != exit {
            path.pop();
            if !direct(path.last().copied().unwrap_or(from), to) {
                path.push(exit);
            }
            path.push(to);
        }
        path
    }

    pub fn steer(&self, from: Point, to: Point) -> Point {
        self.route(from, to).first().copied().unwrap_or(from)
    }
}

#[test]
fn all_baked_routes_end_at_their_destination() {
    for id in 0..super::MAP_COUNT {
        let map = Map::get(id);
        let mut reached = vec![false; map.areas.len()];
        let mut path = Vec::new();
        for goal in 0..map.areas.len() {
            reached.fill(false);
            reached[goal] = true;
            for start in 0..map.areas.len() {
                let mut at = start;
                while !reached[at] {
                    let portal = &map.portals[map.areas[at].exit_to(goal as u16)];
                    assert!(portal.a as usize == at || portal.b as usize == at);
                    path.push(at);
                    assert!(
                        path.len() < map.areas.len(),
                        "{} routing cycle {start} → {goal}",
                        map.name
                    );
                    at = portal.neighbor(at as u16) as usize;
                }
                for step in path.drain(..) {
                    reached[step] = true;
                }
            }
        }
    }
}
