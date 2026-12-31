use super::destruction::{self, Impact, Terrain};
use super::{
    map::Map, steps::Stride, Actor, Command, Event, Frame, Point, Projectile, Smoke, Weapon, HZ,
};
use spatial::{indices, Partition, Positions};
use std::collections::VecDeque;

mod accuracy;
#[cfg(test)]
mod exposure;
#[cfg(test)]
mod jump_tests;
mod motion;
mod ordnance;
mod spatial;
#[cfg(test)]
mod tests;
mod trace;
mod tuning;
pub(super) use tuning::Tuning;

pub use accuracy::{accuracy, compensate, Accuracy, SLOPE_UNIT};
pub use ordnance::{
    armed, blast_radius, detonate_charge, throw_preview, ThrowPreview, CHARGE_RADIUS,
};
pub(super) use ordnance::{
    blast_damage, launch_velocity, predict_detonation, predict_throw, predict_throw_moving,
    BULLET_LIFETIME, BULLET_SPEED, PELLETS,
};
pub use trace::friendly_blocker;

pub const SMOKE_TICKS: u32 = 12 * HZ;
pub const SMOKE_RADIUS: i32 = 116;
const SMOKE_BLOOM: u32 = HZ / 2;
const SMOKE_INITIAL_RADIUS: i32 = 42;
const SMOKE_SIGHT_LIMIT: i32 = SMOKE_RADIUS * SUBPIXEL * 7 / 10;
pub const FLASH_TICKS: u32 = 3 * HZ;
pub const FLASH_RADIUS: i32 = 450;
pub const MAX_REWIND: u8 = (HZ / 5) as u8;
pub const SNIPER_RANGE: i32 = 2048;
pub const SUBPIXEL: i32 = 256;
pub const HEIGHT: i32 = 32;
pub const RADIUS: i32 = 13;
pub const LIGHT_RADIUS: i32 = 8;
pub const MINE_ARM_TICKS: u32 = 2 * HZ;
pub const MINE_PROXIMITY: i32 = 30;

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub struct Motion {
    recoil: u8,
    last_weapon: Weapon,
    fired: u32,
    landing: u32,
    last_jump: u32,
    jump_buffer: u32,
    jump_down: bool,
    airborne: bool,
    scoped: bool,
}

pub fn aim_at(actor: &Actor) -> Point {
    actor.pos + Point::new(0, 0, HEIGHT / 2)
}

pub const fn view_range(weapon: Weapon) -> i32 {
    match weapon {
        Weapon::Sniper => SNIPER_RANGE,
        _ => 1024,
    }
}

fn dot(a: Point, b: Point) -> i64 {
    i64::from(a.x) * i64::from(b.x)
        + i64::from(a.y) * i64::from(b.y)
        + i64::from(a.z) * i64::from(b.z)
}

fn scale(v: Point, ratio: i64, divisor: i64) -> Point {
    let component = |a| (i64::from(a) * ratio / divisor) as i32;
    Point::new(component(v.x), component(v.y), component(v.z))
}

fn normalized(v: Point, length: i32) -> Point {
    let accuracy = i64::from(SUBPIXEL);
    let magnitude = (dot(v, v) * accuracy.pow(2)).isqrt();
    if magnitude == 0 {
        return Point::default();
    }
    scale(v, i64::from(length) * accuracy, magnitude)
}

fn integrate(velocity: Point, remainder: &mut Point) -> Point {
    let accumulated = *remainder + velocity;
    let whole = scale(accumulated, 1, SUBPIXEL.into());
    *remainder = accumulated - scale(whole, SUBPIXEL.into(), 1);
    whole
}

pub fn obscured(frame: &Frame, from: Point, to: Point) -> bool {
    through_smoke(frame.terrain(), &frame.smokes, frame.tick, from, to)
}

pub fn smoke_radius(cloud: &Smoke, tick: u32) -> i32 {
    let remaining = cloud.expires.saturating_sub(tick);
    if remaining == 0 {
        return 0;
    }
    let age = SMOKE_TICKS.saturating_sub(remaining);
    let opening = SMOKE_BLOOM.saturating_sub(age);
    SMOKE_RADIUS
        - (SMOKE_RADIUS - SMOKE_INITIAL_RADIUS) * opening.pow(3) as i32 / SMOKE_BLOOM.pow(3) as i32
}

