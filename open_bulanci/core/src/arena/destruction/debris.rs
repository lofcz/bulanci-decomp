use super::{Impact, Map, Material, Point};
use crate::arena::{
    combat::{aim_at, HEIGHT, RADIUS},
    map::{Ramp, Solid},
    Event, Frame, HZ,
};
use rapier3d::prelude::*;
use std::{
    collections::{BTreeMap, VecDeque},
    sync::Arc,
};

const UNITS_PER_METER: f32 = super::UNITS_PER_METER as f32;
const MAX_SHARDS: usize = 96;
const MAX_SHARDS_PER_BREAK: usize = 16;
const LIFETIME: u32 = HZ * 4;
const MAX_CATCHUP: u32 = HZ / 2;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Fragment {
    pub id: u32,
    pub pos: [f32; 3],
    pub rotation: [f32; 4],
    pub half: [f32; 3],
    pub material: Material,
    pub life: f32,
}

impl Fragment {
    pub fn part(&self) -> usize {
        self.id as usize / MAX_SHARDS_PER_BREAK
    }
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

    fn half_extents(self, material: Material, density: f32, mass: f32) -> Vector {
        let mut half = (self.hi - self.lo) * 0.46;
        if material == Material::Grass {
            let mut axes = [0, 1, 2];
            axes.sort_unstable_by(|&a, &b| half[a].total_cmp(&half[b]));
            let [thin, width, length] = axes;
            half[length] = half[length].min(9. / UNITS_PER_METER);
            half[width] = (half[width] * 0.38).min(half[length] * 0.44);
            half[thin] = half[thin].min(0.75 / UNITS_PER_METER);
        }
        if matches!(material, Material::Timber | Material::Canvas) {
            let axis = half.min_position();
            let area = 4. * half[(axis + 1) % 3] * half[(axis + 2) % 3];
            let thickness = mass / (area * density);
            half[axis] = half[axis].min((thickness * 0.5).max(1. / UNITS_PER_METER));
        }
        half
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

struct ShardLaunch {
    id: u32,
    material: Material,
    pos: Vector,
    half: Vector,
    mass: f32,
    contact: Vector,
    impulse: Vector,
}

struct Shard {
    id: u32,
    body: RigidBodyHandle,
    half: Vector,
    material: Material,
    born: u32,
}

struct World {
    level: Arc<Map>,
    physics: PhysicsWorld,
    players: Vec<Option<RigidBodyHandle>>,
    loads: BTreeMap<u16, RigidBodyHandle>,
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
        let mut physics = PhysicsWorld {
            gravity: Vector::new(0., 0., -super::GRAVITY as f32),
            integration_parameters: IntegrationParameters {
                dt: 1. / HZ as f32,
                ..Default::default()
            },
            ..Default::default()
        };
        let floor = block(
            Vector::new(0., 0., -1.),
            meters(Point::new(map.width, map.height, 0)),
        );
        physics.insert_collider(surface(map, map.ground, floor), None);
        let ceiling = map
            .parts
            .iter()
            .map(|p| p.max.z)
            .chain(map.solids.iter().map(|s| s.max.z))
            .max()
            .unwrap_or_default();
        let top = meters(Point::new(map.width, map.height, ceiling)) + Vector::Z * 64.;
        for axis in [0, 1] {
            for edge in [-1., top[axis]] {
                let mut low = Vector::splat(-1.);
                let mut high = top + Vector::ONE;
                low[axis] = edge;
                high[axis] = edge + 1.;
                physics.insert_collider(surface(map, map.ground, block(low, high)), None);
            }
        }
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
        let mut world = Self {
            split: vec![false; map.parts.len()],
            level,
            physics,
            players: Vec::new(),
            loads: BTreeMap::new(),
            fixtures,
            shards: VecDeque::with_capacity(MAX_SHARDS),
        };
        world.move_players(frame, 0);
        world.move_loads(frame, 0);
        world
    }

    fn move_loads(&mut self, frame: &Frame, ticks: u32) {
        let map = frame.map();
        let span = ticks.max(1) as f32;
        for fall in frame.destruction.falling(map, frame.tick) {
            let part = &map.parts[usize::from(fall.index)];
            let half = meters(part.max - part.min) * 0.5;
            let center = meters(part.min - Point::new(0, 0, fall.drop)) + half;
            let handle = self.loads.entry(fall.index).or_insert_with(|| {
                let body = RigidBodyBuilder::kinematic_position_based().translation(center);
                let shape = ColliderBuilder::cuboid(half.x, half.y, half.z);
                self.physics
                    .insert(body, surface(map, part.material, shape))
                    .0
            });
            let body = &mut self.physics.bodies[*handle];
            let current = body.translation();
            body.set_next_kinematic_translation(current + (center - current) / span);
        }
    }

    fn move_players(&mut self, frame: &Frame, ticks: u32) {
        let span = ticks.max(1) as f32;
        let radius = RADIUS as f32 / UNITS_PER_METER;
        let half = HEIGHT as f32 * 0.5 / UNITS_PER_METER;
        if self.players.len() < frame.players.len() {
            self.players.resize(frame.players.len(), None);
        }
        for (index, handle) in self.players.iter_mut().enumerate() {
            let Some(actor) = frame
                .players
                .get(index)
                .filter(|actor| actor.visible && actor.alive())
            else {
                if let Some(old) = handle.take() {
                    self.physics.remove_body(old);
                }
                continue;
            };
            let target = meters(aim_at(actor));
            let handle = *handle.get_or_insert_with(|| {
                let body = RigidBodyBuilder::kinematic_position_based().translation(target);
                let shape = ColliderBuilder::capsule_z(half - radius, radius)
                    .friction(0.9)
                    .restitution(0.08);
                self.physics.insert(body, shape).0
            });
            let body = &mut self.physics.bodies[handle];
            let current = body.translation();
            let teleport = current.distance_squared(target) > (span * radius * 2.).powi(2);
            if teleport || actor.spawned > frame.tick.saturating_sub(ticks) {
                body.set_translation(target, true);
                body.set_next_kinematic_translation(target);
            } else {
                body.set_next_kinematic_translation(current + (target - current) / span);
            }
        }
    }

    fn remove_oldest(&mut self) {
        if let Some(shard) = self.shards.pop_front() {
            self.physics.remove_body(shard.body);
        }
    }

    fn sync(&mut self, frame: &Frame) {
        self.loads.retain(|&id, handle| {
            if frame.destruction.descending(id) {
                return true;
            }
            self.physics.remove_body(*handle);
            false
        });
        let mut restored = false;
        for (index, slot) in self.fixtures.iter_mut().enumerate() {
            if self.split[index] && !frame.destruction.shattered(index) {
                self.split[index] = false;
                restored = true;
            }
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
                }
                _ => {}
            }
        }
        if restored {
            self.shards.retain(|shard| {
                if self.split[shard.id as usize / MAX_SHARDS_PER_BREAK] {
                    return true;
                }
                self.physics.remove_body(shard.body);
                false
            });
        }
        while self
            .shards
            .front()
            .is_some_and(|s| frame.tick.saturating_sub(s.born) >= LIFETIME)
        {
            self.remove_oldest();
        }
    }

    fn fracture(&mut self, frame: &Frame, hit: Impact, id: usize, launches: &mut Vec<ShardLaunch>) {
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
        if launches.len() == MAX_SHARDS {
            return;
        }
        let drop = Point::new(0, 0, (part.min.z - hit.pos.z).max(0));
        let bounds = Piece {
            lo: meters(part.min - drop),
            hi: meters(part.max - drop),
        };
        let pressure = f32::from(hit.energy).sqrt();
        let point = meters(hit.pos);
        let inward = if drop.z > 0 {
            Vector::Z * f32::from(map.surface(part.material).restitution) * 0.01
        } else {
            -meters(hit.normal).normalize_or_zero()
        };
        let density = f32::from(map.surface(part.material).density);
        let mass_per_volume = if part.mass_grams == 0 {
            density
        } else {
            part.mass_grams as f32 * 0.001 / bounds.volume()
        };
        let seed = (id as u32)
            ^ (hit.pos.x as u32).rotate_left(7)
            ^ (hit.pos.y as u32).rotate_left(19)
            ^ (hit.pos.z as u32).rotate_left(27);
        let capacity = usize::from(part.hit_points(map));
        let impact = usize::from(hit.energy).min(capacity);
        let count = 4 + (MAX_SHARDS_PER_BREAK - 4) * impact / capacity;
        for (i, piece) in bounds
            .fracture(point, seed, count)
            .into_iter()
            .enumerate()
            .rev()
            .take(MAX_SHARDS - launches.len())
        {
            let id = (id * MAX_SHARDS_PER_BREAK + i) as u32;
            let pos = piece.center();
            let mass = mass_per_volume * piece.volume();
            let half = piece.half_extents(part.material, density, mass);
            let radial = (pos - point).normalize_or_zero();
            let mut noise = seed ^ id.wrapping_mul(0x9e3779b9);
            let mut sample = || {
                noise ^= noise << 13;
                noise ^= noise >> 17;
                noise ^= noise << 5;
                (noise as i32 as f32) / i32::MAX as f32
            };
            let scatter = Vector::new(sample(), sample(), sample());
            let energy = pressure / (1. + point.distance_squared(pos));
            let impulse = (inward * 1.4 + radial + scatter * 0.64 + Vector::Z * 0.85) * energy;
            let contact = pos + (point - pos + scatter * half * 0.54).clamp(-half, half);
            launches.push(ShardLaunch {
                id,
                pos,
                half,
                contact,
                impulse,
                material: part.material,
                mass,
            });
        }
    }

    fn launch(&mut self, tick: u32, launches: Vec<ShardLaunch>) {
        while self.shards.len() + launches.len() > MAX_SHARDS {
            self.remove_oldest();
        }
        for ShardLaunch {
            id,
            material,
            pos,
            half,
            mass,
            contact,
            impulse,
        } in launches.into_iter().rev()
        {
            let foliage = material == Material::Grass;
            let body = RigidBodyBuilder::dynamic()
                .translation(pos)
                .angular_damping(if foliage { 1.7 } else { 0.9 })
                .linear_damping(if foliage { 3.8 } else { 0.24 })
                .ccd_enabled(true);
            let shape = ColliderBuilder::cuboid(half.x, half.y, half.z);
            let (handle, _) = self
                .physics
                .insert(body, surface(&self.level, material, shape).mass(mass));
            let body = &mut self.physics.bodies[handle];
            let force = impulse * (body.mass().sqrt() * 0.9);
            let capped = force.clamp_length_max(13. * body.mass());
            body.apply_impulse_at_point(capped, contact, true);
            self.shards.push_back(Shard {
                id,
                body: handle,
                half,
                material,
                born: tick,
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
                for ticks in (1..=elapsed).rev() {
                    world.move_players(frame, ticks);
                    world.move_loads(frame, ticks);
                    world.physics.step();
                }
            }
        }

        let mut launches = Vec::new();
        for event in frame.events.iter().rev() {
            if let Event::Impact(hit) = *event {
                if let Some(id) = hit
                    .part
                    .filter(|&id| hit.broken && frame.destruction.shattered(usize::from(id)))
                {
                    self.world
                        .get_or_insert_with(|| Box::new(World::new(frame)))
                        .fracture(frame, hit, usize::from(id), &mut launches);
                }
            }
        }
        if let Some(world) = &mut self.world {
            world.launch(frame.tick, launches);
        }
    }

    pub fn fragments(&self) -> impl Iterator<Item = Fragment> + '_ {
        let tick = self.sample.map_or(0, |(_, _, tick)| tick);
        self.world.iter().flat_map(move |world| {
            world.shards.iter().map(move |shard| {
                let body = &world.physics.bodies[shard.body];
                Fragment {
                    id: shard.id,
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
    fn airborne_shards_bounce_off_the_descending_shelf_until_its_real_impact() {
        let mut frame = panel_range(serde_json::json!([
            {"min":[64,110,0],"max":[80,150,96],"material":"Glass","tag":"support"},
            {"min":[64,110,96],"max":[192,150,112],"material":"Timber","tag":"shelf","mass_grams":42000}
        ]));
        record_impact(
            &mut frame,
            Impact {
                pos: Point::new(72, 110, 60),
                normal: Point::new(0, -1, 0),
                material: Material::Glass,
                energy: 40,
                part: Some(0),
                broken: false,
            },
        );
        let mut debris = Debris::default();
        debris.observe(&frame);
        let world = debris.world.as_mut().unwrap();
        let shard = world.shards.front().unwrap().body;
        let body = &mut world.physics.bodies[shard];
        body.set_translation(meters(Point::new(150, 130, 44)), true);
        body.set_linvel(Vector::Z * 8., true);
        let mut landed = false;
        let mut bounced = false;
        for tick in 1..HZ {
            frame.tick = tick;
            frame.events.clear();
            let before = frame.destruction.clone();
            super::super::settle(&mut frame, None);
            debris.observe(&frame);
            let world = debris.world.as_ref().unwrap();
            if frame.destruction.descending(1) {
                let shelf = &world.physics.bodies[world.loads[&1]];
                let contact = frame.destruction.falling(frame.map(), tick).next().unwrap();
                let expected = (104 - contact.drop) as f32;
                assert!((shelf.translation().z * UNITS_PER_METER - expected).abs() < 0.01);
                let piece = &world.physics.bodies[shard];
                assert!(piece.translation().z < shelf.translation().z);
                bounced |= tick < HZ / 3 && piece.linvel().z < 0.;
                continue;
            }
            assert!(world.loads.is_empty());
            assert!(debris.fragments().any(|f| f.part() == 1));
            frame.tick += 1;
            frame.events.clear();
            frame.destruction = before;
            frame.destruction.rebase_falls(tick - 1, frame.tick);
            debris.observe(&frame);
            assert!(!debris.fragments().any(|f| f.part() == 1));
            frame.tick += 1;
            super::super::settle(&mut frame, None);
            debris.observe(&frame);
            assert!(debris.fragments().any(|f| f.part() == 1));
            landed = true;
            break;
        }
        assert!(bounced && landed);
    }

    #[test]
    fn fragments_conserve_parent_mass_and_lighter_materials_accelerate_more() {
        let timber = split("Timber");
        let steel = split("Steel");
        assert!(timber.0 < steel.0);
        assert!(timber.1 > steel.1);
    }

    #[test]
    fn a_large_bush_sheds_leaves_and_preserves_its_authored_mass() {
        let mut frame = Frame {
            map: crate::arena::map_id("retail_bedtime_story").unwrap(),
            ..Default::default()
        };
        let level = frame.level();
        let (index, bush) = level
            .parts
            .iter()
            .enumerate()
            .filter(|(_, part)| part.material == Material::Grass)
            .max_by_key(|(_, part)| part.mass_grams)
            .unwrap();
        let hit = Impact {
            pos: bush.center(),
            normal: Point::new(1, 0, 0),
            material: bush.material,
            energy: bush.hit_points(&level),
            part: Some(index as u16),
            broken: false,
        };
        record_impact(&mut frame, hit);
        let mut debris = Debris::default();
        debris.observe(&frame);
        let world = debris.world.as_ref().unwrap();
        let mut mass = vec![0.; level.parts.len()];
        for shard in &world.shards {
            let parent = shard.id as usize / MAX_SHARDS_PER_BREAK;
            let body = &world.physics.bodies[shard.body];
            if parent == index {
                assert!(shard.half.max_element() * UNITS_PER_METER <= 9.);
                assert!(shard.half.min_element() * UNITS_PER_METER < 1.);
            }
            mass[parent] += body.mass();
        }
        assert!(frame.destruction.broken(index));
        for (i, part) in level.parts.iter().enumerate() {
            if frame.destruction.broken(i) && part.mass_grams > 0 {
                assert!((mass[i] * 1000. - part.mass_grams as f32).abs() < 0.1);
            }
        }
    }

    #[test]
    fn only_visible_living_actors_collide_with_shards() {
        let mut frame = panel_range(serde_json::json!([{
            "min":[116,124,0],"max":[148,132,48],"material":"Glass","tag":"pane","mass_grams":12000
        }]));
        frame.players[1].pos = Point::new(132, 110, 0);
        let hit = Impact {
            pos: Point::new(132, 132, 16),
            normal: Point::new(0, 1, 0),
            material: Material::Glass,
            energy: 34,
            part: Some(0),
            broken: false,
        };
        record_impact(&mut frame, hit);
        let mut hidden = frame.clone();
        let mut dead = frame.clone();
        hidden.players[1].visible = false;
        dead.players[1].hp = 0;
        let mut live_sim = Debris::default();
        let mut hidden_sim = Debris::default();
        let mut dead_sim = Debris::default();
        live_sim.observe(&frame);
        hidden_sim.observe(&hidden);
        dead_sim.observe(&dead);
        let world = live_sim.world.as_ref().unwrap();
        let total: f32 = world
            .shards
            .iter()
            .map(|s| world.physics.bodies[s.body].mass())
            .sum();
        assert!((total - 12.).abs() < 0.001);
        let mut contact = false;
        for tick in 1..HZ {
            for sample in [&mut frame, &mut hidden, &mut dead] {
                sample.tick = tick;
                sample.events.clear();
            }
            live_sim.observe(&frame);
            hidden_sim.observe(&hidden);
            dead_sim.observe(&dead);
            assert!(dead_sim.fragments().eq(hidden_sim.fragments()));
            contact |= !live_sim.fragments().eq(hidden_sim.fragments());
            for fragment in live_sim.fragments() {
                let p = Vector::from_array(fragment.pos);
                let center = Vector::new(
                    132.,
                    110.,
                    p.z.clamp(RADIUS as f32, (HEIGHT - RADIUS) as f32),
                );
                assert!(p.is_finite() && p.z >= -1., "{p:?}");
                assert!(p.distance(center) > (RADIUS - 1) as f32, "{p:?}");
            }
        }
        assert!(contact);
    }
}
