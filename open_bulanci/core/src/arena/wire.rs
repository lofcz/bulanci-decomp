use super::net::Client;
use super::{Command, Pilot, Settings, SIMULATION_ID};
use crate::transport::{Token, DATAGRAM_LIMIT};
use anyhow::{ensure, Result};
use serde::{Deserialize, Serialize};

pub mod broker;

#[cfg(not(target_arch = "wasm32"))]
pub fn bind_udp(addr: std::net::SocketAddr) -> std::io::Result<std::net::UdpSocket> {
    const SOCKET_BUFFER: usize = 2 * 1024 * 1024;
    let socket = std::net::UdpSocket::bind(addr)?;
    socket.set_nonblocking(true)?;
    let sock = socket2::SockRef::from(&socket);
    let _ = sock.set_recv_buffer_size(SOCKET_BUFFER);
    let _ = sock.set_send_buffer_size(SOCKET_BUFFER);
    Ok(socket)
}

pub const PROTOCOL: &[u8; 4] = b"OBAN";

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Refusal {
    Version,
    Full,
    Kicked,
    Expired,
    Ended,
}

impl Refusal {
    pub fn message(self) -> &'static str {
        match self {
            Self::Version => "Use the same Open Bulánci build as the arena server",
            Self::Full => "All seats are occupied",
            Self::Kicked => "The vote removed you from this match",
            Self::Expired => "The connection expired",
            Self::Ended => "The match has ended",
        }
    }
}

#[derive(Serialize, Deserialize)]
pub enum Packet<'a> {
    Hello {
        nonce: Token,
        build: [u8; 32],
        name: &'a str,
        watch: bool,
    },
    Challenge {
        nonce: Token,
        cookie: Token,
    },
    Enter {
        nonce: Token,
        cookie: Token,
    },
    Welcome {
        nonce: Token,
        key: Token,
        seat: Option<u8>,
        settings: Settings,
    },
    Reject {
        nonce: Token,
        error: Refusal,
    },
    Input {
        key: Token,
        data: &'a [u8],
    },
    World {
        key: Token,
        data: &'a [u8],
    },
    Leave {
        key: Token,
    },
    Waiting {
        key: Token,
        players: u8,
        minimum: u8,
    },
}

impl<'a> Packet<'a> {
    pub fn encode(&self) -> Result<Vec<u8>> {
        let mut bytes = Vec::with_capacity(DATAGRAM_LIMIT);
        bytes.extend_from_slice(PROTOCOL);
        bytes = postcard::to_extend(self, bytes)?;
        ensure!(bytes.len() <= DATAGRAM_LIMIT, "arena datagram too large");
        Ok(bytes)
    }

    pub fn decode(bytes: &'a [u8]) -> Option<Self> {
        if bytes.len() > DATAGRAM_LIMIT {
            return None;
        }
        let (packet, tail) = postcard::take_from_bytes(bytes.strip_prefix(PROTOCOL)?).ok()?;
        tail.is_empty().then_some(packet)
    }
}

pub struct Link {
    nonce: Token,
    name: String,
    watch: bool,
    cookie: Option<Token>,
    key: Option<Token>,
    pub seat: Option<u8>,
    pub settings: Option<Settings>,
    pub client: Client,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Update {
    Ignore,
    Challenge,
    Accepted,
    Waiting { players: u8, minimum: u8 },
    Frame,
    Rejected(Refusal),
}

impl Link {
    pub fn new(nonce: Token, name: &str, watch: bool) -> Self {
        Self {
            nonce,
            name: Pilot::human(0, name).name,
            watch,
            cookie: None,
            key: None,
            seat: None,
            settings: None,
            client: Client::new(None),
        }
    }

    pub fn join(&self) -> Result<Vec<u8>> {
        let nonce = self.nonce;
        if let Some(cookie) = self.cookie {
            Packet::Enter { nonce, cookie }.encode()
        } else {
            self.hello()
        }
    }

    pub fn hello(&self) -> Result<Vec<u8>> {
        Packet::Hello {
            nonce: self.nonce,
            build: SIMULATION_ID,
            name: &self.name,
            watch: self.watch,
        }
        .encode()
    }

    pub fn command(&mut self, tick: u32, input: Command) -> Result<Vec<u8>> {
        let Some(key) = self.key else {
            return self.join();
        };
        let data = self.client.command(tick, input);
        Packet::Input { key, data: &data }.encode()
    }

    pub fn leave(&self) -> Result<Option<Vec<u8>>> {
        self.key
            .map(|key| Packet::Leave { key }.encode())
            .transpose()
    }

    pub fn receive(&mut self, bytes: &[u8]) -> Result<Update> {
        match Packet::decode(bytes) {
            Some(Packet::Waiting {
                key,
                players,
                minimum,
            }) if self.key == Some(key)
                && self.client.latest().is_none()
                && players < minimum
                && self.settings.is_some_and(|s| minimum <= s.seats) =>
            {
                return Ok(Update::Waiting { players, minimum })
            }
            Some(Packet::World { key, data }) if self.key == Some(key) => {
                if self.client.receive(data)? {
                    return Ok(Update::Frame);
                }
            }
            Some(Packet::Welcome { nonce, key, .. })
                if nonce == self.nonce
                    && self.key == Some(key)
                    && self.client.latest().is_none() =>
            {
                return Ok(Update::Accepted);
            }
            Some(Packet::Challenge { nonce, cookie })
                if nonce == self.nonce && self.key.is_none() =>
            {
                self.cookie = Some(cookie);
                return Ok(Update::Challenge);
            }
            Some(Packet::Welcome {
                nonce,
                key,
                seat,
                settings,
            }) if nonce == self.nonce && self.key.is_none() => {
                settings.validate()?;
                ensure!(
                    seat.is_none() == self.watch && seat.is_none_or(|id| id < settings.seats),
                    "invalid arena assignment"
                );
                self.key = Some(key);
                self.settings = Some(settings);
                self.seat = seat;
                self.client = Client::new(seat);
                return Ok(Update::Accepted);
            }
            Some(Packet::Reject { nonce, error }) if nonce == self.nonce => {
                return Ok(Update::Rejected(error))
            }
            _ => {}
        }
        Ok(Update::Ignore)
    }
}
