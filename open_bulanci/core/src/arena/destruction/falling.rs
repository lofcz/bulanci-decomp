use super::{drop_distance, Frame, Impact, Map, Point, State, GRAVITY, UNITS_PER_METER};
use crate::arena::{
    combat::{self, HEIGHT, RADIUS, SUBPIXEL},
    map::materials::Part,
    Event, Phase, HZ, MAX_PLAYERS,
};
use serde::{Deserialize, Serialize};

const MAX_FALLING: usize = MAX_PLAYERS;
const MIN_MASS_GRAMS: u32 = 2_000;
const RELEASE_TICKS: u32 = HZ / 8;
const JOULES_PER_DAMAGE: i64 = 12;
pub const COLLAPSE: u8 = (MAX_PLAYERS + 1) as u8;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub(super) struct Fall {
    pub(super) index: u16,
    start: u32,
    floor: u16,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Falling {
    pub index: u16,
    pub drop: i32,
    pub floor: i32,
}

impl Fall {
    fn contact_after(height: i32) -> u32 {
        let steps = 2 * i64::from(HZ).pow(2) * i64::from(height.max(1));
        let last = (steps - 1) / i64::from(GRAVITY * UNITS_PER_METER);
        RELEASE_TICKS + last.isqrt() as u32 + 1
    }

    fn landing_tick(&self, map: &Map) -> u32 {
        let height = map.parts[usize::from(self.index)].min.z - i32::from(self.floor);
        self.start + Self::contact_after(height)
    }

    fn advance(
        &mut self,
        map: &Map,
        state: &State,
        tick: u32,
        contacts: &mut Vec<Impact>,
    ) -> Falling {
        let part = &map.parts[usize::from(self.index)];
        let mut motion = self.sample(map, tick);
        if motion.drop + motion.floor == part.min.z {
            self.floor = map.landing(state, part) as u16;
            motion = self.sample(map, tick);
            if motion.drop + motion.floor == part.min.z && motion.floor > 0 {
                transfer(map, state, motion, part, contacts);
            }
        }
        motion
    }

    fn sample(self, map: &Map, tick: u32) -> Falling {
        let part = &map.parts[usize::from(self.index)];
        let elapsed = tick.wrapping_sub(self.start).saturating_sub(RELEASE_TICKS);
        let floor = i32::from(self.floor);
        Falling {
            index: self.index,
            floor,
            drop: drop_distance(elapsed).min(part.min.z - floor),
        }
    }
}

pub(in crate::arena) struct Overhead<'a> {
    pub ticks: u32,
    pub point: Point,
    part: &'a Part,
    power: i32,
}

impl Overhead<'_> {
    pub fn exposure(&self, pos: Point) -> (i64, i64) {
        let (_, gap) = contact(self.part, pos);
        let damage = direct_damage(self.power, gap);
        (i64::from(damage), -i64::from(gap))
    }
}

