use bulanci_core::arena::wire::{
    broker::{Envelope, MAX_ROUTES},
    Packet as ArenaPacket,
};
use bulanci_core::transport::{
    decode_request, random_token, receive, send, valid_room, Message, Packet, Token,
    DATAGRAM_LIMIT, RECONNECT_GRACE, SESSION_TIMEOUT,
};
use std::collections::HashMap;
use std::io;
use std::net::{SocketAddr, UdpSocket};
use std::time::Instant;

mod hosted;
mod recordings;
mod websocket;

pub use bulanci_core::transport::GameHost;
pub use hosted::DEFAULT_HOSTED_ROOMS;
pub use recordings::Recordings;
pub use websocket::WebSocketGateway;

const MAX_ROOMS: usize = 256;
const MAX_CONNECTIONS_PER_ROOM: usize = 16;
const MAX_CANCELLATIONS: usize = MAX_ROOMS * (MAX_ROUTES + 1);

#[derive(PartialEq, Eq, Hash)]
enum Cancellation {
    Endpoint(SocketAddr, Token),
    Lease(Token),
}

struct Member {
    addr: SocketAddr,
    key: Token,
    sequence: u64,
    last_seen: Instant,
    detached: bool,
    relay_only: bool,
}

struct Room {
    arena: bool,
    host: Member,
    guests: HashMap<Token, Member>,
    hosted: Option<Box<hosted::Hosted>>,
}

pub struct Broker {
    socket: UdpSocket,
    rooms: HashMap<String, Room>,
    routes: HashMap<Token, String>,
    leases: HashMap<Token, Token>,
    relay_only: bool,
    relayed: u64,
    hosted_limit: usize,
    recordings: Option<Recordings>,
    uploads: HashMap<Token, hosted::Upload>,
    arena_challenges: HashMap<SocketAddr, hosted::Challenge>,
    cancellations: HashMap<Cancellation, Instant>,
}

impl Broker {
    pub fn bind(addr: SocketAddr) -> io::Result<Self> {
        let socket = bulanci_core::arena::wire::bind_udp(addr)?;
        Ok(Self {
            socket,
            rooms: HashMap::new(),
            routes: HashMap::new(),
            leases: HashMap::new(),
            relay_only: false,
            relayed: 0,
            hosted_limit: DEFAULT_HOSTED_ROOMS,
            recordings: None,
            uploads: HashMap::new(),
            arena_challenges: HashMap::new(),
            cancellations: HashMap::new(),
        })
    }

    pub fn record_hosted_matches(&mut self, recordings: Recordings) {
        self.recordings = Some(recordings);
    }

    pub fn set_relay_only(&mut self, enabled: bool) {
        self.relay_only = enabled;
    }

    pub fn local_addr(&self) -> io::Result<SocketAddr> {
        self.socket.local_addr()
    }

    pub fn relayed_packets(&self) -> u64 {
        self.relayed
    }

    pub fn room_count(&self) -> usize {
        self.rooms.len()
    }

    fn at_capacity(&self) -> bool {
        self.rooms.len() + self.uploads.len() >= MAX_ROOMS
    }

    fn deny(&self, to: SocketAddr, key: Token, reason: &str) -> io::Result<()> {
        send(
            &self.socket,
            to,
            &Packet::Denied {
                key,
                reason: reason.into(),
            },
        )
    }

    fn cancel(&mut self, cancellation: Cancellation, now: Instant) {
        if self.cancellations.len() < MAX_CANCELLATIONS {
            self.cancellations.entry(cancellation).or_insert(now);
        }
    }

    fn close_room(&mut self, name: &str, reason: &str, now: Instant) {
        let Some(room) = self.rooms.remove(name) else {
            return;
        };
        self.cancel(Cancellation::Lease(room.host.key), now);
        for (ticket, guest) in room.guests {
            self.cancel(Cancellation::Lease(guest.key), now);
            self.routes.remove(&ticket);
            self.leases.remove(&guest.key);
            let packet = Packet::Relay {
                ticket,
                round: 0,
                message: Message::Closed(reason.into()),
            };
            for _ in 0..3 {
                let _ = send(&self.socket, guest.addr, &packet);
            }
        }
    }

