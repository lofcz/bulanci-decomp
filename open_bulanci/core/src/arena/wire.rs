use super::net::Client;
use super::{wire_id, Command, Pilot, Settings};
use crate::transport::{Token, DATAGRAM_LIMIT};
use anyhow::{ensure, Context, Result};
use serde::{Deserialize, Serialize};

pub mod broker;
mod commands;
mod resume;
pub use commands::CommandClock;
pub(crate) use resume::Session;

pub const RECONNECT_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(30);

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
            Self::Version => "Use the same Open Bulánci build and arena pack as the server",
            Self::Full => "All seats are occupied",
            Self::Kicked => "The vote removed you from this match",
            Self::Expired => "The connection expired",
            Self::Ended => "The match has ended",
        }
    }
}

fn payload<S: serde::Serializer>(bytes: &[u8], serializer: S) -> Result<S::Ok, S::Error> {
    serializer.serialize_bytes(bytes)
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
        cookie: Token,
        secret: Token,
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
        #[serde(serialize_with = "payload")]
        data: &'a [u8],
    },
    World {
        key: Token,
        #[serde(serialize_with = "payload")]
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
    Resume {
        session: Token,
        nonce: Token,
        tag: resume::Tag,
    },
    ResumeEnter {
        nonce: Token,
        cookie: Token,
        tag: resume::Tag,
    },
    Restored {
        nonce: Token,
        cookie: Token,
        key: Token,
        tag: resume::Tag,
    },
}

impl<'a> Packet<'a> {
    pub fn encode(&self) -> Result<Vec<u8>> {
        Ok(self.write_to(&mut [0; DATAGRAM_LIMIT])?.to_vec())
    }

    pub(super) fn write_to<'b>(&self, bytes: &'b mut [u8; DATAGRAM_LIMIT]) -> Result<&'b [u8]> {
        bytes[..PROTOCOL.len()].copy_from_slice(PROTOCOL);
        let size = postcard::to_slice(self, &mut bytes[PROTOCOL.len()..])
            .context("arena datagram too large")?
            .len();
        Ok(&bytes[..PROTOCOL.len() + size])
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
    session: Option<Session>,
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
            session: None,
            seat: None,
            settings: None,
            client: Client::new(None),
        }
    }

    pub fn reconnect(&mut self, nonce: Token) -> Result<Vec<u8>> {
        ensure!(
            self.session
                .as_ref()
                .is_some_and(|s| nonce != s.id && nonce != self.nonce),
            "reconnecting requires a session and a fresh nonce"
        );
        self.nonce = nonce;
        self.cookie = None;
        self.key = None;
        self.client.reconnect();
        self.hello()
    }

    pub fn join(&self) -> Result<Vec<u8>> {
        let nonce = self.nonce;
        if let Some(cookie) = self.cookie {
            if let Some(session) = &self.session {
                return session.enter(nonce, cookie).encode();
            }
            Packet::Enter { nonce, cookie }.encode()
        } else {
            self.hello()
        }
    }

    pub fn hello(&self) -> Result<Vec<u8>> {
        if let Some(session) = &self.session {
            return session.request(self.nonce).encode();
        }
        Packet::Hello {
            nonce: self.nonce,
            build: wire_id(),
            name: &self.name,
            watch: self.watch,
        }
        .encode()
    }

    pub fn retry(&mut self) -> Result<Vec<u8>> {
        if self.key.is_some() {
            self.command(1, Command::default())
        } else {
            self.hello()
        }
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
            Some(Packet::Restored {
                nonce,
                cookie,
                key,
                tag,
            }) if nonce == self.nonce
                && self.cookie == Some(cookie)
                && self.key.is_none()
                && self
                    .session
                    .as_ref()
                    .is_some_and(|s| s.confirmed(nonce, cookie, key, tag)) =>
            {
                self.key = Some(key);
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
                cookie,
                secret,
                key,
                seat,
                settings,
            }) if nonce == self.nonce && self.cookie == Some(cookie) && self.session.is_none() => {
                settings.validate()?;
                ensure!(
                    seat.is_none() == self.watch && seat.is_none_or(|id| id < settings.seats),
                    "invalid arena assignment"
                );
                self.key = Some(key);
                self.session = Some(Session { id: nonce, secret });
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bounded_payloads_match_the_input_and_snapshot_wire_format() -> Result<()> {
        let key = [73; 16];
        let payload = std::array::from_fn::<_, DATAGRAM_LIMIT, _>(|i| i as u8);
        let mut buffer = [0; DATAGRAM_LIMIT];
        for size in [0, 1, 127, 128, super::super::net::DATAGRAM_LIMIT] {
            let data = &payload[..size];
            for (tag, packet) in [
                (5u8, Packet::Input { key, data }),
                (6u8, Packet::World { key, data }),
            ] {
                let mut expected = PROTOCOL.to_vec();
                expected = postcard::to_extend(&(tag, key, data), expected)?;
                let bytes = packet.write_to(&mut buffer)?;
                assert_eq!(bytes, expected);
                assert_eq!(packet.encode()?, expected);
                match Packet::decode(bytes) {
                    Some(Packet::World { data: body, .. } | Packet::Input { data: body, .. }) => {
                        assert_eq!(body, data);
                    }
                    _ => panic!("missing arena payload"),
                }
            }
        }
        let oversized = Packet::World {
            key,
            data: &payload,
        };
        assert!(oversized.write_to(&mut buffer).is_err());
        assert!(oversized.encode().is_err());
        Ok(())
    }
}
