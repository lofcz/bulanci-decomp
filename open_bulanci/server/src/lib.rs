use bulanci_core::transport::{
    decode_request, random_token, receive, send, valid_room, Message, Packet, Token,
    DATAGRAM_LIMIT, RECONNECT_GRACE, SESSION_TIMEOUT,
};
use std::collections::HashMap;
use std::io;
use std::net::{SocketAddr, UdpSocket};
use std::time::Instant;

mod hosted;
mod websocket;

pub use bulanci_core::transport::GameHost;
pub use hosted::DEFAULT_HOSTED_ROOMS;
pub use websocket::WebSocketGateway;

const MAX_ROOMS: usize = 256;
const MAX_CONNECTIONS_PER_ROOM: usize = 16;

struct Member {
    addr: SocketAddr,
    key: Token,
    sequence: u64,
    last_seen: Instant,
    detached: bool,
}

struct Room {
    host: Member,
    guests: HashMap<Token, Member>,
    hosted: Option<Box<hosted::Hosted>>,
}

pub struct Broker {
    socket: UdpSocket,
    rooms: HashMap<String, Room>,
    routes: HashMap<Token, String>,
    relay_only: bool,
    relayed: u64,
    hosted_limit: usize,
    uploads: HashMap<Token, hosted::Upload>,
}

impl Broker {
    pub fn bind(addr: SocketAddr) -> io::Result<Self> {
        let socket = UdpSocket::bind(addr)?;
        socket.set_nonblocking(true)?;
        Ok(Self {
            socket,
            rooms: HashMap::new(),
            routes: HashMap::new(),
            relay_only: false,
            relayed: 0,
            hosted_limit: DEFAULT_HOSTED_ROOMS,
            uploads: HashMap::new(),
        })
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

    fn expire(&mut self, now: Instant) {
        self.rooms.retain(|_, room| {
            let alive = now.duration_since(room.host.last_seen) < SESSION_TIMEOUT;
            room.guests.retain(|ticket, guest| {
                let timeout = if guest.detached {
                    RECONNECT_GRACE
                } else {
                    SESSION_TIMEOUT
                };
                let keep = alive && now.duration_since(guest.last_seen) < timeout;
                if !keep {
                    self.routes.remove(ticket);
                }
                keep
            });
            alive
        });
    }

    fn handle(&mut self, packet: Packet, from: SocketAddr, now: Instant) -> io::Result<()> {
        match packet {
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
                    if current.host.key != key {
                        return self.deny(from, key, "Room name already in use");
                    }
                    if sequence <= current.host.sequence {
                        return Ok(());
                    }
                    current.host.sequence = sequence;
                    current.host.addr = from;
                    current.host.last_seen = now;
                } else {
                    if self.rooms.len() >= MAX_ROOMS {
                        return self.deny(from, key, "Broker full");
                    }
                    self.rooms.insert(
                        room,
                        Room {
                            host: Member {
                                addr: from,
                                key,
                                sequence,
                                last_seen: now,
                                detached: false,
                            },
                            guests: HashMap::new(),
                            hosted: None,
                        },
                    );
                }
                send(&self.socket, from, &Packet::Registered { key })?;
            }
            Packet::Unregister { key } => {
                self.uploads.retain(|_, upload| !upload.owned_by(from, key));
                if let Some(ticket) = self.routes.iter().find_map(|(ticket, name)| {
                    self.rooms
                        .get(name)?
                        .guests
                        .get(ticket)
                        .filter(|guest| guest.addr == from && guest.key == key)
                        .map(|_| *ticket)
                }) {
                    if let Some(name) = self.routes.remove(&ticket) {
                        if let Some(room) = self.rooms.get_mut(&name) {
                            room.guests.remove(&ticket);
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
                self.rooms.retain(|_, room| {
                    let keep = room.host.addr != from || room.host.key != key;
                    if !keep {
                        for (&ticket, guest) in &room.guests {
                            let _ = send(
                                &self.socket,
                                guest.addr,
                                &Packet::Relay {
                                    ticket,
                                    round: 0,
                                    message: Message::Closed("Host left the room".into()),
                                },
                            );
                            self.routes.remove(&ticket);
                        }
                    }
                    keep
                });
            }
            Packet::Refresh {
                room,
                key,
                ticket,
                relay_only,
                sequence,
            } if valid_room(&room) => {
                let Some(session) = self.rooms.get_mut(&room) else {
                    return self.deny(from, key, "Room not found");
                };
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
                self.handle(
                    Packet::Find {
                        room,
                        key,
                        relay_only,
                    },
                    from,
                    now,
                )?;
            }
            Packet::Find {
                room,
                key,
                relay_only,
            } if valid_room(&room) => {
                let Some(session) = self.rooms.get_mut(&room) else {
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
                let ticket = if let Some((ticket, guest)) = session
                    .guests
                    .iter_mut()
                    .find(|(_, guest)| guest.addr == from && guest.key == key)
                {
                    guest.last_seen = now;
                    *ticket
                } else {
                    if session.guests.len() >= MAX_CONNECTIONS_PER_ROOM {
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
                        },
                    );
                    self.routes.insert(ticket, room);
                    ticket
                };
                let direct = session.hosted.is_none() && !self.relay_only && !relay_only;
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
                let Some(room) = self.rooms.get_mut(name) else {
                    return Ok(());
                };
                let Some(guest) = room.guests.get_mut(&ticket) else {
                    return Ok(());
                };
                let to = if from == guest.addr {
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

    pub fn poll(&mut self) -> io::Result<()> {
        let now = Instant::now();
        self.expire(now);
        let mut bytes = [0; DATAGRAM_LIMIT + 1];
        for _ in 0..256 {
            let Some((n, from)) = receive(&self.socket, &mut bytes)? else {
                break;
            };
            if let Some(packet) = decode_request(&self.socket, from, &bytes[..n])? {
                self.handle(packet, from, now)?;
            }
        }
        self.poll_hosted(now);
        Ok(())
    }
}
