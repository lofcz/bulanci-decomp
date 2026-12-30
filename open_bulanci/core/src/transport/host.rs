use super::*;
mod room;
use crate::engine::EngineSimulation;
use crate::levels::LevelSource;
use crate::lockstep::{Authority, Command, MatchConfig, Phase, RosterEntry, HISTORY_TICKS};
use crate::replay::{Replay, REPLAY_MAGIC};
use room::{Lobby, Member};
use std::collections::{HashMap, VecDeque};
use std::net::UdpSocket;
use std::sync::Arc;

const ADMISSION_LIMIT: usize = 32;
const HANDSHAKE_TIMEOUT: Duration = Duration::from_secs(5);
const MAX_TICKS_PER_POLL: usize = 8;

struct Admission {
    link: Link,
    challenge: Token,
    opened: Instant,
}

struct Transfer {
    id: u32,
    tick: u64,
    bytes: Arc<[u8]>,
    pending: Vec<bool>,
    first: usize,
    sent: usize,
    progress: Instant,
    retry: Instant,
}

impl Transfer {
    fn new(id: u32, tick: u64, bytes: Arc<[u8]>, now: Instant) -> io::Result<Self> {
        let chunks = bytes.len().div_ceil(CHUNK_BYTES);
        let limit = if bytes.starts_with(REPLAY_MAGIC) {
            MAX_REPLAY_CHUNKS
        } else {
            MAX_CHUNKS
        };
        if !(1..=limit).contains(&chunks) {
            return Err(invalid("transfer size outside protocol limits"));
        }
        Ok(Self {
            id,
            tick,
            bytes,
            pending: vec![true; chunks],
            first: 0,
            sent: 0,
            progress: now,
            retry: now,
        })
    }

    fn acknowledge(&mut self, index: usize, now: Instant) -> bool {
        if index < self.sent && self.pending[index] {
            self.pending[index] = false;
            self.progress = now;
            while self.first < self.sent && !self.pending[self.first] {
                self.first += 1;
            }
        }
        self.first == self.pending.len()
    }

    fn send_pending(
        &mut self,
        socket: &UdpSocket,
        link: &Link,
        slot: u8,
        now: Instant,
    ) -> io::Result<()> {
        let start = if now >= self.retry {
            self.retry = now + RETRY;
            self.first
        } else {
            self.sent
        };
        let end = (self.first + TRANSFER_WINDOW).min(self.pending.len());
        for index in start..end {
            if !self.pending[index] {
                continue;
            }
            let begin = index * CHUNK_BYTES;
            let data = self.bytes[begin..(begin + CHUNK_BYTES).min(self.bytes.len())].to_vec();
            let index = index as u32;
            let count = self.pending.len() as u32;
            let message = if self.bytes.starts_with(REPLAY_MAGIC) {
                Message::ReplayChunk {
                    id: self.id,
                    tick: self.tick,
                    index,
                    count,
                    data,
                }
            } else {
                Message::SnapshotChunk {
                    id: self.id,
                    slot,
                    tick: self.tick,
                    index,
                    count,
                    data,
                }
            };
            let (to, packet) = link.packet(now, message);
            send(socket, to, &packet)?;
        }
        self.sent = end;
        Ok(())
    }
}

struct Participant {
    link: Link,
    admission: Option<Token>,
    rebind: Option<(SocketAddr, Token, Instant)>,
    detached: bool,
    slot: u8,
    players: Vec<LocalPlayer>,
    transfer: Option<Transfer>,
    last_snapshot: Option<Instant>,
    history: Option<Transfer>,
    last_history: Option<Instant>,
    chat_sequence: u32,
    pending_chat: VecDeque<ChatLine>,
    retry_chat: Instant,
    bonus_sequence: u32,
    pause_sequence: u32,
    paused: bool,
    ready: bool,
    member: Member,
}

impl Participant {
    fn owns(&self, id: u8) -> bool {
        (self.slot..self.slot + self.players.len() as u8).contains(&id)
    }

    fn send(&self, socket: &UdpSocket, now: Instant, message: Message) -> io::Result<()> {
        let (to, packet) = self.link.packet(now, message);
        send(socket, to, &packet)
    }
}

struct Registration {
    addr: SocketAddr,
    room: String,
    key: Token,
    refresh: Instant,
    sequence: u64,
    last_seen: Instant,
}

