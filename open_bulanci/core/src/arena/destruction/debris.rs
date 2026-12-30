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
        let lo = meters(part.min);
        let hi = meters(part.max);
        let mut cuts = [1usize; 3];
        let span = hi - lo;
        let mut step = span;
        for _ in 0..MAX_SHARDS_PER_BREAK {
            let axis = step.max_position();
            if step[axis] < 0.37 {
                break;
            }
            let count = cuts.iter().product::<usize>();
            if count + count / cuts[axis] > MAX_SHARDS_PER_BREAK {
                break;
            }
            cuts[axis] += 1;
            step[axis] = span[axis] / cuts[axis] as f32;
        }

        let pressure = f32::from(hit.energy).sqrt();
        let point = meters(hit.pos);
        let inward = -meters(hit.normal).normalize_or_zero();
        let center = (hi + lo) * 0.5;
        let half = step * 0.43;
        for z in 0..cuts[2] {
            for y in 0..cuts[1] {
                for x in 0..cuts[0] {
                    let pos = lo
                        + (Vector::new(x as f32, y as f32, z as f32) + Vector::splat(0.5)) * step;
                    let offset = pos - center;
                    let radial = offset.normalize_or_zero();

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
                    let (handle, _) = self
                        .physics
                        .insert(body, surface(map, part.material, shape));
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