fn through_smoke(map: Terrain<'_>, clouds: &[Smoke], tick: u32, from: Point, to: Point) -> bool {
    if clouds.is_empty() {
        return false;
    }
    let direction = to - from;
    let length2 = dot(direction, direction);
    let mut covered = 0;
    clouds.iter().any(|cloud| {
        if cloud.pos.x < from.x.min(to.x) - SMOKE_RADIUS
            || cloud.pos.x > from.x.max(to.x) + SMOKE_RADIUS
            || cloud.pos.y < from.y.min(to.y) - SMOKE_RADIUS
            || cloud.pos.y > from.y.max(to.y) + SMOKE_RADIUS
        {
            return false;
        }
        let radius = smoke_radius(cloud, tick);
        if radius == 0 {
            return false;
        }
        let radius2 = i64::from(radius).pow(2);
        let center = cloud.pos + Point::new(0, 0, HEIGHT / 2);
        let offset = center - from;
        let clearance = dot(offset, offset) - radius2;
        if clearance < 0 && map.clear(cloud.pos, from)
            || to.distance_squared(center) < radius2 && map.clear(cloud.pos, to)
        {
            return true;
        }
        let along = dot(offset, direction);
        if along <= 0 || along >= length2 {
            return false;
        }
        let depth = i128::from(along).pow(2) - i128::from(clearance) * i128::from(length2);
        if depth <= 0 {
            return false;
        }
        let closest = |a: i32, b: i32| {
            let weighted = i64::from(a) * (length2 - along) + i64::from(b) * along;
            ((weighted + length2 / 2).div_euclid(length2)) as i32
        };
        let point = Point::new(
            closest(from.x, to.x),
            closest(from.y, to.y),
            closest(from.z, to.z),
        );
        if !map.clear(cloud.pos, point) {
            return false;
        }
        let chord2 = 4 * depth * i128::from(SUBPIXEL).pow(2) / i128::from(length2);
        covered += (chord2 as i64).isqrt() as i32;
        covered > SMOKE_SIGHT_LIMIT
    })
}

pub fn visible(frame: &Frame, from: Point, to: Point) -> bool {
    frame.terrain().potentially_visible(from, to) && unoccluded(frame, from, to)
}

pub(super) fn unoccluded(frame: &Frame, from: Point, to: Point) -> bool {
    !obscured(frame, from, to) && frame.terrain().clear(from, to)
}

pub fn body_target(frame: &Frame, eye: Point, center: Point) -> Option<Point> {
    if !frame.map().potentially_visible(eye, center) {
        return None;
    }
    exposed_body(frame, eye, center)
}

pub(super) fn exposed_body(frame: &Frame, eye: Point, center: Point) -> Option<Point> {
    body_sample(frame.terrain(), &frame.smokes, frame.tick, eye, center)
}

fn body_sample(
    terrain: Terrain<'_>,
    smoke: &[Smoke],
    tick: u32,
    eye: Point,
    center: Point,
) -> Option<Point> {
    const INSET: i32 = 2;
    let span = Point::new(0, 0, HEIGHT / 2 - INSET);
    let mut visible = terrain.sight(eye);
    let mut clear = |&at: &Point| visible(at) && !through_smoke(terrain, smoke, tick, eye, at);
    if let Some(point) = [center, center + span, center - span]
        .into_iter()
        .find(&mut clear)
    {
        return Some(point);
    }
    let view = center - eye;
    if view.x == 0 && view.y == 0 {
        return None;
    }
    let shoulder = normalized(Point::new(view.y, -view.x, 0), RADIUS - INSET);
    [center + shoulder, center - shoulder]
        .into_iter()
        .find(clear)
}

#[derive(Clone, Debug, Default)]
pub struct Combat {
    map: Option<u8>,
    lamps: Partition<u64>,
    bodies: Partition<u128>,
    strides: Vec<Stride>,
    history: VecDeque<Positions>,
}

pub fn fire_interval(weapon: Weapon) -> u32 {
    super::content::tuning().weapons[weapon as usize].fire_ticks
}

pub fn throw_range() -> i32 {
    let grenade = &super::content::tuning().grenade;
    (grenade.speed * grenade.max_flight_ticks as i32 / SUBPIXEL).max(1)
}

pub fn spawn_ammo() -> [u8; Weapon::ALL.len()] {
    super::content::tuning().ammo
}

pub fn pistol_reload() -> u32 {
    super::content::tuning().weapons[Weapon::Pistol as usize].reload_ticks
}

pub fn dash_cooldown() -> u32 {
    super::content::tuning().movement.dash_cooldown_ticks
}

pub fn dash_ticks() -> u32 {
    super::content::tuning().movement.dash_ticks
}

pub(super) fn gravity() -> i32 {
    super::content::tuning().movement.gravity
}

pub(super) fn run_speed() -> i32 {
    super::content::tuning().movement.run_speed
}

