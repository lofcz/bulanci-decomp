use crate::arena::{wire_id, Settings};
use crate::transport::{Token, DATAGRAM_LIMIT};
use serde::{Deserialize, Serialize};
use std::io;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Hosting<'a> {
    Create {
        room: &'a str,
        key: Token,
        build: [u8; 32],
        settings: Settings,
        watch: bool,
        cookie: Option<Token>,
    },
    Challenge {
        key: Token,
        cookie: Token,
    },
    Detached {
        key: Token,
    },
}

impl Hosting<'_> {
    pub fn encode(&self) -> io::Result<Vec<u8>> {
        let mut bytes = super::PROTOCOL.to_vec();
        bytes.push(b'H');
        let data = postcard::to_extend(self, bytes).map_err(io::Error::other)?;
        if data.len() > DATAGRAM_LIMIT {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "oversized arena host request",
            ));
        }
        Ok(data)
    }

    pub(super) fn decode(bytes: &[u8]) -> Option<Hosting<'_>> {
        let (packet, tail) = postcard::take_from_bytes(bytes).ok()?;
        tail.is_empty().then_some(packet)
    }
}

pub(super) struct Creation {
    pub settings: Settings,
    pub watch: bool,
    pub cookie: Option<Token>,
}

impl Creation {
    pub fn request(&self, room: &str, key: Token) -> io::Result<Vec<u8>> {
        Hosting::Create {
            room,
            key,
            settings: self.settings,
            watch: self.watch,
            build: wire_id(),
            cookie: self.cookie,
        }
        .encode()
    }
}

#[derive(Debug)]
pub struct RoomClosed(pub String);

impl std::fmt::Display for RoomClosed {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for RoomClosed {}
