use super::{Duration, Instant, KEEPALIVE, SESSION_TIMEOUT};
use bulanci_core::lockstep::MAX_PLAYERS;
use bulanci_core::transport::{Message, Packet, DATAGRAM_LIMIT, TRANSFER_WINDOW};
use std::collections::VecDeque;

const MAX_BUFFERED_BYTES: u32 = 256 * 1024;
const MAX_PACKETS: usize = 512;
const CONTROL_BURST: u32 = 2 * MAX_PLAYERS as u32 * DATAGRAM_LIMIT as u32;

pub(super) enum SocketState {
    Pending,
    Open,
    Closed,
}

#[derive(Default)]
pub(super) struct Recovery {
    last_poll: Option<Instant>,
    resumed: Option<Instant>,
    reopened: Option<Instant>,
}

impl Recovery {
    pub fn reopened(&mut self, now: Instant) {
        self.reopened = Some(now);
    }

    pub fn should_reopen(
        &mut self,
        now: Instant,
        socket: SocketState,
        last_seen: Option<Instant>,
        worst_rtt_ms: u32,
    ) -> bool {
        let timeout = (KEEPALIVE + Duration::from_millis(u64::from(worst_rtt_ms)) * 2)
            .clamp(KEEPALIVE * 4, SESSION_TIMEOUT / 2);
        if self
            .last_poll
            .replace(now)
            .is_none_or(|last| now.duration_since(last) >= timeout)
        {
            self.resumed = Some(now);
        }
        match socket {
            SocketState::Pending => false,
            SocketState::Closed => self
                .reopened
                .is_none_or(|at| now.duration_since(at) >= KEEPALIVE),
            SocketState::Open => last_seen.is_some_and(|seen| {
                self.reopened.is_none_or(|opened| seen > opened)
                    && now.duration_since(seen) >= timeout
                    && self
                        .resumed
                        .is_none_or(|at| now.duration_since(at) >= KEEPALIVE)
            }),
        }
    }
}

pub(super) fn writable(buffered: u32) -> bool {
    buffered <= MAX_BUFFERED_BYTES - CONTROL_BURST
}

pub(super) fn can_send(buffered: u32, packet: &Packet) -> bool {
    buffered < MAX_BUFFERED_BYTES
        || matches!(
            packet,
            Packet::Unregister { .. }
                | Packet::Direct {
                    message: Message::Leave,
                    ..
                }
                | Packet::Relay {
                    message: Message::Leave,
                    ..
                }
        )
}

pub(super) fn enqueue(queue: &mut VecDeque<Vec<u8>>, bytes: Vec<u8>) {
    if queue.len() >= TRANSFER_WINDOW && queue.contains(&bytes) {
        if let Some(Packet::Direct { message, .. } | Packet::Relay { message, .. }) =
            Packet::decode(&bytes)
        {
            if matches!(
                message,
                Message::ReplayChunk { .. }
                    | Message::SnapshotChunk { .. }
                    | Message::Frame(_)
                    | Message::Frames(_)
                    | Message::Live { .. }
            ) {
                return;
            }
        }
    }
    if queue.len() == MAX_PACKETS {
        queue.pop_front();
    }
    queue.push_back(bytes);
}

#[cfg(test)]
mod tests {
    use super::*;
    use bulanci_core::transport::CHUNK_BYTES;

