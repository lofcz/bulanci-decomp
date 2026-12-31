use super::motion::{knockback, limit_speed};
use super::trace::{Hit, Target};
use super::{
    aim_at, break_light, damage, dot, indices, integrate, normalized, scale, Combat, Event, Frame,
    Point, Projectile, Smoke, Weapon, FLASH_RADIUS, FLASH_TICKS, HZ, MINE_ARM_TICKS, SMOKE_TICKS,
    SNIPER_RANGE, SUBPIXEL,
};
use crate::arena::{
    content::tuning,
    destruction::{self, Terrain},
};

pub(in crate::arena) const BULLET_SPEED: i32 = crate::engine::BULLET_SPEED * SUBPIXEL / 3;
pub(in crate::arena) const PELLETS: u8 = 5;
const ROCKET_SPEED: i32 = 10 * SUBPIXEL;
pub(in crate::arena) const BULLET_LIFETIME: u32 = HZ * 2;
const MINE_LIFETIME: u32 = HZ * 90;
const MINE_PROXIMITY: i32 = 30;
const GRENADE_FUSE: u32 = HZ * 3 / 2;
const SMOKE_FUSE: u32 = HZ * 3;
pub(super) const GRENADE_RADIUS: i32 = 2;
const GRENADE_IMPACT: i64 = 32;
const GRENADE_GRAVITY: i32 = SUBPIXEL / 4;
const THROW_SPEED: i32 = 10;
const MAX_FLIGHT: i32 = 52;
const MIN_FLIGHT: i32 = 14;
const ELASTICITY: i64 = 45;
const BODY_ELASTICITY: i64 = 30;
const SLEEP_SPEED: i32 = SUBPIXEL;
const MAX_BOUNCES_PER_TICK: usize = 3;

pub fn armed(mine: &Projectile, tick: u32) -> bool {
    tick >= mine.expires.saturating_sub(MINE_LIFETIME) + MINE_ARM_TICKS
}

fn throw_velocity(target: Point, momentum: Point) -> Point {
    let horizontal = Point::new(target.x, target.y, 0);
    let distance = dot(horizontal, horizontal).isqrt() as i32;
    let ticks = (distance / THROW_SPEED).clamp(MIN_FLIGHT, MAX_FLIGHT);
    let mut velocity = if distance > ticks * THROW_SPEED {
        normalized(horizontal, THROW_SPEED * SUBPIXEL)
    } else {
        scale(horizontal, SUBPIXEL.into(), ticks.into())
    };
    velocity.z = (target.z * SUBPIXEL / ticks + GRENADE_GRAVITY * ticks / 2)
        .clamp(-THROW_SPEED * SUBPIXEL, THROW_SPEED * SUBPIXEL);
    let carry = limit_speed(momentum, tuning().movement.run_speed);
    velocity + scale(carry, 5, 4)
}

pub(in crate::arena) fn launch_velocity(
    weapon: Weapon,
    momentum: Point,
    aim: Point,
    pellet: u8,
) -> Point {
    let spread = match weapon {
        Weapon::Mine => return Point::default(),
        Weapon::Rocket => return normalized(aim, ROCKET_SPEED),
        Weapon::Flash | Weapon::Smoke | Weapon::Explosive => return throw_velocity(aim, momentum),
        Weapon::Shotgun => {
            let outer = i32::from(PELLETS) - 1;
            (i32::from(pellet) * 2 - outer) * tuning().weapons[weapon as usize].pellet_spread
                / outer
        }
        _ => 0,
    };
    let bullet = normalized(aim, BULLET_SPEED);
    let drift = Point::new(-bullet.y, bullet.x, 0);
    bullet + scale(drift, spread.into(), BULLET_SPEED.into())
}

impl super::Tuning {
    pub(in crate::arena) fn penetration(&self, weapon: Weapon) -> i32 {
        self.weapons[weapon as usize]
            .gun
            .as_ref()
            .map_or(0, |gun| gun.penetration)
    }
}

impl Projectile {
    const LOSS_BITS: u32 = u8::BITS - destruction::MAX_PENETRATIONS.next_power_of_two().ilog2();
    const LOSS_MASK: u8 = (1 << Self::LOSS_BITS) - 1;

    pub fn penetration_loss(&self) -> u8 {
        self.penetration & Self::LOSS_MASK
    }

