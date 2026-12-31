use super::terrain::Terrain;
use super::{Hit, Map, Point, Ramp, Solid, HEIGHT, NAV_INSET, RADIUS, SECTOR, STEP};

#[derive(Clone, Copy, Debug)]
struct Fraction {
    numerator: i64,
    denominator: i64,
}

impl Fraction {
    const ZERO: Self = Self::new(0, 1);
    const END: Self = Self::new(1, 1);
    const NEVER: Self = Self::new(1, 0);

    const fn new(numerator: i32, denominator: i32) -> Self {
        Self {
            numerator: numerator as i64,
            denominator: denominator as i64,
        }
    }

    fn before(self, other: Self) -> bool {
        self.numerator * other.denominator < other.numerator * self.denominator
    }

    fn along(self, ray: Ray) -> Point {
        let advance =
            |a: i32, b: i32| a + (i64::from(b - a) * self.numerator / self.denominator) as i32;
        Point::new(
            advance(ray.from.x, ray.to.x),
            advance(ray.from.y, ray.to.y),
            advance(ray.from.z, ray.to.z),
        )
    }
}

#[derive(Clone, Copy)]
struct Ray {
    from: Point,
    to: Point,
}

impl Ray {
    fn overlaps(self, min: Point, max: Point) -> bool {
        self.from.z.min(self.to.z) <= max.z
            && self.from.z.max(self.to.z) >= min.z
            && self.from.x.min(self.to.x) <= max.x
            && self.from.x.max(self.to.x) >= min.x
            && self.from.y.min(self.to.y) <= max.y
            && self.from.y.max(self.to.y) >= min.y
    }
}

struct Clip {
    enter: Fraction,
    leave: Fraction,
    normal: Point,
}

impl Clip {
    fn trim(&mut self, start: i32, end: i32, normal: Point) -> bool {
        if start >= 0 {
            if end > 0 || (start == 0 && end == 0) {
                return false;
            }
            let t = Fraction::new(start, start - end);
            if self.enter.before(t) || self.normal == Point::default() {
                self.enter = t;
                self.normal = normal;
            }
        } else if end > 0 {
            let t = Fraction::new(-start, end - start);
            if t.before(self.leave) {
                self.leave = t;
            }
        }
        !self.leave.before(self.enter)
    }
}

impl Solid {
    fn top_plane(&self) -> (Point, Point) {
        let rise = self.max.z - self.min.z;
        let slope = |run: i32, x, y| {
            let (mut a, mut b) = (run, rise);
            while b != 0 {
                (a, b) = (b, a % b);
            }
            Point::new(x * (rise / a), y * (rise / a), run / a)
        };
        let normal = match self.ramp {
            Ramp::Flat => Point::new(0, 0, 1),
            Ramp::East => slope(self.max.x - self.min.x, -1, 0),
            Ramp::West => slope(self.max.x - self.min.x, 1, 0),
            Ramp::South => slope(self.max.y - self.min.y, 0, -1),
            Ramp::North => slope(self.max.y - self.min.y, 0, 1),
        };
        let origin = match self.ramp {
            Ramp::East | Ramp::South => self.min,
            Ramp::West | Ramp::North => Point::new(self.max.x, self.max.y, self.min.z),
            Ramp::Flat => self.max,
        };
        (origin, normal)
    }

