use super::{
    aim_at, break_light, damage, destruction, dot, indices, integrate, limit_speed, scale, tuning,
    Combat, Frame, Hit, Point, Projectile, Target, Terrain, Weapon, GRENADE_RADIUS, SUBPIXEL,
};
use crate::arena::{
    combat::{
        trace::{Segment, SCALE},
        visible, HEIGHT, LIGHT_RADIUS, RADIUS,
    },
    Actor,
};

mod kick;

const MAX_BOUNCES_PER_TICK: usize = 4;
const MAX_ELASTICITY: i64 = 90;

pub(super) fn throw_velocity(mut target: Point, momentum: Point) -> Point {
    let physics = &tuning().grenade;
    if target == Point::default() {
        target.x = 1;
    }
    let horizontal = Point::new(target.x, target.y, 0);
    let unit = i64::from(SUBPIXEL);
    let speed = i64::from(physics.speed);
    let distance = (dot(horizontal, horizontal) * unit.pow(2)).isqrt();
    let time = (distance * unit / speed).clamp(
        i64::from(physics.min_flight_ticks) * unit,
        i64::from(physics.max_flight_ticks) * unit,
    );
    let mut velocity = limit_speed(scale(horizontal, unit.pow(2), time), physics.speed);
    let lift = i64::from(physics.gravity) * time / (2 * unit);
    velocity.z = (i64::from(target.z) * unit.pow(2) / time + lift).clamp(-speed, speed) as i32;
    let carry = limit_speed(momentum, tuning().movement.run_speed);
    velocity + scale(carry, physics.carry_percent, 100)
}

#[derive(Clone, Debug)]
pub struct ThrowPreview {
    pub path: Vec<Point>,
    pub contacts: Vec<Point>,
    pub landing: Point,
    pub normal: Point,
    pub ticks: u32,
}

fn contact_point(center: Point, normal: Point) -> Point {
    let offset = Point::new(normal.x.signum(), normal.y.signum(), normal.z.signum());
    center - scale(offset, GRENADE_RADIUS.into(), 1)
}

impl ThrowPreview {
    pub fn surface(&self) -> Point {
        contact_point(self.landing, self.normal)
    }
}

#[derive(Copy, Clone)]
struct Bounce {
    hit: Hit,
    elapsed: i64,
    after: Point,
    impacts: [Option<destruction::Impact>; 3],
}

struct Targets<'a> {
    actors: &'a [Actor],
    patrols: &'a [crate::arena::interactions::patrol::Patrol],
    players: u128,
    lamps: u64,
}

