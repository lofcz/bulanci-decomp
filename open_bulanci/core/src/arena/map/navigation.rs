use super::{Map, Point, NAV_INSET};
use serde::Deserialize;
use std::cmp::Reverse;
use std::collections::BinaryHeap;

#[derive(Debug, Deserialize)]
pub(super) struct Area {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
    layer: Option<u16>,
    #[serde(skip)]
    pub portals: Vec<u16>,
}

impl Area {
    fn project(&self, map: &Map, x: i32, y: i32) -> Point {
        let x = x.clamp(self.left, self.right);
        let y = y.clamp(self.top, self.bottom);
        let z = self.layer.map_or(0, |i| map.solids[i as usize].top(x, y));
        Point::new(x, y, z)
    }

    fn center(&self, map: &Map) -> Point {
        self.project(
            map,
            (self.left + self.right) / 2,
            (self.top + self.bottom) / 2,
        )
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

fn distance(a: Point, b: Point) -> u32 {
    a.distance_squared(b).isqrt() as u32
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
    fn area_near(&self, pos: Point) -> Option<u16> {
        self.bin(pos.x, pos.y)
            .areas
            .iter()
            .copied()
            .min_by_key(|&index| {
                let projected = self.areas[index as usize].project(self, pos.x, pos.y);
                pos.distance_squared(projected)
            })
    }

    pub fn route(&self, from: Point, to: Point) -> Vec<Point> {
        let (Some(start), Some(goal)) = (self.area_near(from), self.area_near(to)) else {
            return Vec::new();
        };
        if start == goal {
            return vec![to];
        }
        let mut frontier = BinaryHeap::new();
        let mut costs = vec![(u32::MAX, u16::MAX); self.areas.len()];
        frontier.push(Reverse((0, 0, start)));
        costs[start as usize].0 = 0;
        while let Some(Reverse((_, cost, at))) = frontier.pop() {
            if at == goal {
                let mut corridor = vec![(to, to)];
                let mut step = goal;
                while step != start {
                    let portal = &self.portals[costs[step as usize].1 as usize];
                    let forward = portal.b == step;
                    corridor.push(portal.endpoints(self, step, forward));
                    step = portal.neighbor(step);
                    corridor.push(portal.endpoints(self, step, forward));
                }
                corridor.reverse();
                return straighten(from, &corridor, to);
            }
            if cost > costs[at as usize].0 {
                continue;
            }
            let region = &self.areas[at as usize];
            let center = if at == start {
                from
            } else {
                region.center(self)
            };
            for &id in &region.portals {
                let portal = &self.portals[id as usize];
                let neighbor = portal.neighbor(at);
                let dest = if neighbor == goal {
                    to
                } else {
                    self.areas[neighbor as usize].center(self)
                };
                let next_cost = cost + distance(center, dest);
                let best = &mut costs[neighbor as usize];
                if next_cost < best.0 {
                    *best = (next_cost, id);
                    frontier.push(Reverse((
                        next_cost + distance(dest, to),
                        next_cost,
                        neighbor,
                    )));
                }
            }
        }
        Vec::new()
    }

    pub fn steer(&self, from: Point, to: Point) -> Point {
        self.route(from, to).first().copied().unwrap_or(from)
    }
}
