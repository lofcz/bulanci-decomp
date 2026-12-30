use crate::engine::MAX_LOCAL_PLAYERS;
use crate::levels::LevelSource;
use crate::lockstep::{
    check_simulation_id, AuthoritativeFrame, InputFrame, MatchConfig, PROTOCOL_VERSION,
    SIMULATION_ID,
};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::io;
use std::net::SocketAddr;
use std::time::Duration;
use web_time::Instant;

#[cfg(not(target_arch = "wasm32"))]
mod host;
#[cfg(not(target_arch = "wasm32"))]
pub use host::GameHost;
pub mod lobby;

pub const MATCH_START_CUE: Duration = Duration::from_millis(1_660);
pub const DEFAULT_PORT: u16 = 34568;
pub const BROKER_PORT: u16 = 34569;
pub const DATAGRAM_LIMIT: usize = 1200;
pub const CHUNK_BYTES: usize = 1024;
pub const TRANSFER_WINDOW: usize = 24;
pub const FRAME_WINDOW: u64 = 16;
const _: () = assert!(crate::lockstep::HISTORY_TICKS <= u8::MAX as usize);
const ROOM_LIMIT: usize = 2 * 1024 * 1024;
pub const MAX_ROOM_CHUNKS: usize = (ROOM_LIMIT + ROOM_LIMIT / 128 + 1024).div_ceil(CHUNK_BYTES);
pub const MAX_CHUNKS: usize =
    (crate::lockstep::MAX_SNAPSHOT_BYTES + crate::lockstep::MAX_SNAPSHOT_BYTES / 128 + 1024)
        .div_ceil(CHUNK_BYTES);
pub const MAX_REPLAY_CHUNKS: usize =
    (crate::replay::MAX_REPLAY_BYTES + crate::replay::MAX_REPLAY_BYTES / 128 + 1024)
        .div_ceil(CHUNK_BYTES);
pub const SESSION_TIMEOUT: Duration = Duration::from_secs(12);
pub const RECONNECT_GRACE: Duration = Duration::from_secs(3);
pub const KEEPALIVE: Duration = Duration::from_millis(500);
pub const RETRY: Duration = Duration::from_millis(120);
pub const LEASE_REFRESH: Duration = Duration::from_secs(2);
pub const MAX_INPUTS: usize = 12;
pub const INPUT_BACKUP_TICKS: u64 = (MAX_INPUTS / crate::lockstep::MAX_PLAYERS as usize) as u64;
pub const AUTO_COLOR: u8 = u8::MAX;
pub const MAX_CHAT: usize = 120;
pub const CHAT_QUEUE: usize = 32;
pub const MAX_NAME: usize = 48;
const HEADER: &[u8] = b"OBIP";
const DATA: u8 = b'D';
const HANDSHAKE: u8 = b'H';
const INCOMPATIBLE: u8 = b'V';
const DIRECT_TRIAL: Duration = Duration::from_millis(500);
const DIRECT_TIMEOUT: Duration = Duration::from_millis(1500);

pub type Token = [u8; 16];

#[derive(Serialize, Deserialize)]
pub struct HostedGame {
    pub config: MatchConfig,
    pub source: LevelSource,
    pub interactive: bool,
}

impl HostedGame {
    pub fn encode(&self) -> io::Result<Vec<u8>> {
        self.config.validate().map_err(invalid)?;
        self.source.validate().map_err(invalid)?;
        if !self
            .config
            .compatible(&MatchConfig::for_source(&self.source).map_err(invalid)?)
        {
            return Err(invalid("selected level does not match the advertised map"));
        }
        crate::lockstep::encode(b"OBHG", self, ROOM_LIMIT).map_err(invalid)
    }