    fn intersect<const HULL: i32, const PLAYER: bool>(
        &self,
        ray: Ray,
        closest: Fraction,
    ) -> Option<Clip> {
        let a = ray.from;
        let b = ray.to;
        let lo = self.min - Point::new(HULL, HULL, if PLAYER { HEIGHT } else { HULL });
        let hi = self.max + Point::new(HULL, HULL, if PLAYER { 0 } else { HULL });
        let mut clip = Clip {
            enter: Fraction::ZERO,
            leave: closest,
            normal: Point::default(),
        };
        if !clip.trim(lo.x - a.x, lo.x - b.x, Point::new(-1, 0, 0))
            || !clip.trim(a.x - hi.x, b.x - hi.x, Point::new(1, 0, 0))
            || !clip.trim(lo.y - a.y, lo.y - b.y, Point::new(0, -1, 0))
            || !clip.trim(a.y - hi.y, b.y - hi.y, Point::new(0, 1, 0))
            || !clip.trim(lo.z - a.z, lo.z - b.z, Point::new(0, 0, -1))
        {
            return None;
        }
        if HULL > 0
            && self.ramp != Ramp::Flat
            && !clip.trim(a.z - hi.z, b.z - hi.z, Point::new(0, 0, 1))
        {
            return None;
        }
        let (origin, normal) = self.top_plane();
        let support = if PLAYER {
            1 - normal.z
        } else {
            HULL * (normal.x.abs() + normal.y.abs() + normal.z)
        };
        let distance = |pos: Point| {
            (pos.x - origin.x) * normal.x
                + (pos.y - origin.y) * normal.y
                + (pos.z - origin.z) * normal.z
                - support
        };
        if !clip.trim(distance(a), distance(b), normal) {
            return None;
        }
        if clip.normal == Point::default() {
            clip.normal = Point::new(0, 0, 1);
        }
        Some(clip)
    }
}

struct Crossing {
    index: i32,
    step: i32,
    next: Fraction,
}

impl Crossing {
    fn new(start: i32, end: i32, range: i32) -> Self {
        let index = start.clamp(0, range - 1) / SECTOR;
        let step = (end - start).signum();
        let next = match step {
            1 => Fraction::new((index + 1) * SECTOR - start, end - start),
            -1 => Fraction::new(start - index * SECTOR, start - end),
            _ => Fraction::NEVER,
        };
        Self { index, step, next }
    }

    fn advance(&mut self) {
        self.index += self.step;
        self.next.numerator += i64::from(SECTOR);
    }
}

#[derive(Copy, Clone, Debug)]
pub(in crate::arena) struct Contact {
    pub hit: Hit,
    pub solid: Option<Solid>,
    pub part: Option<u16>,
    pub descent: i32,
    at: Fraction,
}

struct Planes {
    time: i64,
    tick: i64,
    contacts: [Option<Contact>; 3],
}

impl Contact {
    fn preferred(self, other: Self, terrain: &Terrain<'_>) -> bool {
        let (Some(a), Some(b)) = (self.solid, other.solid) else {
            return self.solid.is_none() && other.solid.is_some();
        };
        if a == b && self.part == other.part {
            return false;
        }
        let resistance = |solid: Solid, part: Option<u16>| {
            let surface = terrain.surface(solid.material);
            (
                part.is_some_and(|id| !terrain.damageable(id)),
                std::cmp::Reverse(surface.penetration),
                surface.absorption,
                surface.toughness,
                part.is_none(),
                solid.material as u8,
                [
                    solid.min.x,
                    solid.min.y,
                    solid.min.z,
                    solid.max.x,
                    solid.max.y,
                    solid.max.z,
                ],
            )
        };
        resistance(a, self.part) > resistance(b, other.part)
    }

    fn consider(self, terrain: &Terrain<'_>, closest: &mut Self, planes: Option<&mut Planes>) {
        if closest.at.before(self.at) {
            return;
        }
        let earlier = self.at.before(closest.at);
        if earlier || self.preferred(*closest, terrain) {
            *closest = self;
        }
        if let Some(planes) = planes {
            if earlier {
                planes.contacts.fill(None);
            }
            let n = self.hit.normal;
            let axis = if n.z != 0 {
                2
            } else if n.y != 0 {
                1
            } else {
                0
            };
            let slot = &mut planes.contacts[axis];
            if slot.is_none_or(|other| self.preferred(other, terrain)) {
                *slot = Some(self);
            }
        }
    }