impl State {
    pub(in crate::arena) fn overhead<'a>(
        &'a self,
        map: &'a Map,
        tick: u32,
        feet: Point,
        reaction: u32,
    ) -> impl Iterator<Item = Overhead<'a>> + 'a {
        self.falls.iter().filter_map(move |body| {
            let elapsed = tick.wrapping_sub(body.start);
            let head = feet.z + HEIGHT;
            if elapsed < reaction || head < i32::from(body.floor) {
                return None;
            }
            let part = &map.parts[usize::from(body.index)];
            let (mut point, gap) = contact(part, feet);
            if gap >= RADIUS {
                return None;
            }
            let after = Fall::contact_after(part.min.z - head);
            let ticks = after.checked_sub(elapsed)?;
            let power = strength(map, part, body.sample(map, tick.wrapping_add(ticks)).drop);
            if ticks == 0 || direct_damage(power, gap) == 0 {
                return None;
            }
            point.z = part.min.z - body.sample(map, tick).drop - 1;
            Some(Overhead {
                ticks,
                point,
                part,
                power,
            })
        })
    }

    pub fn preview_at(map: &Map, impacts: impl IntoIterator<Item = (u16, u16)>, tick: u32) -> Self {
        let mut state = Self::default();
        for (index, energy) in impacts {
            if usize::from(index) < map.parts.len() {
                state.harm_at(map, index, energy, 0);
            }
        }
        while let Some(at) = state
            .falls
            .iter()
            .map(|b| b.landing_tick(map))
            .min()
            .filter(|&at| at <= tick)
        {
            state.settle_unoccupied(map, at);
        }
        state
    }

    pub(in crate::arena) fn settle_unoccupied(&mut self, map: &Map, tick: u32) {
        if !self.falls.iter().any(|b| {
            let fall = b.sample(map, tick);
            fall.drop + fall.floor == map.parts[usize::from(b.index)].min.z
        }) {
            return;
        }
        let mut contacts = Vec::new();
        let mut bodies = std::mem::take(&mut self.falls);
        bodies.retain_mut(|body| {
            let part = &map.parts[usize::from(body.index)];
            let fall = body.advance(map, self, tick, &mut contacts);
            fall.drop + fall.floor < part.min.z
        });
        self.falls = bodies;
        for hit in contacts {
            self.harm_at(map, hit.part.unwrap(), hit.energy, tick);
        }
    }

    pub fn has_falls(&self) -> bool {
        !self.falls.is_empty()
    }

    pub(super) fn valid_falls(&self, map: &Map) -> bool {
        self.falls.len() <= MAX_FALLING
            && self
                .falls
                .windows(2)
                .all(|pair| pair[0].index < pair[1].index)
            && self.falls.iter().all(|body| {
                let index = usize::from(body.index);
                self.broken(index)
                    && map.parts.get(index).is_some_and(|p| {
                        i32::from(body.floor) < p.min.z && !p.supports().is_empty()
                    })
            })
    }

    pub fn falling<'a>(
        &'a self,
        map: &'a Map,
        tick: u32,
    ) -> impl ExactSizeIterator<Item = Falling> + 'a {
        self.falls.iter().map(move |body| body.sample(map, tick))
    }

    pub(in crate::arena) fn fall_at(&self, map: &Map, id: u16, tick: u32) -> Option<Falling> {
        let i = self
            .falls
            .binary_search_by_key(&id, |body| body.index)
            .ok()?;
        let body = self.falls[i];
        let fall = body.sample(map, tick);
        let distance = map.parts[usize::from(id)].min.z - fall.floor;
        if fall.drop == distance && body.sample(map, tick.saturating_sub(1)).drop == distance {
            return None;
        }
        Some(fall)
    }

    pub fn descending(&self, id: u16) -> bool {
        self.falls
            .binary_search_by_key(&id, |body| body.index)
            .is_ok()
    }

    pub fn shattered(&self, index: usize) -> bool {
        self.broken(index) && !self.descending(index as u16)
    }

    pub(in crate::arena) fn rebase_falls(&mut self, from: u32, to: u32) {
        for body in &mut self.falls {
            let age = from.wrapping_sub(body.start);
            body.start = to.wrapping_sub(age);
        }
    }

    pub(in crate::arena) fn harm_at(
        &mut self,
        map: &Map,
        index: u16,
        energy: u16,
        tick: u32,
    ) -> Option<Vec<u16>> {
        let loads = self.damage_and_collapse(map, index, energy)?;
        for &id in &loads {
            if self.falls.len() >= MAX_FALLING {
                break;
            }
            let part = &map.parts[usize::from(id)];
            if part.mass(map) < MIN_MASS_GRAMS {
                continue;
            }
            let floor = map.landing(self, part);
            if floor < part.min.z {
                let at = self.falls.partition_point(|other| other.index < id);
                self.falls.insert(
                    at,
                    Fall {
                        index: id,
                        start: tick,
                        floor: floor as u16,
                    },
                );
            }
        }
        Some(loads)
    }
}

#[derive(Default, Clone, Copy)]
struct Compression {
    damage: i32,
    impulse: Point,
}

fn strength(map: &Map, part: &Part, distance: i32) -> i32 {
    let mass = i64::from(part.mass(map));
    let joules = mass * i64::from(GRAVITY * distance) / i64::from(1000 * UNITS_PER_METER);
    let surface = map.surface(part.material);
    let stiffness = i64::from(surface.toughness);
    let transmission =
        (100 * stiffness / (stiffness + 50) + i64::from(surface.restitution) / 2).min(100);
    (joules * transmission / (100 * JOULES_PER_DAMAGE)).min(i64::from(u16::MAX)) as i32
}

fn transfer(map: &Map, state: &State, fall: Falling, part: &Part, contacts: &mut Vec<Impact>) {
    let span = part.max - part.min;
    let power = i64::from(strength(map, part, fall.drop));
    let footprint = i64::from(span.x) * i64::from(span.y);
    for id in map.parts_within(part.center(), (span.x.max(span.y) + 1) / 2) {
        let target = &map.parts[usize::from(id)];
        if target.max.z != fall.floor || state.broken(usize::from(id)) {
            continue;
        }
        let left = target.min.x.max(part.min.x);
        let front = target.min.y.max(part.min.y);
        let right = target.max.x.min(part.max.x);
        let back = target.max.y.min(part.max.y);
        if right <= left || back <= front {
            continue;
        }
        let area = i64::from(right - left) * i64::from(back - front);
        let energy = (power * area / footprint) as u16;
        if energy != 0 {
            contacts.push(Impact {
                pos: Point::new((left + right) / 2, (front + back) / 2, fall.floor),
                normal: Point::new(0, 0, 1),
                material: target.material,
                energy,
                part: Some(id),
                broken: false,
            });
        }
    }
}

