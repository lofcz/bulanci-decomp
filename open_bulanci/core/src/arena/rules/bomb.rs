use super::*;

pub const PLANT_TICKS: u16 = (3 * HZ) as u16;
pub const DEFUSE_TICKS: u16 = (10 * HZ) as u16;
pub const KIT_TICKS: u16 = (5 * HZ) as u16;
pub const SITE_RADIUS: i32 = 84;
pub const BOMB_TIMER: u32 = 40 * HZ;
const MIN_PULSE_INTERVAL: u32 = 15 * HZ / 100;
const DEFUSE_REACH: i32 = 44;
const OBJECTIVE_BONUS: i32 = 2;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Bomb {
    pub pos: Point,
    pub carrier: Option<u8>,
    pub pickup_lock: Option<u8>,
    pub site: Option<u8>,
    pub explodes_at: u32,
    pub user: Option<u8>,
    pub progress: u16,
    pub duration: u16,
    pub attackers: u8,
    pub kit: Option<u8>,
}

impl Bomb {
    pub fn planted(&self) -> bool {
        self.site.is_some()
    }

    pub fn last_pulse(&self, tick: u32) -> Option<u32> {
        let remaining = self.explodes_at.checked_sub(tick)?;
        if !self.planted() || !(HZ + 1..=BOMB_TIMER - HZ).contains(&remaining) {
            return None;
        }
        let mut pulse = self.explodes_at.checked_sub(BOMB_TIMER - HZ)?;
        loop {
            let left = self.explodes_at - pulse;
            let interval = HZ / 10 + (9 * HZ * left).div_ceil(10 * BOMB_TIMER);
            let next = pulse + interval.max(MIN_PULSE_INTERVAL);
            if next > tick {
                return Some(pulse);
            }
            pulse = next;
        }
    }

    fn cancel(&mut self) {
        self.user = None;
        self.progress = 0;
        self.duration = 0;
    }
}

pub(super) fn assign(frame: &mut Frame) {
    let pick = |team| {
        let mut eligible = frame.players.iter().filter(|p| p.team == team && p.alive());
        let index = (usize::from(frame.round) - 1) % eligible.clone().count().max(1);
        eligible.nth(index)
    };
    let bomb = &mut frame.objectives.bomb;
    if let Some(carrier) = pick(bomb.attackers) {
        bomb.carrier = Some(carrier.id);
        bomb.pos = carrier.pos;
    }
    bomb.kit = pick(1 - bomb.attackers).map(|p| p.id);
}

fn site_at(map: &Map, pos: Point) -> Option<u8> {
    map.sites
        .iter()
        .position(|&site| near(map, site, pos, SITE_RADIUS))
        .map(|n| n as u8)
}

fn toss(map: &Map, player: &Actor, aim: Point) -> Point {
    let origin = player.pos;
    let target = if aim == Point::default() {
        player.aim
    } else {
        aim
    };
    let dir = target - origin;
    let length = distance(origin, target).isqrt().max(1) as i32;
    let mut reach = 2 * TOUCH_RADIUS;
    let mut landing = origin;
    while reach > 0 {
        let end = map.walk(origin, dir.x * reach / length, dir.y * reach / length);
        if map.clear(
            origin + Point::new(0, 0, TOUCH_HEIGHT),
            end + Point::new(0, 0, TOUCH_HEIGHT),
        ) {
            landing = end;
            break;
        }
        reach /= 2;
    }
    landing.z = map.floor(landing);
    landing
}

fn handoff(frame: &mut Frame, commands: &[Command]) {
    let map = frame.map();
    let bomb = &mut frame.objectives.bomb;
    if let Some(id) = bomb.pickup_lock {
        let p = &frame.players[id as usize];
        if !p.alive() || !near(map, p.pos, bomb.pos, TOUCH_RADIUS) || commands[id as usize].interact
        {
            bomb.pickup_lock = None;
        }
    }
    let Some(id) = bomb.carrier else { return };
    let actor = &frame.players[id as usize];
    let input = commands[id as usize];
    if input.drop_bomb && actor.alive() && !bomb.planted() {
        bomb.pos = toss(map, actor, input.aim);
        bomb.carrier = None;
        bomb.pickup_lock = Some(id);
        bomb.cancel();
        emit(frame, ObjectiveEvent::BombDropped { player: id });
    }
}