    fn expire(&mut self, now: Instant) {
        self.cancellations
            .retain(|_, canceled| now.duration_since(*canceled) < SESSION_TIMEOUT);
        self.arena_challenges
            .retain(|_, challenge| challenge.valid(now));
        self.rooms.retain(|_, room| {
            let managed = room.arena && room.hosted.is_some();
            let alive = managed || now.duration_since(room.host.last_seen) < SESSION_TIMEOUT;
            room.guests.retain(|ticket, guest| {
                let timeout = if managed
                    && room
                        .hosted
                        .as_ref()
                        .is_some_and(|h| h.owned_by(guest.addr, guest.key))
                {
                    bulanci_core::arena::wire::RECONNECT_TIMEOUT
                } else if guest.detached {
                    RECONNECT_GRACE
                } else {
                    SESSION_TIMEOUT
                };
                let keep = alive && now.duration_since(guest.last_seen) < timeout;
                if !keep {
                    self.routes.remove(ticket);
                    self.leases.remove(&guest.key);
                }
                keep
            });
            alive
        });
    }

    fn handle(&mut self, packet: Packet, from: SocketAddr, now: Instant) -> io::Result<()> {
        self.handle_request(packet, from, now, false)
    }

    fn handle_request(
        &mut self,
        packet: Packet,
        from: SocketAddr,
        now: Instant,
        arena: bool,
    ) -> io::Result<()> {
        if arena
            && !matches!(
                packet,
                Packet::Register { .. }
                    | Packet::Find { .. }
                    | Packet::Refresh { .. }
                    | Packet::Unregister { .. }
            )
        {
            return Ok(());
        }
        match packet {
            Packet::Create { key, .. }
            | Packet::Register { key, .. }
            | Packet::Find { key, .. }
                if self.cancellations.contains_key(&Cancellation::Lease(key))
                    || self
                        .cancellations
                        .contains_key(&Cancellation::Endpoint(from, key)) =>
            {
                return Ok(());
            }
            Packet::Create { room, key, chunks } => self.create(from, room, key, chunks, now)?,
            Packet::Upload {
                transfer,
                index,
                data,
            } => self.upload(from, transfer, index, data, now)?,
            Packet::Register {
                room,
                key,
                sequence,
            } if valid_room(&room) => {
                if let Some(current) = self.rooms.get_mut(&room) {
                    if current.host.key != key || current.arena != arena {
                        return self.deny(from, key, "Room name already in use");
                    }
                    if sequence <= current.host.sequence {
                        return Ok(());
                    }
                    let moved = current.host.addr != from;
                    current.host.sequence = sequence;
                    current.host.addr = from;
                    current.host.last_seen = now;
                    if moved && !current.host.relay_only && !self.relay_only {
                        for (&ticket, guest) in &current.guests {
                            if !guest.relay_only && !guest.detached {
                                send(
                                    &self.socket,
                                    guest.addr,
                                    &Packet::Offer {
                                        key: guest.key,
                                        ticket,
                                        peer: Some(from),
                                    },
                                )?;
                            }
                        }
                    }
                } else {
                    if self.uploads.values().any(|upload| upload.reserves(&room)) {
                        return self.deny(from, key, "Room name already in use");
                    }
                    if self.at_capacity() {
                        return self.deny(from, key, "Broker full");
                    }
                    self.rooms.insert(
                        room,
                        Room {
                            arena,
                            host: Member {
                                addr: from,
                                key,
                                sequence,
                                last_seen: now,
                                detached: false,
                                relay_only: false,
                            },
                            guests: HashMap::new(),
                            hosted: None,
                        },
                    );
                }
                send(&self.socket, from, &Packet::Registered { key })?;
            }
            Packet::Unregister { key } => {
                let mut host = (from, key);
                let mut canceled = Cancellation::Endpoint(from, key);
                if arena
                    && self
                        .arena_challenges
                        .get(&from)
                        .is_some_and(|c| c.matches(key))
                {
                    self.arena_challenges.remove(&from);
                }
                self.uploads.retain(|_, upload| {
                    if !arena && upload.owned_by(from, key) {
                        canceled = Cancellation::Lease(key);
                        return false;
                    }
                    true
                });
                if let Some(ticket) = self.leases.get(&key).copied().filter(|ticket| {
                    let Some(room) = self
                        .routes
                        .get(ticket)
                        .and_then(|name| self.rooms.get(name))
                    else {
                        return false;
                    };
                    room.arena == arena
                        && room
                            .guests
                            .get(ticket)
                            .is_some_and(|guest| guest.addr == from)
                }) {
                    self.leases.remove(&key);
                    if let Some(name) = self.routes.remove(&ticket) {
                        if let Some(room) = self.rooms.get_mut(&name) {
                            room.guests.remove(&ticket);
                            canceled = Cancellation::Lease(key);
                            if room
                                .hosted
                                .as_ref()
                                .is_some_and(|game| game.owned_by(from, key))
                            {
                                host = (room.host.addr, room.host.key);
                            } else {
                                let _ = send(
                                    &self.socket,
                                    room.host.addr,
                                    &Packet::Relay {
                                        ticket,
                                        round: 0,
                                        message: Message::Leave,
                                    },
                                );
                            }
                        }
                    }
                }
                let closed = self
                    .rooms
                    .iter()
                    .filter(|(_, room)| {
                        room.arena == arena && (room.host.addr, room.host.key) == host
                    })
                    .map(|(name, _)| name.clone())
                    .collect::<Vec<_>>();
                for name in closed {
                    canceled = Cancellation::Lease(key);
                    self.close_room(&name, "Host left the room", now);
                }
                self.cancel(canceled, now);
            }
            Packet::Refresh {
                room,
                key,
                ticket,
                relay_only,
                sequence,
            } if valid_room(&room) => {
                let Some(session) = self.rooms.get_mut(&room).filter(|r| r.arena == arena) else {
                    return self.deny(from, key, "Room not found");
                };
                if session.host.addr == from {
                    return self.deny(from, key, "Host cannot join itself");
                }
                let Some(guest) = session
                    .guests
                    .get_mut(&ticket)
                    .filter(|guest| guest.key == key)
                else {
                    return self.deny(from, key, "Your reservation expired");
                };
                if sequence <= guest.sequence {
                    return Ok(());
                }
                guest.sequence = sequence;
                if let Some(host) = &mut session.hosted {
                    host.reconnect(guest, from);
                }
                guest.addr = from;
                guest.detached = false;
                guest.relay_only = relay_only;
                self.cancellations
                    .remove(&Cancellation::Endpoint(from, key));
                self.handle_request(
                    Packet::Find {
                        room,
                        key,
                        relay_only,
                    },
                    from,
                    now,
                    arena,
                )?;
            }
            Packet::Find {
                room,
                key,
                relay_only,
            } if valid_room(&room) => {
                let Some(session) = self.rooms.get_mut(&room).filter(|r| r.arena == arena) else {
                    return self.deny(from, key, "Room not found");
                };
                if session.host.addr == from {
                    return self.deny(from, key, "Host cannot join itself");
                }
                if session
                    .hosted
                    .as_ref()
                    .is_some_and(|host| !host.accepts(from, key))
                {
                    return self.deny(from, key, "Room not found");
                }
                let (ticket, relay_only) = if let Some(ticket) = self.leases.get(&key) {
                    let Some(guest) = session.guests.get_mut(ticket) else {
                        return self.deny(from, key, "Lease belongs to another room");
                    };
                    if guest.addr != from {
                        if guest.sequence == 0 {
                            send(
                                &self.socket,
                                from,
                                &Packet::Offer {
                                    key,
                                    ticket: *ticket,
                                    peer: None,
                                },
                            )?;
                        }
                        return Ok(());
                    }
                    guest.last_seen = now;
                    (*ticket, guest.relay_only)
                } else {
                    let limit = if arena {
                        MAX_ROUTES
                    } else {
                        MAX_CONNECTIONS_PER_ROOM
                    };
                    if session.guests.len() >= limit {
                        return self.deny(from, key, "Room connections full");
                    }
                    let ticket = random_token()?;
                    session.guests.insert(
                        ticket,
                        Member {
                            addr: from,
                            key,
                            sequence: 0,
                            last_seen: now,
                            detached: false,
                            relay_only,
                        },
                    );
                    self.routes.insert(ticket, room);
                    self.leases.insert(key, ticket);
                    (ticket, relay_only)
                };
                let direct = !session.host.relay_only && !self.relay_only && !relay_only;
                send(
                    &self.socket,
                    session.host.addr,
                    &Packet::Offer {
                        key: session.host.key,
                        ticket,
                        peer: direct.then_some(from),
                    },
                )?;
                send(
                    &self.socket,
                    from,
                    &Packet::Offer {
                        key,
                        ticket,
                        peer: direct.then_some(session.host.addr),
                    },
                )?;
            }
            Packet::Relay { ticket, .. } => {
                let Some(name) = self.routes.get(&ticket) else {
                    return Ok(());
                };
                let Some(room) = self.rooms.get_mut(name).filter(|r| !r.arena) else {
                    return Ok(());
                };
                let Some(guest) = room.guests.get_mut(&ticket) else {
                    return Ok(());
                };
                let to = if from == guest.addr {
                    if matches!(
                        packet,
                        Packet::Relay {
                            message: Message::Leave,
                            ..
                        }
                    ) && room
                        .hosted
                        .as_ref()
                        .is_some_and(|host| host.owned_by(from, guest.key))
                    {
                        let key = guest.key;
                        return self.handle(Packet::Unregister { key }, from, now);
                    }
                    guest.detached = matches!(
                        packet,
                        Packet::Relay {
                            message: Message::Detached,
                            ..
                        }
                    );
                    guest.last_seen = now;
                    room.host.addr
                } else if from == room.host.addr {
                    room.host.last_seen = now;
                    guest.addr
                } else {
                    return Ok(());
                };
                send(&self.socket, to, &packet)?;
                self.relayed += 1;
            }
            _ => {}
        }
        Ok(())
    }

