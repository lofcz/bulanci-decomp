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
