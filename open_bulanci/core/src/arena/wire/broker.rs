use super::Packet as ArenaPacket;
use crate::arena::{Settings, MAX_PLAYERS};
use crate::transport::{
    valid_room, Link, Message, Packet, Route, Token, DATAGRAM_LIMIT, KEEPALIVE, LEASE_REFRESH,
    RETRY,
};
use anyhow::{bail, ensure, Result};
use std::io;
use std::net::SocketAddr;
use web_time::Instant;

mod hosting;
use hosting::Creation;
pub use hosting::{Hosting, RoomClosed};

pub const MAX_SPECTATORS: usize = 32;
pub const MAX_ROUTES: usize = MAX_PLAYERS + MAX_SPECTATORS;
pub const PROTOCOL: &[u8; 4] = b"OBAR";
const HEADER_SIZE: usize = PROTOCOL.len() + 1 + size_of::<Token>();
const _: () = assert!(super::super::net::DATAGRAM_LIMIT + 23 + HEADER_SIZE <= DATAGRAM_LIMIT);

pub enum Envelope<'a> {
    Control(&'a [u8]),
    Hosting(Hosting<'a>),
    Data {
        ticket: Token,
        relay: bool,
        bytes: &'a [u8],
    },
}

impl<'a> Envelope<'a> {
    pub fn decode(data: &'a [u8]) -> Option<Self> {
        if data.len() > DATAGRAM_LIMIT {
            return None;
        }
        let (&kind, bytes) = data.strip_prefix(PROTOCOL)?.split_first()?;
        match kind {
            b'C' => Some(Self::Control(bytes)),
            b'H' => Hosting::decode(bytes).map(Self::Hosting),
            b'R' | b'D' => {
                let (ticket, bytes) = bytes.split_first_chunk()?;
                bytes.starts_with(super::PROTOCOL).then_some(Self::Data {
                    ticket: *ticket,
                    relay: kind == b'R',
                    bytes,
                })
            }
            _ => None,
        }
    }
}

pub fn control(packet: &Packet) -> io::Result<Vec<u8>> {
    let mut bytes = PROTOCOL.to_vec();
    bytes.push(b'C');
    bytes.extend(packet.encode()?);
    if bytes.len() > DATAGRAM_LIMIT {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "oversized room request",
        ));
    }
    Ok(bytes)
}

impl ArenaPacket<'_> {
    pub fn from_guest(&self) -> bool {
        matches!(
            self,
            Self::Hello { .. }
                | Self::Enter { .. }
                | Self::Input { .. }
                | Self::Leave { .. }
                | Self::Resume { .. }
                | Self::ResumeEnter { .. }
        )
    }
}

pub(crate) fn wrap(link: &Link, now: Instant, data: &[u8]) -> Result<(SocketAddr, Vec<u8>)> {
    ensure!(
        data.len() + HEADER_SIZE <= DATAGRAM_LIMIT,
        "oversized arena packet"
    );
    let direct = link.route(now) == Route::Direct;
    let addr = if direct { link.peer } else { link.broker };
    let mut bytes = Vec::with_capacity(data.len() + HEADER_SIZE);
    bytes.extend(PROTOCOL);
    bytes.push(if direct { b'D' } else { b'R' });
    bytes.extend(link.ticket);
    bytes.extend(data);
    Ok((addr.expect("registered path"), bytes))
}

pub(crate) fn probe(
    link: &mut Link,
    from: SocketAddr,
    message: &Message,
    now: Instant,
) -> Option<Packet> {
    if !link.accepts(from, false) || !matches!(message, Message::Probe(_) | Message::ProbeAck(_)) {
        return None;
    }
    link.observe(now, message, false);
    if let Message::Probe(sequence) = message {
        Some(Packet::Direct {
            ticket: link.ticket,
            round: 0,
            message: Message::ProbeAck(*sequence),
        })
    } else {
        None
    }
}

pub(crate) fn endpoint(peer: Option<SocketAddr>, broker: SocketAddr) -> Option<SocketAddr> {
    peer.filter(|addr| {
        *addr != broker
            && addr.port() != 0
            && addr.is_ipv4() == broker.is_ipv4()
            && !addr.ip().is_unspecified()
            && !addr.ip().is_multicast()
    })
}

pub struct Rendezvous {
    broker: SocketAddr,
    room: String,
    key: Token,
    relay_only: bool,
    creation: Option<Creation>,
    opened: Instant,
    refresh: Instant,
    sequence: u64,
    link: Option<Link>,
    last_data: Option<Instant>,
    relay_until: Option<Instant>,
}

impl Rendezvous {
    pub fn new(
        broker: SocketAddr,
        room: &str,
        key: Token,
        relay_only: bool,
        now: Instant,
    ) -> Result<Self> {
        ensure!(valid_room(room), "invalid arena room name");
        Ok(Self {
            broker,
            room: room.to_owned(),
            key,
            relay_only,
            creation: None,
            opened: now,
            refresh: now,
            sequence: 0,
            link: None,
            last_data: None,
            relay_until: None,
        })
    }

    pub fn hosted(
        broker: SocketAddr,
        room: &str,
        key: Token,
        settings: Settings,
        watch: bool,
        now: Instant,
    ) -> Result<Self> {
        settings.validate()?;
        let mut path = Self::new(broker, room, key, true, now)?;
        path.creation = Some(Creation {
            settings,
            watch,
            cookie: None,
        });
        Ok(path)
    }

    pub fn managed_owner(&self) -> bool {
        self.creation.is_some()
    }

