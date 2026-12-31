use super::{Frame, Map, Point, Projectile};
use crate::arena::{
    combat::{
        aim_at, armed, blast_damage, blast_radius, obscured, view_range, Combat, HEIGHT,
        MINE_ARM_TICKS, MINE_PROXIMITY,
    },
    Actor, Weapon,
};
use serde::{Deserialize, Serialize};

#[cfg(test)]
mod tests;

const CHAIN_BUDGET: usize = 32;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(in crate::arena) struct Minefield {
    pub(in crate::arena) start: u32,
    active: Vec<u64>,
    primed: Vec<u64>,
}

fn flag(index: usize) -> u64 {
    1 << (index % 64)
}

impl Minefield {
    fn new(map: &Map, start: u32) -> Self {
        let count = map.interactions.mines.len();
        let words = count.div_ceil(64);
        let mut active = vec![u64::MAX; words];
        if !count.is_multiple_of(64) {
            active[words - 1] = flag(count) - 1;
        }
        Self {
            start,
            active,
            primed: vec![0; words],
        }
    }

    pub(super) fn valid(&self, map: &Map, tick: u32) -> bool {
        let count = map.interactions.mines.len();
        let words = count.div_ceil(64);
        count > 0
            && self.start <= tick
            && self.active.len() == words
            && self.primed.len() == words
            && (count.is_multiple_of(64) || self.active[words - 1] < flag(count))
            && self
                .primed
                .iter()
                .zip(&self.active)
                .all(|(&fuse, &present)| fuse & !present == 0)
    }

    fn armed(&self, tick: u32) -> bool {
        tick.saturating_sub(self.start) >= MINE_ARM_TICKS
    }

    fn contains(&self, id: usize) -> bool {
        self.active
            .get(id / 64)
            .is_some_and(|bits| *bits & flag(id) != 0)
    }

    fn projectile(&self, map: &Map, id: usize) -> Projectile {
        Projectile::map_mine(id as u32, map.interactions.mines[id], self.start)
    }

    fn restrict(&mut self, frame: &Frame, viewer: Option<&Actor>) {
        self.primed.fill(0);
        let Some(viewer) = viewer else {
            self.active.fill(0);
            return;
        };
        let eye = aim_at(viewer);
        let reach = i64::from(view_range(viewer.weapon)).pow(2);
        let terrain = frame.terrain();
        let cluster = terrain.cluster(eye);
        for (block, active) in self.active.iter_mut().enumerate() {
            let mut candidates = *active;
            while candidates != 0 {
                let i = block * 64 + candidates.trailing_zeros() as usize;
                candidates &= candidates - 1;
                let target =
                    Projectile::map_mine(i as u32, terrain.interactions.mines[i], self.start).pos;
                let distance = eye.distance_squared(target);
                if distance > reach
                    || !terrain.visible_clusters(cluster, terrain.mine_clusters[i], distance)
                    || !terrain.clear(eye, target)
                    || !frame.smokes.is_empty() && obscured(frame, eye, target)
                {
                    *active &= !flag(i);
                }
            }
        }
    }

    fn prime(
        &mut self,
        map: &Map,
        terrain: crate::arena::destruction::Terrain<'_>,
        pos: Point,
        radius: i32,
        from: Point,
    ) {
        for i in map.mine_indices(pos, radius) {
            let bit = flag(i);
            let block = i / 64;
            if self.active[block] & !self.primed[block] & bit == 0 {
                continue;
            }
            let point = self.projectile(map, i).pos;
            if point.distance_squared(pos) < i64::from(radius).pow(2) && terrain.clear(from, point)
            {
                self.primed[block] |= bit;
            }
        }
    }
}

impl super::State {
    pub fn minefield_arm_tick(&self) -> Option<u32> {
        self.minefield.as_ref()?.start.checked_add(MINE_ARM_TICKS)
    }

    pub(in crate::arena) fn restrict_mines(&mut self, frame: &Frame, viewer: Option<&Actor>) {
        if !frame.map().interactions.mines.is_empty() {
            self.minefield
                .get_or_insert_with(|| Minefield::new(frame.map(), frame.tick))
                .restrict(frame, viewer);
        }
    }

    pub fn mines<'a>(&'a self, map: &'a Map) -> impl Iterator<Item = Projectile> + 'a {
        let field = self.minefield.as_ref();
        map.interactions
            .mines
            .iter()
            .enumerate()
            .filter(move |&(id, _)| field.is_none_or(|m| m.contains(id)))
            .map(move |(id, &pos)| {
                Projectile::map_mine(id as u32, pos, field.map_or(0, |m| m.start))
            })
    }
}

