use super::*;
use crate::arena::combat::{aim_at, view_range, HEIGHT};

#[cfg(test)]
mod tests;

pub const RADIO_LIFETIME: u32 = 5 * HZ;
const COOLDOWN: u32 = 3 * HZ / 2;
const TEAM_LIMIT: usize = 3;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Radio {
    Mark,
    Danger,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Callout {
    pub player: u8,
    pub team: u8,
    pub pos: Point,
    pub kind: Radio,
    pub expires: u32,
}

fn target(map: &Map, sender: &Actor, requested: Point) -> Point {
    let eye = aim_at(sender);
    let delta = requested - eye;
    let range = i64::from(view_range(sender.weapon));
    let distance2 = eye.distance_squared(requested);
    let mut end = if distance2 > range * range {
        let distance = (distance2 - 1).isqrt() + 1;
        let project = |n: i32| (i64::from(n) * range / distance) as i32;
        eye + Point::new(project(delta.x), project(delta.y), project(delta.z))
    } else {
        requested
    };
    end.z = end.z.clamp(0, map.floor(end) + HEIGHT);
    map.trace(eye, end).map_or(end, |hit| hit.pos)
}

fn enabled(frame: &Frame) -> bool {
    frame.mode.team_play() && matches!(frame.phase, Phase::Live | Phase::Warmup)
}

pub(super) fn tick(frame: &mut Frame, commands: &[Command], held: &mut u128) {
    let previous = std::mem::take(held);
    if !frame.mode.team_play() {
        frame.objectives.radio.clear();
        return;
    }
    let map = &*frame.level();
    let active = enabled(frame);
    frame.objectives.radio.retain(|call| {
        active && call.expires > frame.tick && frame.players[call.player as usize].connected
    });
    for (actor, &command) in frame.players.iter().zip(commands) {
        let Some(kind) = command.radio else { continue };
        let requested = command.radio_at.unwrap_or(command.aim);
        let bit = 1u128 << actor.id;
        *held |= bit;
        if !active
            || previous & bit != 0
            || !actor.alive()
            || actor.team >= 2
            || !command.valid()
            || requested == Point::default()
        {
            continue;
        }
        let calls = &mut frame.objectives.radio;
        if let Some(old) = calls.iter().find(|call| call.player == actor.id) {
            if old.expires - frame.tick > RADIO_LIFETIME - COOLDOWN {
                continue;
            }
        } else if calls.iter().filter(|call| call.team == actor.team).count() >= TEAM_LIMIT {
            continue;
        }
        calls.retain(|call| call.player != actor.id);
        calls.push(Callout {
            player: actor.id,
            team: actor.team,
            pos: target(map, actor, requested),
            kind,
            expires: frame.tick + RADIO_LIFETIME,
        });
    }
}

pub(crate) fn valid_radio(frame: &Frame, listener: Option<u8>) -> bool {
    let calls = &frame.objectives.radio;
    if calls.is_empty() {
        return true;
    }
    if !enabled(frame) || calls.len() > TEAM_LIMIT * 2 {
        return false;
    }
    let map = &*frame.level();
    let mut count = [0; 2];
    let mut seen = 0u128;
    for call in calls {
        let Some(sender) = frame.player(call.player) else {
            return false;
        };
        if !sender.connected
            || sender.team != call.team
            || call.team >= 2
            || listener.is_some_and(|id| frame.player(id).is_none_or(|p| p.team != call.team))
            || call.expires <= frame.tick
            || call.expires - frame.tick > RADIO_LIFETIME
            || !(0..=map.width).contains(&call.pos.x)
            || !(0..=map.height).contains(&call.pos.y)
            || !(0..=i32::from(i16::MAX)).contains(&call.pos.z)
        {
            return false;
        }
        let bit = 1u128 << call.player;
        count[call.team as usize] += 1;
        if seen & bit != 0 || count[call.team as usize] > TEAM_LIMIT {
            return false;
        }
        seen |= bit;
    }
    true
}
