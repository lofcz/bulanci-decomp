use super::{Broker, GameHost, Member, Room, MAX_ROOMS};
use bulanci_core::transport::{
    invalid, random_token, send, valid_room, HostedGame, Message, Packet, Token, CHUNK_BYTES,
    MAX_ROOM_CHUNKS, SESSION_TIMEOUT, TRANSFER_WINDOW,
};
use std::collections::HashMap;
use std::io;
use std::net::{Ipv4Addr, Ipv6Addr, SocketAddr};
use std::time::Instant;

pub const DEFAULT_HOSTED_ROOMS: usize = 4;
const MAX_HOSTED_ROOMS: usize = 16;

pub(super) struct Hosted {
    owner: Member,
    chunks: u16,
    game: GameHost,
}

impl Hosted {
    pub(super) fn reconnect(&mut self, guest: &Member, addr: SocketAddr) {
        if self.owner.addr == guest.addr && self.owner.key == guest.key {
            self.owner.addr = addr;
        }
    }

    pub(super) fn accepts(&self, from: SocketAddr, key: Token) -> bool {
        (from == self.owner.addr && key == self.owner.key) || self.game.has_players()
    }
}

pub(super) struct Upload {
    owner: Member,
    pending_addr: Option<SocketAddr>,
    room: String,
    chunks: u16,
    next: u16,
    bytes: Vec<u8>,
}

impl Upload {
    pub(super) fn owned_by(&self, from: SocketAddr, key: Token) -> bool {
        self.owner.addr == from && self.owner.key == key
    }

    fn request(&self, transfer: Token) -> Packet {
        Packet::UploadRequest {
            key: self.owner.key,
            transfer,
            first: self.next,
        }
    }
}

impl Broker {
    pub fn set_hosted_limit(&mut self, limit: usize) -> io::Result<()> {
        if limit > MAX_HOSTED_ROOMS {
            return Err(invalid("expected a hosted room limit between 0 and 16"));
        }
        self.hosted_limit = limit;
        Ok(())
    }

    pub fn hosted_count(&self) -> usize {
        self.rooms
            .values()
            .filter(|room| room.hosted.is_some())
            .count()
    }

    fn local_endpoint(&self) -> io::Result<SocketAddr> {
        let mut endpoint = self.local_addr()?;
        if endpoint.ip().is_unspecified() {
            endpoint.set_ip(if endpoint.is_ipv4() {
                Ipv4Addr::LOCALHOST.into()
            } else {
                Ipv6Addr::LOCALHOST.into()
            });
        }
        Ok(endpoint)
    }

    pub(super) fn create(
        &mut self,
        from: SocketAddr,
        room: String,
        key: Token,
        chunks: u16,
        now: Instant,
    ) -> io::Result<()> {
        if !valid_room(&room) || !(1..=MAX_ROOM_CHUNKS).contains(&(chunks as usize)) {
            return self.deny(from, key, "Invalid hosted room or level size");
        }
        if let Some(current) = self.rooms.get(&room) {
            if let Some(host) = current
                .hosted
                .as_ref()
                .filter(|host| host.owner.key == key && host.chunks == chunks)
            {
                if let Some((&ticket, _)) = current
                    .guests
                    .iter()
                    .find(|(_, guest)| guest.key == key && guest.addr == host.owner.addr)
                {
                    return send(
                        &self.socket,
                        from,
                        &Packet::Offer {
                            key,
                            ticket,
                            peer: None,
                        },
                    );
                }
            }
            return self.deny(from, key, "Room name already in use");
        }
        if self.hosted_limit == 0 {
            return self.deny(from, key, "Managed rooms disabled on this broker");
        }
        if let Some((&transfer, upload)) = self
            .uploads
            .iter_mut()
            .find(|(_, upload)| upload.room == room)
        {
            if upload.owner.key == key && chunks == upload.chunks {
                if upload.owner.addr != from {
                    upload.pending_addr = Some(from);
                }
                return send(&self.socket, from, &upload.request(transfer));
            }
            return self.deny(from, key, "Room name already in use");
        }
        if self.uploads.len() + self.hosted_count() >= self.hosted_limit
            || self.rooms.len() >= MAX_ROOMS
        {
            return self.deny(from, key, "No hosted rooms available");
        }
        let transfer = random_token()?;
        let upload = Upload {
            owner: Member {
                addr: from,
                key,
                sequence: 0,
                last_seen: now,
                detached: false,
            },
            pending_addr: None,
            room,
            chunks,
            next: 0,
            bytes: Vec::new(),
        };
        send(&self.socket, from, &upload.request(transfer))?;
        self.uploads.insert(transfer, upload);
        Ok(())
    }