pub struct GameHost {
    socket: UdpSocket,
    instance: Token,
    lobby_sequence: u64,
    name: String,
    config: MatchConfig,
    source: Option<LevelSource>,
    registration: Option<Registration>,
    embedded: bool,
    lobby: Option<Lobby>,
    pending: HashMap<Token, Admission>,
    clients: Vec<Participant>,
    authority: Option<Authority>,
    replay: Option<Replay>,
    end_requested: bool,
    next_tick: Option<Instant>,
    next_heartbeat: Instant,
    next_snapshot: u32,
    canceled_through: u32,
    next_chat: u32,
}

impl GameHost {
    pub fn bind(addr: SocketAddr, name: &str, config: MatchConfig) -> io::Result<Self> {
        Self::with_source(addr, name, config, None)
    }

    pub fn hosted(broker: SocketAddr, room: &str, spec: HostedGame) -> io::Result<(Self, Token)> {
        let bind = SocketAddr::new(broker.ip(), 0);
        let mut game = Self::with_source(bind, room, spec.config, Some(spec.source))?;
        game.embedded = true;
        if spec.interactive {
            game.open_lobby()?;
        }
        game.register(broker, room)?;
        let key = game.registration.as_ref().unwrap().key;
        Ok((game, key))
    }

    pub fn with_source(
        addr: SocketAddr,
        name: &str,
        mut config: MatchConfig,
        source: Option<LevelSource>,
    ) -> io::Result<Self> {
        config.networked = true;
        config.validate().map_err(invalid)?;
        if let Some(level) = &source {
            level.validate().map_err(invalid)?;
            if level.is_stock() == config.community
                || level.map_key() != config.map_key
                || level.content_hash().map_err(invalid)? != config.content_hash
            {
                return Err(invalid("host level does not match the advertised map"));
            }
        } else if config.community {
            return Err(invalid("community games require a level source"));
        }
        if !(2..=4).contains(&config.capacity) || !valid_text(name, MAX_NAME) {
            return Err(invalid("invalid server name or player capacity"));
        }
        let socket = UdpSocket::bind(addr)?;
        socket.set_nonblocking(true)?;
        Ok(Self {
            socket,
            instance: random_token()?,
            lobby_sequence: 0,
            name: name.into(),
            config,
            source: source.filter(|level| !level.is_stock()),
            registration: None,
            embedded: false,
            lobby: None,
            pending: HashMap::new(),
            clients: Vec::new(),
            authority: None,
            replay: None,
            end_requested: false,
            next_tick: None,
            next_heartbeat: Instant::now(),
            next_snapshot: 0,
            canceled_through: 0,
            next_chat: 0,
        })
    }

    pub fn local_addr(&self) -> io::Result<SocketAddr> {
        self.socket.local_addr()
    }

    pub fn authority(&self) -> Option<&Authority> {
        self.authority.as_ref()
    }

    pub fn roster(&self) -> Vec<LocalPlayer> {
        self.clients
            .iter()
            .flat_map(|c| c.players.iter().cloned())
            .collect()
    }

    pub fn has_players(&self) -> bool {
        !self.clients.is_empty()
    }

    pub fn register(&mut self, broker: SocketAddr, room: &str) -> io::Result<()> {
        if !valid_room(room) || broker.is_ipv4() != self.local_addr()?.is_ipv4() {
            return Err(invalid("invalid broker room or address family"));
        }
        self.registration = Some(Registration {
            addr: broker,
            room: room.to_owned(),
            key: random_token()?,
            refresh: Instant::now(),
            sequence: 0,
            last_seen: Instant::now(),
        });
        self.refresh_registration(Instant::now())
    }

    fn refresh_registration(&mut self, now: Instant) -> io::Result<()> {
        if let Some(registration) = &mut self.registration {
            if now >= registration.refresh {
                registration.refresh = now + LEASE_REFRESH;
                registration.sequence += 1;
                send(
                    &self.socket,
                    registration.addr,
                    &Packet::Register {
                        room: registration.room.clone(),
                        key: registration.key,
                        sequence: registration.sequence,
                    },
                )?;
            }
        }
        Ok(())
    }

