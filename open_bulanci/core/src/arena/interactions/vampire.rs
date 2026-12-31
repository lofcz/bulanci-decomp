use super::super::{combat, Frame, Point, Weapon, HZ, MAX_PLAYERS};
use super::Map;
use anyhow::{ensure, Result};
use serde::{Deserialize, Serialize};

#[cfg(test)]
mod tests;

pub const WIDTH: u32 = 160;
pub const HEIGHT: u32 = 224;
pub const FOOT: u32 = 174;
pub const WALK: u32 = 8;
pub const BURST: u32 = 9;
pub const FALL: u32 = 31;
pub const STRIDE: u32 = WALK + BURST + FALL;
pub const COLUMNS: u32 = 16;
pub const SIZE: [u32; 2] = [COLUMNS * WIDTH, (4 * STRIDE).div_ceil(COLUMNS) * HEIGHT];

pub fn tile(direction: u8, frame: u32) -> [u32; 2] {
    let index = u32::from(direction) * STRIDE + frame;
    [index % COLUMNS * WIDTH, index / COLUMNS * HEIGHT]
}

const FIRST: u8 = 32;
const MAX_COUNT: u8 = 4;
const AIM_TIME: u32 = HZ / 2;
const RESPAWN_CHECK: u32 = HZ * 7;
const WALK_MS: u32 = 378 * 100 / 40;
const POSE_MS: u32 = 71;
const FALL_MS: u32 = (FALL - 1) * POSE_MS;
const WORLD: u8 = MAX_PLAYERS as u8;
const EYE: Point = Point::new(0, 0, combat::HEIGHT / 2);

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Nest {
    pub texture: String,
    pub spawns: Vec<Point>,
    pub speed: u32,
    pub limit: u8,
}

