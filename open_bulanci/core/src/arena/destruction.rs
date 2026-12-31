mod debris;
mod falling;
mod impact;

pub(super) use falling::settle;
pub use falling::{Falling, COLLAPSE};
#[cfg(test)]
mod tests;

pub use impact::{ballistic, preview_shot, ShotTrace, TraceImpact};
pub(super) use impact::{blast, strike, MAX_PENETRATIONS};

pub use super::map::materials::Terrain;
pub use debris::{Debris, Fragment};

use super::{
    map::{Map, Material},
    Frame, Point,
};
use serde::{Deserialize, Serialize};

const GRAVITY: i32 = 18;
pub(super) const UNITS_PER_METER: i32 = 32;

pub(super) fn drop_distance(ticks: u32) -> i32 {
    let t = i64::from(ticks.min(10 * super::HZ));
    (i64::from(GRAVITY * UNITS_PER_METER) * t * t / (2 * i64::from(super::HZ).pow(2))) as i32
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Impact {
    pub pos: Point,
    pub normal: Point,
    pub material: Material,
    pub energy: u16,
    pub part: Option<u16>,
    pub broken: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
struct Damage {
    index: u16,
    amount: u16,
    broken: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct State {
    parts: Vec<Damage>,
    #[serde(default)]
    falls: Vec<falling::Fall>,
}

impl State {
    pub fn preview(map: &Map, impacts: impl IntoIterator<Item = (u16, u16)>) -> Self {
        let mut state = Self::default();
        for (index, energy) in impacts {
            if usize::from(index) < map.parts.len() {
                state.harm(map, index, energy);
            }
        }
        state
    }

    fn locate(&self, index: usize) -> Result<usize, usize> {
        self.parts
            .binary_search_by_key(&index, |part| usize::from(part.index))
    }

    pub fn broken(&self, index: usize) -> bool {
        self.locate(index).is_ok_and(|at| self.parts[at].broken)
    }

    pub fn damage(&self, index: usize) -> u16 {
        self.locate(index).map_or(0, |at| self.parts[at].amount)
    }

    pub fn remaining(&self, map: &Map, index: usize) -> u16 {
        map.parts[index]
            .hit_points(map)
            .saturating_sub(self.damage(index))
    }

    pub fn visible(&self, mut retain: impl FnMut(usize) -> bool) -> Self {
        let mut visible = Self {
            parts: self
                .parts
                .iter()
                .copied()
                .filter(|p| retain(usize::from(p.index)))
                .collect(),
            falls: Vec::new(),
        };
        visible.falls = self
            .falls
            .iter()
            .copied()
            .filter(|f| visible.broken(usize::from(f.index)))
            .collect();
        visible
    }

    pub fn fractures(&self) -> Self {
        Self {
            parts: self
                .parts
                .iter()
                .copied()
                .filter(|part| part.broken)
                .collect(),
            falls: Vec::new(),
        }
    }

    pub fn valid(&self, map: &Map) -> bool {
        self.valid_falls(map)
            && self.parts.windows(2).all(|w| w[0].index < w[1].index)
            && self.parts.iter().all(|d| {
                map.parts.get(usize::from(d.index)).is_some_and(|p| {
                    let hp = p.hit_points(map);
                    d.amount != 0 && d.amount <= hp && d.broken == (d.amount == hp)
                })
            })
    }

    pub(super) fn harm(&mut self, map: &Map, index: u16, energy: u16) -> bool {
        self.damage_and_collapse(map, index, energy).is_some()
    }

    fn damage_and_collapse(&mut self, map: &Map, index: u16, energy: u16) -> Option<Vec<u16>> {
        if !self.apply_damage(map, index, energy) {
            return None;
        }
        let mut fallen = Vec::new();
        let mut base = index;
        let mut next = 0;
        loop {
            for &id in map.parts[usize::from(base)].loads() {
                let part = &map.parts[usize::from(id)];
                if part
                    .supports()
                    .iter()
                    .all(|&support| self.broken(usize::from(support)))
                    && self.apply_damage(map, id, part.hit_points(map))
                {
                    fallen.push(id);
                }
            }
            let Some(&id) = fallen.get(next) else {
                break;
            };
            base = id;
            next += 1;
        }
        Some(fallen)
    }

    fn apply_damage(&mut self, map: &Map, index: u16, energy: u16) -> bool {
        if energy == 0 {
            return false;
        }
        let i = usize::from(index);
        let at = self.locate(i).unwrap_or_else(|at| {
            self.parts.insert(
                at,
                Damage {
                    index,
                    amount: 0,
                    broken: false,
                },
            );
            at
        });
        let part = &mut self.parts[at];
        if part.broken {
            return false;
        }
        let hp = map.parts[i].hit_points(map);
        part.amount = part.amount.saturating_add(energy).min(hp);
        part.broken = part.amount == hp;
        part.broken
    }
}

impl Frame {
    pub fn terrain(&self) -> Terrain<'_> {
        Terrain::new(self.map(), &self.destruction).timed(
            &self.interactions,
            self.tick,
            self.broken_lights,
        )
    }
}

pub(super) fn record_impact(frame: &mut Frame, mut hit: Impact) {
    let Some(id) = hit.part else {
        frame.events.push(super::Event::Impact(hit));
        return;
    };
    if frame.destruction.broken(usize::from(id)) {
        return;
    }
    let map = &*frame.level();
    let fallen = if super::interactions::can_damage(frame, id) {
        frame.destruction.harm_at(map, id, hit.energy, frame.tick)
    } else {
        None
    };
    hit.broken = fallen.is_some();
    frame.events.push(super::Event::Impact(hit));
    let Some(fallen) = fallen else {
        return;
    };
    super::interactions::on_break(frame, id);
    for id in fallen {
        super::interactions::on_break(frame, id);
        if frame.destruction.descending(id) {
            continue;
        }
        let part = &map.parts[usize::from(id)];
        frame.events.push(super::Event::Impact(Impact {
            pos: part.center(),
            normal: Point::new(0, 0, 1),
            part: Some(id),
            material: part.material,
            energy: 0,
            broken: true,
        }));
    }
}

pub(super) fn dash(
    frame: &Frame,
    actor: &mut super::Actor,
    incoming: Point,
    speed: i32,
) -> Vec<Impact> {
    let stalled_x = incoming.x != 0 && actor.velocity.x == 0;
    let stalled_y = incoming.y != 0 && actor.velocity.y == 0;
    let mut hits = Vec::new();
    if frame.tick >= actor.dash_until || !(stalled_x || stalled_y) {
        return hits;
    }
    let map = &*frame.level();
    let eye = super::combat::aim_at(actor);
    let physics = &super::content::tuning().movement;
    let extent = super::combat::RADIUS;
    for id in map.parts_near(eye) {
        let part = &map.parts[usize::from(id)];
        if frame.destruction.broken(id.into())
            || !super::interactions::can_damage(frame, id)
            || part.max.z <= actor.pos.z
            || part.min.z >= actor.pos.z + super::combat::HEIGHT
        {
            continue;
        }
        let pos = part.closest(eye);
        let gap = pos - eye;
        let x = stalled_x && gap.x == incoming.x.signum() * extent && gap.y.abs() < extent;
        let y = stalled_y && gap.y == incoming.y.signum() * extent && gap.x.abs() < extent;
        if !x && !y {
            continue;
        }
        let normal = Point::new(
            if x { -incoming.x.signum() } else { 0 },
            if y { -incoming.y.signum() } else { 0 },
            0,
        );
        let perpendicular = if x { incoming.x } else { incoming.y };
        let energy = i64::from(physics.dash_impact_damage) * i64::from(perpendicular).pow(2)
            / i64::from(speed).pow(2);
        hits.push(Impact {
            pos,
            normal,
            material: part.material,
            energy: energy.min(i64::from(u16::MAX)) as u16,
            part: Some(id),
            broken: false,
        });
    }

    for axis in [false, true] {
        let along = |hit: &Impact| (hit.normal.x != 0) == axis;
        let count = hits.iter().filter(|hit| along(hit)).count() as u16;
        if count == 0 {
            continue;
        }
        let mut absorbed = 0;
        let mut total = 0;
        let mut mass = 0;
        let mut blocked = false;
        for hit in hits.iter_mut().filter(|hit| along(hit)) {
            let index = usize::from(hit.part.unwrap());
            hit.energy /= count;
            let remaining = frame.destruction.remaining(map, index);
            blocked |= hit.energy < remaining;
            mass += i64::from(map.parts[index].mass(map));
            total += hit.energy;
            absorbed += hit.energy.min(remaining);
        }
        if !blocked && absorbed < total {
            let runner = i64::from(physics.dash_mass_grams);
            let carry = |speed: i32| {
                let speed = i64::from(speed);
                let residual = speed.pow(2) * i64::from(total - absorbed) / i64::from(total);
                (speed.signum() * residual.isqrt() * runner / (runner + mass)) as i32
            };
            if axis {
                actor.velocity.x = carry(incoming.x);
            } else {
                actor.velocity.y = carry(incoming.y);
            }
        }
    }
    hits.retain(|hit| hit.energy > 0);
    hits
}