pub(super) fn use_action(frame: &mut Frame, commands: &[Command]) {
    handoff(frame, commands);
    let map = frame.map();
    let bomb = &mut frame.objectives.bomb;
    let user = frame
        .players
        .iter()
        .zip(commands)
        .filter(|(p, cmd)| {
            cmd.interact
                && p.alive()
                && p.dash_until <= frame.tick
                && cmd.mx == 0
                && cmd.my == 0
                && !cmd.dash
                && !cmd.jump
                && map.floor(p.pos) == p.pos.z
                && if bomb.planted() {
                    p.team != bomb.attackers && near(map, p.pos, bomb.pos, DEFUSE_REACH)
                } else {
                    Some(p.id) == bomb.carrier && site_at(map, p.pos).is_some()
                }
        })
        .min_by_key(|(p, _)| (Some(p.id) != bomb.user, p.pos.distance_squared(bomb.pos)))
        .map(|(p, _)| p.id);
    if user != bomb.user {
        bomb.cancel();
        if let Some(id) = user {
            bomb.user = user;
            bomb.duration = if !bomb.planted() {
                PLANT_TICKS
            } else if bomb.kit == Some(id) {
                KIT_TICKS
            } else {
                DEFUSE_TICKS
            };
        }
    }
}

fn update_carrier(frame: &mut Frame) {
    let map = frame.map();
    let mut bomb = frame.objectives.bomb;
    if let Some(player) = bomb.carrier {
        let p = &frame.players[player as usize];
        bomb.pos = p.pos;
        if !p.alive() {
            bomb.pos.z = map.floor(bomb.pos);
            bomb.carrier = None;
            bomb.cancel();
            emit(frame, ObjectiveEvent::BombDropped { player });
        }
    }
    if bomb.carrier.is_none() {
        if let Some(p) = frame
            .players
            .iter()
            .filter(|p| {
                p.alive()
                    && Some(p.id) != bomb.pickup_lock
                    && p.team == bomb.attackers
                    && near(map, bomb.pos, p.pos, TOUCH_RADIUS)
            })
            .min_by_key(|p| p.pos.distance_squared(bomb.pos))
        {
            bomb.carrier = Some(p.id);
            bomb.pickup_lock = None;
            bomb.pos = p.pos;
            emit(frame, ObjectiveEvent::BombTaken { player: p.id });
        }
    }
    frame.objectives.bomb = bomb;
}

fn complete_action(frame: &mut Frame) -> Option<EndReason> {
    let map = frame.map();
    let bomb = &mut frame.objectives.bomb;
    let player = bomb.user?;
    let p = &mut frame.players[player as usize];
    if !p.alive() {
        bomb.cancel();
        return None;
    }
    bomb.progress += 1;
    if bomb.progress < bomb.duration {
        return None;
    }
    bomb.cancel();
    if bomb.planted() {
        p.score += OBJECTIVE_BONUS;
        bomb.site = None;
        bomb.explodes_at = 0;
        emit(frame, ObjectiveEvent::Defused { player });
        Some(EndReason::Defused)
    } else {
        let site = site_at(map, p.pos)?;
        p.score += OBJECTIVE_BONUS;
        bomb.site = Some(site);
        bomb.carrier = None;
        bomb.pos = p.pos;
        bomb.explodes_at = frame.tick + BOMB_TIMER;
        frame.phase_end = bomb.explodes_at;
        emit(frame, ObjectiveEvent::Planted { player, site });
        None
    }
}

pub(super) fn resolve(frame: &mut Frame) {
    let bomb = frame.objectives.bomb;
    let attackers = bomb.attackers;
    let defenders = 1 - attackers;
    if let Some(site) = bomb.site {
        if frame.tick >= bomb.explodes_at {
            frame.objectives.bomb.cancel();
            super::super::combat::detonate_charge(frame, bomb.pos);
            emit(frame, ObjectiveEvent::Detonated { site });
            win(frame, attackers, EndReason::Detonated);
            return;
        }
    } else {
        update_carrier(frame);
    }
    if let Some(reason) = complete_action(frame) {
        win(frame, defenders, reason);
        return;
    }
    let mut present = [false; 2];
    let mut alive = [false; 2];
    for p in &frame.players {
        let team = p.team as usize;
        present[team] |= p.connected && !p.kicked;
        alive[team] |= p.alive();
    }
    if present != [true, true] {
        let winner = present
            .iter()
            .position(|&occupied| occupied)
            .map(|team| team as u8);
        finish(frame, winner, EndReason::Forfeit, false);
    } else if !alive[defenders as usize] {
        win(frame, attackers, EndReason::Eliminated);
    } else if !frame.objectives.bomb.planted() {
        if !alive[attackers as usize] {
            win(frame, defenders, EndReason::Eliminated);
        } else if frame.tick >= frame.phase_end {
            win(frame, defenders, EndReason::Time);
        }
    }
}

fn win(frame: &mut Frame, team: u8, reason: EndReason) {
    frame.objectives.bomb.cancel();
    let score = &mut frame.scores[team as usize];
    *score += 1;
    let clinched = *score >= frame.limit;
    let tied_at_limit = frame.round >= 2 * frame.limit.saturating_sub(1) && !clinched;
    finish(
        frame,
        (!tied_at_limit).then_some(team),
        reason,
        !clinched && !tied_at_limit,
    );
}
