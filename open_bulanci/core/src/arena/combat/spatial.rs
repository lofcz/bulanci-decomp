use super::ordnance::GRENADE_RADIUS;
use super::{
    through_smoke, view_range, Actor, Frame, Map, Point, Smoke, HEIGHT, LIGHT_RADIUS, RADIUS,
};
use crate::arena::destruction::{State, Terrain};
use std::ops::BitOrAssign;

const VOXEL: i32 = 128;
const BUCKETS: usize = 512;
const TELEPORT_LIMIT: i32 = 64;

#[derive(Clone, Debug)]
pub(super) struct Partition<T> {
    buckets: Box<[T]>,
    top: i32,
}

fn voxel(p: Point) -> [i32; 3] {
    [p.x, p.y, p.z].map(|v| v.div_euclid(VOXEL))
}

fn hash([x, y, z]: [i32; 3]) -> usize {
    (x ^ y.wrapping_mul(67) ^ z.wrapping_mul(127)) as usize & (BUCKETS - 1)
}

fn cells(min: Point, max: Point, mut visit: impl FnMut(usize)) {
    let [x0, y0, z0] = voxel(min);
    let [x1, y1, z1] = voxel(max);
    for z in z0..=z1 {
        for y in y0..=y1 {
            for x in x0..=x1 {
                visit(hash([x, y, z]));
            }
        }
    }
}

impl<T: Copy + Default> Default for Partition<T> {
    fn default() -> Self {
        Self {
            buckets: vec![T::default(); BUCKETS].into_boxed_slice(),
            top: 0,
        }
    }
}

impl<T: Copy + Default + BitOrAssign> Partition<T> {
    fn insert(&mut self, bit: T, pos: Point, radius: i32, height: i32) {
        let radius = radius + GRENADE_RADIUS;
        let height = height + GRENADE_RADIUS;
        let min = Point::new(
            pos.x - radius,
            pos.y - radius,
            (pos.z - GRENADE_RADIUS).max(0),
        );
        let max = Point::new(pos.x + radius, pos.y + radius, pos.z + height);
        self.top = self.top.max(max.z);
        cells(min, max, |i| self.buckets[i] |= bit);
    }

    pub fn along(&self, from: Point, to: Point) -> T {
        let mut cell = voxel(from);
        let end = voxel(to);
        let mut bits = self.buckets[hash(cell)];
        if cell == end {
            return bits;
        }
        let starts = [from.x, from.y, from.z];
        let change = [to.x - from.x, to.y - from.y, to.z - from.z];
        let distance = change.map(i32::abs);
        let mut edges = std::array::from_fn::<_, 3, _>(|axis| {
            let face = cell[axis] + i32::from(change[axis] > 0);
            (face * VOXEL - starts[axis]).abs()
        });
        while cell != end {
            let mut first: Option<usize> = None;
            for axis in 0..3 {
                if cell[axis] != end[axis]
                    && first.is_none_or(|a| edges[axis] * distance[a] < edges[a] * distance[axis])
                {
                    first = Some(axis);
                }
            }
            let axis = first.unwrap();
            cell[axis] += change[axis].signum();
            edges[axis] += VOXEL;
            bits |= self.buckets[hash(cell)];
        }
        bits
    }
}

impl Partition<u128> {
    pub fn add(&mut self, actor: &Actor) {
        self.insert(1 << actor.id, actor.pos, RADIUS, HEIGHT);
    }

    pub fn fill(&mut self, actors: &[Actor]) {
        self.buckets.fill(0);
        self.top = 0;
        for actor in actors.iter().filter(|a| a.alive()) {
            self.add(actor);
        }
    }

    pub fn nearby(&self, pos: Point, radius: i32) -> u128 {
        let mut bits = 0;
        let min = Point::new(pos.x - radius, pos.y - radius, (pos.z - radius).max(0));
        let max = Point::new(
            pos.x + radius,
            pos.y + radius,
            (pos.z + radius).min(self.top),
        );
        cells(min, max, |i| bits |= self.buckets[i]);
        bits
    }
}

impl Partition<u64> {
    pub fn lamps(&mut self, map: &Map) {
        self.buckets.fill(0);
        self.top = 0;
        for (i, light) in map.lights.iter().enumerate() {
            let mut pos = light.pos;
            pos.z -= LIGHT_RADIUS;
            self.insert(1 << i, pos, LIGHT_RADIUS, 2 * LIGHT_RADIUS);
        }
    }
}

