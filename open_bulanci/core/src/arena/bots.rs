use super::combat::{aim_at, visible, HEIGHT, RADIUS, SUBPIXEL};
use super::rules::SITE_RADIUS;
use super::{Actor, Command, Frame, Mode, Phase, Point, Weapon, HZ};
use std::collections::VecDeque;
use std::rc::Rc;
mod program;
pub use program::Program;
use program::{Agent, Character};
mod competitive;
mod economy;
mod goals;
mod hazards;
mod mines;
mod perception;
mod radio;
mod shooting;
mod tactics;
mod travel;
mod utility;
use perception::Contact;
#[cfg(test)]
mod tests;

const EYES: Point = Point::new(0, 0, HEIGHT / 2);
const LOOK_INTERVAL: u32 = HZ / 6;
const ROUTE_INTERVAL: u32 = HZ / 2;

const WAYPOINT: i32 = RADIUS / 2;
const CLOSE_QUARTERS: i32 = 160;

#[derive(Clone, Copy, Default)]
struct Style {
    seed: u32,
    skill: u32,
    aggression: u32,
    hearing: u32,
    attention: u32,
    reaction: u32,
    tracking: u32,
    lead: u32,
    recoil: u32,
    jump: u32,
    burst: u32,
    teamwork: u32,
    patience: u32,
    utility: u32,
    anchor: u32,
    scout: u32,
    duty: tactics::Duty,
}

impl Style {
    fn identity(frame: &Frame, actor: &Actor) -> Self {
        Self {
            seed: frame.seed as u32
                ^ (frame.seed >> 32) as u32
                ^ u32::from(actor.id).wrapping_mul(0x9e3779b9),
            ..Self::default()
        }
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
    agent: Option<Agent>,
    life: u32,
    path: VecDeque<Point>,
    destination: Option<Point>,
    target: Option<Contact>,
    noise: Option<super::net::Sound>,
    report: Option<radio::Report>,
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
    warning: Option<hazards::Warning>,
    mine_turn: Option<(Point, u32)>,
    let_pass: Option<(Point, Point, u32)>,
    sweep: competitive::Sweep,
    travel: travel::Travel,
    forage: goals::Forage,
    relay: Relay,
    lining_up: Option<utility::Throw>,
    next_throw: u32,
    next_trap: u32,
}

pub struct Squad {
    policy: Rc<Program>,
    characters: Vec<Character>,
    minds: Vec<Mind>,
    skill: u16,
    round: Option<(u8, u16, u64, Mode)>,
}

impl Default for Squad {
    fn default() -> Self {
        Self::new(Program::load().expect("invalid bot program"), 0)
    }
}

impl Squad {
    pub(super) fn new(policy: Program, skill: u16) -> Self {
        Self {
            policy: Rc::new(policy),
            characters: Vec::new(),
            minds: Vec::new(),
            skill,
            round: None,
        }
    }

    fn prepare(&mut self, frame: &Frame) {
        let round = Some((frame.map, frame.round, frame.seed, frame.mode));
        if self.round != round {
            self.minds.clear();
            self.round = round;
        }
        self.minds.resize_with(frame.players.len(), Mind::default);
        self.characters
            .resize_with(frame.players.len(), || Character {
                name: String::new(),
                skill: if self.skill == 0 {
                    frame.bot_skill
                } else {
                    self.skill
                },
            });
    }

    pub(super) fn configure(
        &mut self,
        frame: &Frame,
        id: u8,
        name: &str,
        skill: u16,
    ) -> anyhow::Result<()> {
        self.prepare(frame);
        let actor = frame
            .player(id)
            .ok_or_else(|| anyhow::anyhow!("unknown bot seat {id}"))?;
        let character = Character {
            name: name.to_owned(),
            skill,
        };
        let agent = self
            .policy
            .spawn(frame, actor, &character)
            .map_err(program::explain)?;
        self.characters[id as usize] = character;
        self.minds[id as usize] = Mind {
            agent: Some(agent),
            life: actor.spawned,
            ..Mind::default()
        };
        Ok(())
    }

    pub(super) fn reset(&mut self, id: u8) {
        if let Some(mind) = self.minds.get_mut(id as usize) {
            *mind = Mind::default();
        }
    }

    pub fn command(&mut self, frame: &Frame, commands: &mut [Command]) {
        self.try_command(frame, commands)
            .expect("bot command failed");
    }

