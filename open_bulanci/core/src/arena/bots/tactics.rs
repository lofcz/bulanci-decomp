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

fn gun(actor: &Actor) -> bool {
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
    let map = frame.map();
    let away = actor.pos - enemy.pos;
    let mut best = None;
    let mut high = i64::MIN;
    for &(x, y) in &DIRECTIONS {
        let heading = x * away.x + y * away.y;
        if heading < 0 {
            continue;
        }
        for step in [COVER_DISTANCE / 20, COVER_DISTANCE / 10] {
            let mut spot = actor.pos + Point::new(x * step, y * step, 0);
            spot.z = map.support(spot);
            if !map.fits(spot) || (spot.z - actor.pos.z).abs() > HEIGHT {
                continue;
            }
            if frame.mode == Mode::BattleRoyale && !frame.objectives.zone.contains(spot) {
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

impl Mind {
    pub(super) fn engage(
        &self,
        frame: &Frame,
        actor: &Actor,
        enemy: Contact,
        style: Style,
    ) -> bool {
        if frame.mode != Mode::BattleRoyale || self.alert_until > frame.tick {
            return true;
        }
        let zone = frame.objectives.zone;
        let distance = enemy.gap(actor);
        let reach = if gun(actor) { 4 } else { 1 };
        let comfort = 135 + reach * style.aggression as i32 + 85 * i32::from(zone.stage);
        distance <= comfort || style.aggression >= 73 && zone.contains(actor.pos)
    }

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

    pub(super) fn royale_goal(&mut self, frame: &Frame, actor: &Actor, style: Style) -> Point {
        let zone = frame.objectives.zone;
        let center = zone.next_center;
        let gap = flat_sq(actor.pos, center).isqrt() as i32;
        let remaining = zone.closes_at.saturating_sub(frame.tick);
        let danger = !zone.contains(actor.pos)
            || (gap > zone.next_radius
                && remaining < ((gap - zone.next_radius) / 2) as u32 + HZ * 8);
        let wants_gear = !gun(actor) || actor.hp < 72;
        let safe = |p| {
            if danger {
                within(p, center, zone.next_radius)
            } else {
                zone.contains(p)
            }
        };
        if let Some((pos, _)) = self.scout.filter(|&(p, until)| {
            until > frame.tick && safe(p) && (!wants_gear || !at(p, actor.pos, 32))
        }) {
            return pos;
        }
        let epoch = frame.tick / (HZ * 4);
        let loot = frame
            .objectives
            .supplies
            .iter()
            .enumerate()
            .filter(|(_, s)| s.ready_at <= frame.tick && safe(s.pos))
            .filter(|(_, s)| {
                actor.hp < 100
                    || actor.ammo[s.weapon as usize]
                        < super::super::combat::SPAWN_AMMO[s.weapon as usize]
            })
            .min_by_key(|&(i, s)| {
                let chance = style.roll(i as u32 + epoch, 50);
                let priority = match s.weapon {
                    Weapon::MachineGun | Weapon::Shotgun => 61,
                    Weapon::Sniper | Weapon::Rocket => 82,
                    _ => 125,
                };
                flat_sq(actor.pos, s.pos) * (priority + i64::from(chance))
            });
        if let Some((_, s)) = loot {
            let near = within(actor.pos, s.pos, 200 + style.aggression as i32 * 3);
            if wants_gear || near {
                self.scout = Some((s.pos, frame.tick + HZ * 2));
                return s.pos;
            }
        }
        let mut patrol = center;
        let mut merit = i64::MAX;
        let radius = if danger {
            zone.next_radius * 4 / 5
        } else {
            zone.radius
        };
        let origin = if danger { center } else { zone.center };
        for (i, &p) in frame.map().drops.iter().enumerate() {
            if !within(p, origin, radius) || within(actor.pos, p, 140) {
                continue;
            }
            let weight = 24 + style.roll(i as u32 + epoch, 160);
            let score = flat_sq(actor.pos, p) * i64::from(weight);
            if score < merit {
                merit = score;
                patrol = p;
            }
        }
        self.scout = Some((patrol, frame.tick + HZ * (4 + style.roll(epoch, 6))));
        patrol
    }

    pub(super) fn tactical_goal(
        &mut self,
        frame: &Frame,
        actor: &Actor,
        style: Style,
        target: Option<Contact>,
        weapon: Option<Weapon>,
        goal: Point,
    ) -> Point {
        if frame.mode == Mode::Ctf
            || frame.mode == Mode::Competitive
            || frame.mode == Mode::BattleRoyale && !frame.objectives.zone.contains(actor.pos)
        {
            self.retreat = None;
            return goal;
        }
        if let Some((spot, _)) = self.retreat.filter(|&(_, until)| frame.tick < until) {
            return spot;
        }
        self.retreat = None;
        let Some(target) = target else {
            return goal;
        };
        let gap = target.gap(actor);
        let pressure = self.alert_until > frame.tick || actor.hp < 55;
        let cautious = frame.mode == Mode::BattleRoyale && (style.aggression < 51 || !gun(actor));
        if frame.tick >= self.cover_at
            && (pressure || cautious || weapon.is_none() || gap < CLOSE_QUARTERS / 2)
        {
            self.cover_at = frame.tick + 3 * HZ + style.roll(frame.tick, HZ * 2);
            if let Some(pos) = shelter(frame, actor, target, style) {
                self.retreat = Some((pos, frame.tick + HZ + style.roll(frame.tick, HZ * 2)));
                return pos;
            }
        }
        if weapon == Some(Weapon::Sniper) {
            return actor.pos;
        }
        if gap < CLOSE_QUARTERS * 2 && weapon.is_some() {
            let v = target.pos - actor.pos;
            let turn = if style.roll(frame.tick / HZ, 2) == 0 {
                1
            } else {
                -1
            };
            return actor.pos + Point::new(-turn * v.y.signum() * 90, turn * v.x.signum() * 90, 0);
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
        let map = frame.map();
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