    pub fn rebind(&mut self, now: Instant) {
        self.refresh = now;
        self.relay_until = Some(now + 4 * LEASE_REFRESH);
        if let Some(link) = &mut self.link {
            link.update_peer(None);
        }
    }

    pub fn route(&self, now: Instant) -> Option<Route> {
        self.link.as_ref().map(|link| link.route(now))
    }

    pub fn poll(
        &mut self,
        now: Instant,
        mut send: impl FnMut(SocketAddr, &[u8]) -> io::Result<()>,
    ) -> Result<()> {
        if let Some(link) = &mut self.link {
            if link.route(now) == Route::Direct
                && self
                    .last_data
                    .is_some_and(|t| now.saturating_duration_since(t) >= 2 * KEEPALIVE)
            {
                link.update_peer(None);
                self.relay_until = Some(now + 4 * LEASE_REFRESH);
                self.refresh = now;
            }
            if let Some((addr, packet)) = link.probe(now) {
                send(addr, &packet.encode()?)?;
            }
        }
        if now >= self.refresh {
            if let Some(create) = self.creation.as_ref().filter(|_| self.link.is_none()) {
                self.refresh = now + RETRY;
                send(self.broker, &create.request(&self.room, self.key)?)?;
                return Ok(());
            }
            let room = self.room.clone();
            let key = self.key;
            let relay_only = self.relay_only || self.relay_until.is_some_and(|until| now < until);
            let request = if let Some(link) = &self.link {
                self.sequence += 1;
                self.refresh = now
                    + if self.relay_until.is_some_and(|until| now < until) {
                        RETRY
                    } else {
                        LEASE_REFRESH
                    };
                Packet::Refresh {
                    room,
                    key,
                    ticket: link.ticket,
                    relay_only,
                    sequence: self.sequence,
                }
            } else {
                self.refresh = now + RETRY;
                Packet::Find {
                    room,
                    key,
                    relay_only,
                }
            };
            send(self.broker, &control(&request)?)?;
        }
        Ok(())
    }

    pub fn outgoing(&self, data: &[u8], now: Instant) -> Result<Option<(SocketAddr, Vec<u8>)>> {
        self.link
            .as_ref()
            .map(|link| wrap(link, now, data))
            .transpose()
    }

    pub fn unregister(&self) -> io::Result<(SocketAddr, Vec<u8>)> {
        Ok((self.broker, control(&Packet::Unregister { key: self.key })?))
    }

    pub fn receive<'a>(
        &mut self,
        from: SocketAddr,
        data: &'a [u8],
        now: Instant,
        mut send: impl FnMut(SocketAddr, &[u8]) -> io::Result<()>,
    ) -> Result<Option<&'a [u8]>> {
        if let Some(Envelope::Data {
            ticket,
            relay,
            bytes,
        }) = Envelope::decode(data)
        {
            if let Some(link) = self
                .link
                .as_mut()
                .filter(|l| l.ticket == ticket && l.accepts(from, relay))
            {
                link.last_seen = now;
                self.last_data = Some(now);
                return Ok(Some(bytes));
            }
            return Ok(None);
        }
        if from == self.broker && self.link.is_none() {
            if let Some(Envelope::Hosting(Hosting::Challenge { key, cookie })) =
                Envelope::decode(data)
            {
                if let Some(create) = self.creation.as_mut().filter(|_| key == self.key) {
                    create.cookie = Some(cookie);
                    self.refresh = now + RETRY;
                    send(self.broker, &create.request(&self.room, key)?)?;
                }
                return Ok(None);
            }
        }
        let Some(packet) = Packet::decode(data) else {
            return Ok(None);
        };
        match packet {
            Packet::Offer { key, ticket, peer } if from == self.broker && key == self.key => {
                let relay_confirmed = peer.is_none();
                let peer = endpoint(peer, self.broker).filter(|_| {
                    !self.relay_only && !self.relay_until.is_some_and(|until| now < until)
                });
                let link = self.link.get_or_insert_with(|| {
                    self.last_data = Some(now);
                    self.refresh = now + LEASE_REFRESH;
                    Link::new(ticket, peer, Some(self.broker), now)
                });
                if link.ticket == ticket {
                    if relay_confirmed {
                        self.refresh = now + LEASE_REFRESH;
                    }
                    if peer != link.peer {
                        self.last_data = Some(now);
                        link.update_peer(peer);
                    }
                    if let Some((addr, packet)) = link.probe(now) {
                        send(addr, &packet.encode()?)?;
                    }
                }
            }
            Packet::Denied { key, reason } if from == self.broker && key == self.key => {
                if self.link.is_none() {
                    if reason != "Room not found"
                        || now.saturating_duration_since(self.opened) >= LEASE_REFRESH
                    {
                        bail!("{reason}");
                    }
                } else if self.route(now) != Some(Route::Direct)
                    && self
                        .last_data
                        .is_some_and(|t| now.saturating_duration_since(t) >= 2 * KEEPALIVE)
                {
                    bail!("{reason}");
                }
            }
            Packet::Direct {
                ticket,
                round: 0,
                message,
            } => {
                if let Some(link) = self.link.as_mut().filter(|l| l.ticket == ticket) {
                    if let Some(reply) = probe(link, from, &message, now) {
                        send(from, &reply.encode()?)?;
                    }
                }
            }
            Packet::Relay {
                ticket,
                round: 0,
                message: Message::Closed(reason),
            } if from == self.broker && self.link.as_ref().is_some_and(|l| l.ticket == ticket) => {
                bail!(RoomClosed(reason));
            }
            _ => {}
        }
        Ok(None)
    }
}