    pub fn layers_crossed(&self) -> usize {
        usize::from(self.penetration != 0) + usize::from(self.penetration >> Self::LOSS_BITS)
    }

    fn set_penetration(&mut self, layers: usize, loss: u8) {
        debug_assert!((1..=destruction::MAX_PENETRATIONS).contains(&layers));
        debug_assert!((1..=Self::LOSS_MASK).contains(&loss));
        self.penetration = (((layers - 1) as u8) << Self::LOSS_BITS) | loss;
    }
}

impl Combat {
    pub(super) fn shoot(&self, frame: &mut Frame, index: usize, rewind: u8) {
        let actor = &frame.players[index];
        let player = actor.id;
        let weapon = actor.weapon;
        let from = aim_at(actor);
        let mut to = super::accuracy::destination(frame, actor);
        if to == from {
            to.x += 1;
        }
        let slot = frame.events.len();
        frame.events.push(Event::Shot {
            player,
            weapon,
            from,
            to,
        });
        if weapon == Weapon::Sniper {
            to = from + normalized(to - from, SNIPER_RANGE);
            let trace = self.impact(frame, player, from, to, rewind);
            let mut slug = Projectile {
                owner: player,
                weapon,
                pos: from,
                ..Projectile::default()
            };
            self.ballistic(frame, &mut slug, to, trace, rewind);
            if let Event::Shot { to, .. } = &mut frame.events[slot] {
                *to = slug.pos;
            }
            return;
        }
        if weapon == Weapon::Detonator {
            for mine in &mut frame.ordnance {
                if mine.weapon == Weapon::Mine && mine.owner == player && armed(mine, frame.tick) {
                    mine.expires = frame.tick;
                }
            }
            return;
        }
        let lifetime = match weapon {
            Weapon::Mine => MINE_LIFETIME,
            Weapon::Flash | Weapon::Explosive => GRENADE_FUSE,
            Weapon::Smoke => SMOKE_FUSE,
            _ => BULLET_LIFETIME,
        };
        let pos = if weapon == Weapon::Mine {
            actor.pos + Point::new(0, 0, 1)
        } else {
            from
        };
        let count = if weapon == Weapon::Shotgun {
            PELLETS
        } else {
            1
        };
        for pellet in 0..count {
            let velocity = launch_velocity(weapon, actor.velocity, to - from, pellet);
            let id = (frame.tick << 10) | (u32::from(player) << 3) | u32::from(pellet);
            frame.ordnance.push(Projectile {
                penetration: 0,
                id,
                owner: player,
                weapon,
                pos,
                velocity,
                remainder: Point::default(),
                expires: frame.tick + lifetime,
            });
        }
    }

    pub(super) fn advance_ordnance(&self, frame: &mut Frame) {
        let mut active = std::mem::take(&mut frame.ordnance);
        active.retain_mut(|p| match p.weapon {
            Weapon::Flash | Weapon::Smoke | Weapon::Explosive => self.grenade(frame, p),
            Weapon::Mine => self.mine(frame, p),
            _ => self.bullet(frame, p),
        });
        frame.ordnance = active;
    }

    fn bullet(&self, frame: &mut Frame, p: &mut Projectile) -> bool {
        let to = p.pos + integrate(p.velocity, &mut p.remainder);
        let hit = self.impact(frame, p.owner, p.pos, to, 0);
        if p.weapon != Weapon::Rocket {
            return self.ballistic(frame, p, to, hit, 0) && p.expires > frame.tick;
        }
        p.pos = hit.map_or(to, separate);
        if let Some(Hit {
            target: Target::Light(i),
            ..
        }) = hit
        {
            break_light(frame, i);
        }
        if hit.is_some() || p.expires <= frame.tick {
            self.explode(frame, p);
            return false;
        }
        true
    }

