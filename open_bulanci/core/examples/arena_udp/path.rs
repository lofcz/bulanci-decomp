use super::{samples::Traffic, HZ};
use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::time::Duration;

#[derive(Clone, Copy)]
pub struct Route {
    latency: u32,
    jitter: u32,
    loss: u32,
    stall_at: Option<u32>,
}

impl Route {
    pub fn lan() -> Self {
        Self {
            latency: 0,
            jitter: 0,
            loss: 0,
            stall_at: None,
        }
    }

    pub fn wan(id: u32) -> Self {
        let (rtt, jitter, loss) = match id % 20 {
            0..=6 => (20 + id % 24, 4, 2),
            7..=14 => (45 + id % 39, 9, 10),
            15..=18 => (93 + id % 60, 18, 24),
            _ => (175 + id % 45, 28, 40),
        };
        Self {
            latency: rtt * 500,
            jitter: jitter * 1000,
            loss,
            stall_at: id.is_multiple_of(9).then_some((12 + id % 10) * HZ),
        }
    }

    pub fn blackout(&self, tick: u32) -> Option<u32> {
        let start = self.stall_at?;
        (start..start + HZ).contains(&tick).then_some(start + HZ)
    }
}

pub struct Queue {
    seed: u32,
    seq: u32,
    latest: u32,
    packets: BinaryHeap<Reverse<(Duration, u32, Vec<u8>)>>,
}

impl Queue {
    pub fn new(seed: u32) -> Self {
        Self {
            seed,
            seq: 0,
            latest: 0,
            packets: BinaryHeap::new(),
        }
    }

    fn random(&mut self, bound: u32) -> u32 {
        self.seed = self.seed.wrapping_mul(1664525).wrapping_add(1013904223);
        ((u64::from(self.seed) * u64::from(bound)) >> 32) as u32
    }

    pub fn send(
        &mut self,
        route: Route,
        tick: u32,
        now: Duration,
        packet: Vec<u8>,
        traffic: &mut Traffic,
    ) {
        self.seq += 1;
        traffic.add(packet.len());
        if route.latency == 0 {
            self.packets.push(Reverse((now, self.seq, packet)));
            return;
        }
        if route.blackout(tick).is_some() || self.random(1000) < route.loss {
            traffic.dropped += 1;
            return;
        }
        let delay =
            route.latency + self.random(route.jitter) + self.random(route.jitter) - route.jitter;
        let spike = if self.random(1000) < 9 {
            30_000 + self.random(60_000)
        } else {
            0
        };
        let delivery = now + Duration::from_micros(u64::from(delay + spike));
        self.packets.push(Reverse((delivery, self.seq, packet)));
    }

    pub fn receive(&mut self, now: Duration, traffic: &mut Traffic) -> Option<Vec<u8>> {
        if self.packets.peek()?.0 .0 > now {
            return None;
        }
        let Reverse((_, seq, bytes)) = self.packets.pop()?;
        traffic.reordered += u32::from(seq < self.latest);
        self.latest = self.latest.max(seq);
        Some(bytes)
    }
}
