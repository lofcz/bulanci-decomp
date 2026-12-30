use super::lan::host::Advertiser;
use super::net::{Peer, Replicator, SNAPSHOT_INTERVAL};
use super::tape::Tape;
use super::wire::{broker::MAX_SPECTATORS, Packet, Refusal};
use super::{Command, Frame, Match, Phase, Pilot, Settings, MAX_PLAYERS, SIMULATION_ID};
use crate::transport::{random_token, receive, Token, DATAGRAM_LIMIT, SESSION_TIMEOUT};
use anyhow::{ensure, Result};
use registration::{Incoming, Registration};
use std::collections::{hash_map::Entry, BTreeMap, HashMap};
use std::io;
use std::net::{SocketAddr, UdpSocket};
use std::time::{Duration, Instant};

mod registration;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum Endpoint {
    Direct(SocketAddr),
    Guest(Token),
}

const MAX_PENDING: usize = 2 * (MAX_PLAYERS + MAX_SPECTATORS);
const CHALLENGE_TIMEOUT: Duration = Duration::from_secs(3);
const RECEIVE_BUDGET: usize = 8 * (MAX_PLAYERS + MAX_SPECTATORS);

struct Request {
    nonce: Token,
    cookie: Token,
    name: String,
    watch: bool,
    started: Instant,
}

struct Participant {
    nonce: Token,
    key: Token,
    seat: Option<u8>,
    peer: Peer,
    seen: Instant,
    ready: bool,
}

pub struct Host {
    socket: UdpSocket,
    registration: Option<Registration>,
    lan: Option<Advertiser>,
    settings: Settings,
    game: Match,
    publisher: Replicator,
    local: Option<u8>,
    clients: BTreeMap<Endpoint, Participant>,
    pending: HashMap<Endpoint, Request>,
    kicked: HashMap<Endpoint, Token>,
    spectators: usize,
    sent: u64,
    lost: u64,
}

fn transmit(
    socket: &UdpSocket,
    registration: Option<&Registration>,
    endpoint: Endpoint,
    p: &Packet,
) -> Result<bool> {
    let packet = p.encode()?;
    match endpoint {
        Endpoint::Direct(addr) => send_bytes(socket, addr, &packet),
        Endpoint::Guest(ticket) => {
            registration.map_or(Ok(false), |r| r.send(socket, ticket, &packet))
        }
    }
}

fn send_bytes(socket: &UdpSocket, addr: SocketAddr, packet: &[u8]) -> Result<bool> {
    match socket.send_to(packet, addr) {
        Ok(n) => Ok(n == packet.len()),
        Err(err)
            if matches!(
                err.kind(),
                io::ErrorKind::WouldBlock
                    | io::ErrorKind::ConnectionReset
                    | io::ErrorKind::ConnectionRefused
                    | io::ErrorKind::HostUnreachable
                    | io::ErrorKind::NetworkUnreachable
            ) =>
        {
            Ok(false)
        }
        Err(err) => Err(err.into()),
    }
}

impl Host {
    pub fn bind(
        addr: SocketAddr,
        settings: Settings,
        local: Option<&str>,
        record: bool,
    ) -> Result<Self> {
        let socket = super::wire::bind_udp(addr)?;
        let mut game = Match::new(settings, record)?;
        if let Some(name) = local {
            game.assign(Pilot::human(0, name))?;
        }

        Ok(Self {
            socket,
            registration: None,
            lan: None,
            settings,
            game,
            publisher: Replicator::default(),
            local: local.map(|_| 0),
            clients: BTreeMap::new(),
            pending: HashMap::new(),
            kicked: HashMap::new(),
            spectators: 0,
            sent: 0,
            lost: 0,
        })
    }

    pub fn advertise(&mut self, name: &str, wait: u8) -> Result<()> {
        ensure!(self.registration.is_none(), "registered rooms are private");
        ensure!(wait <= self.settings.seats, "more players than seats");
        self.lan = Some(Advertiser::new(name, wait)?);
        Ok(())
    }

    pub fn register(&mut self, broker: SocketAddr, room: &str) -> Result<()> {
        ensure!(
            self.registration.is_none() && self.clients.is_empty(),
            "arena is already active"
        );
        self.registration = Some(Registration::new(&self.socket, broker, room)?);
        self.lan = None;
        self.pending.clear();
        Ok(())
    }

