use super::send_bytes;
use crate::arena::wire::broker::{control, endpoint, probe, wrap, Envelope, MAX_ROUTES};
use crate::transport::{
    random_token, send, valid_room, Link, Message, Packet, Token, LEASE_REFRESH, RETRY,
    SESSION_TIMEOUT,
};
use anyhow::{bail, ensure, Result};
use std::collections::HashMap;
use std::net::{SocketAddr, UdpSocket};
use std::time::Instant;

pub(super) struct Registration {
    broker: SocketAddr,
    room: String,
    pub(super) key: Token,
    refresh: Instant,
    sequence: u64,
    registered: bool,
    opened: Instant,
    links: HashMap<Token, Link>,
}

pub(super) enum Incoming<'a> {
    Data(Token, &'a [u8]),
    Leave(Token),
}

impl Registration {
    pub fn new(socket: &UdpSocket, broker: SocketAddr, room: &str) -> Result<Self> {
        ensure!(
            valid_room(room) && broker.is_ipv4() == socket.local_addr()?.is_ipv4(),
            "invalid broker room or address family"
        );
        let now = Instant::now();
        let mut registration = Self {
            broker,
            room: room.to_owned(),
            key: random_token()?,
            refresh: now,
            sequence: 0,
            registered: false,
            opened: now,
            links: HashMap::new(),
        };
        registration.poll(socket, now)?;
        Ok(registration)
    }

    pub fn unregister(&self, socket: &UdpSocket) -> Result<()> {
        let bytes = control(&Packet::Unregister { key: self.key })?;
        for _ in 0..3 {
            send_bytes(socket, self.broker, &bytes)?;
        }
        Ok(())
    }

    pub fn poll(&mut self, socket: &UdpSocket, now: Instant) -> Result<()> {
        if now >= self.refresh {
            ensure!(
                self.registered || now.saturating_duration_since(self.opened) < SESSION_TIMEOUT,
                "broker did not acknowledge arena room registration"
            );
            self.sequence += 1;
            let bytes = control(&Packet::Register {
                room: self.room.clone(),
                key: self.key,
                sequence: self.sequence,
            })?;
            send_bytes(socket, self.broker, &bytes)?;
            self.refresh = now
                + if self.registered {
                    LEASE_REFRESH
                } else {
                    RETRY
                };
            self.links
                .retain(|_, link| now.saturating_duration_since(link.last_seen) < SESSION_TIMEOUT);
        }
        for link in self.links.values_mut() {
            if let Some((addr, packet)) = link.probe(now) {
                send(socket, addr, &packet)?;
            }
        }
        Ok(())
    }

    pub fn send(&self, socket: &UdpSocket, ticket: Token, packet: &[u8]) -> Result<bool> {
        let Some(link) = self.links.get(&ticket) else {
            return Ok(false);
        };
        let (addr, bytes) = wrap(link, Instant::now(), packet)?;
        send_bytes(socket, addr, &bytes)
    }

    pub fn receive<'a>(
        &mut self,
        socket: &UdpSocket,
        from: SocketAddr,
        data: &'a [u8],
        now: Instant,
    ) -> Result<Option<Incoming<'a>>> {
        if let Some(Envelope::Data {
            ticket,
            relay,
            bytes,
        }) = Envelope::decode(data)
        {
            if let Some(link) = self
                .links
                .get_mut(&ticket)
                .filter(|l| l.accepts(from, relay))
            {
                link.last_seen = now;
                return Ok(Some(Incoming::Data(ticket, bytes)));
            }
            return Ok(None);
        }
        let Some(packet) = Packet::decode(data) else {
            return Ok(None);
        };
        match packet {
            Packet::Registered { key } if from == self.broker && key == self.key => {
                self.registered = true;
                self.refresh = now + LEASE_REFRESH;
            }
            Packet::Offer { key, ticket, peer } if from == self.broker && key == self.key => {
                let peer = endpoint(peer, self.broker);
                if self.links.len() >= 2 * MAX_ROUTES && !self.links.contains_key(&ticket) {
                    return Ok(None);
                }
                let link = self
                    .links
                    .entry(ticket)
                    .or_insert_with(|| Link::new(ticket, peer, Some(self.broker), now));
                link.update_peer(peer);
                link.last_seen = now;
                if let Some((addr, packet)) = link.probe(now) {
                    send(socket, addr, &packet)?;
                }
            }
            Packet::Denied { key, reason } if from == self.broker && key == self.key => {
                bail!("{reason}")
            }
            Packet::Direct {
                ticket,
                round: 0,
                message,
            } => {
                if let Some(link) = self.links.get_mut(&ticket) {
                    if let Some(reply) = probe(link, from, &message, now) {
                        send(socket, from, &reply)?;
                    }
                }
            }
            Packet::Relay {
                ticket,
                round: 0,
                message: Message::Leave,
            } if from == self.broker && self.links.remove(&ticket).is_some() => {
                return Ok(Some(Incoming::Leave(ticket)));
            }
            _ => {}
        }
        Ok(None)
    }
}

#[test]
fn an_established_room_retries_registration_through_a_broker_outage() -> Result<()> {
    let host = UdpSocket::bind("127.0.0.1:0")?;
    let broker = UdpSocket::bind("127.0.0.1:0")?;
    let broker = broker.local_addr()?;
    let mut room = Registration::new(&host, broker, "factory")?;
    let now = room.opened;
    let reply = Packet::Registered { key: room.key }.encode()?;
    room.receive(&host, host.local_addr()?, &reply, now)?;
    assert!(room.poll(&host, now + SESSION_TIMEOUT).is_err());
    room.receive(&host, broker, &reply, now)?;
    room.poll(&host, now + SESSION_TIMEOUT)?;
    room.poll(&host, now + SESSION_TIMEOUT * 2)?;
    assert_eq!(room.sequence, 3);
    room.receive(&host, broker, &reply, now + SESSION_TIMEOUT * 2)?;
    assert_eq!(room.refresh, now + SESSION_TIMEOUT * 2 + LEASE_REFRESH);
    Ok(())
}