    fn ballistic(
        &self,
        frame: &mut Frame,
        p: &mut Projectile,
        to: Point,
        mut hit: Option<Hit>,
        rewind: u8,
    ) -> bool {
        let Some(gun) = &tuning().weapons[p.weapon as usize].gun else {
            return false;
        };
        let base = gun.damage;
        let mut layers = p.layers_crossed();
        let mut energy = base.saturating_sub(u16::from(p.penetration_loss()));
        for crossing in 0..=destruction::MAX_PENETRATIONS {
            let Some(contact) = hit else {
                p.pos = to;
                return true;
            };
            let origin = p.pos;
            p.pos = contact.pos;
            match contact.target {
                Target::Player(i) => {
                    damage(frame, p.owner, i, p.weapon, energy as i16);
                    return false;
                }
                Target::Light(i) => {
                    break_light(frame, i);
                    return false;
                }
                Target::Wall => {}
            }
            if crate::arena::interactions::pipe(frame, p.owner, origin, contact.pos) {
                return false;
            }
            if p.weapon != Weapon::Sniper && contact.pos == to {
                return true;
            }
            let continuing = crossing == 0 && layers > 0;
            let Some((exit, remaining)) =
                destruction::strike(frame, origin, to, p.weapon, energy, continuing)
            else {
                return false;
            };
            if remaining < energy {
                if layers == destruction::MAX_PENETRATIONS {
                    return false;
                }
                layers += 1;
                energy = remaining;
                if p.weapon != Weapon::Sniper {
                    p.set_penetration(layers, (base - energy) as u8);
                }
            }
            p.pos = exit;
            if p.pos == to {
                return true;
            }
            hit = self.impact(frame, p.owner, p.pos, to, rewind);
        }
        false
    }
}

fn separate(hit: Hit) -> Point {
    let n = hit.normal;
    hit.pos + Point::new(n.x.signum(), n.y.signum(), n.z.signum())
}

#[derive(Copy, Clone)]
struct Response {
    bounce: i64,
    slide: i64,
}

fn surface_hit(
    terrain: Terrain<'_>,
    from: Point,
    to: Point,
    velocity: Point,
) -> Option<(Hit, Point, Option<destruction::Impact>)> {
    let collision = terrain.contact_box::<GRENADE_RADIUS>(from, to)?;
    let surface = terrain.surface(collision.solid.map_or(terrain.ground, |s| s.material));
    let hit = Hit {
        pos: collision.hit.pos,
        normal: collision.hit.normal,
        target: Target::Wall,
    };
    let response = Response {
        bounce: 90 + i64::from(surface.restitution),
        slide: 125 - i64::from(surface.friction) / 2,
    };
    let bounce = rebound(velocity, hit, response);
    let Some(id) = collision.part.filter(|id| terrain.damageable(*id)) else {
        return Some((hit, bounce, None));
    };
    let incoming = -dot(velocity, hit.normal).min(0);
    let scale2 = i64::from(THROW_SPEED * SUBPIXEL).pow(2);
    let energy = GRENADE_IMPACT * incoming.pow(2) / (dot(hit.normal, hit.normal) * scale2);
    if energy == 0 {
        return Some((hit, bounce, None));
    }
    let index = usize::from(id);
    let needed = i64::from(terrain.damage_state()?.remaining(&terrain, index));
    let impact = destruction::Impact {
        pos: terrain.parts[index].closest(hit.pos),
        normal: hit.normal,
        energy: energy as u16,
        material: surface.material,
        part: Some(id),
        broken: energy >= needed,
    };
    let after = if impact.broken {
        let residual = (energy - needed) * i64::from(SUBPIXEL).pow(2) / energy;
        scale(velocity, residual.isqrt(), SUBPIXEL.into())
    } else {
        bounce
    };
    Some((hit, after, Some(impact)))
}

fn rebound(velocity: Point, hit: Hit, surface: Response) -> Point {
    let normal = hit.normal;
    let length2 = dot(normal, normal);
    if length2 == 0 {
        return Point::default();
    }
    let incident = scale(normal, dot(velocity, normal), length2);
    let tangent = velocity - incident;
    let after = scale(tangent, surface.slide * ELASTICITY, 100 * 100)
        - scale(incident, surface.bounce * ELASTICITY, 100 * 100);
    if normal.z > 0 && dot(after, after) < i64::from(SLEEP_SPEED).pow(2) {
        return Point::default();
    }
    after
}

fn resting(map: Terrain<'_>, p: &Projectile) -> bool {
    p.velocity == Point::default()
        && map
            .trace_box::<GRENADE_RADIUS>(p.pos, p.pos - Point::new(0, 0, 2))
            .is_some_and(|hit| hit.normal.z > 0)
}

