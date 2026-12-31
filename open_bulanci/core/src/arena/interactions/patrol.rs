use super::super::{combat, Frame, Point, Weapon, HZ, MAX_PLAYERS};
use super::vampire::{BURST, FALL, MAX_COUNT, WALK};
use super::{Map, Opponent};
use serde::{Deserialize, Serialize};

#[cfg(test)]
mod tests;

const FIRST: u8 = 32;
const FIRST_GUARD: u8 = FIRST + MAX_COUNT;
const AIM_TIME: u32 = HZ / 2;
const RESPAWN_CHECK: u32 = HZ * 7;
const WALK_MS: u32 = 378 * 100 / 40;
const POSE_MS: u32 = 71;
const FALL_MS: u32 = (FALL - 1) * POSE_MS;
const WORLD: u8 = MAX_PLAYERS as u8;
const EYE: Point = Point::new(0, 0, combat::HEIGHT / 2);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Action {
    Patrol,
    Aim,
    Burst,
    Fall,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Patrol {
    pub id: u8,
    pub pos: Point,
    pub facing: u8,
    pub action: Action,
    pub start: u32,
    pub spawned: u32,
    pub hits: u16,
    pub color: u8,
    pub weapon: Weapon,
    pub shot_at: u32,
    pub hurt_at: u32,
    pub hurt_from: u8,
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

impl Patrol {
    pub fn preview(pos: Point, facing: u8) -> Self {
        Self {
            id: FIRST,
            pos,
            facing: facing & 3,
            action: Action::Patrol,
            start: 0,
            spawned: 0,
            hits: 1,
            color: 0,
            weapon: Weapon::MachineGun,
            shot_at: 0,
            hurt_at: 0,
            hurt_from: crate::DOWN,
            turn: 0,
            scan: 0,
        }
    }

    pub fn is_vampire(&self) -> bool {
        self.id < FIRST_GUARD
    }

    pub fn facing_vector(&self) -> Point {
        vector(self.facing, 1)
    }

    pub fn impact(&self) -> Point {
        vector(self.hurt_from, 1)
    }

    pub fn opponent<'a>(&self, map: &'a Map) -> Option<&'a Opponent> {
        let n = self.id.checked_sub(FIRST_GUARD)?;
        map.interactions.opponents.get(usize::from(n))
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
        if !self.alive() {
            return;
        }
        self.hurt_at = tick;
        self.hurt_from = direction(incoming);
        self.hits = self.hits.saturating_sub(1);
        if self.hits == 0 {
            self.action = Action::Fall;
            self.start = tick;
            self.facing = self.hurt_from;
        }
    }

    fn target(&self, frame: &Frame) -> Option<u8> {
        let from = self.center();
        let range = i64::from(combat::view_range(self.weapon)).pow(2);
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

    fn fire(&mut self, frame: &mut Frame, slot: &mut u32) {
        self.shot_at = frame.tick;
        super::launch(
            frame,
            slot,
            WORLD,
            self.center(),
            self.facing_vector(),
            self.weapon,
        );
    }

    fn fire_marker(&mut self, frame: &mut Frame, slot: &mut u32, ticks: u32) {
        let weapon = match self.weapon {
            Weapon::MachineGun => crate::Weapon::MachineGun,
            Weapon::Rocket => crate::Weapon::RocketLauncher,
            Weapon::Pistol => crate::Weapon::Pistol,
            Weapon::Shotgun => crate::Weapon::Shotgun,
            _ => return,
        };
        let pose = |t| u64::from(elapsed(t)) / weapon.frame_ms();
        let now = pose(ticks);
        if now >= u64::from(weapon.last_frame()) {
            self.wander(frame);
        } else if now != pose(ticks.saturating_sub(1))
            && matches!(
                (self.weapon, now),
                (Weapon::MachineGun, 1 | 3 | 5 | 7) | (Weapon::Rocket, 2)
            )
        {
            self.fire(frame, slot);
        }
    }

    fn advance(&mut self, frame: &mut Frame, map: &Map, others: &[Self], slot: &mut u32) {
        let tick = frame.tick;
        let age = tick.saturating_sub(self.start);
        let profile = self.opponent(map);
        match self.action {
            Action::Fall => {}
            Action::Aim => {
                let delay = profile.map_or(AIM_TIME, |o| {
                    let delay_ms = 20_000 / u32::from(o.speed_percent);
                    (delay_ms * HZ).div_ceil(1000)
                });
                if age >= delay {
                    self.action = Action::Burst;
                    self.start = tick;
                    if matches!(self.weapon, Weapon::Pistol | Weapon::Shotgun) {
                        self.fire(frame, slot);
                    }
                }
            }
            Action::Burst => self.fire_marker(frame, slot, age),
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
                let speed = if let Some(o) = profile {
                    (combat::run_speed() as u32 * HZ * u32::from(o.speed_percent))
                        / (combat::SUBPIXEL as u32 * 100)
                } else if let Some(nest) = &map.interactions.vampires {
                    nest.speed
                } else {
                    return;
                };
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

fn spawn(frame: &Frame, map: &Map, others: &[Patrol], id: u8) -> Option<Patrol> {
    let pick = roll(frame.seed, frame.tick, id);
    let mut actor = Patrol {
        id,
        start: frame.tick,
        spawned: if frame.tick <= 1 || others.is_empty() && id < FIRST_GUARD {
            0
        } else {
            frame.tick
        },
        turn: frame.tick.saturating_add(HZ * (1 + pick % 10)),
        scan: frame.tick.saturating_add(HZ * 2),
        ..Patrol::preview(Point::default(), (pick >> 30) as u8)
    };
    let spawns = if let Some(profile) = actor.opponent(map) {
        let identity = roll(frame.seed, 0, id);
        actor.color = profile.color.unwrap_or(identity as u8 % Opponent::COLORS);
        actor.weapon = profile.weapon.unwrap_or(
            Opponent::WEAPONS
                [identity as usize / usize::from(Opponent::COLORS) % Opponent::WEAPONS.len()],
        );
        actor.hits = profile.hits;
        &map.drops
    } else {
        &map.interactions.vampires.as_ref()?.spawns
    };
    let terrain = frame.terrain();
    let offset = pick as usize % spawns.len();
    let empty = |pos: &Point| {
        let safe = i64::from(combat::RADIUS * 7).pow(2);
        terrain.fits(*pos)
            && terrain.support(*pos) == pos.z
            && !frame
                .players
                .iter()
                .any(|a| a.alive() && a.pos.distance_squared(*pos) < safe)
            && !others.iter().any(|a| a.alive() && close(a.pos, *pos))
    };
    let available = spawns[offset..]
        .iter()
        .chain(&spawns[..offset])
        .copied()
        .find(empty);
    actor.pos = if !actor.is_vampire() && available.is_none() {
        map.walkable_surfaces()
            .flat_map(|(a, b)| [a, b])
            .find(empty)?
    } else {
        available?
    };
    Some(actor)
}

pub(super) fn tick(frame: &mut Frame, map: &Map, slot: &mut u32) {
    let mut group = std::mem::take(&mut frame.interactions.patrols);
    let mut count = group.partition_point(Patrol::is_vampire);
    let mut add = count == 0;
    let mut wake = frame.tick.is_multiple_of(RESPAWN_CHECK);
    for i in 0..group.len() {
        let mut actor = group[i];
        if actor.alive() {
            actor.advance(frame, map, &group, slot);
            group[i] = actor;
        } else if (actor.is_vampire() && wake)
            || elapsed(frame.tick.saturating_sub(actor.start)) >= FALL_MS
        {
            if let Some(next) = spawn(frame, map, &group, actor.id) {
                group[i] = next;
                if actor.is_vampire() {
                    wake = false;
                    add |= roll(frame.seed, actor.start, actor.id).is_multiple_of(3);
                }
            }
        }
    }
    let limit = map
        .interactions
        .vampires
        .as_ref()
        .map_or(0, |nest| nest.limit);
    if add && count < usize::from(limit) {
        if let Some(actor) = spawn(frame, map, &group, FIRST + count as u8) {
            group.insert(count, actor);
            count += 1;
        }
    }
    if group.len() - count < map.interactions.opponents.len() {
        for n in 0..map.interactions.opponents.len() {
            let id = FIRST_GUARD + n as u8;
            if let Err(at) = group.binary_search_by_key(&id, |p| p.id) {
                if let Some(actor) = spawn(frame, map, &group, id) {
                    group.insert(at, actor);
                }
            }
        }
    }
    frame.interactions.patrols = group;
}

fn valid_profile(actor: &Patrol, map: &Map) -> bool {
    if actor.is_vampire() {
        map.interactions
            .vampires
            .as_ref()
            .is_some_and(|nest| (FIRST..FIRST + nest.limit).contains(&actor.id))
            && actor.weapon == Weapon::MachineGun
            && actor.hits <= 1
    } else {
        actor.opponent(map).is_some_and(|o| {
            actor.hits <= o.hits
                && o.weapon.is_none_or(|w| w == actor.weapon)
                && o.color.is_none_or(|c| c == actor.color)
                && actor.color < Opponent::COLORS
                && Opponent::WEAPONS.contains(&actor.weapon)
        })
    }
}

pub(super) fn valid(group: &[Patrol], map: &Map, tick: u32) -> bool {
    group.len() <= usize::from(MAX_COUNT) + map.interactions.opponents.len()
        && group.windows(2).all(|p| p[0].id < p[1].id)
        && group.iter().all(|actor| {
            valid_profile(actor, map)
                && actor.alive() == (actor.hits > 0)
                && actor.shot_at <= tick
                && actor.hurt_at <= tick
                && actor.hurt_from <= crate::DOWN
                && actor.start <= tick
                && actor.spawned <= actor.start
                && actor.facing <= crate::DOWN
                && (0..map.width).contains(&actor.pos.x)
                && (0..map.height).contains(&actor.pos.y)
                && (0..=4096).contains(&actor.pos.z)
        })
}