    pub fn seat_host(
        &mut self,
        socket: SocketAddr,
        ticket: Token,
        players: &[LocalPlayer],
    ) -> io::Result<()> {
        validate_players(players)?;
        if !self.clients.is_empty() || players.len() >= self.config.capacity as usize {
            return Err(invalid(
                "reserve at least one remote player for a network match",
            ));
        }
        let now = Instant::now();
        self.admit(
            Link::new(ticket, Some(socket), None, now),
            players.to_vec(),
            None,
            now,
        )?;
        self.embedded = true;
        Ok(())
    }

    fn public_lobby(&self) -> bool {
        !self.embedded || self.registration.is_none()
    }

    fn next_id(&mut self) -> u32 {
        self.next_snapshot = self.next_snapshot.wrapping_add(1).max(1);
        self.next_snapshot
    }

    fn send_lobby(&mut self, now: Instant) -> io::Result<()> {
        self.lobby_sequence += 1;
        let roster = self.roster();
        for client in &self.clients {
            client.send(
                &self.socket,
                now,
                Message::Lobby {
                    sequence: self.lobby_sequence,
                    slot: client.slot,
                    roster: roster.clone(),
                    config: self.config.clone(),
                    room: self.room_status(client),
                    canceled_through: self.canceled_through,
                },
            )?;
        }
        Ok(())
    }

    fn broadcast(&self, now: Instant, message: Message) -> io::Result<()> {
        for client in &self.clients {
            client.send(&self.socket, now, message.clone())?;
        }
        Ok(())
    }

    fn admit(
        &mut self,
        link: Link,
        mut players: Vec<LocalPlayer>,
        admission: Option<Token>,
        now: Instant,
    ) -> io::Result<()> {
        let roster = self.roster();
        let slot = roster.len();
        let full = self.authority.is_some() || slot + players.len() > self.config.capacity as usize;
        if full || validate_players(&players).is_err() {
            let reason = if full {
                "Room full or already started"
            } else {
                "Invalid player profile"
            };
            let (to, packet) = link.packet(now, Message::Closed(reason.into()));
            return send(&self.socket, to, &packet);
        }
        let mut used = [false; 8];
        for player in roster {
            used[player.color as usize] = true;
        }
        for player in &mut players {
            if player.color != AUTO_COLOR {
                if used[player.color as usize] {
                    player.color = AUTO_COLOR;
                } else {
                    used[player.color as usize] = true;
                }
            }
        }
        for player in players.iter_mut().filter(|p| p.color == AUTO_COLOR) {
            player.color = used.iter().position(|v| !*v).unwrap() as u8;
            used[player.color as usize] = true;
        }
        self.clients.push(Participant {
            link,
            admission,
            rebind: None,
            detached: false,
            slot: slot as u8,
            players,
            transfer: None,
            last_snapshot: None,
            history: None,
            last_history: None,
            chat_sequence: 0,
            pending_chat: VecDeque::new(),
            retry_chat: now,
            bonus_sequence: 0,
            pause_sequence: 0,
            paused: false,
            ready: false,
            member: Member::default(),
        });
        self.refresh_catalog();
        self.send_lobby(now)?;
        if self.lobby.is_some() {
            return Ok(());
        }
        self.start_if_full(now)
    }

    fn start_if_full(&mut self, now: Instant) -> io::Result<()> {
        let roster = self.roster();
        if roster.len() == self.config.capacity as usize {
            let players = roster
                .into_iter()
                .enumerate()
                .map(|(id, p)| RosterEntry {
                    id: id as u8,
                    name: p.name,
                    team: p.color,
                })
                .collect();
            let simulation = self.config.simulation().map_err(invalid)?;
            let mut authority = match &self.source {
                Some(level) => {
                    Authority::with_source(self.config.clone(), simulation, players, level.clone())
                }
                None => Authority::new(self.config.clone(), simulation, players),
            }
            .map_err(invalid)?;
            authority.schedule(1, Command::Start).map_err(invalid)?;
            let initial = authority.snapshot();
            let bytes: Arc<[u8]> = initial.encode().map_err(invalid)?.into();
            self.replay = Some(Replay::new(initial));
            let id = self.next_id();
            for client in &mut self.clients {
                if client.ready {
                    client.link.round = client.link.round.wrapping_add(1);
                    client.ready = false;
                    client.paused = false;
                    client.history = None;
                    client.last_history = None;
                    client.pending_chat.clear();
                    client.bonus_sequence = 0;
                }
                client.transfer = Some(Transfer::new(id, 0, bytes.clone(), now)?);
                client.last_snapshot = Some(now);
            }
            self.next_tick = None;
            self.end_requested = false;
            self.authority = Some(authority);
        }
        Ok(())
    }

