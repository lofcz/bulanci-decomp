use super::{Broker, GameHost, Member, Room};
use bulanci_core::transport::{
    invalid, random_token, send, valid_room, HostedGame, Packet, Token, CHUNK_BYTES,
    MAX_ROOM_CHUNKS, SESSION_TIMEOUT, TRANSFER_WINDOW,
};
use std::collections::{hash_map::Entry, HashMap};
use std::io;
use std::net::{Ipv4Addr, Ipv6Addr, SocketAddr};
use std::time::Instant;

pub const DEFAULT_HOSTED_ROOMS: usize = 4;
pub(super) const MAX_HOSTED_ROOMS: usize = 16;

mod arena;
pub(super) use arena::Challenge;

pub(super) struct Hosted {
    owner: Member,
    game: Engine,
}

enum Engine {
    Classic { chunks: u16, game: Box<GameHost> },
    Arena(Box<arena::Managed>),
}

impl Hosted {
    pub(super) fn owned_by(&self, from: SocketAddr, key: Token) -> bool {
        self.owner.addr == from && self.owner.key == key
    }

    pub(super) fn reconnect(&mut self, guest: &Member, addr: SocketAddr) {
        if self.owned_by(guest.addr, guest.key) {
            self.owner.addr = addr;
        }
    }

    pub(super) fn accepts(&self, from: SocketAddr, key: Token) -> bool {
        self.owned_by(from, key) || self.started()
    }

    fn started(&self) -> bool {
        match &self.game {
            Engine::Classic { game, .. } => game.has_players(),
            Engine::Arena(game) => game.started(),
        }
    }

    fn poll(&mut self, now: Instant) -> io::Result<Option<&'static str>> {
        match &mut self.game {
            Engine::Classic { game, .. } => {
                game.poll()?;
                Ok(game.close_reason())
            }
            Engine::Arena(game) => game.poll(now),
        }
    }
}

pub(super) struct Upload {
    owner: Member,
    pending_addr: Option<SocketAddr>,
    room: String,
    chunks: u16,
    next: u16,
    requested_end: u16,
    pending: HashMap<u16, Vec<u8>>,
    bytes: Vec<u8>,
}

impl Upload {
    pub(super) fn reserves(&self, room: &str) -> bool {
        self.room == room
    }

    pub(super) fn owned_by(&self, from: SocketAddr, key: Token) -> bool {
        self.owner.addr == from && self.owner.key == key
    }

