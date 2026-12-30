use super::super::combat::view_range;
use super::super::rules::{Callout, Radio, RADIO_LIFETIME};
use super::*;

pub(super) enum Response {
    Rally(Point),
    Watch(Point),
}

fn available(frame: &Frame, actor: &Actor) -> bool {
    if tactics::urgent(frame, actor) {
        return false;
    }
    match frame.mode {
        Mode::Competitive => {
            let bomb = frame.objectives.bomb;
            !bomb.planted() && (actor.team != bomb.attackers || bomb.carrier.is_some())
        }
        Mode::Ctf => frame.objectives.flags.iter().all(|flag| flag.home()),
        Mode::Tdm => true,
        _ => false,
    }
}

fn rally(frame: &Frame, actor: &Actor, call: &Callout) -> Option<Response> {
    let helper = frame
        .players
        .iter()
        .filter(|p| {
            p.bot && p.alive() && p.id != call.player && p.team == actor.team && available(frame, p)
        })
        .min_by_key(|p| (p.pos.distance_squared(call.pos), p.id))?;
    if helper.id != actor.id {
        return None;
    }
    let map = frame.terrain();
    let mut pos = call.pos;
    pos.z = map.support(pos);
    if !map.fits(pos) {
        let toward = frame.player(call.player)?.pos - pos;
        pos.x += toward.x.signum() * 2 * RADIUS;
        pos.y += toward.y.signum() * 2 * RADIUS;
        pos.z = map.support(pos);
    }
    if !map.fits(pos) {
        return None;
    }
    if at(actor.pos, pos, 4 * RADIUS) && map.clear(aim_at(actor), pos + EYES) {
        pos = actor.pos;
    }
    Some(Response::Rally(pos))
}