    fn close_clients(&mut self, reason: &str) {
        for client in self.clients.drain(..) {
            for (addr, packet) in client
                .link
                .departure_packets(Message::Closed(reason.into()))
            {
                for _ in 0..3 {
                    let _ = send(&self.socket, addr, &packet);
                }
            }
        }
        self.authority = None;
        self.replay = None;
        self.end_requested = false;
        self.next_tick = None;
    }

    fn cancel_rematch(&mut self) {
        self.close_clients("Rematch canceled because a player left");
    }

    fn ready_seats(&self) -> u8 {
        self.clients
            .iter()
            .filter(|client| client.ready)
            .map(|client| client.players.len() as u8)
            .sum()
    }

    fn ready(&mut self, index: usize, now: Instant) -> io::Result<()> {
        if !self
            .authority
            .as_ref()
            .is_some_and(|game| game.phase() == Phase::Ended)
        {
            return Ok(());
        }
        let total = self.config.capacity;
        if self
            .clients
            .iter()
            .map(|client| client.players.len())
            .sum::<usize>()
            != total as usize
        {
            self.cancel_rematch();
            return Ok(());
        }
        if self.clients[index].ready {
            return Ok(());
        }
        self.clients[index].ready = true;
        let ready = self.ready_seats();
        if ready == total {
            return self.start_if_full(now);
        }
        self.broadcast(now, Message::RematchStatus { ready, total })
    }

    fn drop_client(&mut self, index: usize, now: Instant) -> io::Result<()> {
        let leaver = self.clients.remove(index);
        if self.lobby.is_some() && self.next_tick.is_none() && leaver.slot == 0 {
            self.shutdown();
            return Ok(());
        }
        if leaver.ready
            || self.clients.iter().any(|client| client.ready)
            || (self.next_tick.is_none() && leaver.link.round != 0)
        {
            self.cancel_rematch();
            return Ok(());
        }
        if self.clients.is_empty() {
            self.authority = None;
            self.replay = None;
            self.end_requested = false;
            self.next_tick = None;
            return Ok(());
        }
        if self.next_tick.is_none() {
            if self.authority.take().is_some() {
                self.canceled_through = self.next_snapshot;
            }
            self.replay = None;
            let mut slot = 0;
            for participant in &mut self.clients {
                participant.transfer = None;
                participant.slot = slot;
                slot += participant.players.len() as u8;
            }
            self.refresh_catalog();
            return self.send_lobby(now);
        }
        if let Some(authority) = &mut self.authority {
            if authority.phase() != Phase::Ended {
                let tick = authority.tick() + 1;
                for i in 0..leaver.players.len() {
                    authority
                        .schedule(tick, Command::Leave(leaver.slot + i as u8))
                        .map_err(invalid)?;
                }
                if self.clients.len() == 1 {
                    self.end_requested = true;
                }
            }
        }
        Ok(())
    }

    fn sync(&mut self, index: usize, through: u64, now: Instant) -> io::Result<()> {
        if self.clients[index].transfer.is_some()
            || self.clients[index]
                .last_snapshot
                .is_some_and(|t| now.duration_since(t) < KEEPALIVE)
        {
            return Ok(());
        }
        let id = self.next_id();
        if let Some(authority) = &self.authority {
            let bytes = authority
                .sync_snapshot_since(through)
                .encode()
                .map_err(invalid)?
                .into();
            let client = &mut self.clients[index];
            client.transfer = Some(Transfer::new(id, authority.tick(), bytes, now)?);
            client.last_snapshot = Some(now);
        }
        Ok(())
    }

    fn send_history(&mut self, index: usize, now: Instant) -> io::Result<()> {
        let client = &self.clients[index];
        if self.next_tick.is_none()
            || client.history.is_some()
            || client
                .last_history
                .is_some_and(|last| now.duration_since(last) < LEASE_REFRESH)
        {
            return Ok(());
        }
        let Some(replay) = self.replay.as_ref() else {
            return client.send(&self.socket, now, Message::ReplayUnavailable);
        };
        let tick = replay.last_tick();
        let shared = self
            .clients
            .iter()
            .filter_map(|peer| peer.history.as_ref())
            .find(|s| s.tick == tick);
        let bytes = if let Some(transfer) = shared {
            transfer.bytes.clone()
        } else if let Ok(bytes) = replay.encode() {
            bytes.into()
        } else {
            self.replay = None;
            return client.send(&self.socket, now, Message::ReplayUnavailable);
        };
        let id = self.next_id();
        let client = &mut self.clients[index];
        client.history = Some(Transfer::new(id, tick, bytes, now)?);
        client.last_history = Some(now);
        Ok(())
    }

