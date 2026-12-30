use super::{Impact, Map, Material, Point};
use crate::arena::{
    map::{Ramp, Solid},
    Event, Frame, HZ,
};
use rapier3d::prelude::*;
use std::{collections::VecDeque, sync::Arc};

const UNITS_PER_METER: f32 = 32.;
const MAX_SHARDS: usize = 96;
const MAX_SHARDS_PER_BREAK: usize = 16;
const LIFETIME: u32 = HZ * 4;
const MAX_CATCHUP: u32 = HZ / 2;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Fragment {
    pub pos: [f32; 3],
    pub rotation: [f32; 4],
    pub half: [f32; 3],
    pub material: Material,
    pub life: f32,
}

#[derive(Copy, Clone)]
struct Piece {
    lo: Vector,
    hi: Vector,
}

impl Piece {
    fn center(self) -> Vector {
        (self.hi + self.lo) * 0.5
    }

    fn volume(self) -> f32 {
        let span = self.hi - self.lo;
        span.x * span.y * span.z
    }

    fn fracture(self, point: Vector, mut seed: u32, limit: usize) -> Vec<Self> {
        const MIN_EDGE: f32 = 5. / UNITS_PER_METER;
        let mut pieces = Vec::with_capacity(limit);
        pieces.push(self);
        while pieces.len() < limit {
            let mut selected = None;
            let mut priority = 0.;
            for (index, &piece) in pieces.iter().enumerate() {
                let span = piece.hi - piece.lo;
                let axis = span.max_position();
                if span[axis] < 2. * MIN_EDGE {
                    continue;
                }
                let nearby = 1. + piece.center().distance_squared(point);
                let score = piece.volume() * span[axis] / nearby;
                if score > priority {
                    priority = score;
                    selected = Some((index, axis));
                }
            }
            let Some((index, axis)) = selected else { break };
            let mut piece = pieces[index];
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let bias = (seed >> 16) as f32 / f32::from(u16::MAX);
            let lo = piece.lo[axis];
            let hi = piece.hi[axis];
            let split = lo + (hi - lo) * (0.32 + bias * 0.36);
            let split = split.clamp(lo + MIN_EDGE, hi - MIN_EDGE);
            pieces[index].hi[axis] = split;
            piece.lo[axis] = split;
            pieces.push(piece);
        }
        pieces
    }
}

struct Shard {
    body: RigidBodyHandle,
    half: Vector,
    material: Material,
    born: u32,
}

struct World {
    level: Arc<Map>,
    physics: PhysicsWorld,
    split: Vec<bool>,
    shards: VecDeque<Shard>,
    fixtures: Vec<Option<ColliderHandle>>,
}

#[derive(Default)]
pub struct Debris {
    world: Option<Box<World>>,
    sample: Option<(u8, u16, u32)>,
}

fn meters(p: Point) -> Vector {
    Vector::new(p.x as f32, p.y as f32, p.z as f32) / UNITS_PER_METER
}

fn block(a: Vector, b: Vector) -> ColliderBuilder {
    let h = (b - a) * 0.5;
    ColliderBuilder::cuboid(h.x, h.y, h.z).translation((a + b) * 0.5)
}

fn brush(s: &Solid) -> ColliderBuilder {
    if s.ramp != Ramp::Flat {
        let mut points = Vec::with_capacity(6);
        for x in [s.min.x, s.max.x] {
            for y in [s.min.y, s.max.y] {
                points.push(meters(Point::new(x, y, s.min.z)));
                if s.top(x, y) > s.min.z {
                    points.push(meters(Point::new(x, y, s.max.z)));
                }
            }
        }
        if let Some(hull) = ColliderBuilder::convex_hull(&points) {
            return hull;
        }
    }
    block(meters(s.min), meters(s.max))
}

fn surface(map: &Map, material: Material, collider: ColliderBuilder) -> ColliderBuilder {
    let response = map.surface(material);
    collider
        .density(f32::from(response.density))
        .friction(f32::from(response.friction) * 0.01)
        .restitution(f32::from(response.restitution) * 0.01)
}