    fn relay(message: Message) -> Packet {
        Packet::Relay {
            ticket: [1; 16],
            round: 0,
            message,
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn a_silent_open_socket_retries_once_per_outage_and_keeps_split_seats() {
        use super::super::{split_guest, NetworkClient};

        let (_, mut guest, server) = split_guest(2);
        let address = server.local_addr().unwrap();
        let link = guest.link.as_mut().unwrap();
        link.round = 2;
        let start = link.last_seen;
        let ticket = link.ticket;
        let heartbeat = |round| Packet::Direct {
            ticket,
            round,
            message: Message::Live { tick: 0 },
        };
        let mut recovery = Recovery::default();
        let due = |recovery: &mut Recovery, peer: &NetworkClient, now| {
            let last = peer.link.as_ref().unwrap().last_seen;
            recovery.should_reopen(now, SocketState::Open, Some(last), 600)
        };
        let mut events = Vec::new();
        for step in 0..4 {
            let now = start + KEEPALIVE * step;
            guest
                .receive_packet(heartbeat(1), address, now, &mut events)
                .unwrap();
            assert!(!due(&mut recovery, &guest, now));
        }
        let retry = start + KEEPALIVE * 4;
        assert!(due(&mut recovery, &guest, retry));
        recovery.reopened(retry);
        guest.begin_recovery(retry);
        assert!(guest.next_input_tick(0, 1).is_none());
        for step in 1..=8 {
            assert!(!due(&mut recovery, &guest, retry + KEEPALIVE * step));
        }
        assert_eq!(guest.link.as_ref().unwrap().last_seen, start);
        let resumed = retry + KEEPALIVE * 9;
        guest
            .receive_packet(heartbeat(2), address, resumed, &mut events)
            .unwrap();
        assert!(guest.next_input_tick(0, 1).is_some());
        assert_eq!(guest.local_slots(), [1, 2]);
        assert_eq!(guest.link.as_ref().unwrap().ticket, ticket);
        for step in 0..4 {
            assert!(!due(&mut recovery, &guest, resumed + KEEPALIVE * step));
        }
        assert!(due(&mut recovery, &guest, resumed + KEEPALIVE * 4));
    }

    #[test]
    fn delayed_heartbeats_and_waking_tabs_get_time_to_drain_before_reopening() {
        use SocketState::*;

        let start = Instant::now();
        let mut recovery = Recovery::default();
        for step in 0..=6 {
            assert!(!recovery.should_reopen(start + KEEPALIVE * step, Open, Some(start), 1400));
        }
        let awake = start + KEEPALIVE * 16;
        assert!(!recovery.should_reopen(awake, Open, Some(start), 1400));
        assert!(!recovery.should_reopen(awake + KEEPALIVE, Pending, Some(start), 1400));
        let drained = awake + KEEPALIVE * 2;
        assert!(!recovery.should_reopen(drained, Open, Some(drained), 1400));
        assert!(!recovery.should_reopen(drained, Pending, Some(drained), 1400));
        assert!(recovery.should_reopen(drained, Closed, Some(drained), 1400));
        recovery.reopened(drained);
        assert!(!recovery.should_reopen(drained, Closed, Some(drained), 1400));
        assert!(recovery.should_reopen(drained + KEEPALIVE, Closed, Some(drained), 1400));
    }

    #[test]
    fn congestion_reserves_a_split_input_burst_and_allows_explicit_leave() {
        let last = MAX_BUFFERED_BYTES - CONTROL_BURST;
        assert!(writable(last));
        assert!(!writable(last + 1));
        assert!(can_send(last + 1, &relay(Message::Join)));
        assert!(!can_send(MAX_BUFFERED_BYTES, &relay(Message::Join)));
        assert!(can_send(MAX_BUFFERED_BYTES, &relay(Message::Leave)));
        assert!(can_send(
            MAX_BUFFERED_BYTES,
            &Packet::Unregister { key: [2; 16] }
        ));
    }

    #[test]
    fn replay_retries_cannot_crowd_out_live_ticks_and_room_closure() {
        let mut queue = VecDeque::new();
        let window: Vec<_> = (0..TRANSFER_WINDOW as u32)
            .map(|index| {
                relay(Message::ReplayChunk {
                    id: 1,
                    tick: 20,
                    index,
                    count: TRANSFER_WINDOW as u32,
                    data: vec![index as u8; CHUNK_BYTES],
                })
                .encode()
                .unwrap()
            })
            .collect();
        for _ in 0..=MAX_PACKETS / TRANSFER_WINDOW {
            for packet in &window {
                enqueue(&mut queue, packet.clone());
            }
        }
        assert_eq!(queue, window);
        for tick in 1..=MAX_PACKETS as u64 {
            enqueue(&mut queue, relay(Message::Live { tick }).encode().unwrap());
        }
        let closed = relay(Message::Closed("Host left".into())).encode().unwrap();
        enqueue(&mut queue, closed.clone());
        assert_eq!(queue.len(), MAX_PACKETS);
        assert_eq!(queue.pop_back(), Some(closed));
        assert_eq!(
            queue.pop_back(),
            Some(
                relay(Message::Live {
                    tick: MAX_PACKETS as u64
                })
                .encode()
                .unwrap()
            )
        );
    }
}
