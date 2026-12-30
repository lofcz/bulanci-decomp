use super::combat::{aim_at, visible, HEIGHT, RADIUS, SUBPIXEL};
use super::rules::SITE_RADIUS;
use super::{Actor, Command, Frame, Mode, Phase, Point, Weapon, HZ};
use std::collections::VecDeque;
mod perception;
mod shooting;
mod tactics;
use perception::Contact;
#[cfg(test)]
mod tests;

const EYES: Point = Point::new(0, 0, HEIGHT / 2);
const LOOK_INTERVAL: u32 = HZ / 6;
const ROUTE_INTERVAL: u32 = HZ / 2;

const WAYPOINT: i32 = RADIUS / 2;
const CLOSE_QUARTERS: i32 = 160;

#[derive(Clone, Copy)]
struct Style {
    seed: u32,
    skill: u32,
    aggression: u32,
}

impl Style {
    fn at(frame: &Frame, actor: &Actor) -> Self {
        let mut style = Self {
            seed: frame.seed as u32
                ^ (frame.seed >> 32) as u32
                ^ u32::from(actor.id).wrapping_mul(0x9e3779b9),
            skill: 0,
            aggression: 0,
        };
        style.skill = 32 + style.roll(1, 63);
        style.aggression = style.roll(2, 100);
        style.seed ^= u32::from(frame.round).wrapping_mul(0x85ebca6b) ^ actor.spawned;
        style
    }
    fn roll(self, choice: u32, bound: u32) -> u32 {
        let mut x = self.seed.wrapping_add(choice.wrapping_mul(0x9e3779b9));
        x = (x ^ (x >> 16)).wrapping_mul(0x7feb352d);
        x = (x ^ (x >> 15)).wrapping_mul(0x846ca68b);
        (x ^ (x >> 16)) % bound
    }
}

#[derive(Default)]
struct Mind {
    life: u32,
    path: VecDeque<Point>,
    destination: Option<Point>,
    target: Option<Contact>,
    last_known: Option<(Point, u32)>,
    trigger_at: u32,
    burst: u8,
    health: i16,
    alert_until: u32,
    steady_since: Option<u32>,
    retreat: Option<(Point, u32)>,
    cover_at: u32,
    scout: Option<(Point, u32)>,
    next_route: u32,
    checkpoint: Point,
    stuck: u8,
}

#[derive(Default)]
pub struct Squad {
    minds: Vec<Mind>,
    round: Option<(u8, u16, u64, Mode)>,
}

impl Squad {
    pub fn command(&mut self, frame: &Frame, commands: &mut [Command]) {
        let round = Some((frame.map, frame.round, frame.seed, frame.mode));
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
            if mind.life != actor.spawned {
                *mind = Mind {
                    life: actor.spawned,
                    ..Mind::default()
                };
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

impl Mind {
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
        let stalled = (cmd.mx == 0 && v.x != 0 && actor.velocity.y == 0)
            || (cmd.my == 0 && v.y != 0 && actor.velocity.x == 0);
        if stalled
            && map.walk(
                actor.pos,
                i32::from(cmd.mx) * WAYPOINT,
                i32::from(cmd.my) * WAYPOINT,
            ) == actor.pos
        {
            cmd.mx = v.x.signum() as i8;
            cmd.my = v.y.signum() as i8;
        }
        cmd.aim = waypoint + EYES;
        cmd.dash = frame.tick >= actor.dash_ready
            && actor.flash_until <= frame.tick
            && !within(actor.pos, waypoint, CLOSE_QUARTERS)
            && self.target.is_none_or(|t| frame.tick < t.ready)
            && visible(frame, aim_at(actor), cmd.aim);
    }

    fn decide(&mut self, frame: &Frame, actor: &Actor) -> Command {
        let style = Style::at(frame, actor);
        let target = self.look(frame, actor, style);
        if should_use(frame, actor) {
            return Command {
                interact: true,
                ..Command::default()
            };
        }
        let mut cmd = Command::default();
        let pursue = self
            .last_known
            .filter(|(pos, tick)| frame.tick - *tick < 3 * HZ && !at(actor.pos, *pos, RADIUS));
        let goal = match frame.mode {
            Mode::Competitive | Mode::Ctf => team_goal(frame, actor),
            Mode::BattleRoyale => self.royale_goal(frame, actor, style),
            Mode::Tdm | Mode::Lives => pursue.map_or_else(|| roam(frame, actor), |pair| pair.0),
        };
        let weapon = target
            .filter(|&t| self.engage(frame, actor, t, style))
            .and_then(|t| shooting::select(frame, actor, style, t.gap(actor)));
        let destination = self.tactical_goal(frame, actor, style, target, weapon, goal);
        if !at(actor.pos, destination, WAYPOINT) {
            self.navigate(frame, actor, destination, &mut cmd);
        } else {
            cmd.aim = self.watch(frame, actor, style);
        }
        if frame.mode == Mode::BattleRoyale
            && frame.objectives.zone.contains(actor.pos)
            && self.alert_until <= frame.tick
        {
            cmd.dash &= style.roll(frame.tick / (HZ * 3), 100) < style.aggression / 2;
        }
        if let Some(t) = target {
            if let Some(weapon) = weapon {
                if weapon == Weapon::Sniper
                    && self.retreat.is_none()
                    && !tactics::urgent(frame, actor)
                {
                    cmd.mx = 0;
                    cmd.my = 0;
                    cmd.dash = false;
                }
                self.shoot(frame, actor, t, weapon, style, &mut cmd);
            } else if self.retreat.is_none() {
                cmd.aim = t.pos + EYES;
            }
        }
        cmd
    }
}