    fn place<const HULL: i32>(mut self, ray: Ray) -> Self {
        let normal = self.hit.normal;
        let mut pos = self.at.along(ray);
        if HULL > 0 && normal.z > 0 && (normal.x != 0 || normal.y != 0) {
            let solid = self.solid.unwrap();
            let (origin, _) = solid.top_plane();
            let offset = HULL * (normal.x.abs() + normal.y.abs() + normal.z)
                - (pos.x - origin.x) * normal.x
                - (pos.y - origin.y) * normal.y;
            pos.z = (origin.z - (-offset).div_euclid(normal.z)).min(solid.max.z + HULL);
        }
        self.hit.pos = pos;
        self
    }
    pub fn elapsed(&self, duration: i64) -> i64 {
        duration * self.at.numerator / self.at.denominator
    }

    pub fn exit(&self, from: Point, to: Point) -> Option<Point> {
        let ray = Ray { from, to };
        let clip = self.solid?.intersect::<0, false>(ray, Fraction::END)?;
        clip.leave
            .before(Fraction::END)
            .then(|| clip.leave.along(ray))
    }
}

impl Map {
    pub fn clear(&self, from: Point, to: Point) -> bool {
        Terrain::base(self).clear(from, to)
    }

    pub fn trace(&self, from: Point, to: Point) -> Option<Hit> {
        Terrain::base(self).trace(from, to)
    }

    #[cfg(test)]
    pub(in crate::arena) fn trace_box<const HULL: i32>(
        &self,
        from: Point,
        to: Point,
    ) -> Option<Hit> {
        Terrain::base(self).trace_box::<HULL>(from, to)
    }
}

