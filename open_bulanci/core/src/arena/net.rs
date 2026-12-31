use super::{Actor, Frame, HZ};
use anyhow::{ensure, Context, Result};
use delta::{SharedPlayers, Snapshot};
use interest::Sample;
use packet::{Payload, Stamp};
use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex};

mod client;
mod delta;
mod feed;
mod interest;
mod packet;
mod peer;

pub use client::{interpolate, Client};
pub use feed::{feed, Feed, LocalView};
pub use interest::{Sound, SoundKind};
pub use packet::DATAGRAM_LIMIT;
pub use peer::Peer;

pub const SPECTATOR_DELAY: u32 = 3 * HZ;
pub const SNAPSHOT_INTERVAL: u32 = HZ / 20;
const INTERPOLATION: u8 = (2 * SNAPSHOT_INTERVAL) as u8;
const HISTORY: u32 = 2 * HZ;
const SHARED_ROSTER: usize = 16;
const EVENT_HISTORY: u32 = HZ / 2;
const MAX_LEAD: u8 = HZ as u8;
pub(crate) const INPUT_BACKUPS: usize = 2;
const _: () = assert!(HISTORY <= u8::MAX as u32);

pub fn perspective(frame: &Frame, seat: u8) -> (Frame, Vec<Sound>) {
    present(frame, Feed::Playing(seat), seat)
}

fn present(frame: &Frame, view: Feed, seat: u8) -> (Frame, Vec<Sound>) {
    let sample = Sample::new(frame.clone());
    let scope = sample.scope(view.target(), Some(seat));
    let mut state = scope.state();
    state.players = frame
        .players
        .iter()
        .map(|p| {
            if scope.mask & interest::bit(p.id) == 0 {
                delta::redact(p)
            } else {
                interest::Access::to(frame.player(seat), p).project(p)
            }
        })
        .collect();
    let mut events = Vec::new();
    let mut sounds = Vec::new();
    scope.events(&mut events, &mut sounds);
    state
        .events
        .extend(events.into_iter().map(|(_, event)| event));
    (state, sounds)
}

struct Broadcast {
    state: Arc<Frame>,
    payload: Payload,
}

#[derive(Default)]
pub struct Replicator {
    frames: VecDeque<Sample>,
    standby: Option<Sample>,
    broadcasts: Mutex<HashMap<(u8, bool), Broadcast>>,
    changes: Mutex<HashMap<u8, Arc<SharedPlayers>>>,
}

impl Replicator {
    pub fn begin_tick(&mut self, frame: &Frame) {
        if let Some(last) = self.frames.back() {
            if frame.tick == last.frame.tick {
                return;
            }
            if frame.tick < last.frame.tick {
                self.frames.clear();
                self.standby = None;
            }
        }
        self.broadcasts.get_mut().unwrap().clear();
        self.changes.get_mut().unwrap().clear();
        let first = frame.tick.saturating_sub(SPECTATOR_DELAY + HISTORY);
        while self.frames.front().is_some_and(|s| s.frame.tick < first) {
            self.frames.pop_front();
        }
        if self.standby.is_none() {
            let players = frame
                .players
                .iter()
                .map(|p| Actor {
                    id: p.id,
                    name: p.name.clone(),
                    team: p.team,
                    connected: p.connected,
                    bot: p.bot,
                    ..Actor::default()
                })
                .collect();
            self.standby = Some(Sample::new(Frame {
                tick: frame.tick,
                playtest: frame.playtest.clone(),
                bot_skill: frame.bot_skill,
                economy: frame.economy,
                map: frame.map,
                mode: frame.mode,
                limit: frame.limit,
                players,
                ..Frame::default()
            }));
        }
        let mut sample = Sample::new(frame.clone());
        if frame.players.len() >= SHARED_ROSTER && frame.tick.is_multiple_of(SNAPSHOT_INTERVAL) {
            sample.index_sight();
        }
        self.frames.push_back(sample);
    }

    fn at(&self, tick: u32) -> Option<&Sample> {
        let start = self.frames.front()?.frame.tick;
        let index = tick.checked_sub(start)? as usize;
        if let Some(frame) = self.frames.get(index).filter(|s| s.frame.tick == tick) {
            return Some(frame);
        }
        let i = self
            .frames
            .binary_search_by_key(&tick, |s| s.frame.tick)
            .ok()?;
        self.frames.get(i)
    }

    fn source(&self, live_tick: u32, observer: bool) -> Option<&Sample> {
        if !observer {
            return self.at(live_tick);
        }
        live_tick
            .checked_sub(SPECTATOR_DELAY)
            .and_then(|tick| self.at(tick))
            .or(self.standby.as_ref())
    }

    pub fn packets(&self, peer: &mut Peer) -> Vec<Vec<u8>> {
        self.try_packets(peer).unwrap_or_else(|error| {
            eprintln!("Arena snapshot unavailable: {error}");
            Vec::new()
        })
    }