    pub(super) fn upload(
        &mut self,
        from: SocketAddr,
        transfer: Token,
        index: u16,
        data: Vec<u8>,
        now: Instant,
    ) -> io::Result<()> {
        let Some(upload) = self.uploads.get_mut(&transfer) else {
            return Ok(());
        };
        if (upload.owner.addr != from && upload.pending_addr != Some(from))
            || index != upload.next
            || data.is_empty()
            || data.len() > CHUNK_BYTES
            || (index + 1 < upload.chunks && data.len() != CHUNK_BYTES)
        {
            return Ok(());
        }
        if upload.owner.addr != from {
            upload.owner.addr = from;
            upload.pending_addr = None;
        }
        upload.bytes.extend(data);
        upload.next += 1;
        upload.owner.last_seen = now;
        if upload.next < upload.chunks {
            if (upload.next as usize).is_multiple_of(TRANSFER_WINDOW) {
                send(&self.socket, from, &upload.request(transfer))?;
            }
            return Ok(());
        }
        let Upload {
            owner,
            room,
            bytes,
            chunks,
            ..
        } = self.uploads.remove(&transfer).unwrap();
        let key = owner.key;
        if self.rooms.contains_key(&room) || self.rooms.len() >= MAX_ROOMS {
            return self.deny(from, key, "Room no longer available");
        }
        let endpoint = self.local_endpoint()?;
        let (game, host_key) = match HostedGame::decode(&bytes)
            .and_then(|spec| GameHost::hosted(endpoint, &room, spec))
        {
            Ok(pair) => pair,
            Err(_) => return self.deny(from, key, "Cannot host this map or match configuration"),
        };
        let host = Member {
            addr: game.local_addr()?,
            key: host_key,
            sequence: 0,
            last_seen: now,
            detached: false,
        };
        self.rooms.insert(
            room.clone(),
            Room {
                host,
                guests: HashMap::new(),
                hosted: Some(Box::new(Hosted {
                    owner,
                    chunks,
                    game,
                })),
            },
        );
        self.handle(
            Packet::Find {
                room,
                key,
                relay_only: true,
            },
            from,
            now,
        )
    }

    pub(super) fn poll_hosted(&mut self, now: Instant) {
        self.uploads
            .retain(|_, upload| now.duration_since(upload.owner.last_seen) < SESSION_TIMEOUT);
        self.rooms.retain(|_, room| {
            let Some(host) = &mut room.hosted else {
                return true;
            };
            let connected = room
                .guests
                .values()
                .any(|member| member.key == host.owner.key && member.addr == host.owner.addr);
            let reason = if !connected {
                "Host left the room"
            } else if host.game.poll().is_err() {
                "The broker could not run this match"
            } else if now.duration_since(host.owner.last_seen) >= SESSION_TIMEOUT
                && !host.game.has_players()
            {
                "Host did not join the room"
            } else {
                return true;
            };
            for (&ticket, guest) in &room.guests {
                let packet = Packet::Relay {
                    ticket,
                    round: 0,
                    message: Message::Closed(reason.into()),
                };
                let _ = send(&self.socket, guest.addr, &packet);
                self.routes.remove(&ticket);
            }
            false
        });
    }
}
