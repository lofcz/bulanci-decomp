use super::super::combat::{blast_radius, fire_interval};
use super::*;

fn have(actor: &Actor, weapon: Weapon) -> bool {
    actor.ammo[weapon as usize] != 0
}

pub(super) fn select(frame: &Frame, actor: &Actor, style: Style, gap: i32) -> Option<Weapon> {
    let ready = |w| have(actor, w);
    let aggressive = style.aggression;
    let royale = frame.mode == Mode::BattleRoyale;
    let airborne = actor.velocity.z != 0;
    let threatened = actor.hp < 65;
    let special = style.roll(frame.tick / (3 * HZ), 100);
    if gap < 116 && ready(Weapon::Shotgun) {
        return Some(Weapon::Shotgun);
    }
    if (180..430).contains(&gap) && !airborne {
        if frame.mode != Mode::Competitive && threatened && ready(Weapon::Smoke) && special < 45 {
            return Some(Weapon::Smoke);
        }
        if frame.mode != Mode::Competitive && special < 16 && ready(Weapon::Flash) {
            return Some(Weapon::Flash);
        }
        if special < 36 && ready(Weapon::Explosive) {
            return Some(Weapon::Explosive);
        }
        if special < 54 && ready(Weapon::Rocket) {
            return Some(Weapon::Rocket);
        }
    }
    if gap > 415 && ready(Weapon::Sniper) && !airborne {
        return Some(Weapon::Sniper);
    }
    if gap < 535 && ready(Weapon::MachineGun) {
        return Some(Weapon::MachineGun);
    }
    if gap < 485 && gap > 150 && ready(Weapon::Rocket) {
        return Some(Weapon::Rocket);
    }
    if gap < 165 && ready(Weapon::Shotgun) {
        return Some(Weapon::Shotgun);
    }
    if gap > 250 && ready(Weapon::Sniper) && !airborne {
        return Some(Weapon::Sniper);
    }
    let pistol_range = if royale {
        155 + aggressive as i32 * 2 + 36 * i32::from(frame.objectives.zone.stage)
    } else {
        396
    };
    if gap <= pistol_range {
        Some(Weapon::Pistol)
    } else {
        None
    }
}

fn moving(velocity: Point) -> bool {
    velocity.x != 0 || velocity.y != 0 || velocity.z != 0
}

fn estimate(frame: &Frame, actor: &Actor, target: Contact, weapon: Weapon, style: Style) -> Point {
    let distance = target.gap(actor).max(1);
    let speed = match weapon {
        Weapon::Sniper => 0,
        Weapon::Rocket => 10,
        Weapon::Smoke | Weapon::Explosive | Weapon::Flash => 9,
        _ => crate::engine::BULLET_SPEED / 3,
    };
    let flight = distance.checked_div(speed).unwrap_or_default();
    let age = (frame.tick - target.refreshed) as i32;
    let skill = style.skill as i32;
    let accuracy = 50 + skill / 3;
    let lead = |v: i32| {
        v.clamp(-4 * SUBPIXEL, 4 * SUBPIXEL) * (age + flight) * accuracy / (100 * SUBPIXEL)
    };
    let velocity = target.velocity;
    let ideal = target.pos + Point::new(lead(velocity.x), lead(velocity.y), HEIGHT / 2);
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
    if !frame.mode.team_play() {
        return false;
    }
    let eye = aim_at(actor);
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
        if actor.weapon != weapon {
            cmd.weapon = Some(weapon);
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
        if matches!(weapon, Weapon::Rocket | Weapon::Explosive) {
            let from = aim_at(actor);
            if frame.map().trace(from, cmd.aim).is_some_and(|hit| {
                from.distance_squared(hit.pos) < i64::from(blast_radius(weapon)).pow(2)
            }) {
                return;
            }
        }
        cmd.fire = true;
        self.burst += 1;
        let pause = match weapon {
            Weapon::MachineGun if u32::from(self.burst) < 3 + style.roll(target.acquired, 3) => 0,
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