impl Terrain<'_> {
    pub(in crate::arena) fn contact(&self, from: Point, to: Point) -> Option<Contact> {
        self.contact_box::<0>(from, to)
    }

    pub(in crate::arena) fn contact_box<const HULL: i32>(
        &self,
        from: Point,
        to: Point,
    ) -> Option<Contact> {
        const { assert!(HULL >= 0 && HULL <= NAV_INSET) }
        let ray = Ray { from, to };
        self.scan::<false, HULL, false>(ray, None)
            .map(|contact| contact.place::<HULL>(ray))
    }

    pub fn breach(&self, from: Point, to: Point) -> Option<usize> {
        self.contact(from, to)?.part.map(usize::from)
    }

    pub(in crate::arena) fn move_hull(
        &self,
        from: Point,
        dx: i32,
        dy: i32,
        grounded: bool,
    ) -> Point {
        let next = self.slide(from, dx, dy, grounded);
        if dx == 0 || dy == 0 || next.x != from.x + dx || next.y != from.y + dy {
            return next;
        }
        const { assert!(RADIUS + STEP / 2 <= NAV_INSET) }
        debug_assert!(dx.abs().max(dy.abs()) <= STEP);
        let midpoint = from + Point::new(dx / 2, dy / 2, 0);
        let limits = |start, delta: i32, low, high| {
            if delta > 0 {
                (low - RADIUS - start, high + RADIUS - start)
            } else {
                (start - high - RADIUS, start - low + RADIUS)
            }
        };
        let (x, y) = (dx.abs(), dy.abs());
        for solid in self.nearby(midpoint) {
            if solid.min.z >= from.z + HEIGHT || solid.max.z <= from.z {
                continue;
            }
            let (left, right) = limits(from.x, dx, solid.min.x, solid.max.x);
            let (near, far) = limits(from.y, dy, solid.min.y, solid.max.y);
            let (mx, my) = if left >= 0 && far <= y && left * y < far * x {
                (left * dx.signum(), dy)
            } else if near >= 0 && right <= x && near * x < right * y {
                (dx, near * dy.signum())
            } else {
                continue;
            };
            if solid.top(from.x + mx, from.y + my) > from.z + if grounded { STEP } else { 0 } {
                return self.slide(from, mx, my, grounded);
            }
        }
        next
    }

    pub(in crate::arena) fn clear_pose(&self, from: Point, to: Point) -> bool {
        self.fits(to)
            && self
                .scan::<true, RADIUS, true>(Ray { from, to }, None)
                .is_none()
    }

    pub fn clear(&self, from: Point, to: Point) -> bool {
        self.obstruction(Ray { from, to }).is_none()
    }

    pub(in crate::arena) fn sight(&self, from: Point) -> impl FnMut(Point) -> bool + '_ {
        let mut blocker: Option<Solid> = None;
        move |to| {
            let ray = Ray { from, to };
            if blocker.as_ref().is_some_and(|solid| {
                ray.overlaps(solid.min, solid.max)
                    && solid.intersect::<0, false>(ray, Fraction::NEVER).is_some()
            }) {
                return false;
            }
            if let Some(hit) = self.obstruction(ray) {
                blocker = hit.solid;
                return false;
            }
            true
        }
    }

    fn obstruction(&self, ray: Ray) -> Option<Contact> {
        if self.solids.is_empty() && self.parts.is_empty() {
            let inside =
                |p: Point| p.x > 0 && p.x < self.width && p.y > 0 && p.y < self.height && p.z > 0;
            if inside(ray.from) && inside(ray.to) {
                return None;
            }
        }
        self.scan::<true, 0, false>(ray, None)
    }

    pub fn trace(&self, from: Point, to: Point) -> Option<Hit> {
        self.trace_box::<0>(from, to)
    }

    pub(in crate::arena) fn trace_box<const HULL: i32>(
        &self,
        from: Point,
        to: Point,
    ) -> Option<Hit> {
        self.contact_box::<HULL>(from, to)
            .map(|collision| collision.hit)
    }

    pub(in crate::arena) fn projectile_contacts<const HULL: i32>(
        &self,
        from: Point,
        to: Point,
        time: i64,
        tick: i64,
    ) -> [Option<Contact>; 3] {
        const { assert!(HULL > 0 && HULL <= NAV_INSET) }
        let ray = Ray { from, to };
        let mut planes = Planes {
            time,
            tick,
            contacts: [None; 3],
        };
        self.scan::<false, HULL, false>(ray, Some(&mut planes));
        planes.contacts.map(|c| c.map(|c| c.place::<HULL>(ray)))
    }

    fn scan<const ANY: bool, const HULL: i32, const PLAYER: bool>(
        &self,
        ray: Ray,
        mut planes: Option<&mut Planes>,
    ) -> Option<Contact> {
        const { assert!(!ANY || HULL == 0 || PLAYER) }
        let a = ray.from;
        let b = ray.to;
        let mut nearest = Contact {
            hit: Hit {
                pos: a,
                normal: Point::default(),
            },
            solid: None,
            part: None,
            descent: 0,
            at: Fraction::NEVER,
        };
        if !PLAYER {
            for (start, end, axis) in [
                (a.x, b.x, Point::new(1, 0, 0)),
                (self.width - a.x, self.width - b.x, Point::new(-1, 0, 0)),
                (a.y, b.y, Point::new(0, 1, 0)),
                (self.height - a.y, self.height - b.y, Point::new(0, -1, 0)),
                (a.z, b.z, Point::new(0, 0, 1)),
            ] {
                let start = start - HULL;
                let end = end - HULL;
                let at = if start < 0 {
                    Fraction::ZERO
                } else if end <= 0 && end < start {
                    Fraction::new(start, start - end)
                } else {
                    continue;
                };
                Contact {
                    hit: Hit {
                        pos: a,
                        normal: axis,
                    },
                    solid: None,
                    part: None,
                    descent: 0,
                    at,
                }
                .consider(self, &mut nearest, planes.as_deref_mut());
                if start < 0 {
                    return Some(nearest);
                }
            }
        }
        let mut col = Crossing::new(a.x, b.x, self.width);
        let mut row = Crossing::new(a.y, b.y, self.height);
        let moving = self.state.filter(|s| s.has_falls());
        let projectiles = planes.is_some();
        loop {
            let index = col.index + row.index * (self.width / SECTOR);
            let sector = &self.sectors[index as usize];
            let static_solids = sector.solids.iter().filter_map(|&id| {
                let solid = &self.solids[usize::from(id)];
                (!ANY || PLAYER || ray.overlaps(solid.min, solid.max)).then_some((*solid, None, 0))
            });
            let parts = sector.parts.iter().filter_map(|&id| {
                if let Some(state) = moving {
                    let (solid, part) = self.body(id)?;
                    let descent = if projectiles && part.is_none() {
                        let drop = self.parts[usize::from(id)].min.z - solid.min.z;
                        let prev = self.tick.wrapping_sub(1);
                        state
                            .fall_at(self, id, prev)
                            .map_or(0, |p| (drop - p.drop).max(0))
                    } else {
                        0
                    };
                    return (!ANY || PLAYER || ray.overlaps(solid.min, solid.max))
                        .then_some((solid, part, descent));
                }
                let part = &self.parts[usize::from(id)];
                ((!ANY || PLAYER || ray.overlaps(part.min, part.max)) && self.intact(id))
                    .then(|| (part.solid(), Some(id), 0))
            });
            for (solid, part, descent) in static_solids.chain(parts) {
                let mut relative = ray;
                if descent > 0 {
                    let step = planes.as_deref().unwrap();
                    relative.from.z -=
                        ((i64::from(descent) * step.time + step.tick - 1) / step.tick) as i32;
                }
                let Some(clip) = solid.intersect::<HULL, PLAYER>(relative, nearest.at) else {
                    continue;
                };
                if PLAYER && (!clip.enter.before(Fraction::END) || !clip.enter.before(clip.leave)) {
                    continue;
                }
                let contact = Contact {
                    hit: Hit {
                        pos: a,
                        normal: clip.normal,
                    },
                    solid: Some(solid),
                    part,
                    descent,
                    at: clip.enter,
                };
                if ANY {
                    return Some(contact);
                }
                contact.consider(self, &mut nearest, planes.as_deref_mut());
            }
            let crossing = if row.next.before(col.next) {
                &mut row
            } else {
                &mut col
            };
            if !crossing.next.before(Fraction::END) || !crossing.next.before(nearest.at) {
                break;
            }
            crossing.advance();
        }
        (nearest.at.denominator != 0).then_some(nearest)
    }
}