fn toss_step(
    p: &mut Projectile,
    mut trace: impl FnMut(Point, Point, Point) -> Option<(Hit, Point)>,
) {
    p.velocity.z -= GRENADE_GRAVITY / 2;
    let mut delta = integrate(p.velocity, &mut p.remainder);
    p.velocity.z -= GRENADE_GRAVITY / 2;
    let mut time = i64::from(SUBPIXEL);
    for _ in 0..MAX_BOUNCES_PER_TICK {
        if delta == Point::default() {
            break;
        }
        let to = p.pos + delta;
        let Some((hit, after)) = trace(p.pos, to, p.velocity) else {
            p.pos = to;
            break;
        };
        p.pos = hit.pos;
        if hit.normal.z > 1 {
            p.pos.z += 1;
        }
        p.velocity = after;
        p.remainder = Point::default();
        let approach = -dot(delta, hit.normal);
        if approach <= 0 {
            break;
        }
        let unused = dot(hit.pos - to, hit.normal).clamp(0, approach);
        time = time * unused / approach;
        delta = integrate(scale(p.velocity, time, SUBPIXEL.into()), &mut p.remainder);
    }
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
    let map = map.into();
    let ticks = if weapon == Weapon::Smoke {
        SMOKE_FUSE
    } else {
        GRENADE_FUSE
    };
    let mut p = Projectile {
        pos: from,
        weapon,
        velocity: throw_velocity(aim - from, momentum),
        ..Projectile::default()
    };
    let mut forecast = None;
    for ahead in 0..ticks {
        let current = map.projected(forecast.as_ref(), ahead);
        if resting(current, &p) {
            break;
        }
        toss_step(&mut p, |a, b, velocity| {
            let current = map.projected(forecast.as_ref(), ahead);
            let (hit, after, impact) = surface_hit(current, a, b, velocity)?;
            if let Some(impact) = impact {
                if let Some(id) = impact.part {
                    let state = forecast
                        .get_or_insert_with(|| map.damage_state().cloned().unwrap_or_default());
                    state.harm(&map, id, impact.energy);
                }
            }
            Some((hit, after))
        });
    }
    p.pos
}

impl Combat {
    fn grenade(&self, frame: &mut Frame, p: &mut Projectile) -> bool {
        let resting = resting(frame.terrain(), p);
        if p.expires <= frame.tick
            || (p.weapon == Weapon::Smoke
                && resting
                && frame.tick >= p.expires.saturating_sub(SMOKE_FUSE - GRENADE_FUSE))
        {
            self.explode(frame, p);
            return false;
        }
        if resting {
            return true;
        }

        let owner = p.owner;
        toss_step(p, |from, to, velocity| {
            let hit = self.trace::<GRENADE_RADIUS>(frame, owner, from, to, 0)?;
            let response = match hit.target {
                Target::Wall => {
                    let (hit, after, impact) = surface_hit(frame.terrain(), from, to, velocity)?;
                    if let Some(impact) = impact {
                        destruction::record_impact(frame, impact);
                    }
                    return Some((hit, after));
                }
                Target::Light(i) => {
                    break_light(frame, i);
                    100
                }
                Target::Player(_) => BODY_ELASTICITY,
            };
            let surface = Response {
                bounce: response,
                slide: response,
            };
            Some((hit, rebound(velocity, hit, surface)))
        });
        true
    }

    fn mine(&self, frame: &mut Frame, p: &mut Projectile) -> bool {
        let support = frame.terrain().floor(p.pos) + 1;
        if p.pos.z > support {
            p.velocity.z -= GRENADE_GRAVITY;
            p.pos.z = (p.pos.z + integrate(p.velocity, &mut p.remainder).z).max(support);
            if p.pos.z == support {
                p.velocity.z = 0;
                p.remainder.z = 0;
            }
        }
        if frame.tick >= p.expires {
            self.explode(frame, p);
            return false;
        }
        if armed(p, frame.tick) {
            let nearby = self
                .history
                .back()
                .unwrap()
                .actors
                .nearby(p.pos, MINE_PROXIMITY);
            let triggered = indices(nearby).any(|i| {
                let actor = &frame.players[i];
                actor.alive()
                    && actor.pos.distance_squared(p.pos) < i64::from(MINE_PROXIMITY).pow(2)
                    && frame.terrain().clear(p.pos, aim_at(actor))
            });
            if triggered {
                self.explode(frame, p);
                return false;
            }
        }
        true
    }
}