    pub fn local_addr(&self) -> io::Result<SocketAddr> {
        self.socket.local_addr()
    }
    pub fn frame(&self) -> &Frame {
        self.game.frame()
    }
    pub fn connections(&self) -> usize {
        self.clients.len()
    }
    pub fn active(&self) -> usize {
        self.clients
            .values()
            .filter(|c| c.ready && c.seat.is_some())
            .count()
            + usize::from(self.local.is_some())
    }
    pub fn observers(&self) -> usize {
        self.spectators
    }
    pub fn counts(&self) -> (u64, u64) {
        (self.sent, self.lost)
    }

    fn reject(&self, addr: Endpoint, nonce: Token, error: Refusal) -> Result<()> {
        transmit(
            &self.socket,
            self.registration.as_ref(),
            addr,
            &Packet::Reject { nonce, error },
        )?;
        Ok(())
    }

    fn remove(&mut self, addr: Endpoint) -> Result<()> {
        if let Some(participant) = self.clients.remove(&addr) {
            if let Some(seat) = participant.seat {
                if self.frame().player(seat).is_some_and(|p| p.kicked) {
                    self.kicked.insert(addr, participant.nonce);
                    self.reject(addr, participant.nonce, Refusal::Kicked)?;
                } else {
                    self.game.assign(Pilot::bot(seat))?;
                }
            } else {
                self.spectators -= 1;
            }
        }
        Ok(())
    }

    pub fn notify_waiting(&self, minimum: u8) -> Result<()> {
        let players = self.active() as u8;
        if self.frame().tick != 0 || players >= minimum {
            return Ok(());
        }
        for (&addr, client) in &self.clients {
            if client.ready {
                transmit(
                    &self.socket,
                    self.registration.as_ref(),
                    addr,
                    &Packet::Waiting {
                        key: client.key,
                        players,
                        minimum,
                    },
                )?;
            }
        }
        Ok(())
    }

    fn welcome(&self, addr: Endpoint) -> Result<()> {
        let c = &self.clients[&addr];
        transmit(
            &self.socket,
            self.registration.as_ref(),
            addr,
            &Packet::Welcome {
                nonce: c.nonce,
                key: c.key,
                seat: c.seat,
                settings: self.settings,
            },
        )?;
        Ok(())
    }

    fn reserve(&mut self, addr: Endpoint, req: Request, now: Instant) -> Result<()> {
        let seat = if req.watch {
            if self.spectators >= MAX_SPECTATORS {
                return self.reject(addr, req.nonce, Refusal::Full);
            }
            None
        } else {
            let frame = self.frame();
            if frame.phase == Phase::Finished {
                return self.reject(addr, req.nonce, Refusal::Ended);
            }
            let candidate = frame
                .players
                .iter()
                .filter(|p| p.bot && p.connected && !p.kicked)
                .min_by_key(|p| (!p.alive(), p.id));
            let Some(actor) = candidate else {
                return self.reject(addr, req.nonce, Refusal::Full);
            };
            Some(actor.id)
        };
        let key = random_token()?;
        if let Some(id) = seat {
            self.game.assign(Pilot::human(id, &req.name))?;
        } else {
            self.spectators += 1;
        }
        self.clients.insert(
            addr,
            Participant {
                nonce: req.nonce,
                key,
                seen: now,
                seat,
                peer: Peer::new(seat),
                ready: false,
            },
        );
        self.welcome(addr)
    }

    fn receive(&mut self, addr: Endpoint, packet: Packet<'_>, now: Instant) -> Result<()> {
        if let Some(c) = self.clients.get(&addr) {
            match packet {
                Packet::Hello { nonce, .. } | Packet::Enter { nonce, .. } if c.nonce == nonce => {
                    return self.welcome(addr)
                }
                Packet::Input { key, data } if key == c.key => {
                    let tick = self.frame().tick;
                    let client = self.clients.get_mut(&addr).unwrap();
                    if client.peer.accept(data, tick).is_ok() {
                        client.seen = now;
                        client.ready = true;
                    }
                }
                Packet::Leave { key } if c.key == key => return self.remove(addr),
                _ => {}
            }
            return Ok(());
        }
        match packet {
            Packet::Hello {
                nonce,
                name,
                watch,
                build,
            } => {
                if build != SIMULATION_ID {
                    return self.reject(addr, nonce, Refusal::Version);
                }
                if self.kicked.contains_key(&addr) || self.kicked.values().any(|key| key == &nonce)
                {
                    return self.reject(addr, nonce, Refusal::Kicked);
                }
                let full = self.pending.len() >= MAX_PENDING;
                let request = match self.pending.entry(addr) {
                    Entry::Occupied(entry) => entry.into_mut(),
                    Entry::Vacant(_) if full => return Ok(()),
                    Entry::Vacant(entry) => entry.insert(Request {
                        nonce,
                        cookie: random_token()?,
                        name: Pilot::human(0, name).name,
                        watch,
                        started: now,
                    }),
                };
                if request.nonce == nonce {
                    transmit(
                        &self.socket,
                        self.registration.as_ref(),
                        addr,
                        &Packet::Challenge {
                            nonce,
                            cookie: request.cookie,
                        },
                    )?;
                }
            }
            Packet::Enter { nonce, cookie } => {
                if self
                    .pending
                    .get(&addr)
                    .is_some_and(|r| r.nonce == nonce && r.cookie == cookie)
                {
                    let request = self.pending.remove(&addr).unwrap();
                    self.reserve(addr, request, now)?;
                }
            }
            Packet::Input { .. } => {
                if let Some(&nonce) = self.kicked.get(&addr) {
                    self.reject(addr, nonce, Refusal::Kicked)?;
                }
            }
            _ => {}
        }
        Ok(())
    }

