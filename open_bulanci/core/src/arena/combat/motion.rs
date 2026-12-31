use super::{
    dot, indices, integrate, normalized, scale, Actor, Command, Frame, Point, Weapon, HEIGHT,
    RADIUS, SUBPIXEL,
};

use crate::arena::content::tuning;
const CONTACT: i32 = 2 * RADIUS;
const STEP: i32 = RADIUS / 2;
const MAX_CONTACTS: usize = 4;
const SPEED_TOLERANCE: i32 = 2;

#[cfg(test)]
#[path = "physics_tests.rs"]
mod physics_tests;

pub(super) fn surface_speed(velocity: Point) -> i32 {
    let physics = &tuning().movement;
    let speed = (i64::from(velocity.x).pow(2) + i64::from(velocity.y).pow(2)).isqrt() as i32;
    if speed == 0 {
        return 0;
    }
    let close = |cap: i32| (cap - SPEED_TOLERANCE..=cap).contains(&speed);
    if close(physics.run_speed) {
        physics.run_speed
    } else if close(physics.sniper_speed) {
        physics.sniper_speed
    } else if close(physics.walk_speed) {
        physics.walk_speed
    } else {
        speed
    }
}

pub(super) fn limit_speed(velocity: Point, limit: i32) -> Point {
    let length2 = dot(velocity, velocity);
    if length2 <= i64::from(limit).pow(2) {
        return velocity;
    }
    let length = (length2 - 1).isqrt() + 1;
    scale(velocity, limit.into(), length)
}

pub(super) fn knockback(actor: &mut Actor, impulse: Point) {
    let physics = &tuning().movement;
    let velocity = actor.velocity + impulse;
    actor.velocity = limit_speed(Point::new(velocity.x, velocity.y, 0), physics.max_knockback);
    actor.velocity.z = velocity.z.clamp(-physics.terminal_speed, physics.max_lift);
    actor.motion.airborne |= actor.velocity.z > 0;
    actor.dash_until = 0;
}

fn walk_velocity(frame: &Frame, actor: &Actor, wish: Point, grounded: bool, walk: bool) -> Point {
    let physics = &tuning().movement;
    let mut velocity = Point::new(actor.velocity.x, actor.velocity.y, 0);
    let speed = dot(velocity, velocity).isqrt() as i32;
    if grounded && speed > 0 {
        let terrain = frame.terrain();
        let surface = terrain.ground_material(actor.pos).unwrap_or(terrain.ground);
        let friction = i32::from(terrain.surface(surface).friction);
        let reduced = (speed - physics.stop_acceleration * (100 + friction) / 200).max(0);
        velocity = scale(velocity, reduced.into(), speed.into());
    }
    let top = if walk {
        physics.walk_speed
    } else if actor.weapon == Weapon::Sniper {
        physics.sniper_speed
    } else {
        physics.run_speed
    };
    let unit = if wish.x.abs().max(wish.y.abs()) > 1 {
        SUBPIXEL * SUBPIXEL
    } else {
        SUBPIXEL
    };
    let direction = normalized(wish, unit);
    let forward = (dot(velocity, direction) / i64::from(unit)) as i32;
    let remaining = dot(velocity, velocity).isqrt() as i32;
    let (added, limit) = if grounded {
        if forward < 0 && remaining <= physics.ground_acceleration && remaining + forward <= 2 {
            return Point::default();
        }
        let push = (top - forward).clamp(0, physics.ground_acceleration);
        (push, remaining.max(top))
    } else {
        let push = (physics.air_strafe_speed - forward).clamp(0, physics.air_acceleration);
        let drag = (remaining - physics.run_speed).max(0) / 10;
        (push, (remaining - drag).max(top))
    };
    velocity = velocity + scale(direction, added.into(), unit.into());
    limit_speed(velocity, limit)
}

fn horizontal_distance(a: Point, b: Point) -> i32 {
    (a.x - b.x).pow(2) + (a.y - b.y).pow(2)
}

pub(super) struct Push {
    pub target: usize,
    pub impulse: Point,
}

fn blocker(players: &[Actor], nearby: u128, from: Point, to: Point) -> Option<usize> {
    indices(nearby).find_map(|i| {
        let other = &players[i];
        if !other.alive() || !other.visible || (other.pos.z - to.z).abs() >= HEIGHT {
            return None;
        }
        let distance = horizontal_distance(to, other.pos);
        let stacked = (other.pos.z - from.z).abs() >= HEIGHT;
        (distance < CONTACT.pow(2) && (stacked || distance < horizontal_distance(from, other.pos)))
            .then_some(i)
    })
}