impl Mind {
    pub(super) fn respond(&self, frame: &Frame, actor: &Actor, style: Style) -> Option<Response> {
        if frame.objectives.radio.is_empty()
            || self.target.is_some()
            || actor.flash_until > frame.tick
            || self.alert_until > frame.tick
            || self
                .last_known
                .is_some_and(|(_, seen)| frame.tick - seen < 2 * HZ)
            || !available(frame, actor)
        {
            return None;
        }
        let delay = HZ / 3 + (100 - style.skill) / 5 + (100 - style.teamwork) / 4;
        let call = frame.objectives.radio.iter().rev().find(|call| {
            call.team == actor.team
                && call.player != actor.id
                && frame.tick < call.expires
                && frame.tick >= call.expires.saturating_sub(RADIO_LIFETIME) + delay
                && within(actor.pos, call.pos, view_range(Weapon::Pistol))
        })?;
        match call.kind {
            Radio::Danger => Some(Response::Watch(call.pos)),
            Radio::Mark => rally(frame, actor, call),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) struct Report {
    speaker: u8,
    point: Point,
    delivered: u32,
    expires: u32,
}

impl Report {
    fn new(frame: &Frame, speaker: &Actor, sighting: Point, style: Style) -> Self {
        let sector = |x: i32| x.div_euclid(HEIGHT) * HEIGHT + HEIGHT / 2;
        let point = Point::new(sector(sighting.x), sector(sighting.y), sighting.z);
        let delivered = frame.tick + HZ / 4 + (100 - style.teamwork) / 8;
        Self {
            speaker: speaker.id,
            point,
            delivered,
            expires: delivered + HZ * 2,
        }
    }
}

pub(super) fn share(frame: &Frame, minds: &mut [Mind]) {
    if !frame.mode.team_play()
        || frame.phase != Phase::Live
        || !frame.tick.is_multiple_of(LOOK_INTERVAL)
    {
        return;
    }
    for side in [0, 1] {
        let eligible =
            |p: &&Actor| p.bot && p.team == side && p.alive() && p.flash_until <= frame.tick;
        if frame.players.iter().filter(eligible).any(|p| {
            minds[p.id as usize]
                .report
                .is_some_and(|r| frame.tick < r.expires)
        }) {
            continue;
        }
        let source = frame
            .players
            .iter()
            .filter(eligible)
            .filter_map(|p| {
                let mind = &minds[p.id as usize];
                let agent = mind.agent.as_ref()?;
                let enemy = mind.target?;
                let (position, seen) = mind.last_known?;
                if !available(frame, p)
                    || mind.life != p.spawned
                    || frame.tick > seen + 1
                    || frame.tick < enemy.ready + HZ / 6
                    || agent.style.roll(enemy.acquired, 100) >= agent.style.teamwork
                {
                    return None;
                }
                Some((p, position))
            })
            .min_by_key(|(p, _)| (p.hp, p.id));
        let Some((speaker, position)) = source else {
            continue;
        };
        let candidate = frame
            .players
            .iter()
            .filter(eligible)
            .filter_map(|p| {
                let mind = &minds[p.id as usize];
                let style = mind.agent.as_ref()?.style;
                if p.id == speaker.id
                    || mind.life != p.spawned
                    || !available(frame, p)
                    || mind.target.is_some()
                    || mind.alert_until > frame.tick
                    || !within(p.pos, speaker.pos, view_range(Weapon::Pistol))
                {
                    return None;
                }
                let distance = p.pos.distance_squared(speaker.pos).isqrt();
                let cost = distance * i64::from(200 - style.teamwork);
                Some((cost, p.id, style))
            })
            .min_by_key(|&(cost, id, _)| (cost, id));
        if let Some((_, helper, style)) = candidate {
            minds[helper as usize].report = Some(Report::new(frame, speaker, position, style));
        }
    }
}

impl Mind {
    pub(super) fn call(&self, frame: &Frame, actor: &Actor) -> Option<Report> {
        let report = self.report?;
        (frame.tick >= report.delivered
            && frame.tick < report.expires
            && available(frame, actor)
            && actor.flash_until <= frame.tick
            && self.target.is_none()
            && self.alert_until <= frame.tick
            && frame
                .player(report.speaker)
                .is_some_and(|p| actor.allied(p)))
        .then_some(report)
    }

    pub(super) fn support(
        &self,
        frame: &Frame,
        actor: &Actor,
        report: Report,
        order: program::Order,
    ) -> Option<Response> {
        let threat = report.point + EYES;
        if order.action == program::Action::Watch {
            return Some(Response::Watch(threat));
        }
        if order.action != program::Action::Assist {
            return None;
        }
        let friend = frame.player(report.speaker)?;
        let vector = report.point - friend.pos;
        let forward = Point::new(vector.x / 3, vector.y / 3, 0);
        let side = Point::new(-vector.y.signum(), vector.x.signum(), 0);
        let lane = if order.left { -1 } else { 1 };
        let terrain = frame.terrain();
        for sign in [lane, -lane] {
            let dx = forward.x + side.x * CLOSE_QUARTERS * sign;
            let dy = forward.y + side.y * CLOSE_QUARTERS * sign;
            let place = terrain.walk(friend.pos, dx, dy);
            if !within(friend.pos, place, 3 * RADIUS) && terrain.fits(place) {
                if at(actor.pos, place, RADIUS) {
                    return Some(Response::Watch(threat));
                }
                return Some(Response::Rally(place));
            }
        }
        Some(Response::Watch(threat))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::bots::tests::encounter;

    #[test]
    fn one_partner_receives_a_delayed_sector_never_a_firing_solution() {
        let mut frame = encounter();
        frame.players[1].pos = Point::new(283, 48, 0);
        for id in [2, 3] {
            let mut helper = frame.players[0].clone();
            helper.id = id;
            helper.pos = Point::new(80, 48 + 60 * i32::from(id), 0);
            helper.aim = helper.pos + Point::new(-128, 0, HEIGHT / 2);
            frame.players.push(helper);
        }
        let mut squad = Squad::default();
        for id in [0, 2, 3] {
            squad.configure(&frame, id, "support", 500).unwrap();
        }
        let mut commands = [Command::default(); 4];
        let mut call = None;
        for tick in 0..3 * HZ {
            frame.tick = tick;
            squad.command(&frame, &mut commands);
            if let Some(report) = squad.minds[2].report {
                call = Some(report);
                break;
            }
        }
        let report = call.unwrap();
        assert_eq!(report.speaker, 0);
        assert!(squad.minds[3].report.is_none());
        assert_ne!(report.point, frame.players[1].pos);
        assert!(within(report.point, frame.players[1].pos, HEIGHT));
        assert!(report.delivered > frame.tick);
        assert!(squad.minds[2].call(&frame, &frame.players[2]).is_none());
        frame.players[1].visible = false;
        frame.players[1].pos = Point::new(499, 48, 0);
        frame.tick = report.delivered;
        assert_eq!(squad.minds[2].call(&frame, &frame.players[2]), Some(report));
        squad.command(&frame, &mut commands);
        assert!(!commands[2].fire);
        assert!(squad.minds[2].target.is_none() && squad.minds[2].last_known.is_none());
        assert!(squad.minds[2].report.is_some());
        frame.tick = report.expires;
        assert!(squad.minds[2].call(&frame, &frame.players[2]).is_none());
    }
}
