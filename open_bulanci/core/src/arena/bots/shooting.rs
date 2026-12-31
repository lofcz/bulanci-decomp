use super::super::combat::{
    blast_radius, body_target, fire_interval, gravity, run_speed, BULLET_LIFETIME, BULLET_SPEED,
};
use super::*;

fn have(actor: &Actor, weapon: Weapon) -> bool {
    actor.ammo[weapon as usize] != 0
}

fn moving(velocity: Point) -> bool {
    velocity.x != 0 || velocity.y != 0 || velocity.z != 0
}

fn intercept(frame: &Frame, actor: &Actor, target: Contact, weapon: Weapon, style: Style) -> Point {
    let speed = match weapon {
        Weapon::Sniper => 0,
        Weapon::Rocket => 10 * SUBPIXEL,
        Weapon::Smoke | Weapon::Explosive | Weapon::Flash => 9 * SUBPIXEL,
        _ => BULLET_SPEED,
    };
    let flight = (target.gap(actor) * SUBPIXEL)
        .checked_div(speed)
        .unwrap_or_default()
        .min(BULLET_LIFETIME as i32);
    let elapsed = (frame.tick - target.refreshed) as i32 + flight;
    let cap = run_speed();
    let lead = |v: i32| v.clamp(-cap, cap) * elapsed * style.lead as i32 / (100 * SUBPIXEL);
    let velocity = target.velocity;
    let mut point = target.pos + Point::new(lead(velocity.x), lead(velocity.y), 0);
    if target.airborne {
        let terrain = frame.terrain();
        let displacement = velocity.z * elapsed - gravity() * elapsed * elapsed / 2;
        let floor = terrain.support(point);
        let ceiling = terrain.ceiling(point) - HEIGHT;
        let predicted = (point.z + displacement / SUBPIXEL).max(floor).min(ceiling);
        point.z += (predicted - point.z) * style.lead as i32 / 100;
    }
    let center = point + EYES;
    if target.subject.guard || matches!(weapon, Weapon::Smoke | Weapon::Explosive | Weapon::Flash) {
        return center;
    }
    body_target(frame, aim_at(actor), center).unwrap_or(center)
}

fn steady(
    frame: &Frame,
    actor: &Actor,
    target: Contact,
    weapon: Weapon,
    style: Style,
    cmd: &mut Command,
) -> bool {
    if tactics::urgent(frame, actor)
        || actor.dash_until > frame.tick
        || cmd.jump
        || !matches!(weapon, Weapon::MachineGun | Weapon::Pistol | Weapon::Sniper)
        || weapon != Weapon::Sniper && (style.skill < 55 || target.gap(actor) < CLOSE_QUARTERS)
    {
        return true;
    }
    if actor.motion.airborne() {
        return actor.velocity.z.abs() <= SUBPIXEL;
    }
    cmd.dash = false;
    cmd.walk = false;
    let speed = actor.velocity.x.abs().max(actor.velocity.y.abs());
    let brake = |v: i32| {
        if speed >= SUBPIXEL && v.abs() * 2 >= speed {
            -v.signum() as i8
        } else {
            0
        }
    };
    cmd.mx = brake(actor.velocity.x);
    cmd.my = brake(actor.velocity.y);
    speed < SUBPIXEL
}

#[test]
fn a_close_peek_reacts_to_the_exposed_head_until_cover_closes() {
    let mut frame = super::tests::encounter();
    frame.map = crate::arena::map_id("castle").unwrap();
    frame.players[0].spawn(Point::new(1392, 336, 48), 0);
    frame.players[1].spawn(Point::new(1359, 303, 0), 0);
    let mut mind = Mind::default();
    let style = Style::default();
    let actor = &frame.players[0];
    let center = aim_at(&frame.players[1]);
    assert!(!visible(&frame, aim_at(actor), center));
    let contact = (0..HZ)
        .find_map(|tick| {
            frame.tick = tick;
            mind.look(&frame, &frame.players[0], style)
        })
        .unwrap();
    assert!(contact.ready > contact.acquired);
    let aim = intercept(&frame, &frame.players[0], contact, Weapon::Sniper, style);
    assert!(aim.z > center.z);
    assert!(visible(&frame, aim_at(&frame.players[0]), aim));
    frame.players[0].pos = Point::new(1456, 1200, 0);
    frame.players[1].pos = Point::new(1456, 1200, 64);
    for _ in 0..HZ {
        frame.tick += 1;
        assert!(mind.look(&frame, &frame.players[0], style).is_none());
    }
}

fn estimate(frame: &Frame, actor: &Actor, target: Contact, weapon: Weapon, style: Style) -> Point {
    let distance = target.gap(actor).max(1);
    let skill = style.skill as i32;
    let ideal = intercept(frame, actor, target, weapon, style);
    let focus = (frame.tick - target.acquired).min(HZ);
    let restless = if moving(actor.velocity) { 14 } else { 0 };
    let sway = (HZ - focus) as i32 / 4;
    let spread = if weapon == Weapon::Sniper {
        let recovery = 3 * HZ - (frame.tick - target.acquired).min(3 * HZ);
        7 + distance * (50 - skill / 4 + recovery as i32 / 4) / 1000
    } else {
        13 + (100 - skill) / 10 + distance * (62 - skill / 4 + restless + sway) / 1000
    };
    let phase = frame.tick / (HZ / 5);
    let error = |n| style.roll(phase * 3 + n, (2 * spread + 1) as u32) as i32 - spread;
    let side = error(1);
    let direction = ideal - actor.pos;
    let miss = Point::new(
        -direction.y * side / distance,
        direction.x * side / distance,
        error(2) / 2,
    );
    if weapon == Weapon::Smoke {
        return actor.pos + Point::new(direction.x / 4, direction.y / 4, 0);
    }
    ideal + miss
}