impl Frame {
    pub(in crate::arena) fn mined(&self, pos: Point, until: u32) -> bool {
        let terrain = self.terrain();
        let center = pos + Point::new(0, 0, HEIGHT / 2);
        let in_reach =
            |point: Point| point.distance_squared(pos) < i64::from(MINE_PROXIMITY).pow(2);
        let exposed = |point: Point| blast_damage(terrain, point, Weapon::Mine, center, center) > 0;
        if self.ordnance.iter().any(|shot| {
            shot.weapon == Weapon::Mine
                && (shot.expires <= until && exposed(shot.pos)
                    || armed(shot, until) && in_reach(shot.pos) && terrain.clear(shot.pos, center))
        }) {
            return true;
        }
        let Some(field) = self
            .interactions
            .minefield
            .as_ref()
            .filter(|f| f.armed(until))
        else {
            return false;
        };
        let radius = MINE_PROXIMITY.max(blast_radius(Weapon::Mine));
        self.map().mine_indices(pos, radius).any(|i| {
            if !field.contains(i) {
                return false;
            }
            let point = field.projectile(&terrain, i).pos;
            in_reach(point) && terrain.clear(center, point)
                || field.primed[i / 64] & flag(i) != 0 && exposed(point)
        })
    }

    pub fn mines(&self) -> impl Iterator<Item = Projectile> + '_ {
        self.interactions.mines(self.map())
    }

    pub fn mines_near(&self, pos: Point, radius: i32) -> impl Iterator<Item = Projectile> + '_ {
        let map = self.map();
        let field = self.interactions.minefield.as_ref();
        let limit = i64::from(radius.max(0)).pow(2);
        map.mine_indices(pos, radius)
            .filter(move |&id| field.is_none_or(|m| m.contains(id)))
            .map(move |id| {
                Projectile::map_mine(
                    id as u32,
                    map.interactions.mines[id],
                    field.map_or(0, |m| m.start),
                )
            })
            .filter(move |p| p.pos.distance_squared(pos) <= limit)
    }
}

pub(in crate::arena) fn blast(frame: &mut Frame, pos: Point, radius: i32) {
    let due = frame.tick.saturating_add(1);
    for i in 0..frame.ordnance.len() {
        let p = &frame.ordnance[i];
        if p.weapon == Weapon::Mine
            && p.expires > due
            && armed(p, frame.tick)
            && pos.distance_squared(p.pos) < i64::from(radius).pow(2)
            && frame.terrain().clear(pos, p.pos)
        {
            frame.ordnance[i].expires = due;
        }
    }
    let Some(mut field) = frame.interactions.minefield.take() else {
        return;
    };
    if field.armed(frame.tick) {
        field.prime(frame.map(), frame.terrain(), pos, radius, pos);
    }
    frame.interactions.minefield = Some(field);
}

pub(in crate::arena) fn freeze(frame: &mut Frame) {
    if let Some(field) = &mut frame.interactions.minefield {
        field.start = frame.tick;
    } else if !frame.map().interactions.mines.is_empty() {
        frame.interactions.minefield = Some(Minefield::new(frame.map(), frame.tick));
    }
}

pub(in crate::arena) fn tick(combat: &Combat, frame: &mut Frame, radius: i32) {
    let map = frame.map();
    if map.interactions.mines.is_empty() {
        return;
    }
    let Some(mut field) = frame.interactions.minefield.take() else {
        frame.interactions.minefield =
            Some(Minefield::new(frame.map(), frame.tick.saturating_sub(1)));
        return;
    };
    if !field.armed(frame.tick) {
        frame.interactions.minefield = Some(field);
        return;
    }
    let map = frame.map();
    let terrain = frame.terrain();
    for actor in &frame.players {
        if actor.alive() {
            field.prime(
                map,
                terrain,
                actor.pos,
                radius,
                crate::arena::combat::aim_at(actor),
            );
        }
    }
    for v in &frame.interactions.patrols {
        if v.alive() {
            field.prime(map, terrain, v.pos, radius, v.center());
        }
    }
    let mut blasts = Vec::new();
    for slot in (0..field.primed.len()).rev() {
        while field.primed[slot] != 0 && blasts.len() < CHAIN_BUDGET {
            let bit = 63 - field.primed[slot].leading_zeros() as usize;
            let index = slot * 64 + bit;
            field.active[slot] &= !flag(index);
            field.primed[slot] &= !flag(index);
            blasts.push(field.projectile(map, index));
        }
    }
    frame.interactions.minefield = Some(field);
    for blast in blasts {
        combat.explode(frame, &blast);
    }
}
