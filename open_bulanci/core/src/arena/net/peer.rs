use super::super::{combat::MAX_REWIND, Command, VoteCommand};
use super::{Stamp, HISTORY, INTERPOLATION, MAX_LEAD};
use anyhow::{ensure, Result};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, VecDeque};

const BACKUPS: usize = 2;
const COMMAND: u8 = 0x43;
const MAX_INPUT_BYTES: usize = 192;
const SMOOTHING: f32 = 8.0;
pub(super) const MIN_LEAD: u8 = BACKUPS as u8 + 1;

#[derive(Clone, Copy, Serialize, Deserialize)]
struct Input {
    tick: u32,
    cmd: Command,
}

#[derive(Serialize, Deserialize)]
struct Move {
    kind: u8,
    ack: Option<u32>,
    head: Input,
    backup: [Option<Input>; BACKUPS],
}

pub(super) fn transmit(
    ack: Option<u32>,
    tick: u32,
    cmd: Command,
    pending: &VecDeque<(u32, Command)>,
) -> Vec<u8> {
    let mut recent = pending.iter().rev().filter(|(t, _)| *t < tick);
    let backup = std::array::from_fn(|_| recent.next().map(|&(tick, cmd)| Input { tick, cmd }));
    let packet = Move {
        kind: COMMAND,
        ack,
        head: Input { tick, cmd },
        backup,
    };
    postcard::to_allocvec(&packet).expect("fixed command format")
}

pub(super) fn hold(previous: Command, next: Option<&Command>) -> Command {
    let mut cmd = Command {
        weapon: None,
        dash: false,
        vote: VoteCommand::default(),
        ..previous
    };
    if let Some(next) = next {
        if cmd.mx != next.mx {
            cmd.mx = 0;
        }
        if cmd.my != next.my {
            cmd.my = 0;
        }
        cmd.fire &= next.fire;
        cmd.interact &= next.interact;
    }
    cmd
}

#[derive(Default)]
struct Timing {
    latency: Option<f32>,
    jitter: f32,
}

impl Timing {
    fn acknowledge(&mut self, sample: u32) {
        let sample = sample as f32;
        let old = self.latency.unwrap_or(sample);
        self.jitter += ((sample - old).abs() - self.jitter) / SMOOTHING;
        self.latency = Some(old + (sample - old) / SMOOTHING);
    }

    fn lead(&self) -> u8 {
        let window = self.latency.unwrap_or_default() + self.jitter * 2.0;
        (window.ceil() as u8).saturating_add(MIN_LEAD).min(MAX_LEAD)
    }

    fn rewind(&self) -> u8 {
        let one_way = (self.latency.unwrap_or_default() * 0.5).ceil();
        (one_way as u8)
            .saturating_add(INTERPOLATION)
            .min(MAX_REWIND)
    }
}

pub struct Peer {
    pub(super) seat: Option<u8>,
    sent: VecDeque<(u32, u128)>,
    ack: Option<u32>,
    timing: Timing,
    queued: BTreeMap<u32, Command>,
    last: Option<(u32, Command)>,
}

impl Peer {
    pub fn new(seat: Option<u8>) -> Self {
        Self {
            seat,
            sent: VecDeque::new(),
            ack: None,
            timing: Timing::default(),
            queued: BTreeMap::new(),
            last: None,
        }
    }

    pub(super) fn stamp(&self, tick: u32) -> (Stamp, u128) {
        let mut stamp = Stamp {
            tick,
            baseline_age: 0,
            lead: self.timing.lead(),
            latency: self.timing.latency.unwrap_or_default().round() as u8,
            jitter: self.timing.jitter.round() as u8,
        };
        if let Some(ack) = self.ack {
            if tick > ack && tick - ack <= HISTORY {
                if let Some(&(_, mask)) = self.sent.iter().rev().find(|(t, _)| *t == ack) {
                    stamp.baseline_age = (tick - ack) as u8;
                    return (stamp, mask);
                }
            }
        }
        (stamp, 0)
    }

    pub(super) fn remember(&mut self, tick: u32, mask: u128) {
        while self
            .sent
            .front()
            .is_some_and(|(t, _)| t.saturating_add(HISTORY) < tick)
        {
            self.sent.pop_front();
        }
        if self.sent.back().is_none_or(|(t, _)| tick > *t) {
            self.sent.push_back((tick, mask));
        }
    }

    pub fn accept(&mut self, bytes: &[u8], now_tick: u32) -> Result<()> {
        ensure!(bytes.len() <= MAX_INPUT_BYTES, "oversize command");
        let (packet, trailer) = postcard::take_from_bytes::<Move>(bytes)?;
        ensure!(
            trailer.is_empty() && packet.kind == COMMAND,
            "invalid move packet"
        );
        let newest = packet.head.tick;
        let boot = packet.ack.is_none() && newest == 1 && packet.head.cmd == Command::default();
        ensure!(
            newest != 0 && newest <= now_tick.saturating_add(MAX_LEAD.into()),
            "command ahead of queue"
        );
        ensure!(
            boot || now_tick.saturating_sub(newest) <= HISTORY,
            "expired command"
        );
        ensure!(
            packet.ack.is_none_or(|t| t <= now_tick),
            "future acknowledgment"
        );
        let moves = std::iter::once(packet.head).chain(packet.backup.into_iter().flatten());
        let mut previous = None;
        for input in moves.clone() {
            ensure!(
                input.tick > 0 && previous.is_none_or(|t| input.tick < t),
                "unordered commands"
            );
            ensure!(input.cmd.valid(), "invalid command");
            ensure!(
                self.seat.is_some() || input.cmd == Command::default(),
                "observer command"
            );
            previous = Some(input.tick);
        }
        if let Some(ack) = packet.ack {
            if self.ack.is_none_or(|old| ack > old)
                && self.sent.iter().rev().any(|(t, _)| *t == ack)
            {
                self.ack = Some(ack);
                self.timing.acknowledge(now_tick - ack);
            }
        } else {
            self.ack = None;
        }
        if self.seat.is_some() {
            for input in moves {
                if input.tick > now_tick {
                    self.queued.entry(input.tick).or_insert(input.cmd);
                }
            }
        }
        Ok(())
    }

    pub fn command(&mut self, tick: u32) -> Command {
        while self
            .queued
            .first_key_value()
            .is_some_and(|(t, _)| *t < tick)
        {
            self.queued.pop_first();
        }
        let mut cmd = if let Some(cmd) = self.queued.remove(&tick) {
            self.last = Some((tick, cmd));
            cmd
        } else if let Some((t, cmd)) = self.last {
            if tick <= t || tick - t > BACKUPS as u32 {
                return Command::default();
            }
            hold(cmd, self.queued.first_key_value().map(|(_, cmd)| cmd))
        } else {
            return Command::default();
        };
        cmd.rewind = if cmd.fire { self.timing.rewind() } else { 0 };
        cmd
    }
}