fn equip(actor: &mut Actor, selected: Option<Weapon>) {
    if let Some(weapon) = selected {
        if weapon == Weapon::Pistol || actor.ammo[weapon as usize] > 0 {
            actor.weapon = weapon;
        }
    }
}

#[derive(Default)]
pub(super) struct Movement {
    dashed: bool,
    push: Option<motion::Push>,
    pub(super) kicks: Vec<(usize, Point)>,
    pub(super) impacts: Vec<Impact>,
    pub(super) portal_entry: Option<Point>,
}

fn prepare(frame: &Frame, actor: &mut Actor, cmd: Command, nearby: u128) -> Movement {
    if actor.reload_ready > 0 && frame.tick >= actor.reload_ready {
        actor.ammo[Weapon::Pistol as usize] = spawn_ammo()[Weapon::Pistol as usize];
        actor.reload_ready = 0;
    }
    let busy = frame.objectives.bomb.user == Some(actor.id);
    if !busy {
        equip(actor, cmd.weapon);
        if actor.ammo[actor.weapon as usize] == 0 && frame.tick >= actor.fire_ready {
            actor.weapon = Weapon::Pistol;
        }
    }
    actor.motion.scoped = !busy && cmd.scoped && actor.weapon == Weapon::Sniper;
    let start = actor.pos;
    let (dashed, incoming, push) = motion::advance(frame, actor, cmd, nearby, busy);
    let impacts = destruction::dash(
        frame,
        actor,
        incoming,
        super::content::tuning().movement.dash_speed,
    );
    let entrance = actor.pos;
    let kicks = if frame.tick < actor.dash_until {
        Projectile::kicks(frame, start, entrance)
    } else {
        Vec::new()
    };
    let teleported = super::interactions::teleport(frame, actor, start);
    if teleported {
        actor.aim = actor.aim + (actor.pos - entrance);
        actor.motion.airborne = actor.pos.z > frame.terrain().support(actor.pos);
        actor.motion.landing = 0;
        actor.motion.jump_buffer = 0;
    }
    Movement {
        dashed,
        push,
        kicks,
        impacts,
        portal_entry: teleported.then_some(entrance),
    }
}

fn trigger(frame: &Frame, actor: &mut Actor, cmd: Command) -> bool {
    if !cmd.fire || frame.tick < actor.fire_ready || frame.objectives.bomb.user == Some(actor.id) {
        return false;
    }
    let ammo = &mut actor.ammo[actor.weapon as usize];
    if *ammo == 0 {
        return false;
    }
    if actor.weapon == Weapon::Mine && actor.pos.z > frame.terrain().support(actor.pos) {
        return false;
    }
    if actor.weapon == Weapon::Detonator {
        let mut mines = frame
            .ordnance
            .iter()
            .filter(|mine| mine.owner == actor.id && mine.weapon == Weapon::Mine);
        if !mines.clone().any(|mine| ordnance::armed(mine, frame.tick)) {
            return false;
        }
        if mines.all(|mine| ordnance::armed(mine, frame.tick)) {
            *ammo -= 1;
        }
    } else {
        *ammo -= 1;
    }
    actor.fire_ready = frame.tick + fire_interval(actor.weapon);
    if actor.weapon == Weapon::Pistol && *ammo == 0 {
        actor.reload_ready = frame.tick + pistol_reload();
    }
    true
}

impl Combat {
    pub(super) fn ready(frame: &mut Frame, commands: &[Command]) {
        for (actor, cmd) in frame.players.iter_mut().zip(commands) {
            if actor.alive() {
                equip(actor, cmd.weapon);
                actor.motion.scoped = cmd.scoped && actor.weapon == Weapon::Sniper;
                motion::face(actor, cmd.aim);
            }
        }
    }

    pub fn predict(frame: &Frame, actor: &mut Actor, cmd: Command) {
        Self::predict_contacts(frame, actor, cmd);
    }

    pub(super) fn predict_contacts(frame: &Frame, actor: &mut Actor, cmd: Command) -> Movement {
        if !actor.alive() {
            return Movement::default();
        }
        let movement = prepare(frame, actor, cmd, (1 << frame.players.len()) - 1);
        if trigger(frame, actor, cmd) {
            accuracy::fired(frame.tick, actor);
        }
        movement
    }