fn contact(part: &Part, pos: Point) -> (Point, i32) {
    let mut point = part.closest(pos);
    point.z = pos.z;
    let gap = (point.x - pos.x).abs().max((point.y - pos.y).abs());
    (point, gap)
}

fn direct_damage(power: i32, gap: i32) -> i32 {
    power * (RADIUS - gap).max(0) / RADIUS
}

fn land(
    frame: &mut Frame,
    fall: Falling,
    previous_z: i32,
    part: &Part,
    loads: &mut [Compression],
) -> bool {
    let z = part.min.z - fall.drop;
    let on_ground = z == fall.floor;
    let mut collision = on_ground;
    let mut center = part.center();
    center.z = z;
    let power = strength(frame.map(), part, fall.drop);
    let speed = power.min(100) * SUBPIXEL / 16;
    let reach = RADIUS * 3;
    let terrain = frame.terrain();
    for (actor, load) in frame.players.iter().zip(loads) {
        let feet = actor.pos;
        let head = feet.z + HEIGHT;
        if !actor.alive()
            || !actor.visible
            || head < z
            || head <= fall.floor
            || (feet.z > z && head > previous_z)
            || feet.x <= part.min.x - reach
            || feet.x >= part.max.x + reach
            || feet.y <= part.min.y - reach
            || feet.y >= part.max.y + reach
        {
            continue;
        }
        let (point, gap) = contact(part, feet);
        let direct = gap < RADIUS;
        if !direct && (!on_ground || gap >= reach || feet.z > z) {
            continue;
        }

        let source = Point::new(point.x, point.y, z.max(feet.z) + 1);
        if !terrain.clear(source, combat::aim_at(actor)) {
            continue;
        }
        let radial = if direct {
            collision = true;
            load.damage += direct_damage(power, gap);
            Point::new(feet.x - center.x, feet.y - center.y, 0)
        } else {
            feet - point
        };
        let push = if direct {
            speed
        } else {
            speed * (reach - gap) / (3 * (reach - RADIUS))
        };
        let scale = i64::from(push);
        let length = radial.distance_squared(Point::default()).isqrt().max(1);
        let axis = |value| (i64::from(value) * scale / length) as i32;
        let vertical = if direct { -speed / 2 } else { push / 2 };
        load.impulse = load.impulse + Point::new(axis(radial.x), axis(radial.y), vertical);
    }
    if collision {
        frame.events.push(Event::Impact(Impact {
            pos: center,
            normal: Point::new(0, 0, 1),
            material: part.material,
            energy: power as u16,
            part: Some(fall.index),
            broken: true,
        }));
    }
    collision
}

pub(in crate::arena) fn settle(frame: &mut Frame, local: Option<u8>) {
    if !frame.destruction.has_falls() {
        return;
    }
    let map = &*frame.level();
    let mut loads = [Compression::default(); MAX_PLAYERS];
    let mut contacts = Vec::new();
    let mut bodies = std::mem::take(&mut frame.destruction.falls);
    bodies.retain_mut(|body| {
        let part = &map.parts[usize::from(body.index)];
        let fall = body.advance(map, &frame.destruction, frame.tick, &mut contacts);
        if fall.drop == 0 {
            return true;
        }
        let previous_z = part.min.z - body.sample(map, frame.tick.wrapping_sub(1)).drop;
        !land(frame, fall, previous_z, part, &mut loads)
    });

    frame.destruction.falls = bodies;
    if matches!(frame.phase, Phase::RoundOver | Phase::Finished) {
        return;
    }
    for hit in contacts {
        if local.is_none() {
            super::record_impact(frame, hit);
        } else if let Some(id) = hit.part.filter(|&id| frame.terrain().damageable(id)) {
            frame.destruction.harm_at(map, id, hit.energy, frame.tick);
        }
    }
    for (victim, load) in loads.into_iter().enumerate().take(frame.players.len()) {
        if local.is_some_and(|id| usize::from(id) != victim) {
            continue;
        }
        if load.damage > 0 || load.impulse != Point::default() {
            combat::crush(
                frame,
                victim,
                load.impulse,
                load.damage.min(i32::from(i16::MAX)) as i16,
            );
        }
    }
}