    fn catch_up(&mut self, index: usize, through: u64, now: Instant) -> io::Result<()> {
        if self.clients[index].transfer.is_some() || self.next_tick.is_none() {
            return Ok(());
        }
        if let Some(authority) = &self.authority {
            if through >= authority.tick() {
                return Ok(());
            }
            for tick in through + 1..=authority.tick().min(through.saturating_add(FRAME_WINDOW)) {
                let Some(frame) = authority.frame(tick) else {
                    return self.sync(index, through, now);
                };
                self.clients[index].send(&self.socket, now, Message::Frame(frame.clone()))?;
            }
        }
        Ok(())
    }

    fn client_message(&mut self, index: usize, message: Message, now: Instant) -> io::Result<()> {
        match message {
            Message::Room(cmd) if self.lobby.is_some() && self.authority.is_none() => {
                return self.room_command(index, cmd, now)
            }
            Message::Leave => return self.drop_client(index, now),
            Message::Rematch => return self.ready(index, now),
            Message::EndRound if self.next_tick.is_some() => {
                if let Some(game) = &self.authority {
                    if game.phase() == Phase::Ended {
                        self.clients[index].send(
                            &self.socket,
                            now,
                            Message::RoundEnded { tick: game.tick() },
                        )?;
                    } else {
                        self.end_requested = true;
                    }
                }
            }
            Message::Join | Message::Resume { .. } => {
                if let Some(authority) =
                    self.authority.as_ref().filter(|_| self.next_tick.is_some())
                {
                    self.clients[index].send(
                        &self.socket,
                        now,
                        Message::Live {
                            tick: authority.tick(),
                        },
                    )?;
                } else {
                    self.send_lobby(now)?;
                }
            }
            Message::Ping(id) => self.clients[index].send(&self.socket, now, Message::Pong(id))?,
            Message::RequestReplay => self.send_history(index, now)?,
            Message::ChunkAck { id, index: chunk } => {
                let client = &mut self.clients[index];
                for transfer in [&mut client.transfer, &mut client.history] {
                    if let Some(state) = transfer.as_mut().filter(|s| s.id == id) {
                        if state.acknowledge(chunk as usize, now) {
                            *transfer = None;
                        }
                        break;
                    }
                }
            }
            Message::Inputs(inputs) if inputs.len() <= MAX_INPUTS => {
                if inputs
                    .iter()
                    .all(|input| self.clients[index].owns(input.player))
                {
                    if let Some(authority) = &mut self.authority {
                        for input in inputs {
                            let _ = authority.submit(input);
                        }
                    }
                }
            }
            Message::Progress { through } => self.catch_up(index, through, now)?,
            Message::BonusKeys { first, keys }
                if keys.len() <= EngineSimulation::BONUS_KEY_CAPACITY
                    && keys.iter().all(|&key| key < 4)
                    && self.next_tick.is_some() =>
            {
                let client = &mut self.clients[index];
                for (offset, key) in keys.into_iter().enumerate() {
                    if first.wrapping_add(offset as u32) != client.bonus_sequence.wrapping_add(1) {
                        continue;
                    }
                    if let Some(game) = self.authority.as_mut() {
                        if game.phase() == Phase::Playing && game.countdown().is_none() {
                            let command = Command::BonusKey {
                                source: client.slot,
                                key,
                            };
                            if game.schedule(game.tick() + 1, command).is_err() {
                                break;
                            }
                        }
                    }
                    client.bonus_sequence = client.bonus_sequence.wrapping_add(1);
                }
                client.send(
                    &self.socket,
                    now,
                    Message::BonusAck {
                        through: client.bonus_sequence,
                    },
                )?;
            }
            Message::RequestSnapshot { through } => {
                self.sync(index, through.saturating_sub(HISTORY_TICKS as u64), now)?
            }
            Message::Chat {
                sequence,
                local_player,
                text,
            } if valid_chat(&text)
                && (local_player as usize) < self.clients[index].players.len() =>
            {
                if sequence > self.clients[index].chat_sequence {
                    if self
                        .clients
                        .iter()
                        .any(|c| c.pending_chat.len() >= CHAT_QUEUE)
                    {
                        return Ok(());
                    }
                    let client = &mut self.clients[index];
                    client.chat_sequence = sequence;
                    self.next_chat = self.next_chat.wrapping_add(1);
                    let line = ChatLine {
                        sequence: self.next_chat,
                        slot: client.slot + local_player,
                        sender: client.players[usize::from(local_player)].name.clone(),
                        text,
                    };
                    for peer in &mut self.clients {
                        peer.pending_chat.push_back(line.clone());
                    }
                }
                self.clients[index].send(&self.socket, now, Message::ChatAck { sequence })?;
            }
            Message::ChatAck { sequence } => {
                let client = &mut self.clients[index];
                if client
                    .pending_chat
                    .front()
                    .is_some_and(|line| line.sequence == sequence)
                {
                    client.pending_chat.pop_front();
                    client.retry_chat = now;
                }
            }
            Message::Pause { sequence, paused } if self.next_tick.is_some() => {
                if sequence > self.clients[index].pause_sequence {
                    self.clients[index].pause_sequence = sequence;
                    self.clients[index].paused = paused;
                }
                self.clients[index].send(&self.socket, now, Message::PauseAck { sequence })?;
            }
            _ => {}
        }
        Ok(())
    }