pub(super) fn ally_at_risk(frame: &Frame, actor: &Actor, aim: Point, weapon: Weapon) -> bool {
    friendly_fire(frame, actor, aim_at(actor), aim, weapon)
}

fn friendly_fire(frame: &Frame, actor: &Actor, eye: Point, aim: Point, weapon: Weapon) -> bool {
    if !frame.mode.team_play() {
        return false;
    }
    let ray = aim - eye;
    let dot = |a: Point, b: Point| {
        i64::from(a.x) * i64::from(b.x)
            + i64::from(a.y) * i64::from(b.y)
            + i64::from(a.z) * i64::from(b.z)
    };
    let length2 = dot(ray, ray);
    let splash = blast_radius(weapon);
    frame.players.iter().any(|other| {
        if !other.alive() || actor.id == other.id || !actor.allied(other) {
            return false;
        }
        let friend = aim_at(other);
        if splash > 0 && aim.distance_squared(friend) < i64::from(splash / 2).pow(2) {
            return true;
        }
        let offset = friend - eye;
        let along = dot(offset, ray);
        along > 0
            && along < length2
            && (dot(offset, offset) - i64::from(HEIGHT / 2).pow(2)) * length2 < along.pow(2)
    })
}

pub(super) fn firing_lane(
    frame: &Frame,
    actor: &Actor,
    target: Contact,
    weapon: Weapon,
    left: bool,
) -> Option<Command> {
    let terrain = frame.terrain();
    let aim = target.pos + EYES;
    let direction = target.pos - actor.pos;
    let turn = if left { -1 } else { 1 };
    let axis = |v: i32| {
        if v.abs() * 2 >= direction.x.abs().max(direction.y.abs()) {
            v.signum()
        } else {
            0
        }
    };
    for side in [turn, -turn] {
        let mx = -side * axis(direction.y);
        let my = side * axis(direction.x);
        for reach in [3 * RADIUS, 6 * RADIUS] {
            let spot = terrain.walk(actor.pos, mx * reach, my * reach);
            if within(actor.pos, spot, RADIUS)
                || (spot.z - actor.pos.z).abs() > HEIGHT / 2
                || !visible(frame, spot + EYES, aim)
                || friendly_fire(frame, actor, spot + EYES, aim, weapon)
                || frame.players.iter().any(|mate| {
                    mate.id != actor.id
                        && actor.allied(mate)
                        && mate.alive()
                        && at(spot, mate.pos, RADIUS * 2)
                })
            {
                continue;
            }
            return Some(Command {
                mx: mx as i8,
                my: my as i8,
                aim,
                walk: true,
                weapon: Some(weapon),
                ..Command::default()
            });
        }
    }
    None
}

impl Mind {
    pub(super) fn shoot(
        &mut self,
        frame: &Frame,
        actor: &Actor,
        target: Contact,
        weapon: Weapon,
        style: Style,
        cmd: &mut Command,
    ) {
        cmd.aim = estimate(frame, actor, target, weapon, style);
        if actor.weapon == weapon && matches!(weapon, Weapon::Pistol | Weapon::MachineGun) {
            let correction = crate::arena::combat::compensate(frame, actor, cmd.aim) - cmd.aim;
            let grip = style.recoil as i32;
            cmd.aim = cmd.aim + Point::new(correction.x * grip / 100, correction.y * grip / 100, 0);
        }
        if actor.weapon != weapon {
            cmd.weapon = Some(weapon);
        }
        cmd.scoped = weapon == Weapon::Sniper;
        if (cmd.scoped || frame.tick + 3 >= actor.fire_ready.max(self.trigger_at))
            && !steady(frame, actor, target, weapon, style, cmd)
        {
            self.steady_since = None;
            return;
        }
        if weapon == Weapon::Sniper {
            if moving(actor.velocity) || actor.dash_until > frame.tick {
                self.steady_since = None;
                return;
            }
            let stationary = *self.steady_since.get_or_insert(frame.tick);
            let settle = HZ * 3 / 4 + (100 - style.skill) / 2;
            if frame.tick < stationary + settle {
                return;
            }
        } else {
            self.steady_since = None;
        }
        if frame.tick + 1 < actor.fire_ready
            || frame.tick < self.trigger_at
            || !have(actor, weapon)
            || ally_at_risk(frame, actor, cmd.aim, weapon)
        {
            return;
        }
        if matches!(weapon, Weapon::Explosive | Weapon::Smoke | Weapon::Flash) {
            let Some(aim) = utility::throwing_solution(frame, actor, cmd, weapon) else {
                self.trigger_at = frame.tick + LOOK_INTERVAL;
                return;
            };
            cmd.aim = aim;
        }
        if weapon == Weapon::Rocket {
            let from = aim_at(actor);
            if frame.terrain().trace(from, cmd.aim).is_some_and(|hit| {
                from.distance_squared(hit.pos) < i64::from(blast_radius(weapon)).pow(2)
            }) {
                return;
            }
        }
        cmd.fire = true;
        self.burst += 1;
        let pause = match weapon {
            Weapon::MachineGun
                if u32::from(self.burst) < style.burst + style.roll(target.acquired, 2) =>
            {
                0
            }
            Weapon::MachineGun => {
                self.burst = 0;
                HZ / 4 + style.roll(frame.tick, 22)
            }
            Weapon::Pistol => 8 + (100 - style.skill) / 7 + style.roll(frame.tick, 13),
            Weapon::Sniper => HZ / 2,
            _ => style.roll(frame.tick, 12),
        };
        if weapon != Weapon::MachineGun {
            self.burst = 0;
        }
        self.trigger_at = frame.tick + fire_interval(weapon) + pause;
    }
}