    fn request(&mut self, transfer: Token) -> Packet {
        self.requested_end = self.chunks.min(self.next + TRANSFER_WINDOW as u16);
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
            if let Some(host) = current.hosted.as_ref().filter(|host| {
                host.owner.key == key
                    && matches!(host.game, Engine::Classic{chunks:n,..} if n == chunks)
            }) {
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
            .find(|(_, upload)| upload.reserves(&room))
        {
            if upload.owner.key == key && chunks == upload.chunks {
                if upload.owner.addr != from {
                    upload.pending_addr = Some(from);
                }
                return send(&self.socket, from, &upload.request(transfer));
            }
            return self.deny(from, key, "Room name already in use");
        }
        if self.uploads.len() + self.hosted_count() >= self.hosted_limit || self.at_capacity() {
            return self.deny(from, key, "No hosted rooms available");
        }
        let transfer = random_token()?;
        let mut upload = Upload {
            owner: Member {
                addr: from,
                key,
                sequence: 0,
                last_seen: now,
                detached: false,
                relay_only: true,
            },
            pending_addr: None,
            room,
            chunks,
            next: 0,
            requested_end: 0,
            pending: HashMap::new(),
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
            || !(upload.next..upload.requested_end).contains(&index)
            || data.is_empty()
            || data.len() > CHUNK_BYTES
            || (index + 1 < upload.chunks && data.len() != CHUNK_BYTES)
        {
            return Ok(());
        }
        let Entry::Vacant(chunk) = upload.pending.entry(index) else {
            return Ok(());
        };
        chunk.insert(data);
        if upload.owner.addr != from {
            upload.owner.addr = from;
            upload.pending_addr = None;
        }
        while let Some(chunk) = upload.pending.remove(&upload.next) {
            upload.bytes.extend(chunk);
            upload.next += 1;
        }
        upload.owner.last_seen = now;
        if upload.next < upload.chunks {
            if upload.next == upload.requested_end {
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
        if self.rooms.contains_key(&room) || self.at_capacity() {
            return self.deny(from, key, "Room no longer available");
        }
        let endpoint = self.local_endpoint()?;
        let (mut game, host_key) = match HostedGame::decode(&bytes)
            .and_then(|spec| GameHost::hosted(endpoint, &room, spec))
        {
            Ok(pair) => pair,
            Err(_) => return self.deny(from, key, "Cannot host this map or match configuration"),
        };
        if let Some(recordings) = &self.recordings {
            recordings.attach(&mut game);
        }
        let host = Member {
            addr: game.local_addr()?,
            key: host_key,
            sequence: 0,
            last_seen: now,
            detached: false,
            relay_only: true,
        };
        self.rooms.insert(
            room.clone(),
            Room {
                arena: false,
                host,
                guests: HashMap::new(),
                hosted: Some(Box::new(Hosted {
                    owner,
                    game: Engine::Classic {
                        chunks,
                        game: Box::new(game),
                    },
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
        let mut closed = Vec::new();
        for (name, room) in &mut self.rooms {
            let Some(host) = &mut room.hosted else {
                continue;
            };
            let connected = room
                .guests
                .values()
                .any(|member| member.key == host.owner.key && member.addr == host.owner.addr);
            let reason = if !connected {
                "Host left the room"
            } else {
                match host.poll(now) {
                    Err(_) => "The broker could not run this match",
                    Ok(Some(reason)) => reason,
                    Ok(None)
                        if now.duration_since(host.owner.last_seen) >= SESSION_TIMEOUT
                            && !host.started() =>
                    {
                        "Host did not join the room"
                    }
                    Ok(None) => continue,
                }
            };
            closed.push((name.clone(), reason));
        }
        for (name, reason) in closed {
            self.close_room(&name, reason, now);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::UdpSocket;

    #[test]
    fn late_rematch_cancellation_keeps_the_host_reason_and_releases_the_room() {
        use bulanci_core::levels::{LevelSource, STOCK_LEVELS};
        use bulanci_core::lockstep::{Command, MatchConfig};
        use bulanci_core::transport::{receive, LocalPlayer, Message, DATAGRAM_LIMIT};
        use std::time::Duration;

        let local = SocketAddr::from((Ipv4Addr::LOCALHOST, 0));
        let mut broker = Broker::bind(local).unwrap();
        let clients = [0, 1].map(|_| {
            let socket = UdpSocket::bind(local).unwrap();
            socket.set_nonblocking(true).unwrap();
            socket
        });
        let source = LevelSource::stock(STOCK_LEVELS[0]).unwrap();
        let data = HostedGame {
            config: MatchConfig::for_source(&source).unwrap(),
            source,
            interactive: false,
        }
        .encode()
        .unwrap();
        let from = clients[0].local_addr().unwrap();
        let room = "rematch";
        let now = Instant::now();
        let key = random_token().unwrap();
        let chunks = data.len().div_ceil(CHUNK_BYTES) as u16;
        let open = Packet::Create {
            room: room.into(),
            key,
            chunks,
        };
        let find = Packet::Find {
            room: room.into(),
            key: random_token().unwrap(),
            relay_only: true,
        };
        broker.handle(open.clone(), from, now).unwrap();
        let transfer = *broker.uploads.keys().next().unwrap();
        for (index, data) in data.chunks(CHUNK_BYTES).enumerate() {
            broker
                .upload(from, transfer, index as u16, data.to_vec(), now)
                .unwrap();
        }
        let mut joining = false;
        let mut left = false;
        let mut bytes = [0; DATAGRAM_LIMIT + 1];
        while now.elapsed() < Duration::from_secs(5) {
            broker.poll().unwrap();
            for (slot, socket) in clients.iter().enumerate() {
                while let Some((n, _)) = receive(socket, &mut bytes).unwrap() {
                    let (ticket, message) = match Packet::decode(&bytes[..n]).unwrap() {
                        Packet::Offer { ticket, .. } => (ticket, Message::Join),
                        Packet::Relay {
                            ticket, message, ..
                        } => {
                            let response = match message {
                                Message::Challenge(challenge) => Message::Accept {
                                    challenge,
                                    instance: None,
                                    players: vec![LocalPlayer::new(&format!("P{slot}"))],
                                    expected: None,
                                },
                                Message::Lobby { .. } if slot == 0 && !joining => {
                                    joining = true;
                                    broker
                                        .handle(
                                            find.clone(),
                                            clients[1].local_addr().unwrap(),
                                            Instant::now(),
                                        )
                                        .unwrap();
                                    continue;
                                }
                                Message::SnapshotChunk { id, index, .. } => {
                                    Message::ChunkAck { id, index }
                                }
                                Message::Frame(frame) if slot == 0 && frame.tick == 1 => {
                                    Message::EndRound
                                }
                                Message::Frame(frame)
                                    if slot == 0 && frame.commands.contains(&Command::End) =>
                                {
                                    Message::Rematch
                                }
                                Message::RematchStatus { ready: 1, total: 2 } if slot == 1 => {
                                    left = true;
                                    Message::Leave
                                }
                                Message::Closed(reason) if slot == 0 => {
                                    assert!(left);
                                    assert_eq!(reason, "Rematch canceled because a player left");
                                    assert!(broker.rooms.is_empty());
                                    assert!(broker.routes.is_empty());
                                    let now = Instant::now();
                                    broker.handle(open, from, now).unwrap();
                                    assert!(broker.uploads.is_empty());
                                    broker
                                        .handle(
                                            Packet::Register {
                                                room: room.into(),
                                                key: random_token().unwrap(),
                                                sequence: 1,
                                            },
                                            from,
                                            now,
                                        )
                                        .unwrap();
                                    assert_eq!(broker.room_count(), 1);
                                    broker
                                        .handle(find, clients[1].local_addr().unwrap(), now)
                                        .unwrap();
                                    assert!(broker.routes.is_empty());
                                    return;
                                }
                                _ => continue,
                            };
                            (ticket, response)
                        }
                        _ => continue,
                    };
                    broker
                        .handle(
                            Packet::Relay {
                                ticket,
                                round: 0,
                                message,
                            },
                            socket.local_addr().unwrap(),
                            Instant::now(),
                        )
                        .unwrap();
                    if left {
                        broker.poll_hosted(Instant::now() + SESSION_TIMEOUT);
                    }
                }
            }
            std::thread::sleep(Duration::from_millis(1));
        }
        panic!("managed host did not receive the rematch cancellation");
    }

    #[test]
    fn reversed_upload_windows_keep_unique_chunks_and_resume_from_the_first_gap() {
        let local = SocketAddr::from((Ipv4Addr::LOCALHOST, 0));
        let mut broker = Broker::bind(local).unwrap();
        let first = UdpSocket::bind(local).unwrap();
        let next = UdpSocket::bind(local).unwrap();
        let first = first.local_addr().unwrap();
        let next = next.local_addr().unwrap();
        let key = random_token().unwrap();
        let now = Instant::now();
        let window = TRANSFER_WINDOW as u16;
        let count = window * 2 + 3;
        broker
            .create(first, "room".into(), key, count, now)
            .unwrap();
        let transfer = *broker.uploads.keys().next().unwrap();
        let chunk = |index: u16| vec![index as u8; CHUNK_BYTES];
        for index in (0..window).rev().filter(|&i| i != 2) {
            broker
                .upload(first, transfer, index, chunk(index), now)
                .unwrap();
        }
        let later = now + SESSION_TIMEOUT / 2;
        for duplicate in [0, 3, window, u16::MAX] {
            broker
                .upload(first, transfer, duplicate, chunk(99), later)
                .unwrap();
        }
        let upload = &broker.uploads[&transfer];
        assert_eq!(upload.next, 2);
        assert_eq!(upload.pending.len(), TRANSFER_WINDOW - 3);
        assert_eq!(upload.owner.last_seen, now);
        broker
            .create(next, "room".into(), key, count, later)
            .unwrap();
        broker.upload(next, transfer, 2, chunk(2), later).unwrap();
        assert_eq!(broker.uploads[&transfer].next, window);
        broker
            .upload(first, transfer, window, chunk(99), later)
            .unwrap();
        for index in (window..window + 2)
            .rev()
            .chain((window + 2..count - 1).rev())
        {
            broker
                .upload(next, transfer, index, chunk(index), later)
                .unwrap();
        }
        let upload = &broker.uploads[&transfer];
        assert_eq!(upload.next, count - 1);
        assert_eq!(upload.requested_end, count);
        assert!(upload.pending.is_empty());
        assert_eq!(
            upload.bytes,
            (0..count - 1).flat_map(chunk).collect::<Vec<_>>()
        );
    }
}