    fn route(
        &mut self,
        from: SocketAddr,
        ticket: Token,
        round: u32,
        message: Message,
        relay: bool,
        now: Instant,
    ) -> io::Result<()> {
        if let Some(index) = self.clients.iter().position(|c| c.link.ticket == ticket) {
            let client = &mut self.clients[index];
            if client.link.round != round && !message.session_control() {
                return Ok(());
            }
            if !client.link.accepts(from, relay) {
                if relay || client.link.broker.is_some() || client.admission.is_none() {
                    return Ok(());
                }
                match message {
                    Message::Join => {
                        let challenge = match client.rebind {
                            Some((addr, nonce, issued))
                                if addr == from
                                    && now.duration_since(issued) < HANDSHAKE_TIMEOUT =>
                            {
                                nonce
                            }
                            _ => random_token()?,
                        };
                        client.rebind = Some((from, challenge, now));
                        return send(
                            &self.socket,
                            from,
                            &Packet::Direct {
                                ticket,
                                round,
                                message: Message::ResumeChallenge(challenge),
                            },
                        );
                    }
                    Message::Resume {
                        challenge,
                        previous,
                    } if client.admission == Some(previous)
                        && client.rebind.is_some_and(|(addr, nonce, issued)| {
                            addr == from
                                && nonce == challenge
                                && now.duration_since(issued) < HANDSHAKE_TIMEOUT
                        }) =>
                    {
                        client.link.update_peer(Some(from));
                        client.rebind = None;
                    }
                    _ => return Ok(()),
                }
            }
            client.detached = matches!(message, Message::Detached);
            client.link.observe(now, &message, relay);
            if let (false, Message::Probe(sequence)) = (relay, &message) {
                return send(
                    &self.socket,
                    from,
                    &Packet::Direct {
                        ticket,
                        round,
                        message: Message::ProbeAck(*sequence),
                    },
                );
            }
            return self.client_message(index, message, now);
        }
        if round != 0 && !matches!(message, Message::Join) {
            return Ok(());
        }
        if !self.pending.contains_key(&ticket)
            && self.public_lobby()
            && !relay
            && matches!(message, Message::Join)
            && self.pending.len() < ADMISSION_LIMIT
        {
            self.pending.insert(
                ticket,
                Admission {
                    link: Link::new(ticket, Some(from), None, now),
                    challenge: random_token()?,
                    opened: now,
                },
            );
        }
        let Some(pending) = self.pending.get_mut(&ticket) else {
            return Ok(());
        };
        if !pending.link.accepts(from, relay) {
            return Ok(());
        }
        pending.link.observe(now, &message, relay);
        match message {
            Message::Probe(sequence) if !relay => send(
                &self.socket,
                from,
                &Packet::Direct {
                    ticket,
                    round,
                    message: Message::ProbeAck(sequence),
                },
            )?,
            Message::Join => {
                let reply = if round == 0 {
                    Message::Challenge(pending.challenge)
                } else {
                    Message::Closed("Your reservation expired".into())
                };
                let (to, packet) = pending.link.packet(now, reply);
                send(&self.socket, to, &packet)?;
            }
            Message::Ping(id) => {
                let (to, packet) = pending.link.packet(now, Message::Pong(id));
                send(&self.socket, to, &packet)?;
            }
            Message::Accept {
                challenge,
                instance,
                players,
                expected,
            } if challenge == pending.challenge => {
                let admission = self.pending.remove(&ticket).unwrap();
                let rejection = if instance.is_some_and(|id| id != self.instance) {
                    Some("Selected LAN game is no longer available")
                } else if expected.is_some_and(|config| !self.config.compatible(&config)) {
                    Some("Selected map differs from the host")
                } else {
                    None
                };
                if let Some(reason) = rejection {
                    let (to, packet) = admission.link.packet(now, Message::Closed(reason.into()));
                    return send(&self.socket, to, &packet);
                }
                self.admit(admission.link, players, Some(challenge), now)?;
            }
            _ => {}
        }
        Ok(())
    }

