use super::{
    dot, indices, integrate, normalized, scale, Actor, Command, Frame, Point, Weapon,
    DASH_COOLDOWN, DASH_TICKS, HEIGHT, RADIUS, SUBPIXEL,
};

pub(super) const DASH_SPEED: i32 = 16;
pub(super) const RUN_SPEED: i32 = 4;
const WALK_SPEED: i32 = RUN_SPEED / 2;
const SNIPER_SPEED: i32 = 3;
const STOP_ACCELERATION: i32 = SUBPIXEL;
const GROUND_ACCELERATION: i32 = 2 * SUBPIXEL;
const AIR_ACCELERATION: i32 = SUBPIXEL / 4;
const GRAVITY: i32 = SUBPIXEL / 2;
const JUMP_SPEED: i32 = 5 * SUBPIXEL;
const TERMINAL_SPEED: i32 = 14 * SUBPIXEL;
const CONTACT: i32 = 2 * RADIUS;
const STEP: i32 = RADIUS / 2;

fn walk_velocity(actor: &Actor, wish: Point, grounded: bool, walk: bool) -> Point {
    let mut velocity = Point::new(actor.velocity.x, actor.velocity.y, 0);
    let speed = dot(velocity, velocity).isqrt() as i32;
    if grounded && speed > 0 {
        let reduced = (speed - STOP_ACCELERATION).max(0);
        velocity = scale(velocity, reduced.into(), speed.into());
    }
    let top = if walk {
        WALK_SPEED
    } else if actor.weapon == Weapon::Sniper {
        SNIPER_SPEED
    } else {
        RUN_SPEED
    } * SUBPIXEL;
    let direction = normalized(wish, SUBPIXEL);
    let forward = (dot(velocity, direction) / i64::from(SUBPIXEL)) as i32;
    let acceleration = if grounded {
        GROUND_ACCELERATION
    } else {
        AIR_ACCELERATION
    };
    let added = (top - forward).clamp(0, acceleration);
    velocity = velocity + scale(direction, added.into(), SUBPIXEL.into());
    if dot(velocity, velocity) > i64::from(top).pow(2) {
        velocity = normalized(velocity, top);
    }
    velocity
}

fn horizontal_distance(a: Point, b: Point) -> i32 {
    (a.x - b.x).pow(2) + (a.y - b.y).pow(2)
}

fn blocked(players: &[Actor], nearby: u128, from: Point, to: Point) -> bool {
    indices(nearby).any(|i| {
        let other = &players[i];
        if !other.alive() || !other.visible || (other.pos.z - to.z).abs() >= HEIGHT {
            return false;
        }
        let distance = horizontal_distance(to, other.pos);
        distance < CONTACT.pow(2) && distance < horizontal_distance(from, other.pos)
    })
}

fn support(frame: &Frame, nearby: u128, pos: Point) -> i32 {
    let mut floor = frame.map().support(pos);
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
    let mut ceiling = frame.map().ceiling(pos);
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

fn slide(frame: &Frame, nearby: u128, from: Point, movement: Point, grounded: bool) -> Point {
    let map = frame.map();
    let mut pos = from;
    let distance = movement.x.abs().max(movement.y.abs());
    let steps = (distance + STEP - 1) / STEP;
    let mut previous = Point::default();
    for step in 1..=steps {
        let total = scale(movement, step.into(), steps.into());
        let delta = total - previous;
        previous = total;
        let next = map.slide(pos, delta.x, delta.y, grounded);
        if blocked(&frame.players, nearby, pos, next) {
            for (dx, dy) in [(delta.x, 0), (0, delta.y)] {
                if dx == 0 && dy == 0 {
                    continue;
                }
                let alternative = map.slide(pos, dx, dy, grounded);
                if !blocked(&frame.players, nearby, pos, alternative) {
                    pos = alternative;
                }
            }
        } else {
            pos = next;
        }
    }
    pos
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
) -> bool {
    let nearby = nearby & !(1 << actor.id);
    let from = actor.pos;
    let grounded = from.z <= support(frame, nearby, from);
    let wish = Point::new(cmd.mx.signum().into(), cmd.my.signum().into(), 0);
    face(actor, cmd.aim);
    let mut dashed = false;
    let horizontal = if busy {
        Point::default()
    } else if frame.tick < actor.dash_until {
        actor.velocity
    } else if grounded && cmd.dash && frame.tick >= actor.dash_ready {
        let mut direction = wish;
        if direction == Point::default() {
            direction = Point::new(actor.aim.x - from.x, actor.aim.y - from.y, 0);
        }
        if direction != Point::default() {
            actor.dash_ready = frame.tick + DASH_COOLDOWN;
            actor.dash_until = frame.tick + DASH_TICKS;
            dashed = true;
        }
        normalized(direction, DASH_SPEED * SUBPIXEL)
    } else {
        if actor.dash_until == frame.tick {
            actor.velocity.x = 0;
            actor.velocity.y = 0;
        }
        walk_velocity(actor, wish, grounded, cmd.walk)
    };
    actor.velocity.x = horizontal.x;
    actor.velocity.y = horizontal.y;
    let jump = grounded && !busy && cmd.jump && frame.tick >= actor.dash_until;
    if grounded {
        actor.velocity.z = if jump { JUMP_SPEED } else { 0 };
        actor.remainder.z = 0;
    }
    let airborne = !grounded || jump;
    if airborne {
        actor.velocity.z = (actor.velocity.z - GRAVITY / 2).max(-TERMINAL_SPEED);
    }
    let delta = integrate(actor.velocity, &mut actor.remainder);
    let mut pos = slide(frame, nearby, from, delta, !airborne);
    if pos.x - from.x != delta.x {
        actor.velocity.x = 0;
        actor.remainder.x = 0;
    }
    if pos.y - from.y != delta.y {
        actor.velocity.y = 0;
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
            actor.velocity.z = 0;
            actor.remainder.z = 0;
        } else {
            actor.velocity.z = (actor.velocity.z - GRAVITY / 2).max(-TERMINAL_SPEED);
        }
    }
    if cmd.aim == Point::default() {
        actor.aim = actor.aim + (pos - from);
    }
    actor.pos = pos;
    dashed
}
