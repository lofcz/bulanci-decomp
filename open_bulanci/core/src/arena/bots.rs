use super::combat::{aim_at, visible, HEIGHT, RADIUS, SUBPIXEL};
use super::rules::SITE_RADIUS;
use super::{Actor, Command, Frame, Mode, Phase, Point, Weapon, HZ};
use std::collections::VecDeque;

const EYES: Point = Point::new(0, 0, HEIGHT / 2);
const LOOK_INTERVAL: u32 = HZ / 6;
const ROUTE_INTERVAL: u32 = HZ / 2;
const VIEW: i64 = 840;
const AIM_DELAY: u32 = HZ / 5;
const WAYPOINT: i32 = RADIUS / 2;
const CLOSE_QUARTERS: i32 = 160;

#[derive(Default)]
struct Mind {
    path: VecDeque<Point>,
    destination: Option<Point>,
    target: Option<u8>,
    last_known: Option<(Point, u32)>,
    engage_at: u32,
    next_route: u32,
    checkpoint: Point,
    stuck: u8,
}

#[derive(Default)]
pub struct Squad {
    minds: Vec<Mind>,
    round: Option<(u8, u16)>,
}

impl Squad {
    pub fn command(&mut self, frame: &Frame, commands: &mut [Command]) {
        let round = Some((frame.map, frame.round));
        if self.round != round {
            self.minds.clear();
            self.round = round;
        }
        self.minds.resize_with(frame.players.len(), Mind::default);
        for ((actor, cmd), mind) in frame.players.iter().zip(commands).zip(&mut self.minds) {
            if !actor.bot || !actor.alive() || frame.phase != Phase::Live {
                if actor.bot {
                    *cmd = Command::default();
                }
                *mind = Mind::default();
                continue;
            }
            *cmd = mind.decide(frame, actor);
        }
    }
}

fn flat_sq(a: Point, b: Point) -> i64 {
    i64::from(a.x - b.x).pow(2) + i64::from(a.y - b.y).pow(2)
}

fn within(a: Point, b: Point, r: i32) -> bool {
    flat_sq(a, b) <= i64::from(r).pow(2)
}

fn at(a: Point, b: Point, r: i32) -> bool {
    within(a, b, r) && (a.z - b.z).abs() <= HEIGHT / 2
}

fn staggered(frame: &Frame, actor: &Actor, period: u32) -> bool {
    (frame.tick + u32::from(actor.id)).is_multiple_of(period)
}

fn roam(frame: &Frame, actor: &Actor) -> Point {
    let places = &frame.map().loot;
    let offset = usize::from(actor.id) * 7 + (frame.tick / (HZ * 7)) as usize;
    places[offset % places.len()]
}

fn team_goal(frame: &Frame, actor: &Actor) -> Point {
    let map = frame.map();
    let role = usize::from(actor.id) / 2;
    let home = actor.team as usize;
    let enemy = home ^ 1;
    let guard = role % 4 == 1;
    match frame.mode {
        Mode::Ctf => {
            let flags = frame.objectives.flags;
            let carrying = flags[enemy].carrier == Some(actor.id);
            let own = flags[home];
            if !own.home() {
                let recover = own.carrier.is_none() && within(actor.pos, own.pos, CLOSE_QUARTERS);
                let intercept = if carrying {
                    !frame
                        .players
                        .iter()
                        .any(|p| p.id != actor.id && p.team == actor.team && p.alive())
                } else {
                    guard || flags[enemy].carrier.is_some()
                };
                if recover || intercept {
                    return own.pos;
                }
            }
            if !carrying && !flags[enemy].home() {
                return flags[enemy].pos;
            }
            let start = map.flags[if carrying { enemy } else { home }];
            let base = map.flags[if carrying { home } else { enemy }];
            let span = base - start;
            let forward = |point: Point| {
                let v = point - start;
                i64::from(v.x) * i64::from(span.x) + i64::from(v.y) * i64::from(span.y)
            };
            let attack = frame.seed >> (actor.team * 2);
            let lane = (role + usize::from(actor.deaths) + (attack % 3) as usize) % 3;
            let depth = forward(base);
            let progress = forward(actor.pos) * 3;
            if lane == 0 || progress >= depth * 2 {
                return base;
            }
            let flank = if lane == 1 { -1 } else { 1 };
            let leg = if progress < depth { 1 } else { 2 };
            let lane_goal = Point::new(
                start.x + span.x * (leg * 2 + 1) / 6 - flank * span.y / 3,
                start.y + span.y * (leg * 2 + 1) / 6 + flank * span.x / 3,
                0,
            );
            map.drops
                .iter()
                .copied()
                .filter(|&p| forward(p) * 3 > depth * i64::from(leg))
                .min_by_key(|&p| flat_sq(p, lane_goal))
                .unwrap_or(base)
        }
        Mode::Competitive => {
            let bomb = frame.objectives.bomb;
            if bomb.planted() {
                if actor.team == bomb.attackers && within(actor.pos, bomb.pos, 120) {
                    return actor.pos;
                }
                return bomb.pos;
            }
            if actor.team == bomb.attackers {
                if bomb.carrier.is_none() {
                    return bomb.pos;
                }
                let chosen = (usize::from(frame.round) + (frame.seed as usize & 1)) % 2;
                if bomb.carrier == Some(actor.id) || !guard {
                    map.sites[chosen]
                } else {
                    map.sites[chosen ^ 1]
                }
            } else {
                let site = map.sites[role % 2];
                if within(actor.pos, site, 90) {
                    actor.pos
                } else {
                    site
                }
            }
        }
        _ => roam(frame, actor),
    }
}