fn support(frame: &Frame, nearby: u128, pos: Point) -> i32 {
    let mut floor = frame.terrain().support(pos);
    for i in indices(nearby) {
        let player = &frame.players[i];
        let head = player.pos.z + HEIGHT;
        if head <= pos.z
            && head > floor
            && player.alive()
            && player.visible
            && horizontal_distance(pos, player.pos) < CONTACT.pow(2)
        {
            floor = head;
        }
    }
    floor
}

fn ceiling(frame: &Frame, nearby: u128, pos: Point) -> i32 {
    let mut ceiling = frame.terrain().ceiling(pos);
    for i in indices(nearby) {
        let player = &frame.players[i];
        if player.pos.z >= pos.z + HEIGHT
            && player.pos.z < ceiling
            && player.alive()
            && player.visible
            && horizontal_distance(pos, player.pos) < CONTACT.pow(2)
        {
            ceiling = player.pos.z;
        }
    }
    ceiling
}

fn slide(
    frame: &Frame,
    nearby: u128,
    actor: &mut Actor,
    movement: Point,
    grounded: bool,
) -> (Point, Option<Push>) {
    let mut push = None;
    let map = frame.terrain();
    let mut pos = actor.pos;
    let mut left = Point::new(movement.x, movement.y, 0);
    let mut contacts = 0;
    while left != Point::default() && contacts < MAX_CONTACTS {
        let span = left.x.abs().max(left.y.abs());
        let parts = (span + STEP - 1) / STEP;
        let delta = scale(left, 1, parts.into());
        let next = map.move_hull(pos, delta.x, delta.y, grounded);
        if next.x - pos.x != delta.x {
            actor.velocity.x = 0;
            left.x = next.x - pos.x;
        }
        if next.y - pos.y != delta.y {
            actor.velocity.y = 0;
            left.y = next.y - pos.y;
        }
        let Some(target) = blocker(&frame.players, nearby, pos, next) else {
            left.x -= next.x - pos.x;
            left.y -= next.y - pos.y;
            pos = next;
            continue;
        };
        contacts += 1;
        let length = (next.x - pos.x).abs().max((next.y - pos.y).abs());
        for i in (1..length).rev() {
            let partial = scale(next - pos, i.into(), length.into());
            let safe = map.move_hull(pos, partial.x, partial.y, grounded);
            if blocker(&frame.players, nearby, pos, safe).is_none() {
                left.x -= safe.x - pos.x;
                left.y -= safe.y - pos.y;
                pos = safe;
                break;
            }
        }
        let other = &frame.players[target];
        let normal = Point::new(pos.x - other.pos.x, pos.y - other.pos.y, 0);
        if dot(left, normal) >= 0 {
            actor.velocity.x = 0;
            actor.velocity.y = 0;
            break;
        }
        if push.is_none() && frame.tick < actor.dash_until && !actor.allied(other) {
            let speed = dot(actor.velocity, normal);
            let closing = dot(actor.velocity - other.velocity, normal).max(speed);
            if closing < 0 {
                let fraction = tuning().movement.dash_transfer_percent;
                let impulse = scale(normal, closing * fraction, 100 * dot(normal, normal));
                push = Some(Push { target, impulse });
            }
        }
        let tangent = Point::new(-normal.y, normal.x, 0);
        let clip = |v| scale(tangent, dot(v, tangent), dot(tangent, tangent));
        let velocity = clip(actor.velocity);
        actor.velocity.x = velocity.x;
        actor.velocity.y = velocity.y;
        left = clip(left);
    }
    (pos, push)
}

pub(super) fn face(actor: &mut Actor, aim: Point) {
    if aim != Point::default() {
        actor.aim = Point::new(
            aim.x.clamp(-16_384, 16_384),
            aim.y.clamp(-16_384, 16_384),
            aim.z.clamp(-16_384, 16_384),
        );
    }
}