fn collide(
    terrain: Terrain<'_>,
    targets: &Targets<'_>,
    from: Point,
    to: Point,
    velocity: Point,
    time: i64,
) -> Option<Bounce> {
    let planes = terrain.projectile_contacts::<GRENADE_RADIUS>(from, to, time, SCALE);
    let elapsed = planes
        .iter()
        .flatten()
        .next()
        .map(|contact| contact.elapsed(SCALE));
    let mut segment = Segment::sweep(from, to, elapsed);
    for player in indices(targets.players) {
        segment.intersect::<GRENADE_RADIUS>(
            aim_at(&targets.actors[player]),
            RADIUS,
            HEIGHT / 2,
            Target::Player(player),
        );
    }
    for (i, v) in targets.patrols.iter().enumerate() {
        if v.alive() {
            segment.intersect::<GRENADE_RADIUS>(v.center(), RADIUS, HEIGHT / 2, Target::Patrol(i));
        }
    }
    for lamp in indices(targets.lamps.into()) {
        segment.intersect::<GRENADE_RADIUS>(
            terrain.lights[lamp].pos,
            LIGHT_RADIUS,
            LIGHT_RADIUS,
            Target::Light(lamp),
        );
    }
    let physics = &tuning().grenade;
    if let Some((hit, elapsed)) = segment.first() {
        let factor = match hit.target {
            Target::Player(_) | Target::Patrol(_) => physics.body_elasticity,
            Target::Light(_) => 100,
            Target::Wall => unreachable!(),
        };
        return Some(Bounce {
            hit,
            elapsed,
            after: rebound(velocity, hit.normal, factor, factor, 0),
            impacts: [None; 3],
        });
    }
    let wall = planes.iter().rev().flatten().next()?;
    let hit = Hit {
        pos: wall.hit.pos,
        normal: wall.hit.normal,
        target: Target::Wall,
    };
    let mut bounce = Bounce {
        hit,
        elapsed: wall.elapsed(SCALE),
        after: Point::default(),
        impacts: [None; 3],
    };
    let mut responses = [None; 3];
    let mut slowest = i64::MAX;
    let mut count = 0;
    for (axis, collision) in planes.into_iter().enumerate() {
        let Some(collision) = collision else {
            continue;
        };
        let surface = terrain.surface(collision.solid.map_or(terrain.ground, |s| s.material));
        let normal = collision.hit.normal;
        let support = Point::new(0, 0, -collision.descent * SUBPIXEL);
        let relative = velocity - support;
        let friction = i64::from(surface.friction);
        let slide = 125 - friction / 2;
        let mut after = rebound(
            relative,
            normal,
            90 + i64::from(surface.restitution),
            slide,
            friction,
        );
        let mut carry = slide * physics.elasticity;
        let incoming = -dot(relative, normal).min(0);
        let speed2 = incoming.pow(2) / dot(normal, normal);
        let energy = (physics.impact_damage * speed2 / i64::from(physics.speed).pow(2))
            .min(i64::from(u16::MAX)) as u16;
        if energy > 0 {
            let part = collision.part.filter(|id| terrain.damageable(*id));
            let mut impact = destruction::Impact {
                pos: contact_point(hit.pos, normal),
                normal,
                energy,
                material: surface.material,
                part,
                broken: false,
            };
            if let Some(id) = part {
                let index = usize::from(id);
                let needed = terrain.damage_state()?.remaining(&terrain, index);
                impact.pos = terrain.parts[index].closest(hit.pos);
                impact.broken = energy >= needed;
                if impact.broken {
                    let residual = i64::from(energy - needed) * 10000 / i64::from(energy);
                    let retained = residual.isqrt().min(physics.breakthrough_percent);
                    after = scale(relative, retained, 100);
                    carry = retained * 100;
                }
            }
            bounce.impacts[axis] = Some(impact);
        }
        let world_velocity = after + support;
        responses[axis] = Some((normal, world_velocity));
        count += 1;
        if carry < slowest {
            slowest = carry;
            bounce.after = world_velocity;
        }
    }
    if count > 1 {
        let [x, y, z] = responses;
        if let Some((_, response)) = x {
            bounce.after.x = response.x;
        }
        if let Some((_, response)) = y {
            bounce.after.y = response.y;
        }
        if let Some((normal, response)) = z {
            if normal.x != 0 && x.is_some() || normal.y != 0 && y.is_some() {
                let correction = dot(bounce.after - response, normal);
                bounce.after.z -= correction.div_euclid(i64::from(normal.z)) as i32;
                bounce.after = limit_speed(bounce.after, dot(velocity, velocity).isqrt() as i32);
            } else {
                bounce.after = bounce.after
                    + scale(
                        normal,
                        dot(response - bounce.after, normal),
                        dot(normal, normal),
                    );
            }
        }
    }
    Some(bounce)
}

fn stable(normal: Point, friction: i64) -> bool {
    let run = i64::from(normal.x).pow(2) + i64::from(normal.y).pow(2);
    normal.z > 0 && run * 10000 <= (friction * i64::from(normal.z)).pow(2)
}

fn rebound(velocity: Point, normal: Point, bounce: i64, slide: i64, friction: i64) -> Point {
    let physics = &tuning().grenade;
    let incident = scale(normal, dot(velocity, normal), dot(normal, normal));
    let tangent = velocity - incident;
    let damp = |v, factor: i64| {
        scale(
            v,
            (factor * physics.elasticity).min(MAX_ELASTICITY * 100),
            10000,
        )
    };
    let after = damp(tangent, slide) - damp(incident, bounce);

    if normal.z > 0 && dot(after, after) < i64::from(physics.sleep_speed).pow(2) {
        if stable(normal, friction) {
            return Point::default();
        }
        return tangent;
    }
    after
}

fn resting(map: Terrain<'_>, p: &Projectile) -> Option<Point> {
    if p.velocity != Point::default() {
        return None;
    }
    let below = p.pos - Point::new(0, 0, 1);
    let collision = if map.damage_state().is_some_and(|s| s.has_falls()) {
        map.projectile_contacts::<GRENADE_RADIUS>(p.pos, below, SCALE, SCALE)
            .into_iter()
            .flatten()
            .find(|c| c.descent == 0 && c.hit.normal.z > 0)?
    } else {
        map.contact_box::<GRENADE_RADIUS>(p.pos, below)?
    };
    let surface = map.surface(collision.solid.map_or(map.ground, |s| s.material));
    let normal = collision.hit.normal;
    stable(normal, surface.friction.into()).then_some(normal)
}