#[cfg(test)]
#[test]
fn royale_blast_queries_only_visit_occupied_height_bands_without_dropping_targets() {
    use super::{aim_at, FLASH_RADIUS};
    use crate::arena::{map_id, MAX_PLAYERS};

    let map = Map::get(map_id("grove").unwrap());
    let mut actors = Vec::new();
    for (i, &pos) in map.drops.iter().take(MAX_PLAYERS).enumerate() {
        let mut actor = Actor {
            connected: true,
            id: i as u8,
            ..Actor::default()
        };
        actor.spawn(pos, 0);
        actors.push(actor);
    }
    let mut grid = Partition::default();
    grid.fill(&actors);
    let mut candidates = 0;
    for player in &actors {
        let origin = aim_at(player);
        let nearby = grid.nearby(origin, FLASH_RADIUS);
        for target in &actors {
            if origin.distance_squared(aim_at(target)) <= i64::from(FLASH_RADIUS).pow(2) {
                assert_ne!(nearby & (1 << target.id), 0);
            }
        }
        candidates += nearby.count_ones() as usize;
    }
    assert!(candidates < actors.len().pow(2) / 2);
    let mut high = actors[0].pos;
    high.z += 2 * VOXEL;
    actors[0].pos = high;
    grid.fill(&actors);
    assert_ne!(grid.nearby(high, 0) & 1, 0);
    grid.fill(&actors[1..]);
    assert_eq!(grid.nearby(high, 0), 0);
}

#[derive(Debug, Clone, Copy, Default)]
struct Pose {
    feet: Point,
    since: u32,
    alive: bool,
    range: i32,
}

#[derive(Debug, Clone, Default)]
pub(super) struct Positions {
    pub tick: u32,
    pub actors: Partition<u128>,
    poses: Vec<Pose>,
    smokes: Vec<Smoke>,
    destruction: State,
    pub patrols: Vec<(u8, u32, Point)>,
}

impl Positions {
    pub fn record(&mut self, frame: &Frame, previous: Option<&Self>) {
        self.tick = frame.tick;
        self.actors.fill(&frame.players);
        self.poses.clear();
        for player in &frame.players {
            let uninterrupted = previous
                .and_then(|last| last.poses.get(player.id as usize))
                .filter(|old| {
                    old.alive
                        && old.since >= player.spawned
                        && old.feet.distance_squared(player.pos) <= i64::from(TELEPORT_LIMIT).pow(2)
                });
            self.poses.push(Pose {
                feet: player.pos,
                since: uninterrupted.map_or(frame.tick, |old| old.since),
                alive: player.alive(),
                range: 0,
            });
        }
    }

    pub fn feet_at(&self, earlier: &Self, index: usize) -> Option<Point> {
        (self.poses[index].since <= earlier.tick).then(|| earlier.poses[index].feet)
    }

    pub fn solid(&self, index: usize) -> bool {
        self.poses[index].alive
    }

    pub fn record_view(&mut self, frame: &Frame) {
        self.patrols.clear();
        self.patrols.extend(
            frame
                .interactions
                .patrols
                .iter()
                .filter(|v| v.alive())
                .map(|v| (v.id, v.spawned, v.pos)),
        );
        self.smokes.clone_from(&frame.smokes);
        self.destruction.clone_from(&frame.destruction);
        for (pose, player) in self.poses.iter_mut().zip(&frame.players) {
            if player.alive() && player.flash_until <= frame.tick {
                pose.range = view_range(player.weapon);
            }
        }
    }

    pub fn saw(&self, map: &Map, owner: u8, target: Point) -> bool {
        self.sightline(map, owner, target, true)
    }

    pub fn saw_patrol(&self, map: &Map, owner: u8, target: Point) -> bool {
        self.sightline(map, owner, target, false)
    }

    fn sightline(&self, map: &Map, owner: u8, target: Point, body: bool) -> bool {
        let viewer = self.poses[usize::from(owner)];
        if viewer.range == 0
            || viewer.feet.distance_squared(target) > i64::from(viewer.range).pow(2)
        {
            return false;
        }
        let height = Point::new(0, 0, HEIGHT / 2);
        let eye = viewer.feet + height;
        let center = target + height;
        if !map.potentially_visible(eye, center) {
            return false;
        }
        let mut map = Terrain::new(map, &self.destruction);
        map.tick = self.tick;
        if body {
            super::body_sample(map, &self.smokes, self.tick, eye, center).is_some()
        } else {
            !through_smoke(map, &self.smokes, self.tick, eye, center) && map.clear(eye, center)
        }
    }
}

pub(super) fn indices(mut mask: u128) -> impl Iterator<Item = usize> {
    std::iter::from_fn(move || {
        if mask == 0 {
            return None;
        }
        let i = mask.trailing_zeros();
        mask &= mask - 1;
        Some(i as usize)
    })
}
