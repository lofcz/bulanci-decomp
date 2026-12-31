use super::{Map, Material, Point, Solid, HEIGHT, RADIUS, STEP};
use crate::arena::{destruction::State, interactions};
use std::ops::Deref;

#[derive(Clone, Copy, Debug)]
pub struct Terrain<'a> {
    pub(super) map: &'a Map,
    pub(super) state: Option<&'a State>,
    pub(in crate::arena) broken_lights: u64,
    clock: Option<&'a interactions::State>,
    pub(in crate::arena) tick: u32,
}

impl<'a> From<&'a Map> for Terrain<'a> {
    fn from(map: &'a Map) -> Self {
        Self::base(map)
    }
}

impl Deref for Terrain<'_> {
    type Target = Map;

    fn deref(&self) -> &Map {
        self.map
    }
}

impl<'a> Terrain<'a> {
    pub fn new(map: &'a Map, state: &'a State) -> Self {
        Self {
            map,
            state: Some(state),
            broken_lights: 0,
            clock: None,
            tick: 0,
        }
    }

    pub(super) fn base(map: &'a Map) -> Self {
        Self {
            map,
            state: None,
            broken_lights: 0,
            clock: None,
            tick: 0,
        }
    }

    pub(in crate::arena) fn timed(
        mut self,
        state: &'a interactions::State,
        tick: u32,
        broken_lights: u64,
    ) -> Self {
        self.clock = Some(state);
        self.tick = tick;
        self.broken_lights = broken_lights;
        self
    }

    pub(in crate::arena) fn projected<'b>(
        &'b self,
        state: Option<&'b State>,
        ahead: u32,
    ) -> Terrain<'b> {
        Terrain {
            map: self.map,
            state: state.or(self.state),
            broken_lights: self.broken_lights,
            clock: self.clock,
            tick: self.tick.saturating_add(ahead),
        }
    }

    pub(in crate::arena) fn damageable(&self, id: u16) -> bool {
        self.clock
            .is_none_or(|watch| interactions::can_damage_at(self.map, watch, id, self.tick))
    }

    pub(in crate::arena) fn damage_state(&self) -> Option<&'a State> {
        self.state
    }

    pub(super) fn intact(&self, id: u16) -> bool {
        self.state.is_some_and(|s| !s.broken(usize::from(id)))
    }

    pub(super) fn body(&self, id: u16) -> Option<(Solid, Option<u16>)> {
        let state = self.state?;
        let index = usize::from(id);
        let mut solid = self.parts[index].solid();
        if !state.broken(index) {
            return Some((solid, Some(id)));
        }
        let fall = state.fall_at(self.map, id, self.tick)?;
        solid.min.z -= fall.drop;
        solid.max.z -= fall.drop;
        Some((solid, None))
    }

    fn supports(&self, pos: Point) -> impl Iterator<Item = Solid> + '_ {
        let parts = self
            .bin(pos.x, pos.y)
            .parts
            .iter()
            .filter_map(|&id| self.body(id).map(|(solid, _)| solid));
        self.map.nearby(pos).copied().chain(parts)
    }

    pub(super) fn nearby(&self, pos: Point) -> impl Iterator<Item = Solid> + '_ {
        let parts = self
            .bin(pos.x, pos.y)
            .parts
            .iter()
            .filter(|&&id| self.intact(id))
            .map(|&id| self.parts[usize::from(id)].solid());
        self.map.nearby(pos).copied().chain(parts)
    }

    pub fn ground_material(&self, pos: Point) -> Option<Material> {
        if pos.z == 0 {
            return Some(self.map.ground);
        }
        self.supports(pos)
            .find(|s| s.overlaps(pos, RADIUS) && s.min.z <= pos.z && s.top(pos.x, pos.y) == pos.z)
            .map(|s| s.material)
    }

    pub fn floor(&self, pos: Point) -> i32 {
        self.ground_at(pos, 0)
    }

    pub fn support(&self, pos: Point) -> i32 {
        self.ground_at(pos, RADIUS)
    }

    fn ground_at(&self, pos: Point, radius: i32) -> i32 {
        let mut height = 0;
        for solid in self.supports(pos) {
            if solid.overlaps(pos, radius) && solid.min.z <= pos.z {
                let z = solid.top(pos.x, pos.y);
                if z <= pos.z {
                    height = height.max(z);
                }
            }
        }
        height
    }

    pub fn fits(&self, pos: Point) -> bool {
        pos.x >= RADIUS
            && pos.y >= RADIUS
            && pos.x + RADIUS <= self.width
            && pos.y + RADIUS <= self.height
            && pos.z >= 0
            && !self.nearby(pos).any(|solid| {
                solid.min.z < pos.z + HEIGHT
                    && solid.overlaps(pos, RADIUS)
                    && solid.top(pos.x, pos.y) > pos.z
            })
    }

    pub(in crate::arena) fn ceiling(&self, feet: Point) -> i32 {
        self.nearby(feet)
            .filter(|s| s.min.z >= feet.z + HEIGHT && s.overlaps(feet, RADIUS))
            .map(|s| s.min.z)
            .min()
            .unwrap_or(i32::MAX)
    }

    fn step(&self, from: Point, dx: i32, dy: i32, grounded: bool) -> Option<Point> {
        if !grounded {
            let pos = from + Point::new(dx, dy, 0);
            return self.fits(pos).then_some(pos);
        }
        let mut pos = Point::new(from.x + dx, from.y + dy, from.z + STEP);
        let below = self.support(pos);
        pos.z = if below >= from.z - STEP {
            below
        } else {
            from.z
        };
        self.fits(pos).then_some(pos)
    }

    pub fn walk(&self, from: Point, dx: i32, dy: i32) -> Point {
        self.slide(from, dx, dy, true)
    }

    pub(in crate::arena) fn slide(&self, from: Point, dx: i32, dy: i32, grounded: bool) -> Point {
        let steps = (dx.abs().max(dy.abs()) + STEP - 1) / STEP;
        let mut pos = from;
        let mut last = (0, 0);
        for i in 1..=steps {
            let next = (dx * i / steps, dy * i / steps);
            let (x, y) = (next.0 - last.0, next.1 - last.1);
            last = next;
            if let Some(full) = self.step(pos, x, y, grounded) {
                pos = full;
            } else {
                for (a, b) in [(x, 0), (0, y)] {
                    let length = a.abs() + b.abs();
                    for j in (1..=length).rev() {
                        if let Some(slide) =
                            self.step(pos, a.signum() * j, b.signum() * j, grounded)
                        {
                            pos = slide;
                            break;
                        }
                    }
                }
            }
        }
        pos
    }
}

impl Map {
    pub fn floor(&self, pos: Point) -> i32 {
        Terrain::base(self).floor(pos)
    }

    pub fn support(&self, pos: Point) -> i32 {
        Terrain::base(self).support(pos)
    }

    pub fn fits(&self, pos: Point) -> bool {
        Terrain::base(self).fits(pos)
    }

    pub fn walk(&self, from: Point, dx: i32, dy: i32) -> Point {
        Terrain::base(self).walk(from, dx, dy)
    }
}
