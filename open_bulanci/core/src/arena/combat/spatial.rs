use super::{
    through_smoke, view_range, Actor, Frame, Map, Point, Smoke, HEIGHT, LIGHT_RADIUS, RADIUS,
};
use std::ops::BitOrAssign;

const VOXEL: i32 = 128;
const BUCKETS: usize = 512;
const TELEPORT_LIMIT: i32 = 64;

#[derive(Clone, Debug)]
pub(super) struct Partition<T>(Box<[T]>);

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
        Self(vec![T::default(); BUCKETS].into_boxed_slice())
    }
}

impl<T: Copy + Default + BitOrAssign> Partition<T> {
    fn insert(&mut self, bit: T, pos: Point, radius: i32, height: i32) {
        let min = Point::new(pos.x - radius, pos.y - radius, pos.z - 1);
        let max = Point::new(pos.x + radius, pos.y + radius, pos.z + height);
        cells(min, max, |i| self.0[i] |= bit);
    }

    pub fn along(&self, from: Point, to: Point) -> T {
        let mut cell = voxel(from);
        let end = voxel(to);
        let mut bits = self.0[hash(cell)];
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
            bits |= self.0[hash(cell)];
        }
        bits
    }
}

impl Partition<u128> {
    pub fn fill(&mut self, actors: &[Actor]) {
        self.0.fill(0);
        for actor in actors.iter().filter(|a| a.alive()) {
            self.insert(1 << actor.id, actor.pos, RADIUS + 1, HEIGHT + 1);
        }
    }

    pub fn nearby(&self, pos: Point, radius: i32) -> u128 {
        let mut bits = 0;
        let min = Point::new(pos.x - radius, pos.y - radius, pos.z - radius);
        let max = Point::new(pos.x + radius, pos.y + radius, pos.z + radius);
        cells(min, max, |i| bits |= self.0[i]);
        bits
    }
}

impl Partition<u64> {
    pub fn lamps(&mut self, map: &Map) {
        self.0.fill(0);
        for (i, light) in map.lights.iter().enumerate() {
            let mut pos = light.pos;
            pos.z -= LIGHT_RADIUS;
            self.insert(1 << i, pos, LIGHT_RADIUS + 1, 2 * LIGHT_RADIUS + 1);
        }
    }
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
        self.smokes.clone_from(&frame.smokes);
        for (pose, player) in self.poses.iter_mut().zip(&frame.players) {
            if player.alive() && player.flash_until <= frame.tick {
                pose.range = view_range(player.weapon);
            }
        }
    }

    pub fn saw(&self, map: &Map, owner: u8, target: Point) -> bool {
        let viewer = self.poses[usize::from(owner)];
        if viewer.range == 0
            || viewer.feet.distance_squared(target) > i64::from(viewer.range).pow(2)
        {
            return false;
        }
        let height = Point::new(0, 0, HEIGHT / 2);
        let eye = viewer.feet + height;
        let center = target + height;
        !through_smoke(map, &self.smokes, self.tick, eye, center) && map.clear(eye, center)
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