fn toss_step(
    p: &mut Projectile,
    moving: bool,
    mut trace: impl FnMut(Point, Point, Point, i64) -> Option<Bounce>,
) {
    p.velocity.z -= tuning().grenade.gravity / 2;
    let mut delta = integrate(p.velocity, &mut p.remainder);
    p.velocity.z -= tuning().grenade.gravity / 2;
    let mut time = SCALE;
    for i in 0..MAX_BOUNCES_PER_TICK {
        if delta == Point::default() && (!moving || i != 0) {
            break;
        }
        let to = p.pos + delta;
        let Some(bounce) = trace(p.pos, to, p.velocity, time) else {
            p.pos = to;
            break;
        };
        p.pos = bounce.hit.pos;
        p.velocity = bounce.after;
        p.remainder = Point::default();
        time = time * (SCALE - bounce.elapsed) / SCALE;
        delta = integrate(scale(p.velocity, time, SCALE), &mut p.remainder);
    }
}

fn forecast_contact(
    map: Terrain<'_>,
    targets: &mut Targets<'_>,
    damage: &mut Option<destruction::State>,
    from: Point,
    to: Point,
    velocity: Point,
    time: i64,
) -> Option<Bounce> {
    let terrain = map.projected(damage.as_ref(), 0);
    let bounce = collide(terrain, targets, from, to, velocity, time)?;
    if let Target::Light(index) = bounce.hit.target {
        targets.lamps &= !(1 << index);
    }
    for impact in bounce.impacts.into_iter().flatten() {
        if let Some(id) = impact.part {
            let state =
                damage.get_or_insert_with(|| map.damage_state().cloned().unwrap_or_default());
            state.harm_at(&map, id, impact.energy, map.tick);
        }
    }
    Some(bounce)
}

impl Projectile {
    pub(in crate::arena) fn predict_kick(&mut self, frame: &Frame) -> Option<destruction::State> {
        let map = frame.terrain();
        if self.expires <= frame.tick || resting(map, self).is_some() {
            return None;
        }
        let mut players = 0;
        for (i, p) in frame.players.iter().enumerate() {
            if p.visible && p.alive() && p.id != self.owner {
                players |= 1 << i;
            }
        }
        let mut targets = Targets {
            actors: &frame.players,
            patrols: &frame.interactions.patrols,
            players,
            lamps: lamps(map),
        };
        let mut damage = None;
        toss_step(
            self,
            frame.destruction.has_falls(),
            |from, to, velocity, time| {
                forecast_contact(map, &mut targets, &mut damage, from, to, velocity, time)
            },
        );
        damage
    }
}

fn forecast(
    map: Terrain<'_>,
    mut p: Projectile,
    mut targets: Targets<'_>,
    ticks: u32,
    mut record: impl FnMut(Point, bool),
) -> (Point, Point, u32) {
    let mut forecast = map.damage_state().filter(|s| s.has_falls()).cloned();
    let physics = &tuning().grenade;
    let earliest = ticks.saturating_sub(physics.lifetime(p.weapon) - physics.fuse_ticks);
    for ahead in 0..ticks {
        let next = map.projected(None, ahead + 1);
        if let Some(state) = forecast.as_mut().filter(|s| s.has_falls()) {
            state.settle_unoccupied(&map, next.tick);
        }
        let current = next.projected(forecast.as_ref(), 0);
        if let Some(normal) = resting(current, &p) {
            if ahead < earliest && current.damage_state().is_some_and(|s| s.has_falls()) {
                continue;
            }
            return (p.pos, normal, earliest.max(ahead));
        }
        let moving = current.damage_state().is_some_and(|s| s.has_falls());
        toss_step(&mut p, moving, |a, b, velocity, time| {
            let bounce = forecast_contact(next, &mut targets, &mut forecast, a, b, velocity, time)?;
            record(bounce.hit.pos, true);
            Some(bounce)
        });
        record(p.pos, false);
    }
    let final_map = map.projected(forecast.as_ref(), ticks + 1);
    (p.pos, resting(final_map, &p).unwrap_or_default(), ticks)
}

fn thrown(weapon: Weapon, from: Point, aim: Point, momentum: Point) -> Projectile {
    Projectile {
        pos: from,
        weapon,
        velocity: throw_velocity(aim - from, momentum),
        ..Projectile::default()
    }
}

fn lamps(map: Terrain<'_>) -> u64 {
    ((1u128 << map.lights.len()) - 1) as u64 & !map.broken_lights
}

pub(crate) fn predict_throw<'a>(
    map: impl Into<Terrain<'a>>,
    weapon: Weapon,
    from: Point,
    aim: Point,
) -> Point {
    predict_throw_moving(map, weapon, from, aim, Point::default())
}

pub(crate) fn predict_throw_moving<'a>(
    map: impl Into<Terrain<'a>>,
    weapon: Weapon,
    from: Point,
    aim: Point,
    momentum: Point,
) -> Point {
    landing(
        map.into(),
        thrown(weapon, from, aim, momentum),
        tuning().grenade.lifetime(weapon),
    )
}