#[test]
fn sight_agrees_with_first_contact_on_layered_and_fractured_maps() {
    use crate::arena::destruction::State;
    for id in 0..super::MAP_COUNT {
        let map = Map::get(id);
        let intact = State::default();
        let damage = State::preview(
            map,
            (0..map.parts.len())
                .step_by(2)
                .map(|i| (i as u16, u16::MAX)),
        );
        let compare = |a: Point, b: Point| {
            for terrain in [
                Terrain::base(map),
                Terrain::new(map, &intact),
                Terrain::new(map, &damage),
            ] {
                for (from, to) in [(a, b), (b, a)] {
                    assert_eq!(
                        terrain.clear(from, to),
                        terrain.trace(from, to).is_none(),
                        "{} {from:?} -> {to:?}",
                        map.name
                    );
                    let mut visible = terrain.sight(from);
                    for target in [
                        to,
                        to + Point::new(0, 0, HEIGHT / 2),
                        to - Point::new(RADIUS, 0, 0),
                        to + Point::new(0, RADIUS, 0),
                    ] {
                        assert_eq!(
                            visible(target),
                            terrain.clear(from, target),
                            "{} {from:?} -> {target:?}",
                            map.name
                        );
                    }
                }
            }
        };
        for solid in map
            .solids
            .iter()
            .copied()
            .chain(map.parts.iter().map(|p| p.solid()))
        {
            for z in [solid.min.z, solid.max.z, solid.max.z + 1] {
                let edge = Point::new(solid.min.x, solid.min.y, z);
                compare(edge - Point::new(SECTOR, 0, 0), edge);
                compare(edge, Point::new(solid.max.x, solid.max.y, z));
            }
            compare(
                solid.min - Point::new(1, 1, 1),
                solid.max + Point::new(1, 1, 1),
            );
        }
        let mut seed = u32::from(id) + 1;
        let mut sample = |size| {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            (seed >> 8) as i32 % size
        };
        let mut point = || Point::new(sample(map.width), sample(map.height), sample(192));
        for _ in 0..1024 {
            compare(point(), point());
        }
    }
}