fn royale_goal(frame: &Frame, actor: &Actor) -> Point {
    let zone = frame.objectives.zone;
    let in_danger = !zone.contains(actor.pos)
        || (frame.tick >= zone.starts_at && !within(actor.pos, zone.next_center, zone.next_radius));
    if in_danger {
        return zone.next_center;
    }
    frame
        .objectives
        .supplies
        .iter()
        .filter(|s| s.ready_at <= frame.tick && zone.contains(s.pos))
        .min_by_key(|s| flat_sq(actor.pos, s.pos))
        .map_or(zone.next_center, |s| s.pos)
}

fn should_use(frame: &Frame, actor: &Actor) -> bool {
    if frame.mode != Mode::Competitive {
        return false;
    }
    let bomb = frame.objectives.bomb;
    if bomb.planted() {
        actor.team != bomb.attackers && at(actor.pos, bomb.pos, 38)
    } else {
        bomb.carrier == Some(actor.id)
            && frame
                .map()
                .sites
                .iter()
                .any(|&p| at(actor.pos, p, SITE_RADIUS - 8))
    }
}

fn choose_weapon(frame: &Frame, actor: &Actor, distance: i32) -> Weapon {
    let pick = (u32::from(actor.id) + frame.tick / (HZ * 3)) % 7;
    let abundant = |w: Weapon| actor.ammo[w as usize] > 0;
    if distance > CLOSE_QUARTERS && distance < 440 {
        let special = match pick {
            0 => Weapon::Explosive,
            1 => Weapon::Flash,
            2 => Weapon::Rocket,
            3 if actor.hp < 55 => Weapon::Smoke,
            _ => Weapon::MachineGun,
        };
        if abundant(special) {
            return special;
        }
    }
    if distance < CLOSE_QUARTERS && abundant(Weapon::Shotgun) {
        return Weapon::Shotgun;
    }
    if distance > 380 && abundant(Weapon::Sniper) {
        return Weapon::Sniper;
    }
    if abundant(Weapon::MachineGun) {
        return Weapon::MachineGun;
    }
    Weapon::Pistol
}

impl Mind {
    fn look(&mut self, frame: &Frame, actor: &Actor) {
        if actor.flash_until > frame.tick {
            self.target = None;
            return;
        }
        let origin = aim_at(actor);
        if staggered(frame, actor, LOOK_INTERVAL) {
            let mut best = VIEW * VIEW;
            let mut selected = None;
            for enemy in &frame.players {
                if !enemy.alive() || actor.allied(enemy) {
                    continue;
                }
                let pos = aim_at(enemy);
                let mut d = origin.distance_squared(pos);
                if self.target == Some(enemy.id) {
                    d = d * 3 / 4;
                }
                if d < best && visible(frame, origin, pos) {
                    selected = Some(enemy.id);
                    best = d;
                }
            }
            if self.target != selected {
                self.target = selected;
                self.engage_at = frame.tick + AIM_DELAY + u32::from(actor.id % 6);
            }
        }
        if let Some(enemy) = self.target.and_then(|id| frame.player(id)) {
            if enemy.alive() && visible(frame, origin, aim_at(enemy)) {
                self.last_known = Some((enemy.pos, frame.tick));
            } else {
                self.target = None;
            }
        }
    }

