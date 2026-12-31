use super::*;

pub(super) const DIRECTIONS: [(i32, i32); 8] = [
    (10, 0),
    (7, 7),
    (0, 10),
    (-7, 7),
    (-10, 0),
    (-7, -7),
    (0, -10),
    (7, -7),
];
const COVER_DISTANCE: i32 = 165;

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub(super) enum Duty {
    Anchor,
    Scout,
    #[default]
    Support,
}

pub(super) fn deploy(frame: &Frame, minds: &mut [Mind]) {
    if !matches!(frame.mode, Mode::Competitive | Mode::Ctf) {
        return;
    }
    for team in 0..2 {
        let players = frame.players.iter().filter(|p| p.team == team && p.alive());
        let bots = players.clone().filter_map(|p| {
            let style = minds.get(p.id as usize)?.agent.as_ref()?.style;
            let carrying = match frame.mode {
                Mode::Competitive => {
                    frame.objectives.bomb.attackers == team
                        && frame.objectives.bomb.carrier == Some(p.id)
                }
                Mode::Ctf => frame.objectives.flags[1 - team as usize].carrier == Some(p.id),
                _ => false,
            };
            (!carrying).then_some((p.id, style))
        });
        let anchor = if players.count() >= 3 && bots.clone().count() > 1 {
            bots.clone()
                .max_by_key(|(_, style)| (style.anchor, style.seed))
                .map(|(id, _)| id)
        } else {
            None
        };
        let scout = bots
            .filter(|(id, _)| Some(*id) != anchor)
            .max_by_key(|(_, style)| (style.scout, style.seed))
            .map(|(id, _)| id);
        for (actor, mind) in frame.players.iter().zip(&mut *minds) {
            if actor.team != team {
                continue;
            }
            let Some(agent) = mind.agent.as_mut() else {
                continue;
            };
            let duty = if Some(actor.id) == anchor {
                Duty::Anchor
            } else if Some(actor.id) == scout {
                Duty::Scout
            } else {
                Duty::Support
            };
            if agent.style.duty != duty {
                agent.style.duty = duty;
                mind.sweep = competitive::Sweep::default();
            }
        }
    }
}

pub(super) fn urgent(frame: &Frame, actor: &Actor) -> bool {
    match frame.mode {
        Mode::Ctf => frame
            .objectives
            .flags
            .iter()
            .any(|f| f.carrier == Some(actor.id)),
        Mode::Competitive => {
            let bomb = frame.objectives.bomb;
            bomb.carrier == Some(actor.id) || bomb.planted() && actor.team != bomb.attackers
        }
        Mode::BattleRoyale => !frame.objectives.zone.contains(actor.pos),
        _ => false,
    }
}

pub(super) fn gun(actor: &Actor) -> bool {
    [
        Weapon::Shotgun,
        Weapon::MachineGun,
        Weapon::Sniper,
        Weapon::Rocket,
    ]
    .iter()
    .any(|&weapon| actor.ammo[weapon as usize] > 0)
}

fn shelter(frame: &Frame, actor: &Actor, enemy: Contact, style: Style) -> Option<Point> {
    let map = frame.terrain();
    let away = actor.pos - enemy.pos;
    let mut best = None;
    let mut high = i64::MIN;
    for &(x, y) in &DIRECTIONS {
        let heading = x * away.x + y * away.y;
        if heading < 0 {
            continue;
        }
        for step in [COVER_DISTANCE / 20, COVER_DISTANCE / 10] {
            let spot = map.walk(actor.pos, x * step, y * step);
            if within(actor.pos, spot, 2 * RADIUS)
                || spot.z != map.support(spot)
                || (spot.z - actor.pos.z).abs() > HEIGHT
                || !travel::landing_safe(frame, actor, spot)
                || map.walk(actor.pos, spot.x - actor.pos.x, spot.y - actor.pos.y) != spot
            {
                continue;
            }
            let covered = !map.clear(enemy.pos + EYES, spot + EYES);
            let direct = map.clear(aim_at(actor), spot + EYES);
            if !covered && !direct {
                continue;
            }
            let bias = style.roll(frame.tick.wrapping_add((x * y) as u32), 15);
            let score = 120 * i64::from(covered)
                + 32 * i64::from(direct)
                + i64::from(heading) / 120
                + i64::from(bias);
            if score > high {
                best = Some(spot);
                high = score;
            }
        }
    }
    best
}

fn peek(frame: &Frame, actor: &Actor, point: Point, left: bool) -> Point {
    let terrain = frame.terrain();
    let v = point - actor.pos;
    let turn = if left { -1 } else { 1 };
    let mut fallback = actor.pos;
    for sign in [turn, -turn] {
        let step = sign * 2 * RADIUS;
        let edge = terrain.walk(actor.pos, -v.y.signum() * step, v.x.signum() * step);
        if at(edge, actor.pos, WAYPOINT)
            || (frame.mode == Mode::BattleRoyale && !frame.objectives.zone.contains(edge))
        {
            continue;
        }
        if visible(frame, edge + EYES, point + EYES) {
            return edge;
        }
        if fallback == actor.pos {
            fallback = edge;
        }
    }
    fallback
}