    pub fn decode(bytes: &[u8]) -> io::Result<Self> {
        crate::lockstep::decode(b"OBHG", bytes, ROOM_LIMIT).map_err(invalid)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct LocalPlayer {
    pub name: String,
    pub color: u8,
}

impl LocalPlayer {
    pub fn new(name: &str) -> Self {
        Self {
            name: name.to_owned(),
            color: AUTO_COLOR,
        }
    }
}

pub fn validate_players(players: &[LocalPlayer]) -> io::Result<()> {
    if !(1..=MAX_LOCAL_PLAYERS).contains(&players.len())
        || players.iter().any(|player| {
            !valid_text(&player.name, MAX_NAME) || (player.color != AUTO_COLOR && player.color > 7)
        })
    {
        return Err(invalid(
            "expected one to three player names and colors 0 through 7",
        ));
    }
    Ok(())
}

#[cfg(not(target_arch = "wasm32"))]
pub fn random_token() -> io::Result<Token> {
    let mut token = [0; 16];
    getrandom::fill(&mut token).map_err(|e| io::Error::other(e.to_string()))?;
    Ok(token)
}

pub fn invalid(message: impl ToString) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message.to_string())
}

pub fn valid_text(text: &str, max_bytes: usize) -> bool {
    !text.trim().is_empty() && text.len() <= max_bytes && !text.chars().any(char::is_control)
}

pub fn valid_chat(text: &str) -> bool {
    !text.is_empty()
        && text.encode_utf16().count() <= MAX_CHAT
        && !text.chars().any(char::is_control)
}

