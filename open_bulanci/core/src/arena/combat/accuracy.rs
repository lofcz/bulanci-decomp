use super::{aim_at, dot, fire_interval, Actor, Frame, Point, Weapon, HZ};
use crate::arena::content::tuning;

pub const SLOPE_UNIT: i32 = 1000;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Accuracy {
    pub recoil: i32,
    pub spread: i32,
}

fn burst(tick: u32, actor: &Actor) -> u8 {
    let motion = actor.motion;
    if motion.last_weapon != actor.weapon || motion.recoil == 0 {
        return 0;
    }
    let cycle = fire_interval(actor.weapon);
    let elapsed = tick
        .saturating_sub(motion.fired)
        .saturating_sub(cycle + cycle / 10);
    let recovery = tuning().aim.burst_recovery_ticks;
    let remaining = recovery.saturating_sub(elapsed);
    (remaining * u32::from(motion.recoil) / recovery) as u8
}

pub(super) fn fired(tick: u32, actor: &mut Actor) {
    actor.motion.recoil = match &tuning().weapons[actor.weapon as usize].gun {
        Some(gun) if !gun.recoil.is_empty() => burst(tick, actor).saturating_add(1),
        _ => 0,
    };
    actor.motion.last_weapon = actor.weapon;
    actor.motion.fired = tick;
}

impl super::Motion {
    pub fn airborne(self) -> bool {
        self.airborne
    }

    pub fn landing(self, tick: u32) -> bool {
        self.landing_ticks(tick) > 0
    }

    pub fn landing_ticks(self, tick: u32) -> u32 {
        self.landing.saturating_sub(tick)
    }

    pub fn last_shot(self, weapon: Weapon) -> Option<u32> {
        (self.fired > 0 && self.last_weapon == weapon).then_some(self.fired)
    }
}

pub fn accuracy(frame: &Frame, actor: &Actor) -> Accuracy {
    let tuning = tuning();
    let Some(gun) = &tuning.weapons[actor.weapon as usize].gun else {
        return Accuracy::default();
    };
    let aim = &tuning.aim;
    let cone = if actor.motion.scoped {
        gun.scoped.as_ref().unwrap_or(&gun.spread)
    } else {
        &gun.spread
    };
    let count = burst(frame.tick, actor);
    let recoil = gun
        .recoil
        .get(usize::from(count))
        .or_else(|| gun.recoil.last())
        .copied()
        .unwrap_or_default();
    let v = actor.velocity;
    let speed = (i64::from(v.x).pow(2) + i64::from(v.y).pow(2)).isqrt() as i32;
    let run = tuning.movement.run_speed;
    let range = aim.movement_full_percent - aim.movement_start_percent;
    let moving = (100 * speed / run - aim.movement_start_percent).clamp(0, range);
    let mut spread = cone.standing
        + moving * cone.running / range
        + i32::from(count.min(aim.burst_steps)) * aim.burst_spread;
    if actor.motion.airborne {
        let jump = tuning.movement.jump_speed as u32;
        let vertical = v.z.unsigned_abs().min(jump);
        let rise = (vertical * 10000 / jump).isqrt() as i32;
        spread += cone.air * rise.max(aim.apex_percent) / 100;
    } else {
        let landing = actor.motion.landing_ticks(frame.tick);
        spread += landing.min(HZ / 4) as i32 * aim.landing_spread;
    }
    if frame.tick < actor.dash_until {
        spread += cone.air;
    }
    Accuracy { recoil, spread }
}

fn offset(actor: &Actor, target: Point, lateral: i32, vertical: i32) -> Point {
    if lateral == 0 && vertical == 0 {
        return target;
    }
    let dir = target - aim_at(actor);
    let [x, y, z] = [dir.x, dir.y, dir.z].map(i64::from);
    let distance = dot(dir, dir).isqrt();
    let radius = (x * x + y * y).isqrt();
    let (u, v) = if radius == 0 { (1, 0) } else { (x, y) };
    let side = i64::from(lateral) * distance;
    let rise = i64::from(vertical);
    let tilt = |n: i64, scale: i64| {
        let unit = i64::from(SLOPE_UNIT) * scale.max(1);
        ((n + n.signum() * (unit / 2)) / unit) as i32
    };
    target
        + Point::new(
            tilt(-v * side - u * z * rise, radius),
            tilt(u * side - v * z * rise, radius),
            tilt(radius * rise, 1),
        )
}

pub fn compensate(frame: &Frame, actor: &Actor, target: Point) -> Point {
    offset(actor, target, -accuracy(frame, actor).recoil, 0)
}

impl Accuracy {
    pub fn center(self, actor: &Actor, target: Point) -> Point {
        offset(actor, target, self.recoil, 0)
    }
}

fn sample(frame: &Frame, actor: &Actor, spread: i32) -> (i32, i32) {
    if spread == 0 {
        return (0, 0);
    }
    let mut seed = frame.seed ^ (u64::from(frame.tick) << 8) ^ u64::from(actor.id);
    loop {
        seed = seed.wrapping_add(0x9e3779b97f4a7c15);
        let mut bits = seed;
        bits = (bits ^ (bits >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        bits = (bits ^ (bits >> 27)).wrapping_mul(0x94d049bb133111eb);
        bits ^= bits >> 31;
        let x = i32::from(bits as i16);
        let y = i32::from((bits >> 16) as i16);
        let unit = i32::from(i16::MAX);
        if x * x <= unit * unit - y * y {
            return (x * spread / unit, y * spread / unit);
        }
    }
}

pub(super) fn destination(frame: &Frame, actor: &Actor) -> Point {
    let cone = accuracy(frame, actor);
    if cone == Accuracy::default() {
        return actor.aim;
    }
    let (x, y) = sample(frame, actor, cone.spread);
    let eye = aim_at(actor);
    let mut ray = actor.aim - eye;
    if ray == Point::default() {
        ray.x = 1;
    }
    let min_length = i64::from(SLOPE_UNIT / 2);
    while dot(ray, ray) < min_length.pow(2) {
        ray = ray + ray;
    }
    offset(actor, eye + ray, cone.recoil + x, y)
}