fn flash_exposure(frame: &Frame, from: Point, eye: Point) -> i32 {
    let map = frame.terrain();
    if map.clear(from, eye) {
        return 6;
    }
    let towards = eye - from;
    let side = normalized(Point::new(-towards.y, towards.x, 0), 42);
    let above = from + Point::new(0, 0, 8);
    [from + Point::new(0, 0, 32), above + side, above - side]
        .into_iter()
        .filter(|&via| map.clear(from, via) && map.clear(via, eye))
        .count() as i32
}

fn flash(frame: &mut Frame, origin: Point, victim: usize) {
    let actor = &frame.players[victim];
    let eye = aim_at(actor);
    let distance = eye.distance_squared(origin).isqrt() as i32;
    if distance >= FLASH_RADIUS {
        return;
    }
    let exposure = flash_exposure(frame, origin, eye);
    if exposure == 0 {
        return;
    }
    let alignment = dot(
        normalized(actor.aim - eye, 100),
        normalized(origin - eye, 100),
    );
    let sensitivity = match alignment {
        6000.. => 10,
        3000.. => 7,
        -2000.. => 4,
        _ => 2,
    };
    let ticks = FLASH_TICKS as i32 * (FLASH_RADIUS - distance) * exposure * sensitivity
        / (FLASH_RADIUS * 6 * 10);
    frame.players[victim].flash_until = actor.flash_until.max(frame.tick + ticks as u32);
}

pub fn blast_radius(weapon: Weapon) -> i32 {
    if weapon == Weapon::Flash {
        return FLASH_RADIUS;
    }
    tuning().weapons[weapon as usize]
        .blast
        .as_ref()
        .map_or(0, |b| b.radius)
}

pub const CHARGE_RADIUS: i32 = 420;

pub fn detonate_charge(frame: &mut Frame, pos: Point) {
    let origin = pos + Point::new(0, 0, 8);
    let occupants = (1 << frame.players.len()) - 1;
    explode(
        frame,
        origin,
        Weapon::Explosive,
        crate::arena::SOLO,
        CHARGE_RADIUS,
        200,
        occupants,
    );
}

impl Combat {
    fn explode(&self, frame: &mut Frame, p: &Projectile) {
        let radius = blast_radius(p.weapon);
        let nearby = self.history.back().unwrap().actors.nearby(p.pos, radius);
        let peak = tuning().weapons[p.weapon as usize]
            .blast
            .as_ref()
            .map_or(0, |b| b.damage);
        explode(frame, p.pos, p.weapon, p.owner, radius, peak, nearby);
    }
}

fn explode(
    frame: &mut Frame,
    pos: Point,
    weapon: Weapon,
    owner: u8,
    radius: i32,
    peak: i64,
    nearby: u128,
) {
    frame.events.push(Event::Blast { pos, weapon });
    if weapon == Weapon::Smoke {
        frame.smokes.push(Smoke {
            pos,
            expires: frame.tick + SMOKE_TICKS,
        });
        return;
    }
    let radius2 = i64::from(radius).pow(2);
    for i in indices(nearby) {
        let actor = &frame.players[i];
        if !actor.alive() {
            continue;
        }
        if weapon == Weapon::Flash {
            flash(frame, pos, i);
            continue;
        }
        let center = aim_at(actor);
        let d2 = pos.distance_squared(center);
        if d2 >= radius2 {
            continue;
        }
        let samples = [-10, 0, 10];
        let terrain = frame.terrain();
        let exposed: i64 = samples
            .into_iter()
            .map(|z| i64::from(terrain.transmission(pos, center + Point::new(0, 0, z), None)))
            .sum();
        let amount = peak * (radius2 - d2) * exposed / (radius2 * samples.len() as i64 * 100);
        if amount > 0 && (owner == actor.id || frame.player(owner).is_none_or(|a| !a.allied(actor)))
        {
            let force = amount * 8 * i64::from(SUBPIXEL) / i64::from(crate::arena::MAX_HEALTH);
            let mut impulse = normalized(center - pos, force as i32);
            impulse.z = impulse.z.saturating_add((force / 4) as i32);
            knockback(&mut frame.players[i], impulse);
            damage(frame, owner, i, weapon, amount as i16);
        }
    }
    if weapon != Weapon::Flash {
        let map = &*frame.level();
        for (i, light) in map.lights.iter().enumerate() {
            if pos.distance_squared(light.pos) <= radius2 && frame.terrain().clear(pos, light.pos) {
                break_light(frame, i);
            }
        }
        destruction::blast(frame, pos, radius, peak);
    }
}