pub fn valid_room(room: &str) -> bool {
    (1..=32).contains(&room.len())
        && room
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || c == b'-' || c == b'_')
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum Packet {
    Discover {
        query: Token,
    },
    Advertise {
        query: Token,
        instance: Token,
        sequence: u64,
        accepting: bool,
        name: String,
        roster: Vec<LocalPlayer>,
        config: MatchConfig,
    },
    Register {
        room: String,
        key: Token,
        sequence: u64,
    },
    Registered {
        key: Token,
    },
    Find {
        room: String,
        key: Token,
        relay_only: bool,
    },
    Offer {
        key: Token,
        ticket: Token,
        peer: Option<SocketAddr>,
    },
    Denied {
        key: Token,
        reason: String,
    },
    Unregister {
        key: Token,
    },
    Direct {
        ticket: Token,
        round: u32,
        message: Message,
    },
    Relay {
        ticket: Token,
        round: u32,
        message: Message,
    },
    Create {
        key: Token,
        room: String,
        chunks: u16,
    },
    UploadRequest {
        key: Token,
        transfer: Token,
        first: u16,
    },
    Upload {
        transfer: Token,
        index: u16,
        data: Vec<u8>,
    },
    Refresh {
        room: String,
        key: Token,
        ticket: Token,
        relay_only: bool,
        sequence: u64,
    },
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ChatLine {
    pub sequence: u32,
    pub slot: u8,
    pub sender: String,
    pub text: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum Message {
    Probe(u32),
    ProbeAck(u32),
    Join,
    Challenge(Token),
    Accept {
        challenge: Token,
        instance: Option<Token>,
        players: Vec<LocalPlayer>,
        expected: Option<MatchConfig>,
    },
    Lobby {
        sequence: u64,
        slot: u8,
        roster: Vec<LocalPlayer>,
        config: MatchConfig,
        room: Option<lobby::RoomStatus>,
        canceled_through: u32,
    },
    Room(lobby::RoomCommand),
    SharedMaps {
        catalog: u32,
        page: lobby::MapPage,
    },
    SourceAck {
        revision: u32,
        next: u32,
    },
    SnapshotChunk {
        id: u32,
        slot: u8,
        tick: u64,
        index: u32,
        count: u32,
        data: Vec<u8>,
    },
    ChunkAck {
        id: u32,
        index: u32,
    },
    RequestSnapshot {
        through: u64,
    },
    Progress {
        through: u64,
    },
    Live {
        tick: u64,
    },
    Inputs(Vec<InputFrame>),
    Frame(AuthoritativeFrame),
    BonusKeys {
        first: u32,
        keys: Vec<u8>,
    },
    BonusAck {
        through: u32,
    },
    Chat {
        sequence: u32,
        local_player: u8,
        text: String,
    },
    ChatLine(ChatLine),
    ChatAck {
        sequence: u32,
    },
    Pause {
        sequence: u32,
        paused: bool,
    },
    PauseAck {
        sequence: u32,
    },
    Leave,
    Closed(String),
    Ping(u32),
    Pong(u32),
    RequestReplay,
    ReplayChunk {
        id: u32,
        tick: u64,
        index: u32,
        count: u32,
        data: Vec<u8>,
    },
    ReplayUnavailable,
    Detached,
    ResumeChallenge(Token),
    Resume {
        challenge: Token,
        previous: Token,
    },
    Rematch,
    RematchStatus {
        ready: u8,
        total: u8,
    },
    EndRound,
    RoundEnded {
        tick: u64,
    },
    MissingFrames {
        through: u64,
        missing: Vec<u8>,
    },
    Frames(Vec<AuthoritativeFrame>),
    RequestReplaySince {
        through: u64,
        hash: crate::lockstep::StateHash,
    },
}

impl Message {
    pub fn session_control(&self) -> bool {
        matches!(
            self,
            Self::Join
                | Self::Leave
                | Self::Closed(_)
                | Self::Detached
                | Self::ResumeChallenge(_)
                | Self::Resume { .. }
                | Self::Probe(_)
                | Self::ProbeAck(_)
        )
    }
}

struct Envelope<'a> {
    kind: u8,
    protocol: u16,
    simulation: &'a [u8; 32],
    key: Option<Token>,
    payload: &'a [u8],
}

impl<'a> Envelope<'a> {
    fn read(bytes: &'a [u8]) -> Option<Self> {
        if bytes.len() > DATAGRAM_LIMIT {
            return None;
        }
        let (&kind, bytes) = bytes.strip_prefix(HEADER)?.split_first()?;
        let (version, bytes) = bytes.split_first_chunk::<2>()?;
        let (simulation, bytes) = bytes.split_first_chunk::<32>()?;
        let (key, payload) = match kind {
            DATA => (None, bytes),
            HANDSHAKE | INCOMPATIBLE => {
                let (key, bytes) = bytes.split_first_chunk::<16>()?;
                (Some(*key), bytes)
            }
            _ => return None,
        };
        Some(Self {
            kind,
            protocol: u16::from_le_bytes(*version),
            simulation,
            key,
            payload,
        })
    }

    fn compatible(&self) -> bool {
        self.protocol == PROTOCOL_VERSION && self.simulation == &SIMULATION_ID
    }

    fn write(kind: u8, key: Option<Token>) -> Vec<u8> {
        let mut bytes = HEADER.to_vec();
        bytes.push(kind);
        bytes.extend(PROTOCOL_VERSION.to_le_bytes());
        bytes.extend(SIMULATION_ID);
        if let Some(key) = key {
            bytes.extend(key);
        }
        bytes
    }
}

impl Packet {
    fn handshake(&self) -> Option<Token> {
        match self {
            Self::Find { key, .. } | Self::Register { key, .. } | Self::Create { key, .. } => {
                Some(*key)
            }
            Self::Direct {
                ticket,
                message: Message::Join,
                ..
            }
            | Self::Relay {
                ticket,
                message: Message::Join,
                ..
            } => Some(*ticket),
            _ => None,
        }
    }

    pub fn encode(&self) -> io::Result<Vec<u8>> {
        let key = self.handshake();
        let mut bytes = Envelope::write(if key.is_some() { HANDSHAKE } else { DATA }, key);
        bytes.extend(postcard::to_allocvec(self).map_err(invalid)?);
        if bytes.len() > DATAGRAM_LIMIT {
            return Err(invalid("packet exceeds datagram limit"));
        }
        Ok(bytes)
    }

    pub fn rejection(bytes: &[u8]) -> Option<Vec<u8>> {
        let envelope = Envelope::read(bytes)?;
        (envelope.kind == HANDSHAKE && !envelope.compatible())
            .then(|| Envelope::write(INCOMPATIBLE, envelope.key))
    }

    pub fn decode(bytes: &[u8]) -> Option<Self> {
        let envelope = Envelope::read(bytes)?;
        if envelope.kind == INCOMPATIBLE && envelope.payload.is_empty() {
            let reason = check_simulation_id(envelope.simulation)
                .err()
                .map(|e| e.to_string())
                .unwrap_or_else(|| {
                    format!(
                        "Incompatible protocol {}. Use the same Open Bulánci build as the server.",
                        envelope.protocol
                    )
                });
            return Some(Self::Denied {
                key: envelope.key?,
                reason,
            });
        }
        if !envelope.compatible() || envelope.kind == INCOMPATIBLE {
            return None;
        }
        let (packet, rest) = postcard::take_from_bytes::<Self>(envelope.payload).ok()?;
        (rest.is_empty() && packet.handshake() == envelope.key).then_some(packet)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Route {
    Direct,
    Probing,
    Relay,
}

#[derive(Default)]
pub struct TransferRoute {
    relay: bool,
    switch_after: Option<Instant>,
}

impl TransferRoute {
    pub fn progress(&mut self, now: Instant) {
        self.switch_after = Some(now + DIRECT_TIMEOUT);
    }

    fn route(&mut self, link: &Link, now: Instant) -> Route {
        let route = link.route(now);
        if route != Route::Direct || link.broker.is_none() {
            *self = Self::default();
            return route;
        }
        if now >= *self.switch_after.get_or_insert(now + DIRECT_TIMEOUT) {
            self.relay = !self.relay;
            self.progress(now);
        }
        if self.relay {
            Route::Relay
        } else {
            Route::Direct
        }
    }

    pub fn packet(&mut self, link: &Link, now: Instant, message: Message) -> (SocketAddr, Packet) {
        link.packet_on(self.route(link, now), message)
    }
}

pub struct Link {
    pub ticket: Token,
    pub round: u32,
    pub peer: Option<SocketAddr>,
    pub broker: Option<SocketAddr>,
    pub last_seen: Instant,
    trial_until: Option<Instant>,
    direct_ack: Option<Instant>,
    last_probe: Option<Instant>,
    probe_sequence: u32,
    probes: VecDeque<(u32, Instant)>,
}

impl Link {
    pub fn new(
        ticket: Token,
        peer: Option<SocketAddr>,
        broker: Option<SocketAddr>,
        now: Instant,
    ) -> Self {
        Self {
            ticket,
            round: 0,
            peer,
            broker,
            last_seen: now,
            trial_until: Some(now + DIRECT_TRIAL),
            direct_ack: None,
            last_probe: None,
            probe_sequence: 0,
            probes: VecDeque::new(),
        }
    }

    pub fn route(&self, now: Instant) -> Route {
        if self.broker.is_none()
            || self
                .direct_ack
                .is_some_and(|at| now.saturating_duration_since(at) < DIRECT_TIMEOUT)
        {
            Route::Direct
        } else if self.peer.is_some() && self.trial_until.is_some_and(|until| now < until) {
            Route::Probing
        } else {
            Route::Relay
        }
    }

    pub fn accepts(&self, from: SocketAddr, relay: bool) -> bool {
        if relay {
            self.broker == Some(from)
        } else {
            self.peer == Some(from)
        }
    }

    pub fn update_peer(&mut self, peer: Option<SocketAddr>) {
        if self.peer != peer {
            self.peer = peer;
            self.reset_direct_path();
        }
    }

    pub fn reset_direct_path(&mut self) {
        self.trial_until = None;
        self.last_probe = None;
        self.direct_ack = None;
        self.probes.clear();
    }

    pub fn observe(&mut self, now: Instant, message: &Message, relay: bool) {
        if let Message::ProbeAck(sequence) = message {
            if relay {
                return;
            }
            let Some(index) = self.probes.iter().position(|(id, _)| id == sequence) else {
                return;
            };
            let sent = self.probes[index].1;
            self.probes.drain(..=index);
            if now.saturating_duration_since(sent) >= DIRECT_TIMEOUT
                || (self.route(now) == Route::Relay && self.route(sent) != Route::Relay)
            {
                return;
            }
            self.direct_ack = Some(now);
        }
        self.last_seen = now;
    }

    pub fn probe(&mut self, now: Instant) -> Option<(SocketAddr, Packet)> {
        let peer = self.peer?;
        self.broker?;
        let delay = if self.route(now) == Route::Probing {
            RETRY
        } else {
            KEEPALIVE
        };
        if self
            .last_probe
            .is_some_and(|at| now.saturating_duration_since(at) < delay)
        {
            return None;
        }
        self.last_probe = Some(now);
        self.probe_sequence = self.probe_sequence.wrapping_add(1);
        self.probes
            .retain(|(_, sent)| now.saturating_duration_since(*sent) < DIRECT_TIMEOUT);
        self.probes.push_back((self.probe_sequence, now));
        Some((
            peer,
            Packet::Direct {
                ticket: self.ticket,
                round: self.round,
                message: Message::Probe(self.probe_sequence),
            },
        ))
    }

    pub fn departure_packets(
        &self,
        message: Message,
    ) -> impl Iterator<Item = (SocketAddr, Packet)> {
        let direct = self.peer.map(|addr| {
            (
                addr,
                Packet::Direct {
                    ticket: self.ticket,
                    round: self.round,
                    message: message.clone(),
                },
            )
        });
        let relay = self.broker.map(|addr| {
            (
                addr,
                Packet::Relay {
                    ticket: self.ticket,
                    round: self.round,
                    message,
                },
            )
        });
        direct.into_iter().chain(relay)
    }

    pub fn packet(&self, now: Instant, message: Message) -> (SocketAddr, Packet) {
        self.packet_on(self.route(now), message)
    }

    fn packet_on(&self, route: Route, message: Message) -> (SocketAddr, Packet) {
        let ticket = self.ticket;
        let round = self.round;
        if let Some(broker) = self.broker.filter(|_| route == Route::Relay) {
            (
                broker,
                Packet::Relay {
                    ticket,
                    round,
                    message,
                },
            )
        } else {
            (
                self.peer.expect("direct endpoint"),
                Packet::Direct {
                    ticket,
                    round,
                    message,
                },
            )
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub fn send(socket: &std::net::UdpSocket, addr: SocketAddr, packet: &Packet) -> io::Result<()> {
    send_bytes(socket, addr, &packet.encode()?)
}

#[cfg(not(target_arch = "wasm32"))]
pub fn decode_request(
    socket: &std::net::UdpSocket,
    addr: SocketAddr,
    bytes: &[u8],
) -> io::Result<Option<Packet>> {
    let packet = Packet::decode(bytes);
    if packet.is_none() {
        if let Some(reply) = Packet::rejection(bytes) {
            send_bytes(socket, addr, &reply)?;
        }
    }
    Ok(packet)
}

#[cfg(not(target_arch = "wasm32"))]
fn send_bytes(socket: &std::net::UdpSocket, addr: SocketAddr, bytes: &[u8]) -> io::Result<()> {
    match socket.send_to(bytes, addr) {
        Ok(_) => Ok(()),
        #[cfg(target_os = "android")]
        Err(e) if e.kind() == io::ErrorKind::PermissionDenied => Ok(()),
        Err(e)
            if matches!(
                e.kind(),
                io::ErrorKind::WouldBlock
                    | io::ErrorKind::ConnectionRefused
                    | io::ErrorKind::ConnectionReset
                    | io::ErrorKind::NetworkUnreachable
                    | io::ErrorKind::HostUnreachable
            ) =>
        {
            Ok(())
        }
        Err(e) => Err(e),
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub fn receive(
    socket: &std::net::UdpSocket,
    bytes: &mut [u8; DATAGRAM_LIMIT + 1],
) -> io::Result<Option<(usize, SocketAddr)>> {
    match socket.recv_from(bytes) {
        Ok(packet) => Ok(Some(packet)),
        #[cfg(target_os = "android")]
        Err(e) if e.kind() == io::ErrorKind::PermissionDenied => Ok(None),
        Err(e)
            if matches!(
                e.kind(),
                io::ErrorKind::WouldBlock
                    | io::ErrorKind::Interrupted
                    | io::ErrorKind::ConnectionReset
                    | io::ErrorKind::ConnectionRefused
            ) =>
        {
            Ok(None)
        }
        Err(e) if e.raw_os_error() == Some(10040) => Ok(None),
        Err(e) => Err(e),
    }
}
