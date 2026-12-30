use super::super::{
    rules::{Cooldown, ObjectiveEvent},
    Actor, Event, Frame, Mode,
};
use super::{present, Sound, SPECTATOR_DELAY};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Feed {
    Playing(u8),
    Following(u8),
    Delayed,
}

impl Feed {
    pub fn target(self) -> Option<u8> {
        match self {
            Self::Playing(id) | Self::Following(id) => Some(id),
            Self::Delayed => None,
        }
    }

    pub(super) fn valid(self, seat: Option<u8>, frame: &Frame, tick: u32) -> bool {
        match (self, seat) {
            (Self::Playing(id), Some(owner)) => {
                id == owner && tick == frame.tick && frame.player(id).is_some()
            }
            (Self::Following(id), Some(owner)) => {
                tick == frame.tick && feed(frame, Some(owner), Some(id), None) == self
            }
            (Self::Delayed, Some(owner)) => {
                frame.tick.checked_add(SPECTATOR_DELAY) == Some(tick)
                    && eliminated(frame, owner).is_some()
            }
            (Self::Delayed, None) => {
                frame.tick <= tick
                    && (tick - frame.tick >= SPECTATOR_DELAY
                        || frame.players.iter().all(|actor| !actor.visible))
            }
            _ => false,
        }
    }
}

pub(super) fn out(frame: &Frame, seat: u8) -> bool {
    eliminated(frame, seat).is_some()
}

fn eliminated(frame: &Frame, seat: u8) -> Option<&Actor> {
    if !matches!(frame.mode, Mode::BattleRoyale | Mode::Lives) {
        return None;
    }
    frame
        .player(seat)
        .filter(|p| p.connected && !p.kicked && !p.alive() && p.lives == 0 && p.respawn_at == 0)
}

pub fn feed(
    frame: &Frame,
    seat: Option<u8>,
    preferred: Option<u8>,
    delayed: Option<&Frame>,
) -> Feed {
    let Some(id) = seat else { return Feed::Delayed };
    let Some(actor) = frame
        .player(id)
        .filter(|p| p.connected && !p.kicked && !p.alive())
    else {
        return Feed::Playing(id);
    };
    if frame.mode == Mode::Competitive {
        let eligible = |p: &Actor| actor.allied(p) && p.alive() && !p.kicked;
        if let Some(target) = preferred
            .and_then(|id| frame.player(id))
            .filter(|p| eligible(p))
            .or_else(|| frame.players.iter().find(|p| eligible(p)))
        {
            return Feed::Following(target.id);
        }
    }
    if eliminated(frame, id).is_some()
        && delayed.is_some_and(|past| {
            past.tick.checked_add(SPECTATOR_DELAY) == Some(frame.tick)
                && (frame.map, frame.mode, frame.round, frame.seed)
                    == (past.map, past.mode, past.round, past.seed)
                && eliminated(past, id)
                    .is_some_and(|old| old.spawned == actor.spawned && old.deaths == actor.deaths)
        })
    {
        return Feed::Delayed;
    }
    Feed::Playing(id)
}

pub(super) fn live_ballot(event: &Event) -> bool {
    matches!(
        event,
        Event::Objective(
            ObjectiveEvent::VoteStarted { .. }
                | ObjectiveEvent::VotePassed(_)
                | ObjectiveEvent::VoteFailed(_)
        )
    )
}

pub(super) fn ballot(dest: &mut Frame, live: &Frame) {
    dest.objectives.vote = live.objectives.vote.map(|mut vote| {
        vote.expires_at = vote.expires_at.saturating_sub(SPECTATOR_DELAY);
        vote
    });
    dest.objectives
        .vote_locks
        .clone_from(&live.objectives.vote_locks);
    for lock in &mut dest.objectives.vote_locks {
        let (Cooldown::Player { until, .. } | Cooldown::Issue { until, .. }) = lock;
        *until = until.saturating_sub(SPECTATOR_DELAY);
    }
}

#[derive(Default)]
pub struct LocalView {
    frames: VecDeque<Frame>,
}

impl LocalView {
    pub fn sample(
        &mut self,
        frame: &Frame,
        seat: u8,
        preferred: Option<u8>,
    ) -> (Feed, Frame, Vec<Sound>) {
        if eliminated(frame, seat).is_some() {
            if self.frames.back().is_some_and(|f| {
                f.tick > frame.tick
                    || f.seed != frame.seed
                    || f.map != frame.map
                    || f.round != frame.round
                    || f.mode != frame.mode
            }) {
                self.frames.clear();
            }
            if self.frames.back().is_none_or(|f| f.tick != frame.tick) {
                self.frames.push_back(frame.clone());
            }
            let start = frame.tick.saturating_sub(SPECTATOR_DELAY);
            while self.frames.front().is_some_and(|f| f.tick < start) {
                self.frames.pop_front();
            }
        } else {
            self.frames.clear();
        }
        let view = feed(frame, Some(seat), preferred, self.frames.front());
        if view == Feed::Delayed {
            let mut delayed = self.frames.front().unwrap().clone();
            ballot(&mut delayed, frame);
            delayed.events.retain(|e| !live_ballot(e));
            delayed
                .events
                .extend(frame.events.iter().filter(|e| live_ballot(e)));
            return (view, delayed, Vec::new());
        }
        let (scene, sounds) = present(frame, view, seat);
        (view, scene, sounds)
    }
}