impl Mind {
    pub(super) fn watch(&self, frame: &Frame, actor: &Actor, style: Style) -> Point {
        if let Some((pos, _)) = self
            .last_known
            .filter(|(_, seen)| frame.tick - *seen < 2 * HZ)
        {
            return pos + EYES;
        }
        let dir = style.roll(frame.tick / (HZ * 2), DIRECTIONS.len() as u32) as usize;
        let (x, y) = DIRECTIONS[dir];
        aim_at(actor) + Point::new(x * 20, y * 20, 0)
    }

    pub(super) fn tactical_goal(
        &mut self,
        frame: &Frame,
        actor: &Actor,
        style: Style,
        target: Option<Contact>,
        order: program::Order,
        goal: Point,
    ) -> Point {
        use program::Action;
        if urgent(frame, actor) {
            self.retreat = None;
            return goal;
        }
        if let Some((spot, _)) = self.retreat.filter(|&(_, until)| frame.tick < until) {
            return spot;
        }
        self.retreat = None;
        let Some(target) = target else {
            if order.action == Action::Watch {
                return actor.pos;
            }
            if order.action == Action::Peek {
                if let Some((point, _)) = self.last_known {
                    return peek(frame, actor, point, order.left);
                }
            }
            return goal;
        };
        if frame.tick >= self.cover_at && order.action == Action::Cover {
            self.cover_at = frame.tick + 3 * HZ + style.roll(frame.tick, HZ * 2);
            if let Some(pos) = shelter(frame, actor, target, style) {
                self.retreat = Some((pos, frame.tick + HZ + style.roll(frame.tick, HZ * 2)));
                return pos;
            }
        }
        if order.action == Action::Hold {
            return actor.pos;
        }
        if matches!(order.action, Action::Strafe | Action::Flank) {
            let v = target.pos - actor.pos;
            let turn = if order.left { -1 } else { 1 };
            let step = if order.action == Action::Flank {
                172
            } else {
                90
            };
            let span = flat_sq(actor.pos, target.pos).isqrt().max(1) as i32;
            let side = Point::new(-turn * v.y * step / span, turn * v.x * step / span, 0);
            let forward = if order.action == Action::Flank {
                Point::new(v.x / 3, v.y / 3, 0)
            } else {
                Point::default()
            };
            for sign in [1, -1] {
                let spot = frame.terrain().walk(
                    actor.pos,
                    forward.x + side.x * sign,
                    forward.y + side.y * sign,
                );
                if !within(spot, actor.pos, 2 * RADIUS)
                    && (frame.mode != Mode::BattleRoyale || frame.objectives.zone.contains(spot))
                {
                    return spot;
                }
            }
        }
        goal
    }
}

impl Mind {
    pub(super) fn make_room(&mut self, frame: &Frame, actor: &Actor, goal: Point) -> Option<Point> {
        if !frame.mode.team_play() {
            return None;
        }
        if let Some((edge, spot, until)) = self.let_pass {
            if frame.tick < until {
                if !at(actor.pos, edge, 3) {
                    return Some(edge);
                }
                self.let_pass = Some((spot, spot, until));
                return Some(spot);
            }
            self.let_pass = None;
            self.path.clear();
            self.next_route = frame.tick;
            self.stuck = 0;
        }
        if self.stuck == 0 || !staggered(frame, actor, LOOK_INTERVAL) {
            return None;
        }
        let carrying = |p: &Actor| {
            frame.objectives.bomb.carrier == Some(p.id)
                || frame
                    .objectives
                    .flags
                    .iter()
                    .any(|f| f.carrier == Some(p.id))
        };
        let priority = |p: &Actor| (p.bot, !carrying(p), p.id);
        let toward = self.path.front().copied().unwrap_or(goal) - actor.pos;
        let blocker = frame.players.iter().find(|p| {
            if !actor.allied(p) || !p.alive() || !at(p.pos, actor.pos, 3 * RADIUS) {
                return false;
            }
            let delta = p.pos - actor.pos;
            delta.x * toward.x + delta.y * toward.y > 0
        })?;
        if priority(blocker) >= priority(actor)
            && !frame.players.iter().any(|p| {
                actor.allied(p)
                    && p.alive()
                    && priority(p) < priority(actor)
                    && at(p.pos, blocker.pos, 3 * RADIUS)
            })
        {
            return None;
        }
        let away = actor.pos - blocker.pos;
        let (x, y) = if away.x.abs() > away.y.abs() {
            (away.x.signum(), 0)
        } else {
            (0, away.y.signum())
        };
        let map = frame.terrain();
        let stride = 3 * RADIUS;
        let turn = if x * away.y - y * away.x < 0 { -1 } else { 1 };
        let mut edge = actor.pos;
        for _ in 0..5 {
            for turn in [turn, -turn] {
                let spot = map.walk(edge, -y * turn * stride, x * turn * stride);
                if within(spot, edge, 2 * RADIUS + WAYPOINT)
                    || (spot.z - actor.pos.z).abs() > HEIGHT
                {
                    continue;
                }
                if frame
                    .players
                    .iter()
                    .any(|p| actor.allied(p) && p.alive() && at(spot, p.pos, 2 * RADIUS))
                {
                    continue;
                }
                self.let_pass = Some((edge, spot, frame.tick + HZ * 3 / 2));
                self.path.clear();
                self.next_route = frame.tick;
                return Some(edge);
            }
            let next = map.walk(edge, x * stride, y * stride);
            if edge == next {
                break;
            }
            edge = next;
        }
        None
    }
}