    pub fn poll(&mut self) -> Result<()> {
        let now = Instant::now();
        self.pending
            .retain(|_, r| now.saturating_duration_since(r.started) < CHALLENGE_TIMEOUT);
        let mut bytes = [0u8; DATAGRAM_LIMIT + 1];
        for _ in 0..RECEIVE_BUDGET {
            let Some((size, from)) = receive(&self.socket, &mut bytes)? else {
                break;
            };
            let (endpoint, data) = if let Some(registration) = &mut self.registration {
                match registration.receive(&self.socket, from, &bytes[..size], now)? {
                    Some(Incoming::Data(ticket, data)) => (Endpoint::Guest(ticket), data),
                    Some(Incoming::Leave(ticket)) => {
                        let endpoint = Endpoint::Guest(ticket);
                        self.pending.remove(&endpoint);
                        self.remove(endpoint)?;
                        continue;
                    }
                    None => continue,
                }
            } else {
                if let Some(reply) = self.lan.as_mut().and_then(|lan| {
                    lan.reply(&bytes[..size], self.game.frame(), self.spectators, now)
                }) {
                    let _ = self.socket.send_to(&reply, from);
                    continue;
                }
                (Endpoint::Direct(from), &bytes[..size])
            };
            if let Some(packet) = Packet::decode(data) {
                self.receive(endpoint, packet, now)?;
            }
        }
        if let Some(registration) = &mut self.registration {
            registration.poll(&self.socket, now)?;
        }
        let mut expired = Vec::new();
        for (&addr, c) in &self.clients {
            if now.saturating_duration_since(c.seen) >= SESSION_TIMEOUT {
                expired.push(addr);
            }
        }
        for addr in expired {
            self.reject(addr, self.clients[&addr].nonce, Refusal::Expired)?;
            self.remove(addr)?;
        }
        Ok(())
    }

    pub fn step(&mut self, local_input: Command) -> Result<&Frame> {
        let tick = self.frame().tick + 1;
        if let Some(seat) = self.local {
            if self.frame().player(seat).is_some_and(|p| p.connected) {
                self.game.set(seat, local_input)?;
            }
        }
        for c in self.clients.values_mut() {
            if let Some(seat) = c.seat {
                let mut command = c.peer.command(tick);
                if matches!(command.vote, super::VoteCommand::Kick(target) if Some(target) == self.local)
                {
                    command.vote = Default::default();
                }
                self.game.set(seat, command)?;
            }
        }
        let current = self.game.step()?;
        self.publisher.begin_tick(current);
        let mut kicked = Vec::new();
        for (&addr, c) in &mut self.clients {
            if c.seat
                .and_then(|id| current.player(id))
                .is_some_and(|p| p.kicked)
            {
                kicked.push(addr);
                continue;
            }
            if !c.ready || !tick.is_multiple_of(SNAPSHOT_INTERVAL) {
                continue;
            }
            for data in self.publisher.try_packets(&mut c.peer)? {
                let sent = transmit(
                    &self.socket,
                    self.registration.as_ref(),
                    addr,
                    &Packet::World {
                        key: c.key,
                        data: &data,
                    },
                )?;
                self.sent += u64::from(sent);
                self.lost += u64::from(!sent);
            }
        }
        for addr in kicked {
            self.remove(addr)?;
        }
        Ok(self.frame())
    }

    pub fn finish(&mut self) -> Result<Option<Tape>> {
        self.game.finish()
    }
}

impl Drop for Host {
    fn drop(&mut self) {
        if let Some(registration) = &self.registration {
            let _ = registration.unregister(&self.socket);
        }
    }
}