pub(super) fn advance(
    frame: &Frame,
    actor: &mut Actor,
    cmd: Command,
    nearby: u128,
    busy: bool,
) -> (bool, Point, Option<Push>) {
    let physics = &tuning().movement;
    let nearby = nearby & !(1 << actor.id);
    let from = actor.pos;
    let grounded = actor.velocity.z <= 0 && from.z <= support(frame, nearby, from);
    let wish = Point::new(cmd.mx.into(), cmd.my.into(), 0);
    face(actor, cmd.aim);
    let mut dashed = false;
    let horizontal = if busy {
        walk_velocity(frame, actor, Point::default(), grounded, true)
    } else if frame.tick < actor.dash_until {
        actor.velocity
    } else if grounded && cmd.dash && frame.tick >= actor.dash_ready {
        let mut direction = wish;
        if direction == Point::default() {
            direction = Point::new(actor.aim.x - from.x, actor.aim.y - from.y, 0);
        }
        if direction != Point::default() {
            actor.dash_ready = frame.tick + physics.dash_cooldown_ticks;
            actor.dash_until = frame.tick + physics.dash_ticks;
            dashed = true;
        }
        let speed = physics.dash_speed;
        limit_speed(normalized(direction, speed), speed)
    } else {
        if actor.dash_until != 0 && actor.dash_until == frame.tick {
            actor.velocity.x = 0;
            actor.velocity.y = 0;
        }
        walk_velocity(frame, actor, wish, grounded, cmd.walk)
    };
    actor.velocity.x = horizontal.x;
    actor.velocity.y = horizontal.y;
    let motion = &mut actor.motion;
    let can_jump = !busy && frame.tick >= actor.dash_until;
    let pressed = can_jump && cmd.jump && !motion.jump_down;
    motion.jump_down = can_jump && cmd.jump;
    if !can_jump || frame.tick > motion.jump_buffer {
        motion.jump_buffer = 0;
    }
    if !grounded && pressed && actor.velocity.z < 0 {
        motion.jump_buffer = frame.tick + physics.jump_buffer_ticks;
    }
    let jump = grounded && (pressed || motion.jump_buffer != 0);
    if grounded {
        actor.velocity.z = 0;
        if jump {
            let rested = motion.last_jump == 0
                || frame.tick.saturating_sub(motion.last_jump) >= physics.jump_recovery_ticks;
            let running = !cmd.walk
                && dot(horizontal, horizontal)
                    >= i64::from(physics.run_speed - SPEED_TOLERANCE).pow(2);
            actor.velocity.z = if !rested {
                physics.jump_speed - SUBPIXEL
            } else if running {
                physics.running_jump_speed
            } else {
                physics.jump_speed
            };
            motion.jump_buffer = 0;
            motion.last_jump = frame.tick;
        }
        actor.remainder.z = 0;
    }
    let airborne = !grounded || jump;
    motion.airborne = airborne;
    if airborne {
        actor.velocity.z = (actor.velocity.z - physics.gravity / 2).max(-physics.terminal_speed);
    }
    let delta = integrate(actor.velocity, &mut actor.remainder);
    let (mut pos, push) = slide(frame, nearby, actor, delta, !airborne);
    if pos.x - from.x != delta.x || actor.velocity.x != horizontal.x {
        actor.remainder.x = 0;
    }
    if pos.y - from.y != delta.y || actor.velocity.y != horizontal.y {
        actor.remainder.y = 0;
    }
    if airborne {
        let rising = actor.velocity.z > 0;
        let limit = if rising {
            ceiling(frame, nearby, pos) - HEIGHT
        } else {
            support(frame, nearby, pos)
        };
        pos.z = if rising {
            (pos.z + delta.z).min(limit)
        } else {
            (pos.z + delta.z).max(limit)
        };
        if pos.z == limit {
            if !rising {
                let speed = -actor.velocity.z;
                actor.motion.airborne = false;
                if speed >= 3 * SUBPIXEL {
                    let penalty = (speed * 2 / SUBPIXEL) as u32;
                    actor.motion.landing = frame.tick + penalty.min(super::HZ / 4);
                }
            }
            actor.velocity.z = 0;
            actor.remainder.z = 0;
        } else {
            actor.velocity.z =
                (actor.velocity.z - physics.gravity / 2).max(-physics.terminal_speed);
        }
    } else if pos.z > 0 && pos.z > support(frame, nearby, pos) {
        actor.motion.airborne = true;
    }
    if cmd.aim == Point::default() {
        actor.aim = actor.aim + (pos - from);
    }
    actor.pos = pos;
    (dashed, horizontal, push)
}