    fn relay_arena(
        &mut self,
        ticket: Token,
        from: SocketAddr,
        data: &[u8],
        payload: &[u8],
        now: Instant,
    ) -> io::Result<()> {
        let Some(room) = self
            .routes
            .get(&ticket)
            .and_then(|name| self.rooms.get_mut(name))
            .filter(|r| r.arena)
        else {
            return Ok(());
        };
        let Some(guest) = room.guests.get_mut(&ticket) else {
            return Ok(());
        };
        let guest_sent = from == guest.addr;
        if guest.detached || (!guest_sent && from != room.host.addr) {
            return Ok(());
        }
        let Some(packet) = ArenaPacket::decode(payload).filter(|p| p.from_guest() == guest_sent)
        else {
            return Ok(());
        };
        let to = if packet.from_guest() {
            guest.last_seen = now;
            room.host.addr
        } else {
            room.host.last_seen = now;
            guest.addr
        };
        match self.socket.send_to(data, to) {
            Ok(_) => self.relayed += 1,
            Err(e)
                if matches!(
                    e.kind(),
                    io::ErrorKind::WouldBlock
                        | io::ErrorKind::ConnectionReset
                        | io::ErrorKind::ConnectionRefused
                        | io::ErrorKind::NetworkUnreachable
                        | io::ErrorKind::HostUnreachable
                ) =>
            {
                ()
            }
            Err(e) => return Err(e),
        }
        Ok(())
    }