    fn navigate(&mut self, frame: &Frame, actor: &Actor, goal: Point, cmd: &mut Command) {
        let map = frame.map();
        if staggered(frame, actor, ROUTE_INTERVAL) {
            let blocked =
                within(actor.pos, self.checkpoint, RADIUS) && !within(goal, actor.pos, RADIUS);
            self.stuck = if blocked {
                self.stuck.saturating_add(1)
            } else {
                0
            };
            self.checkpoint = actor.pos;
        }
        let need_path = self.destination.is_none_or(|last| !at(last, goal, 32))
            || self.path.is_empty()
            || self.stuck > 0;
        if need_path
            && frame.tick >= self.next_route
            && (frame.tick + u32::from(actor.id)).is_multiple_of(LOOK_INTERVAL)
        {
            self.destination = Some(goal);
            self.path = map.route(actor.pos, goal).into();
            self.next_route = frame.tick + ROUTE_INTERVAL;
        }

        while self
            .path
            .front()
            .is_some_and(|&p| at(actor.pos, p, WAYPOINT))
        {
            self.path.pop_front();
        }
        let waypoint = self.path.front().copied().unwrap_or(goal);
        let mut v = waypoint - actor.pos;
        if self.stuck > 0 && frame.tick % ROUTE_INTERVAL < LOOK_INTERVAL {
            let turn = if (actor.id ^ self.stuck) & 1 == 0 {
                1
            } else {
                -1
            };
            v = Point::new(-turn * v.y, turn * v.x, 0);
        }
        let threshold = (v.x.abs().max(v.y.abs()) / 6).clamp(2, 10);
        let axis = |dir: i32| {
            if dir.abs() > threshold {
                dir.signum() as i8
            } else {
                0
            }
        };
        cmd.mx = axis(v.x);
        cmd.my = axis(v.y);
        cmd.aim = waypoint + EYES;
        cmd.dash = frame.tick >= actor.dash_ready
            && actor.flash_until <= frame.tick
            && !within(actor.pos, waypoint, CLOSE_QUARTERS)
            && self.target.is_none()
            && visible(frame, aim_at(actor), cmd.aim);
    }

    fn decide(&mut self, frame: &Frame, actor: &Actor) -> Command {
        self.look(frame, actor);
        if should_use(frame, actor) {
            return Command {
                interact: true,
                ..Command::default()
            };
        }
        let mut cmd = Command::default();
        let pursue = self
            .last_known
            .filter(|(pos, tick)| frame.tick - *tick < 2 * HZ && !at(actor.pos, *pos, RADIUS));
        let goal = match frame.mode {
            Mode::Competitive | Mode::Ctf => team_goal(frame, actor),
            Mode::BattleRoyale => royale_goal(frame, actor),
            Mode::Tdm | Mode::Lives => pursue.map_or_else(|| roam(frame, actor), |pair| pair.0),
        };
        if !at(actor.pos, goal, WAYPOINT) {
            self.navigate(frame, actor, goal, &mut cmd);
        }
        if let Some(enemy) = self.target.and_then(|id| frame.player(id)) {
            let distance = flat_sq(enemy.pos, actor.pos).isqrt() as i32;
            let weapon = choose_weapon(frame, actor, distance);
            let delay = match weapon {
                Weapon::Sniper => 0,
                Weapon::Rocket => distance / 10,
                _ => distance / (crate::engine::BULLET_SPEED / 3).max(1),
            };
            let wobble = |phase: u32| {
                ((frame.tick / LOOK_INTERVAL + u32::from(actor.id) * 11 + phase) % 17) as i32 - 8
            };
            let aim = aim_at(enemy);
            cmd.aim = aim
                + Point::new(
                    enemy.velocity.x * delay / SUBPIXEL + wobble(0),
                    enemy.velocity.y * delay / SUBPIXEL + wobble(7),
                    0,
                );
            cmd.fire = frame.tick >= self.engage_at;
            if weapon != actor.weapon {
                cmd.weapon = Some(weapon);
            }
            if matches!(frame.mode, Mode::Tdm | Mode::Lives) && distance < CLOSE_QUARTERS {
                let v = enemy.pos - actor.pos;
                let side = if (frame.tick / HZ + u32::from(actor.id)) & 1 == 1 {
                    1
                } else {
                    -1
                };
                cmd.mx = -(v.y.signum() as i8) * side;
                cmd.my = (v.x.signum() as i8) * side;
            }
        }
        cmd
    }
}