    fn receive_packet(&mut self, packet: Packet, from: SocketAddr, now: Instant) -> io::Result<()> {
        match packet {
            Packet::Create { key, .. } | Packet::Find { key, .. } => {
                send(
                    &self.socket,
                    from,
                    &Packet::Denied {
                        key,
                        reason: "Use a broker gateway for online rooms".into(),
                    },
                )?;
            }
            Packet::Discover { query } if self.public_lobby() => {
                self.lobby_sequence += 1;
                let roster = self.roster();
                let name = roster
                    .first()
                    .filter(|_| self.lobby.is_some())
                    .map_or(&self.name, |owner| &owner.name);
                send(
                    &self.socket,
                    from,
                    &Packet::Advertise {
                        query,
                        instance: self.instance,
                        sequence: self.lobby_sequence,
                        accepting: self.authority.is_none(),
                        name: name.clone(),
                        roster,
                        config: self.config.clone(),
                    },
                )?;
            }
            Packet::Direct {
                ticket,
                round,
                message,
            } => self.route(from, ticket, round, message, false, now)?,
            Packet::Relay {
                ticket,
                round,
                message,
            } => self.route(from, ticket, round, message, true, now)?,
            Packet::Registered { key } => {
                if let Some(registration) = self
                    .registration
                    .as_mut()
                    .filter(|r| r.addr == from && r.key == key)
                {
                    registration.last_seen = now;
                }
            }
            Packet::Offer { key, ticket, peer } => {
                if !self
                    .registration
                    .as_ref()
                    .is_some_and(|r| r.addr == from && r.key == key)
                {
                    return Ok(());
                }
                if let Some(client) = self.clients.iter_mut().find(|c| c.link.ticket == ticket) {
                    if client.link.broker == Some(from) {
                        client.link.update_peer(peer);
                    }
                } else if let Some(admission) = self.pending.get_mut(&ticket) {
                    if admission.link.broker == Some(from) {
                        admission.link.update_peer(peer);
                    }
                } else if self.pending.len() < ADMISSION_LIMIT {
                    self.pending.insert(
                        ticket,
                        Admission {
                            link: Link::new(ticket, peer, Some(from), now),
                            challenge: random_token()?,
                            opened: now,
                        },
                    );
                }
            }
            Packet::Denied { key, reason }
                if self
                    .registration
                    .as_ref()
                    .is_some_and(|r| r.addr == from && r.key == key) =>
            {
                return Err(io::Error::new(io::ErrorKind::AddrInUse, reason));
            }
            _ => {}
        }
        Ok(())
    }