    pub fn poll(&mut self) -> io::Result<()> {
        let now = Instant::now();
        self.expire(now);
        let mut bytes = [0; DATAGRAM_LIMIT + 1];
        for _ in 0..8 * MAX_ROUTES {
            let Some((n, from)) = receive(&self.socket, &mut bytes)? else {
                break;
            };
            let data = &bytes[..n];
            match Envelope::decode(data) {
                Some(Envelope::Control(bytes)) => {
                    if let Some(packet) = decode_request(&self.socket, from, bytes)? {
                        self.handle_request(packet, from, now, true)?;
                    }
                }
                Some(Envelope::Data {
                    ticket,
                    relay: true,
                    bytes,
                }) => {
                    self.relay_arena(ticket, from, data, bytes, now)?;
                }
                Some(Envelope::Hosting(offer)) => self.hosting(from, offer, now)?,
                Some(Envelope::Data { .. }) => {}
                None => {
                    if let Some(packet) = decode_request(&self.socket, from, data)? {
                        self.handle(packet, from, now)?;
                    }
                }
            }
        }
        self.poll_hosted(now);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::Ipv4Addr;

    #[test]
    fn a_managed_owner_can_reopen_before_the_next_broker_poll() {
        use bulanci_core::levels::{LevelSource, STOCK_LEVELS};
        use bulanci_core::lockstep::MatchConfig;
        use bulanci_core::transport::{HostedGame, CHUNK_BYTES};

        let local = SocketAddr::from((Ipv4Addr::LOCALHOST, 0));
        let owner = UdpSocket::bind(local).unwrap();
        let from = owner.local_addr().unwrap();
        let mut broker = Broker::bind(local).unwrap();
        let key = random_token().unwrap();
        let now = Instant::now();
        let source = LevelSource::stock(STOCK_LEVELS[0]).unwrap();
        let data = HostedGame {
            config: MatchConfig::for_source(&source).unwrap(),
            source,
            interactive: true,
        }
        .encode()
        .unwrap();
        let chunks = data.len().div_ceil(CHUNK_BYTES) as u16;
        broker
            .create(from, "room".into(), key, chunks, now)
            .unwrap();
        let transfer = *broker.uploads.keys().next().unwrap();
        for (index, chunk) in data.chunks(CHUNK_BYTES).enumerate() {
            broker
                .upload(from, transfer, index as u16, chunk.to_vec(), now)
                .unwrap();
        }
        let old = &broker.rooms["room"].host;
        let (old_addr, old_key) = (old.addr, old.key);
        broker
            .handle(Packet::Unregister { key }, from, now)
            .unwrap();
        assert!(broker.routes.is_empty());
        assert!(broker.rooms.is_empty());
        let register = |key| Packet::Register {
            room: "room".into(),
            key,
            sequence: 1,
        };
        broker.handle(register(old_key), old_addr, now).unwrap();
        assert!(broker.rooms.is_empty());
        let replacement = random_token().unwrap();
        broker.handle(register(replacement), from, now).unwrap();
        broker.poll().unwrap();
        assert_eq!(broker.rooms["room"].host.key, replacement);
    }

    #[test]
    fn a_managed_upload_reserves_its_name_and_place_until_canceled() {
        let local = SocketAddr::from((Ipv4Addr::LOCALHOST, 0));
        let owner = UdpSocket::bind(local).unwrap();
        let native = UdpSocket::bind(local).unwrap();
        let mut broker = Broker::bind(local).unwrap();
        let now = Instant::now();
        let key = random_token().unwrap();
        let register = |room| Packet::Register {
            room,
            key: random_token().unwrap(),
            sequence: 1,
        };
        let native = native.local_addr().unwrap();
        let owner = owner.local_addr().unwrap();
        broker.create(owner, "shared".into(), key, 2, now).unwrap();
        broker
            .handle(register("shared".into()), native, now)
            .unwrap();
        assert!(broker.rooms.is_empty());
        for i in 1..MAX_ROOMS {
            broker
                .handle(register(format!("room{i}")), native, now)
                .unwrap();
        }
        broker
            .handle(register("extra".into()), native, now)
            .unwrap();
        assert_eq!(broker.room_count(), MAX_ROOMS - 1);
        assert!(!broker.rooms.contains_key("extra"));
        broker
            .handle(Packet::Unregister { key }, owner, now)
            .unwrap();
        broker
            .handle(register("shared".into()), native, now)
            .unwrap();
        assert_eq!(broker.room_count(), MAX_ROOMS);
        assert_eq!(broker.rooms["shared"].host.addr, native);
    }

    #[test]
    fn late_room_opens_cannot_reclaim_a_canceled_name_or_upload_slot() {
        let local = SocketAddr::from((Ipv4Addr::LOCALHOST, 0));
        let owner = UdpSocket::bind(local).unwrap();
        let from = owner.local_addr().unwrap();
        let now = Instant::now();
        for managed in [false, true] {
            let mut broker = Broker::bind(local).unwrap();
            broker.set_hosted_limit(1).unwrap();
            let open = |key| {
                if managed {
                    Packet::Create {
                        room: "room".into(),
                        key,
                        chunks: 2,
                    }
                } else {
                    Packet::Register {
                        room: "room".into(),
                        key,
                        sequence: 1,
                    }
                }
            };
            let key = random_token().unwrap();
            broker.handle(open(key), from, now).unwrap();
            broker
                .handle(Packet::Unregister { key }, from, now)
                .unwrap();
            broker.handle(open(key), from, now).unwrap();
            assert!(broker.rooms.is_empty());
            assert!(broker.uploads.is_empty());
            let fresh = random_token().unwrap();
            broker.handle(open(fresh), from, now).unwrap();
            broker
                .handle(Packet::Unregister { key }, from, now)
                .unwrap();
            if managed {
                assert!(broker
                    .uploads
                    .values()
                    .any(|upload| upload.owned_by(from, fresh)));
            } else {
                assert_eq!(broker.rooms["room"].host.key, fresh);
            }
            broker.expire(now + SESSION_TIMEOUT);
            assert!(broker.cancellations.is_empty());
        }
    }

    #[test]
    fn retired_rooms_cannot_be_reopened_by_retries_from_the_previous_port() {
        use bulanci_core::transport::CHUNK_BYTES;

        let local = SocketAddr::from((Ipv4Addr::LOCALHOST, 0));
        let first = UdpSocket::bind(local).unwrap();
        let rebound = UdpSocket::bind(local).unwrap();
        let from = first.local_addr().unwrap();
        let to = rebound.local_addr().unwrap();
        let now = Instant::now();
        for managed in [false, true] {
            let mut broker = Broker::bind(local).unwrap();
            let key = random_token().unwrap();
            let open = |key, sequence| {
                if managed {
                    Packet::Create {
                        room: "rebind".into(),
                        key,
                        chunks: 2,
                    }
                } else {
                    Packet::Register {
                        room: "rebind".into(),
                        key,
                        sequence,
                    }
                }
            };
            broker.handle(open(key, 1), from, now).unwrap();
            broker.handle(open(key, 2), to, now).unwrap();
            if managed {
                let transfer = *broker.uploads.keys().next().unwrap();
                broker
                    .upload(to, transfer, 0, vec![1; CHUNK_BYTES], now)
                    .unwrap();
                assert!(broker.uploads[&transfer].owned_by(to, key));
            } else {
                assert_eq!(broker.rooms["rebind"].host.addr, to);
            }
            broker.handle(Packet::Unregister { key }, to, now).unwrap();
            broker.handle(open(key, 1), from, now).unwrap();
            assert!(broker.uploads.is_empty());
            assert!(broker.rooms.is_empty());
            let replacement = random_token().unwrap();
            broker.handle(open(replacement, 1), to, now).unwrap();
            if managed {
                assert!(broker
                    .uploads
                    .values()
                    .any(|upload| upload.owned_by(to, replacement)));
            } else {
                assert_eq!(broker.rooms["rebind"].host.key, replacement);
            }
        }
    }

    #[test]
    fn host_moves_honor_the_latest_relay_policy_even_after_a_late_find() {
        let local = SocketAddr::from((Ipv4Addr::LOCALHOST, 0));
        let first = UdpSocket::bind(local).unwrap();
        let second = UdpSocket::bind(local).unwrap();
        let guest = UdpSocket::bind(local).unwrap();
        guest.set_nonblocking(true).unwrap();
        let mut broker = Broker::bind(local).unwrap();
        let now = Instant::now();
        let host_key = random_token().unwrap();
        let key = random_token().unwrap();
        let register = |sequence| Packet::Register {
            room: "roam".into(),
            key: host_key,
            sequence,
        };
        let first = first.local_addr().unwrap();
        let second = second.local_addr().unwrap();
        let addr = guest.local_addr().unwrap();
        broker.handle(register(1), first, now).unwrap();
        let find = Packet::Find {
            room: "roam".into(),
            key,
            relay_only: false,
        };
        broker.handle(find.clone(), addr, now).unwrap();
        let ticket = *broker.routes.keys().next().unwrap();
        let refresh = |sequence, relay_only| Packet::Refresh {
            room: "roam".into(),
            key,
            ticket,
            sequence,
            relay_only,
        };
        let offers = || {
            let mut peers = Vec::new();
            let mut bytes = [0; DATAGRAM_LIMIT + 1];
            while let Some((n, _)) = receive(&guest, &mut bytes).unwrap() {
                let Some(Packet::Offer {
                    key: recipient,
                    ticket: reservation,
                    peer,
                }) = Packet::decode(&bytes[..n])
                else {
                    panic!("expected broker offer")
                };
                assert_eq!((recipient, reservation), (key, ticket));
                peers.push(peer);
            }
            peers
        };
        broker.handle(refresh(1, true), addr, now).unwrap();
        broker.handle(find, addr, now).unwrap();
        broker.handle(register(2), second, now).unwrap();
        assert_eq!(offers(), [Some(first), None, None]);
        broker.handle(refresh(2, false), addr, now).unwrap();
        broker.handle(register(1), first, now).unwrap();
        broker.handle(register(3), first, now).unwrap();
        broker.handle(register(4), first, now).unwrap();
        assert_eq!(offers(), [Some(second), Some(first)]);
        broker.set_relay_only(true);
        broker.handle(register(5), second, now).unwrap();
        assert!(offers().is_empty());
    }

    #[test]
    fn a_lost_offer_can_be_recovered_from_a_new_port_without_another_reservation() {
        let local = SocketAddr::from((Ipv4Addr::LOCALHOST, 0));
        let host = UdpSocket::bind(local).unwrap();
        let first = UdpSocket::bind(local).unwrap();
        let second = UdpSocket::bind(local).unwrap();
        second.set_read_timeout(Some(RECONNECT_GRACE)).unwrap();
        let mut broker = Broker::bind(local).unwrap();
        let now = Instant::now();
        let room = "lost-offer".to_string();
        let host_addr = host.local_addr().unwrap();
        broker
            .handle(
                Packet::Register {
                    room: room.clone(),
                    key: random_token().unwrap(),
                    sequence: 1,
                },
                host_addr,
                now,
            )
            .unwrap();
        let key = random_token().unwrap();
        let find = Packet::Find {
            room: room.clone(),
            key,
            relay_only: false,
        };
        let first_addr = first.local_addr().unwrap();
        let second_addr = second.local_addr().unwrap();
        broker.handle(find.clone(), first_addr, now).unwrap();
        let ticket = *broker.routes.keys().next().unwrap();
        let rebound = now + RECONNECT_GRACE;
        broker.handle(find.clone(), second_addr, rebound).unwrap();
        assert_eq!(broker.routes.len(), 1);
        assert_eq!(broker.rooms[&room].guests.len(), 1);
        let guest = &broker.rooms[&room].guests[&ticket];
        assert_eq!(guest.addr, first_addr);
        assert_eq!(guest.last_seen, now);
        let offer = || {
            let mut bytes = [0; DATAGRAM_LIMIT];
            let (n, _) = second.recv_from(&mut bytes).unwrap();
            let Some(Packet::Offer {
                key: offered_key,
                ticket: offered_ticket,
                peer,
            }) = Packet::decode(&bytes[..n])
            else {
                panic!("expected broker offer");
            };
            assert_eq!(offered_key, key);
            assert_eq!(offered_ticket, ticket);
            peer
        };
        assert_eq!(offer(), None);
        broker
            .handle(
                Packet::Refresh {
                    room: room.clone(),
                    key,
                    ticket,
                    relay_only: false,
                    sequence: 1,
                },
                second_addr,
                rebound,
            )
            .unwrap();
        assert_eq!(offer(), Some(host_addr));
        let guest = &broker.rooms[&room].guests[&ticket];
        assert_eq!(guest.addr, second_addr);
        assert_eq!(guest.last_seen, rebound);
        broker
            .handle(Packet::Unregister { key }, second_addr, rebound)
            .unwrap();
        broker.handle(find, first_addr, rebound).unwrap();
        assert!(broker.rooms[&room].guests.is_empty());
        assert!(broker.routes.is_empty());
    }

    #[test]
    fn canceled_finds_do_not_rebook_a_guest_and_a_valid_ticket_can_return_to_a_previous_endpoint() {
        let local = SocketAddr::from((Ipv4Addr::LOCALHOST, 0));
        let host = UdpSocket::bind(local).unwrap();
        let first = UdpSocket::bind(local).unwrap();
        let second = UdpSocket::bind(local).unwrap();
        let mut broker = Broker::bind(local).unwrap();
        let now = Instant::now();
        broker
            .handle(
                Packet::Register {
                    room: "room".into(),
                    key: random_token().unwrap(),
                    sequence: 1,
                },
                host.local_addr().unwrap(),
                now,
            )
            .unwrap();
        let key = random_token().unwrap();
        let first = first.local_addr().unwrap();
        let second = second.local_addr().unwrap();
        let find = Packet::Find {
            room: "room".into(),
            key,
            relay_only: true,
        };
        broker.handle(find.clone(), first, now).unwrap();
        let ticket = *broker.routes.keys().next().unwrap();
        let refresh = |sequence| Packet::Refresh {
            room: "room".into(),
            key,
            ticket,
            relay_only: true,
            sequence,
        };
        broker.handle(refresh(1), second, now).unwrap();
        broker.handle(find.clone(), first, now).unwrap();
        assert_eq!(broker.routes.len(), 1);
        assert_eq!(broker.rooms["room"].guests[&ticket].addr, second);
        broker
            .handle(Packet::Unregister { key }, first, now)
            .unwrap();
        broker.handle(find.clone(), first, now).unwrap();
        assert_eq!(broker.routes.len(), 1);
        let returned = now + RECONNECT_GRACE;
        broker.handle(refresh(2), first, returned).unwrap();
        let guest = &broker.rooms["room"].guests[&ticket];
        assert_eq!(guest.addr, first);
        assert_eq!(guest.last_seen, returned);
        broker
            .handle(Packet::Unregister { key }, first, returned)
            .unwrap();
        broker.handle(find, first, returned).unwrap();
        assert!(broker.routes.is_empty());
        assert!(broker.rooms["room"].guests.is_empty());
    }
}