impl World {
    fn new(frame: &Frame) -> Self {
        let level = frame.level();
        let map = &*level;
        let mut physics = PhysicsWorld::default();
        physics.gravity = Vector::new(0., 0., -18.);
        physics.integration_parameters.dt = 1. / HZ as f32;
        let floor = block(
            Vector::new(0., 0., -1.),
            meters(Point::new(map.width, map.height, 0)),
        );
        physics.insert_collider(surface(map, map.ground, floor), None);
        for solid in &map.solids {
            physics.insert_collider(surface(map, solid.material, brush(solid)), None);
        }
        let fixtures = map
            .parts
            .iter()
            .enumerate()
            .map(|(index, part)| {
                if frame.destruction.broken(index) {
                    return None;
                }
                let collider = block(meters(part.min), meters(part.max));
                Some(physics.insert_collider(surface(map, part.material, collider), None))
            })
            .collect();
        Self {
            split: vec![false; map.parts.len()],
            level,
            physics,
            fixtures,
            shards: VecDeque::with_capacity(MAX_SHARDS),
        }
    }

    fn remove_oldest(&mut self) {
        if let Some(shard) = self.shards.pop_front() {
            self.physics.remove_body(shard.body);
        }
    }

    fn sync(&mut self, frame: &Frame) {
        for (index, slot) in self.fixtures.iter_mut().enumerate() {
            match (*slot, frame.destruction.broken(index)) {
                (Some(handle), true) => {
                    self.physics.remove_collider(handle);
                    *slot = None;
                }
                (None, false) => {
                    let part = &self.level.parts[index];
                    let shape = block(meters(part.min), meters(part.max));
                    let collider = surface(&self.level, part.material, shape);
                    *slot = Some(self.physics.insert_collider(collider, None));
                    self.split[index] = false;
                }
                _ => {}
            }
        }
        while self
            .shards
            .front()
            .is_some_and(|s| frame.tick.saturating_sub(s.born) >= LIFETIME)
        {
            self.remove_oldest();
        }
    }

    fn shatter(&mut self, frame: &Frame, hit: Impact, id: usize) {
        let map = frame.map();
        let Some(part) = map.parts.get(id) else {
            return;
        };
        if std::mem::replace(&mut self.split[id], true) {
            return;
        }
        if let Some(handle) = self.fixtures[id].take() {
            self.physics.remove_collider(handle);
        }
        let bounds = Piece {
            lo: meters(part.min),
            hi: meters(part.max),
        };
        let pressure = f32::from(hit.energy).sqrt();
        let point = meters(hit.pos);
        let inward = -meters(hit.normal).normalize_or_zero();
        let mass_per_volume = f32::from(map.surface(part.material).density);
        let seed = (id as u32)
            ^ (hit.pos.x as u32).rotate_left(7)
            ^ (hit.pos.y as u32).rotate_left(19)
            ^ (hit.pos.z as u32).rotate_left(27);
        let capacity = usize::from(part.hit_points(map));
        let impact = usize::from(hit.energy).min(capacity);
        let count = 4 + (MAX_SHARDS_PER_BREAK - 4) * impact / capacity;
        for piece in bounds.fracture(point, seed, count) {
            let pos = piece.center();
            let half = (piece.hi - piece.lo) * 0.46;
            let radial = (pos - bounds.center()).normalize_or_zero();
            let energy = pressure / (1. + point.distance_squared(pos));
            let impulse = (inward + radial * 1.35 + Vector::Z * 0.68) * energy;
            if self.shards.len() >= MAX_SHARDS {
                self.remove_oldest();
            }
            let body = RigidBodyBuilder::dynamic()
                .translation(pos)
                .angular_damping(0.9)
                .linear_damping(0.24)
                .ccd_enabled(true);
            let shape = ColliderBuilder::cuboid(half.x, half.y, half.z);
            let (handle, _) = self.physics.insert(
                body,
                surface(map, part.material, shape).mass(mass_per_volume * piece.volume()),
            );
            let body = &mut self.physics.bodies[handle];
            let contact = pos + (point - pos).clamp(-half, half);
            let force = impulse * (body.mass().sqrt() * 0.9);
            let capped = force.clamp_length_max(13. * body.mass());
            body.apply_impulse_at_point(capped, contact, true);
            self.shards.push_back(Shard {
                body: handle,
                half,
                material: part.material,
                born: frame.tick,
            });
        }
    }
}