    fn advance(&mut self, now: Instant) -> io::Result<()> {
        if self.authority.is_none() {
            return Ok(());
        }
        if self.next_tick.is_none() {
            if self.clients.iter().any(|c| c.transfer.is_some()) {
                return Ok(());
            }
            self.next_tick = Some(now + self.config.tick_duration());
            self.broadcast(now, Message::Live { tick: 0 })?;
        }
        for step in 1..=MAX_TICKS_PER_POLL {
            let next = self.next_tick.unwrap();
            if now < next {
                break;
            }
            let authority = self.authority.as_mut().unwrap();
            if authority.phase() == Phase::Ended {
                break;
            }
            let paused =
                self.clients
                    .iter()
                    .filter(|client| client.paused)
                    .fold(0u8, |mask, client| {
                        let seats = (1u8 << client.players.len()) - 1;
                        mask | (seats << client.slot)
                    });
            if std::mem::take(&mut self.end_requested) {
                authority
                    .schedule(authority.tick() + 1, Command::End)
                    .map_err(invalid)?;
            } else if self.clients.len() > 1 && paused != authority.pause_mask() {
                authority
                    .schedule(authority.tick() + 1, Command::PauseSlots(paused))
                    .map_err(invalid)?;
            }
            let frame = authority.advance().map_err(invalid)?;
            if self
                .replay
                .as_mut()
                .is_some_and(|replay| replay.record(frame.clone()).is_err())
            {
                self.replay = None;
            }
            let interval = self.config.tick_duration_after(authority.tick());
            let scheduled = next + interval;
            self.next_tick = Some(if step == MAX_TICKS_PER_POLL && scheduled <= now {
                now + interval
            } else {
                scheduled
            });
            self.broadcast(now, Message::Frame(frame))?;
        }
        Ok(())
    }

    pub fn poll(&mut self) -> io::Result<()> {
        let now = Instant::now();
        self.refresh_registration(now)?;
        let mut bytes = [0; DATAGRAM_LIMIT + 1];
        for _ in 0..256 {
            let Some((n, from)) = receive(&self.socket, &mut bytes)? else {
                break;
            };
            if let Some(packet) = decode_request(&self.socket, from, &bytes[..n])? {
                self.receive_packet(packet, from, now)?;
            }
        }
        if self.embedded
            && self.authority.is_none()
            && self
                .registration
                .as_ref()
                .is_some_and(|r| now.duration_since(r.last_seen) >= SESSION_TIMEOUT)
        {
            return Err(io::Error::new(
                io::ErrorKind::TimedOut,
                "Broker did not acknowledge room registration",
            ));
        }
        self.pending
            .retain(|_, admission| now.duration_since(admission.opened) < HANDSHAKE_TIMEOUT);
        for admission in self.pending.values_mut() {
            if let Some((to, packet)) = admission.link.probe(now) {
                send(&self.socket, to, &packet)?;
            }
        }
        for index in (0..self.clients.len()).rev() {
            let Some(client) = self.clients.get_mut(index) else {
                break;
            };
            let timeout = if client.detached {
                RECONNECT_GRACE
            } else {
                SESSION_TIMEOUT
            };
            if now.duration_since(client.link.last_seen) >= timeout
                || client
                    .transfer
                    .as_ref()
                    .is_some_and(|s| now.duration_since(s.progress) >= SESSION_TIMEOUT)
            {
                self.drop_client(index, now)?;
                continue;
            }
            if let Some((to, packet)) = client.link.probe(now) {
                send(&self.socket, to, &packet)?;
            }
            if let Some(transfer) = &mut client.transfer {
                transfer.send_pending(&self.socket, &client.link, client.slot, now)?;
            } else if let Some(history) = &mut client.history {
                if now.duration_since(history.progress) >= SESSION_TIMEOUT {
                    client.history = None;
                } else {
                    history.send_pending(&self.socket, &client.link, client.slot, now)?;
                }
            }
            if now >= client.retry_chat {
                if let Some(line) = client.pending_chat.front() {
                    client.send(&self.socket, now, Message::ChatLine(line.clone()))?;
                    client.retry_chat = now + RETRY;
                }
            }
        }
        self.advance(now)?;
        if now >= self.next_heartbeat {
            self.next_heartbeat = now + KEEPALIVE;
            if let Some(authority) = &self.authority {
                if self.next_tick.is_some() {
                    self.broadcast(
                        now,
                        Message::Live {
                            tick: authority.tick(),
                        },
                    )?;
                    let ready = self.ready_seats();
                    if ready > 0 {
                        self.broadcast(
                            now,
                            Message::RematchStatus {
                                ready,
                                total: self.config.capacity,
                            },
                        )?;
                    }
                }
            } else {
                self.send_lobby(now)?;
            }
        }
        Ok(())
    }

    pub fn shutdown(&mut self) {
        self.close_clients("Host left the room");
        self.pending.clear();
        if let Some(registration) = self.registration.take() {
            let _ = send(
                &self.socket,
                registration.addr,
                &Packet::Unregister {
                    key: registration.key,
                },
            );
        }
    }
}

impl Drop for GameHost {
    fn drop(&mut self) {
        self.shutdown();
    }
}