pub(crate) fn predict_detonation(frame: &Frame, p: &Projectile) -> Point {
    if !matches!(p.weapon, Weapon::Flash | Weapon::Smoke | Weapon::Explosive) {
        return p.pos;
    }
    let ticks = p.expires.saturating_sub(frame.tick.saturating_add(1));
    let terrain = frame.terrain();
    landing(terrain, *p, ticks.min(tuning().grenade.lifetime(p.weapon)))
}

fn landing(map: Terrain<'_>, p: Projectile, ticks: u32) -> Point {
    let targets = Targets {
        actors: &[],
        patrols: &[],
        players: 0,
        lamps: lamps(map),
    };
    forecast(map, p, targets, ticks, |_, _| {}).0
}

pub fn throw_preview(frame: &Frame, actor: &Actor, aim: Point) -> Option<ThrowPreview> {
    if !matches!(
        actor.weapon,
        Weapon::Flash | Weapon::Smoke | Weapon::Explosive
    ) || !actor.alive()
        || actor.ammo[actor.weapon as usize] == 0
    {
        return None;
    }
    let from = aim_at(actor);
    let mut players = 0;
    for (i, player) in frame.players.iter().enumerate() {
        if actor.id != player.id
            && player.alive()
            && player.visible
            && visible(frame, from, aim_at(player))
        {
            players |= 1 << i;
        }
    }
    let map = frame.terrain();
    let patrols: Vec<_> = frame
        .interactions
        .patrols
        .iter()
        .filter(|v| v.alive() && visible(frame, from, v.center()))
        .copied()
        .collect();
    let targets = Targets {
        actors: &frame.players,
        patrols: &patrols,
        players,
        lamps: lamps(map),
    };
    let p = thrown(actor.weapon, from, aim, actor.velocity);
    let mut path = vec![from];
    let mut contacts = Vec::new();
    let ticks = tuning().grenade.lifetime(actor.weapon);
    let (landing, normal, ticks) = forecast(map, p, targets, ticks, |pos, contact| {
        if path.last() != Some(&pos) {
            path.push(pos);
        }
        if contact && contacts.last() != Some(&pos) {
            contacts.push(pos);
        }
    });
    Some(ThrowPreview {
        path,
        contacts,
        landing,
        normal,
        ticks,
    })
}

impl Actor {
    pub fn recovering_throw(&self, frame: &Frame) -> bool {
        if !matches!(
            self.weapon,
            Weapon::Flash | Weapon::Smoke | Weapon::Explosive
        ) {
            return false;
        }
        let last = self.motion.last_shot(self.weapon).or_else(|| {
            let lifetime = tuning().grenade.lifetime(self.weapon);
            frame
                .ordnance
                .iter()
                .rev()
                .find(|p| p.owner == self.id && p.weapon == self.weapon)
                .and_then(|p| p.expires.checked_sub(lifetime))
                .filter(|&at| at >= self.spawned)
        });
        last.is_some_and(|at| {
            frame.tick.saturating_sub(at) < crate::arena::combat::fire_interval(self.weapon)
        })
    }
}

impl Combat {
    pub(super) fn grenade(&self, frame: &mut Frame, p: &mut Projectile) -> bool {
        let physics = &tuning().grenade;
        let stopped = resting(frame.terrain(), p).is_some();
        if p.ready_to_detonate(frame.tick, stopped) {
            self.explode(frame, p);
            return false;
        }
        if stopped {
            return true;
        }

        let owner = p.owner;
        let weapon = p.weapon;
        let players = &self.history.back().unwrap().actors;
        toss_step(
            p,
            frame.destruction.has_falls(),
            |from, to, velocity, time| {
                let targets = Targets {
                    actors: &frame.players,
                    patrols: &frame.interactions.patrols,
                    players: players.along(from, to) & !(1 << owner),
                    lamps: self.lamps.along(from, to) & !frame.broken_lights,
                };
                let bounce = collide(frame.terrain(), &targets, from, to, velocity, time)?;
                match bounce.hit.target {
                    Target::Wall => {
                        for impact in bounce.impacts.into_iter().flatten() {
                            destruction::record_impact(frame, impact);
                        }
                    }
                    Target::Light(i) => break_light(frame, i),
                    Target::Patrol(i) => {
                        if physics.body_damage > 0
                            && -dot(velocity, bounce.hit.normal) > i64::from(physics.sleep_speed)
                        {
                            frame.interactions.patrols[i].hit(frame.tick, velocity);
                        }
                    }
                    Target::Player(i) => {
                        if -dot(velocity, bounce.hit.normal) > i64::from(physics.sleep_speed) {
                            damage(frame, owner, i, weapon, physics.body_damage);
                        }
                    }
                }
                Some(bounce)
            },
        );
        true
    }
}