impl Nest {
    pub(super) fn validate(&self, map: &Map) -> Result<()> {
        ensure!(
            (1..=MAX_COUNT).contains(&self.limit)
                && (usize::from(self.limit)..=128).contains(&self.spawns.len())
                && (1..=512).contains(&self.speed)
                && self.texture.ends_with(".png")
                && !self
                    .texture
                    .split('/')
                    .any(|p| matches!(p, "" | "." | "..")),
            "invalid vampire nest"
        );
        for (i, &p) in self.spawns.iter().enumerate() {
            ensure!(
                (0..map.width).contains(&p.x)
                    && (0..map.height).contains(&p.y)
                    && (0..=4096).contains(&p.z)
                    && !self.spawns[..i].contains(&p)
                    && map.fits(p)
                    && map.support(p) == p.z,
                "invalid vampire spawn {i}"
            );
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Action {
    Patrol,
    Aim,
    Burst,
    Fall,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Vampire {
    pub id: u8,
    pub pos: Point,
    pub facing: u8,
    pub action: Action,
    pub start: u32,
    pub spawned: u32,
    turn: u32,
    scan: u32,
}

fn elapsed(ticks: u32) -> u32 {
    (u64::from(ticks) * 1000 / u64::from(HZ)).min(u64::from(u32::MAX)) as u32
}

fn roll(seed: u64, tick: u32, id: u8) -> u32 {
    let n = seed.wrapping_add(u64::from(tick) * 257 + u64::from(id));
    let n = (n ^ (n >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    let n = (n ^ (n >> 27)).wrapping_mul(0x94d049bb133111eb);
    (n ^ (n >> 31)) as u32
}

fn vector(dir: u8, distance: i32) -> Point {
    match dir {
        crate::LEFT => Point::new(-distance, 0, 0),
        crate::RIGHT => Point::new(distance, 0, 0),
        crate::UP => Point::new(0, -distance, 0),
        _ => Point::new(0, distance, 0),
    }
}

pub(in crate::arena) fn direction(v: Point) -> u8 {
    if v.x.abs() > v.y.abs() {
        if v.x < 0 {
            crate::LEFT
        } else {
            crate::RIGHT
        }
    } else if v.y < 0 {
        crate::UP
    } else {
        crate::DOWN
    }
}

fn close(a: Point, b: Point) -> bool {
    (a.z - b.z).abs() < combat::HEIGHT
        && (a.x - b.x).abs() < 2 * combat::RADIUS
        && (a.y - b.y).abs() < 2 * combat::RADIUS
}

impl Vampire {
    pub fn preview(pos: Point, facing: u8) -> Self {
        Self {
            id: FIRST,
            pos,
            facing: facing & 3,
            action: Action::Patrol,
            start: 0,
            spawned: 0,
            turn: 0,
            scan: 0,
        }
    }

    pub fn alive(&self) -> bool {
        self.action != Action::Fall
    }
    pub fn center(&self) -> Point {
        self.pos + EYE
    }
    pub fn frame(&self, tick: u32) -> u32 {
        let age = tick.saturating_sub(self.start);
        match self.action {
            Action::Patrol => elapsed(age) % WALK_MS * WALK / WALK_MS,
            Action::Aim => WALK,
            Action::Burst => WALK + (elapsed(age) / POSE_MS).min(BURST - 1),
            Action::Fall => WALK + BURST + (elapsed(age) / POSE_MS).min(FALL - 1),
        }
    }

    pub fn opacity(&self, tick: u32) -> u8 {
        if self.spawned == 0 || !self.alive() {
            return u8::MAX;
        }
        let step = (tick.saturating_sub(self.spawned) / (HZ / 10)).min(10);
        (step * 255 / 10) as u8
    }

    pub(in crate::arena) fn hit(&mut self, tick: u32, incoming: Point) {
        if self.alive() {
            self.action = Action::Fall;
            self.start = tick;
            self.facing = direction(incoming);
        }
    }

    fn target(&self, frame: &Frame) -> Option<u8> {
        let from = self.center();
        let range = i64::from(combat::view_range(Weapon::MachineGun)).pow(2);
        frame
            .players
            .iter()
            .filter(|p| p.alive())
            .filter_map(|p| {
                let to = combat::aim_at(p);
                let d = to - from;
                let dist = to.distance_squared(from);
                (d.z.abs() <= combat::HEIGHT / 2
                    && d.x.abs().min(d.y.abs()) <= combat::RADIUS
                    && dist <= range
                    && combat::visible(frame, from, to))
                .then(|| (dist, p.id, direction(d)))
            })
            .min()
            .map(|(_, _, dir)| dir)
    }

    fn wander(&mut self, frame: &Frame) {
        let n = roll(frame.seed, frame.tick, self.id);
        self.facing = ((self.facing as u32 + 1 + n % 3) % 4) as u8;
        self.turn = frame.tick.saturating_add(HZ * (1 + (n / 3) % 10));
        self.action = Action::Patrol;
        self.start = frame.tick;
    }

    fn advance(&mut self, frame: &mut Frame, speed: u32, others: &[Self], slot: &mut u32) {
        let tick = frame.tick;
        let age = tick.saturating_sub(self.start);
        match self.action {
            Action::Fall => {}
            Action::Aim => {
                if age >= AIM_TIME {
                    self.action = Action::Burst;
                    self.start = tick;
                }
            }
            Action::Burst => {
                let pose = elapsed(age) / POSE_MS;
                if pose >= BURST - 1 {
                    self.wander(frame);
                } else if pose % 2 == 1 && elapsed(age - 1) / POSE_MS != pose {
                    super::launch(
                        frame,
                        slot,
                        WORLD,
                        self.center(),
                        vector(self.facing, 1),
                        Weapon::MachineGun,
                    );
                }
            }
            Action::Patrol => {
                if tick >= self.scan {
                    self.scan = tick.saturating_add(HZ / 6);
                    if let Some(dir) = self.target(frame) {
                        self.facing = dir;
                        self.action = Action::Aim;
                        self.start = tick;
                        self.scan = tick.saturating_add(HZ * 2);
                        return;
                    }
                }
                let stride = (u64::from(tick) * u64::from(speed) % u64::from(HZ)) as u32;
                let step = vector(self.facing, ((stride + speed) / HZ) as i32);
                let mut next = frame.terrain().walk(self.pos, step.x, step.y);
                next.z = frame.terrain().support(next);
                if (next == self.pos && step != Point::default())
                    || frame
                        .players
                        .iter()
                        .any(|p| p.alive() && close(p.pos, next))
                    || others
                        .iter()
                        .any(|p| p.id != self.id && p.alive() && close(p.pos, next))
                {
                    self.wander(frame);
                } else {
                    self.pos = next;
                    if tick >= self.turn {
                        self.wander(frame);
                    }
                }
            }
        }
    }
}

fn spawn(frame: &Frame, nest: &Nest, others: &[Vampire], id: u8) -> Option<Vampire> {
    let pick = roll(frame.seed, frame.tick, id);
    let offset = pick as usize % nest.spawns.len();
    let empty = |pos: &Point| {
        let safe = i64::from(combat::RADIUS * 7).pow(2);
        frame.terrain().fits(*pos)
            && !frame
                .players
                .iter()
                .any(|a| a.alive() && a.pos.distance_squared(*pos) < safe)
            && !others.iter().any(|a| a.alive() && close(a.pos, *pos))
    };
    let pos = nest.spawns[offset..]
        .iter()
        .chain(&nest.spawns[..offset])
        .copied()
        .find(empty)?;
    Some(Vampire {
        id,
        start: frame.tick,
        spawned: if others.is_empty() { 0 } else { frame.tick },
        turn: frame.tick.saturating_add(HZ * (1 + pick % 10)),
        scan: frame.tick.saturating_add(HZ * 2),
        ..Vampire::preview(pos, (pick >> 30) as u8)
    })
}

pub(super) fn tick(frame: &mut Frame, nest: &Nest, slot: &mut u32) {
    let mut group = std::mem::take(&mut frame.interactions.vampires);
    let mut add = group.is_empty();
    let mut wake = frame.tick.is_multiple_of(RESPAWN_CHECK);
    for i in 0..group.len() {
        let mut actor = group[i];
        if actor.alive() {
            actor.advance(frame, nest.speed, &group, slot);
            group[i] = actor;
        } else if wake || elapsed(frame.tick.saturating_sub(actor.start)) >= FALL_MS {
            if let Some(next) = spawn(frame, nest, &group, actor.id) {
                group[i] = next;
                wake = false;
                add |= roll(frame.seed, actor.start, actor.id).is_multiple_of(3);
            }
        }
    }
    if add && group.len() < usize::from(nest.limit) {
        if let Some(actor) = spawn(frame, nest, &group, FIRST + group.len() as u8) {
            group.push(actor);
        }
    }
    frame.interactions.vampires = group;
}

pub(super) fn valid(group: &[Vampire], map: &Map, tick: u32) -> bool {
    let Some(nest) = map.interactions.vampires.as_ref() else {
        return group.is_empty();
    };
    group.len() <= usize::from(nest.limit)
        && group.windows(2).all(|p| p[0].id < p[1].id)
        && group.iter().all(|actor| {
            (FIRST..FIRST + nest.limit).contains(&actor.id)
                && actor.start <= tick
                && actor.spawned <= actor.start
                && actor.facing <= crate::DOWN
                && (0..map.width).contains(&actor.pos.x)
                && (0..map.height).contains(&actor.pos.y)
                && (0..=4096).contains(&actor.pos.z)
        })
}
