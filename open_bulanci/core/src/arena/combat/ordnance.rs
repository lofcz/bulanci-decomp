use super::motion::{knockback, limit_speed};
use super::trace::{Hit, Target};
use super::{
    aim_at, break_light, damage, dot, indices, integrate, normalized, scale, Combat, Event, Frame,
    Point, Projectile, Smoke, Weapon, FLASH_RADIUS, FLASH_TICKS, HZ, MINE_ARM_TICKS,
    MINE_PROXIMITY, SMOKE_TICKS, SNIPER_RANGE, SUBPIXEL,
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
pub(super) const GRENADE_RADIUS: i32 = 2;

mod throws;
use throws::throw_velocity;
pub(crate) use throws::{predict_detonation, predict_throw, predict_throw_moving};
pub use throws::{throw_preview, ThrowPreview};

pub fn armed(mine: &Projectile, tick: u32) -> bool {
    mine.mine_arm_ticks_left(tick) == 0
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
    fn enters_next_step(&self, terrain: Terrain<'_>, from: Point) -> bool {
        let mut remainder = self.remainder;
        let next = self.pos + integrate(self.velocity, &mut remainder);
        let Some(ahead) = terrain.contact(self.pos, next) else {
            return false;
        };
        ahead.hit.pos == self.pos
            && terrain
                .contact(from, self.pos)
                .is_some_and(|entry| entry.solid == ahead.solid && entry.part == ahead.part)
    }

    pub fn mine_age_ticks(&self, tick: u32) -> u32 {
        tick.saturating_sub(self.expires.saturating_sub(MINE_LIFETIME))
    }

    pub fn mine_arm_ticks_left(&self, tick: u32) -> u32 {
        MINE_ARM_TICKS.saturating_sub(self.mine_age_ticks(tick))
    }

    pub(in crate::arena) fn map_mine(id: u32, pos: Point, start: u32) -> Self {
        Self {
            id,
            owner: crate::arena::MAX_PLAYERS as u8,
            weapon: Weapon::Mine,
            pos: pos + Point::new(0, 0, 1),
            expires: start.saturating_add(MINE_LIFETIME),
            ..Self::default()
        }
    }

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
            let aim = to;
            to = from + normalized(aim - from, SNIPER_RANGE);
            let trace = if from.distance_squared(aim) < i64::from(SNIPER_RANGE).pow(2) {
                self.impact(frame, player, from, aim, rewind)
                    .or_else(|| self.impact(frame, player, aim, to, rewind))
            } else {
                self.impact(frame, player, from, to, rewind)
            };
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
            Weapon::Flash | Weapon::Explosive | Weapon::Smoke => tuning().grenade.lifetime(weapon),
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
        for i in 0..frame.ordnance.len() {
            let mut p = frame.ordnance[i];
            let active = match p.weapon {
                Weapon::Flash | Weapon::Smoke | Weapon::Explosive => self.grenade(frame, &mut p),
                Weapon::Mine => self.mine(frame, &mut p),
                _ => self.bullet(frame, &mut p),
            };
            if !active {
                p.expires = frame.tick;
            }
            frame.ordnance[i] = p;
        }
        frame.ordnance.retain(|p| p.expires > frame.tick);
        crate::arena::interactions::mines::tick(self, frame, MINE_PROXIMITY);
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
                Target::Patrol(i) => {
                    if energy > 0 {
                        frame.interactions.patrols[i].hit(frame.tick, to - origin);
                    }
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
            if p.weapon != Weapon::Sniper
                && contact.pos == to
                && p.enters_next_step(frame.terrain(), origin)
            {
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

impl Combat {
    fn mine(&self, frame: &mut Frame, p: &mut Projectile) -> bool {
        let support = frame.terrain().floor(p.pos) + 1;
        if p.pos.z > support {
            p.velocity.z -= tuning().grenade.gravity;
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
            let triggered = frame.interactions.patrols.iter().any(|v| {
                v.alive()
                    && v.pos.distance_squared(p.pos) < i64::from(MINE_PROXIMITY).pow(2)
                    && frame.terrain().clear(p.pos, v.center())
            }) || indices(nearby).any(|i| {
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
    pub(in crate::arena) fn explode(&self, frame: &mut Frame, p: &Projectile) {
        let radius = blast_radius(p.weapon);
        let nearby = self.history.back().unwrap().actors.nearby(p.pos, radius);
        let peak = tuning().weapons[p.weapon as usize]
            .blast
            .as_ref()
            .map_or(0, |b| b.damage);
        explode(frame, p.pos, p.weapon, p.owner, radius, peak, nearby);
    }
}

pub(crate) fn blast_damage(
    terrain: Terrain<'_>,
    pos: Point,
    weapon: Weapon,
    center: Point,
    aim: Point,
) -> i64 {
    let Some(blast) = &tuning().weapons[weapon as usize].blast else {
        return 0;
    };
    damage_at(terrain, pos, center, aim, blast.radius, blast.damage)
}

fn damage_at(
    terrain: Terrain<'_>,
    pos: Point,
    center: Point,
    aim: Point,
    radius: i32,
    peak: i64,
) -> i64 {
    let radius2 = i64::from(radius).pow(2);
    let distance2 = pos.distance_squared(center);
    if distance2 >= radius2 {
        return 0;
    }
    let exposure = blast_exposure(terrain, pos, center, aim);
    peak * (radius2 - distance2) * exposure / (radius2 * 10 * 100)
}

pub(crate) fn blast_exposure(
    terrain: Terrain<'_>,
    source: Point,
    center: Point,
    aim: Point,
) -> i64 {
    let up = Point::new(0, 0, super::HEIGHT / 2 - 1);
    let facing = aim - center;
    let side = if facing.x == 0 && facing.y == 0 {
        Point::new(0, super::RADIUS - 1, 0)
    } else {
        normalized(Point::new(-facing.y, facing.x, 0), super::RADIUS - 1)
    };
    [
        (center, 4),
        (center + up, 2),
        (center - up, 2),
        (center + side, 1),
        (center - side, 1),
    ]
    .into_iter()
    .map(|(point, weight)| i64::from(terrain.transmission(source, point, None)) * weight)
    .sum()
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
        let amount = damage_at(frame.terrain(), pos, center, actor.aim, radius, peak);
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
        for i in 0..frame.interactions.patrols.len() {
            let patrol = frame.interactions.patrols[i];
            let center = patrol.center();
            if patrol.alive() && damage_at(frame.terrain(), pos, center, center, radius, peak) > 0 {
                frame.interactions.patrols[i].hit(frame.tick, center - pos);
            }
        }
        let map = &*frame.level();
        for (i, light) in map.lights.iter().enumerate() {
            if pos.distance_squared(light.pos) <= radius2 && frame.terrain().clear(pos, light.pos) {
                break_light(frame, i);
            }
        }
        crate::arena::interactions::mines::blast(frame, pos, radius);
        destruction::blast(frame, pos, radius, peak);
    }
}