    pub(super) fn try_command(
        &mut self,
        frame: &Frame,
        commands: &mut [Command],
    ) -> mlua::Result<()> {
        self.prepare(frame);
        radio::share(frame, &mut self.minds);
        for ((actor, cmd), mind) in frame
            .players
            .iter()
            .zip(&mut *commands)
            .zip(&mut self.minds)
        {
            if !actor.bot || !actor.alive() || !matches!(frame.phase, Phase::Live | Phase::Warmup) {
                if actor.bot {
                    *cmd = Command::default();
                }
                if mind.agent.is_some() {
                    *mind = Mind::default();
                }
                continue;
            }
            if mind.agent.is_none() || mind.life != actor.spawned {
                let profile = &self.characters[actor.id as usize];
                *mind = Mind {
                    agent: Some(self.policy.spawn(frame, actor, profile)?),
                    life: actor.spawned,
                    ..Mind::default()
                };
            }
        }
        if frame.phase == Phase::Live {
            tactics::deploy(frame, &mut self.minds);
            for ((actor, cmd), mind) in frame
                .players
                .iter()
                .zip(&mut *commands)
                .zip(&mut self.minds)
            {
                if mind.agent.is_some() {
                    *cmd = mind.command(frame, actor)?;
                }
            }
        } else if frame.phase == Phase::Warmup {
            economy::orders(frame, commands, &self.minds)?;
        }
        Ok(())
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

impl Mind {
    fn roam(&mut self, frame: &Frame, actor: &Actor, style: Style) -> Point {
        const PATROL: u32 = 7 * HZ;
        if let Some((point, _)) = self.scout.filter(|&(_, until)| frame.tick < until) {
            return point;
        }
        let map = frame.terrain();
        let places = &map.loot;
        let change = frame.tick / PATROL;
        let offset = usize::from(actor.id) * 7 + change as usize;
        let mut goal = places[offset % places.len()];
        let sight = super::combat::view_range(Weapon::Pistol);
        let playing = frame
            .players
            .iter()
            .filter(|p| p.connected && (frame.mode != Mode::Lives || p.lives > 0))
            .count();
        let radius = sight * playing.isqrt().max(2) as i32 / 2;
        if map.width.max(map.height) > 2 * radius + sight / 2 {
            let center = Point::new(map.width / 2, map.height / 2, 0);
            let mut nearby = places
                .iter()
                .copied()
                .filter(|&p| within(center, p, radius));
            let count = nearby.clone().count();
            if count != 0 {
                goal = nearby
                    .nth(style.roll(change, count as u32) as usize)
                    .unwrap();
            }
        }
        self.scout = Some((goal, (change + 1) * PATROL));
        goal
    }
}

#[derive(Default)]
struct Relay {
    returning: bool,
    leg: i32,
}

impl Relay {
    fn goal(&mut self, frame: &Frame, actor: &Actor, style: Style) -> Point {
        let map = frame.terrain();
        let role = usize::from(actor.id) / 2;
        let home = actor.team as usize;
        let enemy = home ^ 1;
        let guard = style.duty == tactics::Duty::Anchor;
        let flags = frame.objectives.flags;
        let carrying = flags[enemy].carrier == Some(actor.id);
        if self.returning != carrying {
            self.returning = carrying;
            self.leg = 0;
        }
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
        let passed = if progress >= 2 * depth {
            2
        } else if progress >= depth {
            1
        } else {
            0
        };
        self.leg = self.leg.max(passed);
        if lane == 0 || self.leg == 2 {
            return base;
        }
        let flank = if lane == 1 { -1 } else { 1 };
        let leg = self.leg + 1;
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
}

fn should_use(frame: &Frame, actor: &Actor) -> bool {
    if frame.mode != Mode::Competitive {
        return false;
    }
    let bomb = frame.objectives.bomb;
    let near = |p, r| at(actor.pos, p, r) && frame.terrain().clear(aim_at(actor), p + EYES);
    if bomb.planted() {
        actor.team != bomb.attackers
            && bomb.user.is_none_or(|id| id == actor.id)
            && near(bomb.pos, 38)
    } else {
        bomb.carrier == Some(actor.id)
            && frame.map().sites.iter().any(|&p| near(p, SITE_RADIUS - 8))
    }
}

impl Mind {
    fn navigate(&mut self, frame: &Frame, actor: &Actor, goal: Point, cmd: &mut Command) {
        let map = frame.terrain();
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
        if let Some(spot) = self.make_room(frame, actor, goal) {
            let away = spot - actor.pos;
            let turn = |d: i32| if d.abs() > 2 { d.signum() as i8 } else { 0 };
            cmd.mx = turn(away.x);
            cmd.my = turn(away.y);
            return;
        }
        let need_path = self.destination.is_none_or(|last| !at(last, goal, 32))
            || self.path.is_empty()
            || self.stuck > 0;
        if need_path
            && frame.tick >= self.next_route
            && (frame.tick + u32::from(actor.id)).is_multiple_of(LOOK_INTERVAL)
        {
            self.destination = Some(goal);
            self.route(frame, actor, goal);
            self.next_route = frame.tick + ROUTE_INTERVAL;
        }

        while self.path.front().is_some_and(|&p| {
            at(actor.pos, p, WAYPOINT)
                || p.z < actor.pos.z && within(actor.pos, p, WAYPOINT) && !map.fits(p)
        }) {
            self.path.pop_front();
        }
        if self.travel(frame, actor, goal, cmd) {
            return;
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

    fn command(&mut self, frame: &Frame, actor: &Actor) -> mlua::Result<Command> {
        self.relocate(frame, actor);
        let style = self.agent.as_ref().unwrap().style;
        let mut cmd = self.intent(frame, actor, style)?;
        self.avoid_patrols(frame, actor, style, &mut cmd);
        self.avoid_mines(frame, actor, style, &mut cmd);
        utility::avoid(frame, actor, style, &mut cmd);
        Ok(cmd)
    }

    fn intent(&mut self, frame: &Frame, actor: &Actor, style: Style) -> mlua::Result<Command> {
        let target = self.look(frame, actor, style);
        if should_use(frame, actor) {
            self.lining_up = None;
            return Ok(Command {
                interact: true,
                ..Command::default()
            });
        }
        if frame.mode == Mode::Competitive {
            if let Some(toss) = self.throw_grenade(frame, actor, target, style) {
                return Ok(toss);
            }
        }
        let mut cmd = Command::default();
        let pursue = self
            .last_known
            .filter(|(pos, tick)| frame.tick - *tick < 3 * HZ && !at(actor.pos, *pos, RADIUS));
        let goal = match frame.mode {
            Mode::Competitive => self.competitive_goal(frame, actor, style),
            Mode::Ctf => self.relay.goal(frame, actor, style),
            Mode::BattleRoyale => self.royale_goal(frame, actor, style)?,
            Mode::Tdm | Mode::Lives => {
                pursue.map_or_else(|| self.roam(frame, actor, style), |pair| pair.0)
            }
        };
        let report = self.call(frame, actor);
        let order = self.agent.as_mut().unwrap().plan(
            frame,
            actor,
            target,
            self.alert_until > frame.tick,
            report.is_some(),
            self.last_known
                .map(|(_, seen)| frame.tick.saturating_sub(seen)),
        )?;
        let weapon = order.weapon;
        if order.action == program::Action::Peek && !tactics::urgent(frame, actor) {
            if let (Some(enemy), Some(gun)) = (target, weapon) {
                if let Some(angle) = shooting::firing_lane(frame, actor, enemy, gun, order.left) {
                    self.steady_since = None;
                    return Ok(angle);
                }
            }
        }
        let response = self
            .respond(frame, actor, style)
            .or_else(|| report.and_then(|call| self.support(frame, actor, call, order)));
        let destination = if let Some(radio::Response::Rally(point)) = response {
            point
        } else {
            self.tactical_goal(frame, actor, style, target, order, goal)
        };
        if order.action == program::Action::Peek && response.is_none() {
            let v = destination - actor.pos;
            cmd.mx = v.x.signum() as i8;
            cmd.my = v.y.signum() as i8;
            cmd.walk = true;
        } else if !at(actor.pos, destination, WAYPOINT) {
            let fighting = target.is_some()
                && response.is_none()
                && !tactics::urgent(frame, actor)
                && !self.travel.committed(frame.tick)
                && (self.retreat.is_some()
                    || matches!(
                        order.action,
                        program::Action::Strafe | program::Action::Flank
                    ));
            let delta = destination - actor.pos;
            if fighting && frame.terrain().walk(actor.pos, delta.x, delta.y) == destination {
                (cmd.mx, cmd.my) = Command::direction(delta.x as i16, delta.y as i16);
                self.path.clear();
                self.destination = None;
                self.next_route = frame.tick;
            } else {
                self.navigate(frame, actor, destination, &mut cmd);
            }
        } else {
            cmd.aim = self
                .sweep
                .watch(frame, actor, style)
                .unwrap_or_else(|| self.watch(frame, actor, style));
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
                if weapon == Weapon::Detonator {
                    if utility::mine_target(frame, actor, t) {
                        cmd.weapon = Some(Weapon::Detonator);
                        cmd.aim = t.pos + EYES;
                        cmd.fire = frame.tick + 1 >= actor.fire_ready;
                    }
                } else {
                    self.shoot(frame, actor, t, weapon, style, &mut cmd);
                }
            } else if self.retreat.is_none() {
                cmd.aim = t.pos + EYES;
            }
        }
        if target.is_none() {
            self.listen(frame, actor, style, &mut cmd);
            if matches!(order.action, program::Action::Peek | program::Action::Watch) {
                if let Some((point, _)) = self.last_known {
                    cmd.walk = true;
                    cmd.dash = false;
                    cmd.aim = point + EYES;
                }
            }
            if let Some(radio::Response::Watch(point)) = response {
                cmd.aim = point;
                cmd.dash = false;
                cmd.walk = within(actor.pos, point, super::steps::RANGE);
            }
            if frame.mode == Mode::Competitive {
                self.guard_charge(frame, actor, style, &mut cmd);
            }
        }
        if order.action == program::Action::Trap {
            self.trap(frame, actor, &mut cmd);
        }
        Ok(cmd)
    }
}