    pub fn try_packets(&self, peer: &mut Peer) -> Result<Vec<Vec<u8>>> {
        let live = &self.frames.back().context("missing server tick")?.frame;
        let tick = live.tick;
        ensure!(
            peer.seat.is_none_or(|id| live.player(id).is_some()),
            "unassigned seat"
        );
        let past = tick.checked_sub(SPECTATOR_DELAY).and_then(|at| self.at(at));
        let feed = feed(live, peer.seat, peer.preferred(), past.map(|s| &s.frame));
        let observer = feed == Feed::Delayed;
        let current = self.source(tick, observer).context("missing arena frame")?;
        peer.begin(tick, &current.frame, feed);
        let (mut stamp, sent) = peer.stamp(tick);
        let baseline = sent
            .and_then(|base| self.source(base.stamp.tick, observer))
            .filter(|s| s.frame.seed == current.frame.seed && s.frame.mode == current.frame.mode);
        if baseline.is_none() {
            stamp.baseline_age = 0;
        }
        let standby = |s: &Sample| self.standby.as_ref().is_some_and(|x| std::ptr::eq(x, s));
        let at = current.frame.tick;
        let from = baseline
            .filter(|s| !standby(s))
            .map_or_else(
                || at.saturating_sub(SNAPSHOT_INTERVAL - 1),
                |s| s.frame.tick.saturating_add(1),
            )
            .max(at.saturating_sub(EVENT_HISTORY - 1));
        let shared = observer
            && peer.seat.is_none_or(|id| {
                (from..=at).all(|step| {
                    self.at(step)
                        .is_none_or(|s| s.frame.events.is_empty() || feed::out(&s.frame, id))
                })
            });
        let channel = (stamp.baseline_age, peer.seat.is_some());
        if shared {
            if let Some(broadcast) = self.broadcasts.lock().unwrap().get(&channel) {
                peer.remember(stamp, u128::MAX, broadcast.state.clone());
                return Ok(broadcast.payload.packets(stamp));
            }
        }
        let view = current.scope(feed.target(), peer.seat);
        let mut snapshot = Snapshot {
            feed,
            state: view.state(),
            events: Vec::new(),
            sounds: Vec::new(),
        };
        if !standby(current) {
            for tick in from..=at {
                if let Some(frame) = self.at(tick).filter(|s| !s.frame.events.is_empty()) {
                    let event_view = match (feed, peer.seat) {
                        (Feed::Following(target), Some(owner)) => {
                            if feed::feed(&frame.frame, Some(owner), Some(target), None) == feed {
                                feed
                            } else {
                                Feed::Playing(owner)
                            }
                        }
                        (Feed::Delayed, Some(owner)) => {
                            if !feed::out(&frame.frame, owner) {
                                continue;
                            }
                            feed
                        }
                        _ => feed,
                    };
                    frame
                        .event_scope(event_view.target(), peer.seat)
                        .events(&mut snapshot.events, &mut snapshot.sounds);
                }
            }
        }
        if observer && peer.seat.is_some() {
            feed::ballot(&mut snapshot.state, live);
            snapshot.events.retain(|(_, e)| !feed::live_ballot(e));
            let start = sent.map_or_else(
                || tick.saturating_sub(SNAPSHOT_INTERVAL - 1),
                |s| s.stamp.tick.saturating_add(1),
            );
            for at in start.max(tick.saturating_sub(EVENT_HISTORY - 1))..=tick {
                if let Some(frame) = self.at(at) {
                    snapshot.events.extend(
                        frame
                            .frame
                            .events
                            .iter()
                            .filter(|e| feed::live_ballot(e))
                            .map(|&e| (at.saturating_sub(SPECTATOR_DELAY), e)),
                    );
                }
            }
        }
        let old = baseline
            .zip(sent)
            .map(|(s, base)| (s.frame.players.as_slice(), base));
        let recipient = if observer { None } else { peer.seat };
        let players = &current.frame.players;
        let shared_players = old
            .filter(|_| recipient.is_some() && players.len() >= SHARED_ROSTER)
            .map(|(baseline, _)| {
                self.changes
                    .lock()
                    .unwrap()
                    .entry(stamp.baseline_age)
                    .or_insert_with(|| Arc::new(SharedPlayers::new(players, baseline)))
                    .clone()
            });
        let data = snapshot.encode(
            players,
            recipient,
            view.mask,
            old,
            shared_players.as_deref(),
        )?;
        let payload = Payload::new(data, shared)?;
        let packets = payload.packets(stamp);
        let state = Arc::new(snapshot.state);
        peer.remember(stamp, view.mask, state.clone());
        if shared {
            self.broadcasts
                .lock()
                .unwrap()
                .insert(channel, Broadcast { state, payload });
        }
        Ok(packets)
    }
}

#[cfg(test)]
mod tests;
