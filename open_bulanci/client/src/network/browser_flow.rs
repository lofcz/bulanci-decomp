use bulanci_core::lockstep::MAX_PLAYERS;
use bulanci_core::transport::{Message, Packet, DATAGRAM_LIMIT, TRANSFER_WINDOW};
use std::collections::VecDeque;

const MAX_BUFFERED_BYTES: u32 = 256 * 1024;
const MAX_PACKETS: usize = 512;
const CONTROL_BURST: u32 = 2 * MAX_PLAYERS as u32 * DATAGRAM_LIMIT as u32;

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