impl Debris {
    pub fn observe(&mut self, frame: &Frame) {
        if self
            .world
            .as_ref()
            .is_some_and(|world| !std::ptr::eq(&*world.level, frame.map()))
        {
            self.world = None;
            self.sample = None;
        }
        let now = (frame.map, frame.round, frame.tick);
        if self.sample == Some(now) {
            return;
        }
        let elapsed = match self.sample.replace(now) {
            Some((map, round, tick))
                if map == frame.map
                    && round == frame.round
                    && tick < frame.tick
                    && frame.tick - tick <= MAX_CATCHUP =>
            {
                frame.tick - tick
            }
            _ => {
                self.world = None;
                0
            }
        };
        if let Some(world) = self.world.as_mut() {
            world.sync(frame);
            if world.shards.is_empty() {
                self.world = None;
            } else {
                for _ in 0..elapsed {
                    world.physics.step();
                }
            }
        }

        for event in &frame.events {
            if let Event::Impact(hit) = *event {
                if let Some(id) = hit.part.filter(|_| hit.broken) {
                    self.world
                        .get_or_insert_with(|| Box::new(World::new(frame)))
                        .shatter(frame, hit, usize::from(id));
                }
            }
        }
    }

    pub fn fragments(&self) -> impl Iterator<Item = Fragment> + '_ {
        let tick = self.sample.map_or(0, |(_, _, tick)| tick);
        self.world.iter().flat_map(move |world| {
            world.shards.iter().map(move |shard| {
                let body = &world.physics.bodies[shard.body];
                Fragment {
                    pos: (body.translation() * UNITS_PER_METER).to_array(),
                    rotation: body.rotation().to_array(),
                    half: (shard.half * UNITS_PER_METER).to_array(),
                    material: shard.material,
                    life: 1. - (tick - shard.born) as f32 / LIFETIME as f32,
                }
            })
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::destruction::{record_impact, tests::panel_range};

    fn split(material: &str) -> (f32, f32) {
        let mut frame = panel_range(serde_json::json!([{
            "min":[96,96,0],"max":[128,128,32],"material":material,"health":40,"tag":"cube"
        }]));
        let impact = Impact {
            pos: Point::new(106, 128, 16),
            normal: Point::new(0, 1, 0),
            material: frame.map().parts[0].material,
            energy: 40,
            part: Some(0),
            broken: false,
        };
        record_impact(&mut frame, impact);
        let mut debris = Debris::default();
        debris.observe(&frame);
        let world = debris.world.as_ref().unwrap();
        let mut total = 0.;
        let mut fastest = 0f32;
        for shard in &world.shards {
            let body = &world.physics.bodies[shard.body];
            total += body.mass();
            fastest = fastest.max(body.linvel().length());
        }
        let density = f32::from(frame.map().surface(impact.material).density);
        assert!(
            (total / density - 1.).abs() < 0.001,
            "body mass {total} != {density}"
        );
        let first = world.shards.front().unwrap().half;
        assert!(world.shards.iter().any(|shard| shard.half != first));
        (total, fastest)
    }

    #[test]
    fn fragments_conserve_parent_mass_and_lighter_materials_accelerate_more() {
        let timber = split("Timber");
        let steel = split("Steel");
        assert!(timber.0 < steel.0);
        assert!(timber.1 > steel.1);
    }
}