    fn record(&mut self, frame: &Frame) {
        if self.map != Some(frame.map) {
            self.map = Some(frame.map);
            self.lamps.lamps(frame.map());
            self.history.clear();
        }
        if self
            .history
            .back()
            .is_some_and(|last| last.tick + 1 != frame.tick)
        {
            self.history.clear();
        }
        let mut current = if self.history.len() > usize::from(MAX_REWIND) {
            self.history.pop_front().unwrap()
        } else {
            Positions::default()
        };
        current.record(frame, self.history.back());
        self.history.push_back(current);
    }
    pub fn step(&mut self, frame: &mut Frame, commands: &[Command]) {
        frame.smokes.retain(|smoke| smoke.expires > frame.tick);
        self.bodies.fill(&frame.players);
        self.strides.resize(frame.players.len(), Stride::default());
        let speed = &super::content::tuning().movement;
        let mut pushes = [Point::default(); super::MAX_PLAYERS];
        let stride = (speed.dash_speed.max(speed.max_knockback) + SUBPIXEL - 1) / SUBPIXEL;
        let command = |i| commands.get(i).copied().unwrap_or_default();
        for i in 0..frame.players.len() {
            if !frame.players[i].alive() {
                continue;
            }
            let mut player = std::mem::take(&mut frame.players[i]);
            let start = player.pos;
            let fraction = player.remainder;
            let vertical_speed = player.velocity.z;
            let nearby = self.bodies.nearby(player.pos, 2 * stride + HEIGHT);
            let movement = prepare(frame, &mut player, command(i), nearby);
            if let Some(push) = movement.push {
                pushes[push.target] = pushes[push.target] + push.impulse;
            }
            for (index, velocity) in movement.kicks {
                frame.ordnance[index].velocity = velocity;
            }
            if movement.dashed {
                frame.events.push(Event::Dash { player: player.id });
            }
            for hit in movement.impacts {
                destruction::record_impact(frame, hit);
            }
            if let Some(pos) = movement.portal_entry {
                frame.events.push(Event::Portal { pos });
                frame.events.push(Event::Portal { pos: player.pos });
                self.strides[i] = Stride::default();
                self.bodies.add(&player);
            } else if let Some(step) = self.strides[i].advance(
                frame.terrain(),
                frame.tick,
                start,
                fraction,
                vertical_speed,
                &player,
            ) {
                frame.events.push(Event::Step {
                    player: player.id,
                    step,
                });
            }
            frame.players[i] = player;
        }
        for (actor, impulse) in frame.players.iter_mut().zip(pushes) {
            if impulse != Point::default() {
                motion::knockback(actor, impulse);
            }
        }
        destruction::settle(frame, None);
        self.record(frame);
        for i in 0..frame.players.len() {
            let cmd = command(i);
            if !cmd.fire || !frame.players[i].alive() {
                continue;
            }
            let mut player = std::mem::take(&mut frame.players[i]);
            let fired = trigger(frame, &mut player, cmd);
            frame.players[i] = player;
            if fired {
                self.shoot(frame, i, cmd.rewind);
                accuracy::fired(frame.tick, &mut frame.players[i]);
            }
        }
        super::interactions::tick(frame);
        self.advance_ordnance(frame);
        self.history.back_mut().unwrap().record_view(frame);
    }
}

fn break_light(frame: &mut Frame, index: usize) {
    let light = 1 << index;
    if frame.broken_lights & light == 0 {
        frame.broken_lights |= light;
        frame.events.push(Event::Light { index: index as u8 });
    }
}

pub(super) fn crush(frame: &mut Frame, victim: usize, impulse: Point, amount: i16) {
    motion::knockback(&mut frame.players[victim], impulse);
    damage(
        frame,
        destruction::COLLAPSE,
        victim,
        Weapon::Detonator,
        amount,
    );
}

fn damage(frame: &mut Frame, owner: u8, victim: usize, weapon: Weapon, amount: i16) {
    let target = &frame.players[victim];
    if !target.alive() || amount <= 0 {
        return;
    }
    if owner != target.id
        && frame
            .player(owner)
            .is_some_and(|shooter| shooter.allied(target))
    {
        return;
    }
    let player = &mut frame.players[victim];
    let actual = player.hp.min(amount);
    player.hp -= actual;
    frame.events.push(Event::Hit {
        player: owner,
        victim: player.id,
        damage: actual as u8,
    });
    if let Some(gun) = &super::content::tuning().weapons[weapon as usize].gun {
        let full = i64::from(gun.damage);
        let loss = gun.tagging_percent * i64::from(actual).min(full);
        let velocity = scale(player.velocity, 100 * full - loss, 100 * full);
        player.velocity.x = velocity.x;
        player.velocity.y = velocity.y;
    }
    if player.hp == 0 {
        player.velocity = Point::default();
        player.dash_until = 0;
        frame.events.push(Event::Kill {
            killer: owner,
            victim: player.id,
            weapon,
        });
    }
}
