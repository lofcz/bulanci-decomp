use super::*;
mod grace;
mod room;
use crate::engine::{EngineSimulation, TICK_RATE};
use crate::levels::LevelSource;
use crate::lockstep::{Authority, Command, MatchConfig, Phase, RosterEntry, HISTORY_TICKS};
use crate::replay::{Replay, REPLAY_MAGIC, REPLAY_PART_TICKS, REPLAY_TAIL_MAGIC};
use grace::InputGrace;
use room::{Lobby, Member};
use std::collections::{HashMap, VecDeque};
use std::net::UdpSocket;
use std::sync::Arc;

const ADMISSION_LIMIT: usize = 32;
const HANDSHAKE_TIMEOUT: Duration = Duration::from_secs(5);
const MAX_TICKS_PER_POLL: usize = 8;
const FRAME_BACKUPS: u64 = 2;
const FRAME_BACKUP_DURATION: Duration = Duration::from_secs(5);

struct Admission {
    link: Link,
    challenge: Token,
    opened: Instant,
}

struct PendingChunk {
    index: usize,
    sent: Instant,
    retry_after: Duration,
    via_relay: bool,
}

struct Transfer {
    id: u32,
    tick: u64,
    bytes: Arc<[u8]>,
    count: usize,
    next: usize,
    in_flight: Vec<PendingChunk>,
    progress: Instant,
    path: TransferRoute,
}

impl Transfer {
    fn is_replay(bytes: &[u8]) -> bool {
        bytes.starts_with(REPLAY_MAGIC) || bytes.starts_with(REPLAY_TAIL_MAGIC)
    }

    fn new(id: u32, tick: u64, bytes: Arc<[u8]>, now: Instant) -> io::Result<Self> {
        let chunks = bytes.len().div_ceil(CHUNK_BYTES);
        let limit = if Self::is_replay(&bytes) {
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
            count: chunks,
            next: 0,
            in_flight: Vec::with_capacity(chunks.min(TRANSFER_WINDOW)),
            progress: now,
            path: TransferRoute::default(),
        })
    }

    fn acknowledge(&mut self, index: usize, now: Instant) -> bool {
        if let Some(position) = self.in_flight.iter().position(|chunk| chunk.index == index) {
            self.in_flight.remove(position);
            self.progress = now;
            self.path.progress(now);
        }
        self.next == self.count && self.in_flight.is_empty()
    }

    fn next_chunk(&mut self, now: Instant, route: Route) -> Option<usize> {
        let via_relay = route == Route::Relay;
        for chunk in &mut self.in_flight {
            let same_path = via_relay == chunk.via_relay;
            let delay = if same_path { chunk.retry_after } else { RETRY };
            if now < chunk.sent + delay {
                continue;
            }
            chunk.sent = now;
            chunk.via_relay = via_relay;
            chunk.retry_after = if same_path {
                (delay * 2).min(KEEPALIVE)
            } else {
                RETRY
            };
            return Some(chunk.index);
        }
        if self.next == self.count || self.in_flight.len() == TRANSFER_WINDOW {
            return None;
        }
        let index = self.next;
        self.next += 1;
        self.in_flight.push(PendingChunk {
            index,
            sent: now,
            retry_after: RETRY,
            via_relay,
        });
        Some(index)
    }

    fn send_pending(
        &mut self,
        socket: &UdpSocket,
        link: &Link,
        slot: u8,
        now: Instant,
    ) -> io::Result<()> {
        let route = self.path.route(link, now);
        while let Some(index) = self.next_chunk(now, route) {
            let begin = index * CHUNK_BYTES;
            let data = self.bytes[begin..(begin + CHUNK_BYTES).min(self.bytes.len())].to_vec();
            let index = index as u32;
            let count = self.count as u32;
            let message = if Self::is_replay(&self.bytes) {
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
            let (to, packet) = link.packet_on(route, message);
            send(socket, to, &packet)?;
        }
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
    through: u64,
    catching_up: bool,
    recovery_window: Option<(u64, Instant)>,
    backup_until: Option<Instant>,
    history: Option<Transfer>,
    last_history: Option<Instant>,
    chat_sequence: u32,
    pending_chat: VecDeque<ChatLine>,
    retry_chat: Instant,
    bonus_sequence: u32,
    pending_bonus: Vec<u8>,
    pause_sequence: u32,
    paused: bool,
    ready: bool,
    member: Member,
}

impl Participant {
    fn seat_mask(&self) -> u8 {
        ((1u8 << self.players.len()) - 1) << self.slot
    }

    fn owns(&self, id: u8) -> bool {
        (self.slot..self.slot + self.players.len() as u8).contains(&id)
    }

    fn send(&self, socket: &UdpSocket, now: Instant, message: Message) -> io::Result<()> {
        let (to, packet) = self.link.packet(now, message);
        send(socket, to, &packet)
    }

    fn send_frames(
        &self,
        socket: &UdpSocket,
        now: Instant,
        frames: &[AuthoritativeFrame],
    ) -> io::Result<()> {
        match frames {
            [] => Ok(()),
            [frame] => self.send(socket, now, Message::Frame(frame.clone())),
            _ => {
                let (to, packet) = self.link.packet(now, Message::Frames(frames.to_vec()));
                if let Ok(bytes) = packet.encode() {
                    return send_bytes(socket, to, &bytes);
                }
                let (first, rest) = frames.split_at(frames.len() / 2);
                self.send_frames(socket, now, first)?;
                self.send_frames(socket, now, rest)
            }
        }
    }

    fn send_live(
        &self,
        socket: &UdpSocket,
        now: Instant,
        host: &Authority,
        frame: &AuthoritativeFrame,
    ) -> io::Result<()> {
        if self.backup_until.is_some_and(|until| now < until) && frame.tick > 1 {
            let from = frame.tick.saturating_sub(1 + FRAME_BACKUPS);
            let frames = host.frames_since(from).cloned().collect();
            let (to, packet) = self.link.packet(now, Message::Frames(frames));
            if let Ok(bytes) = packet.encode() {
                return send_bytes(socket, to, &bytes);
            }
        }
        self.send(socket, now, Message::Frame(frame.clone()))
    }

    fn close(&self, socket: &UdpSocket, reason: &str) {
        for (addr, packet) in self.link.departure_packets(Message::Closed(reason.into())) {
            for _ in 0..3 {
                let _ = send(socket, addr, &packet);
            }
        }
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

type ReplaySink = Box<dyn FnMut(Arc<Replay>) + Send + Sync>;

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
    close_reason: Option<&'static str>,
    authority: Option<Authority>,
    replay: Option<Arc<Replay>>,
    previous_part: Option<Arc<Replay>>,
    replay_sink: Option<ReplaySink>,
    replay_round: u32,
    end_requested: bool,
    input_grace: InputGrace,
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
        config: MatchConfig,
        source: Option<LevelSource>,
    ) -> io::Result<Self> {
        Self::open(name, config, source, || UdpSocket::bind(addr))
    }

    pub fn lan(
        fallback: SocketAddr,
        name: &str,
        config: MatchConfig,
        source: LevelSource,
    ) -> io::Result<Self> {
        use socket2::{Domain, Protocol, Socket, Type};
        let dual_stack = || -> io::Result<UdpSocket> {
            let socket = Socket::new(Domain::IPV6, Type::DGRAM, Some(Protocol::UDP))?;
            socket.set_only_v6(false)?;
            let addr = SocketAddr::from((std::net::Ipv6Addr::UNSPECIFIED, fallback.port()));
            socket.bind(&addr.into())?;
            Ok(socket.into())
        };
        Self::open(name, config, Some(source), || {
            if fallback.ip().is_unspecified() {
                dual_stack().or_else(|_| UdpSocket::bind(fallback))
            } else {
                UdpSocket::bind(fallback)
            }
        })
    }

    fn open(
        name: &str,
        mut config: MatchConfig,
        source: Option<LevelSource>,
        bind: impl FnOnce() -> io::Result<UdpSocket>,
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
        let socket = bind()?;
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
            close_reason: None,
            authority: None,
            replay: None,
            previous_part: None,
            replay_sink: None,
            replay_round: 0,
            end_requested: false,
            input_grace: InputGrace::default(),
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

    pub fn on_recording(&mut self, save: impl FnMut(Arc<Replay>) + Send + Sync + 'static) {
        self.replay_sink = Some(Box::new(save));
    }

    fn part_complete(game: &Authority) -> bool {
        game.phase() == Phase::Ended || game.tick().is_multiple_of(REPLAY_PART_TICKS)
    }

    fn publish_recording(&mut self) {
        if let (Some(save), Some(replay)) = (&mut self.replay_sink, &self.replay) {
            if !replay.is_empty() {
                save(Arc::clone(replay));
            }
        }
    }

    fn release_match(&mut self) {
        if self
            .authority
            .take()
            .is_some_and(|game| !Self::part_complete(&game))
        {
            self.publish_recording();
        }
        self.replay = None;
        self.previous_part = None;
        self.end_requested = false;
        self.next_tick = None;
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

    pub fn close_reason(&self) -> Option<&'static str> {
        self.close_reason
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
        let socket = match socket {
            SocketAddr::V4(addr) if self.socket.local_addr()?.is_ipv6() => {
                SocketAddr::new(addr.ip().to_ipv6_mapped().into(), addr.port())
            }
            _ => socket,
        };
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
        self.close_reason = None;
        self.clients.push(Participant {
            link,
            admission,
            rebind: None,
            detached: false,
            slot: slot as u8,
            players,
            transfer: None,
            last_snapshot: None,
            through: 0,
            catching_up: false,
            recovery_window: None,
            backup_until: None,
            history: None,
            last_history: None,
            chat_sequence: 0,
            pending_chat: VecDeque::new(),
            retry_chat: now,
            bonus_sequence: 0,
            pending_bonus: Vec::new(),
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
            self.replay = Some(Arc::new(Replay::new(initial)));
            self.previous_part = None;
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
                    client.pending_bonus.clear();
                }
                client.transfer = Some(Transfer::new(id, 0, bytes.clone(), now)?);
                client.last_snapshot = Some(now);
                client.through = 0;
                client.catching_up = false;
                client.recovery_window = None;
                client.backup_until = None;
            }
            self.replay_round = self.clients[0].link.round;
            self.input_grace = InputGrace::default();
            self.next_tick = None;
            self.end_requested = false;
            self.authority = Some(authority);
        }
        Ok(())
    }

    fn close_clients(&mut self, reason: &'static str) {
        self.close_reason = Some(reason);
        for client in self.clients.drain(..) {
            client.close(&self.socket, reason);
        }
        self.release_match();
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
        self.input_grace = InputGrace::default();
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
            self.release_match();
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
                participant.last_snapshot = None;
                participant.through = 0;
                participant.catching_up = false;
                participant.recovery_window = None;
                participant.backup_until = None;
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
            client.through = authority.tick();
            client.catching_up = true;
            client.recovery_window = None;
        }
        Ok(())
    }

    fn send_history(
        &mut self,
        index: usize,
        now: Instant,
        cursor: Option<(u64, crate::lockstep::StateHash)>,
    ) -> io::Result<()> {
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
        let tail = cursor.and_then(|cursor| {
            let part = if cursor.0 < replay.initial.tick {
                self.previous_part.as_ref()?
            } else {
                replay
            };
            let bytes = part.encode_since(cursor).ok()?;
            Some((part.last_tick(), Arc::<[u8]>::from(bytes)))
        });
        let (tick, bytes) = if let Some(tail) = tail {
            tail
        } else {
            let tick = replay.last_tick();
            let shared = self
                .clients
                .iter()
                .filter_map(|peer| peer.history.as_ref())
                .find(|transfer| transfer.tick == tick && transfer.bytes.starts_with(REPLAY_MAGIC));
            let bytes = if let Some(transfer) = shared {
                transfer.bytes.clone()
            } else if let Ok(bytes) = replay.encode() {
                bytes.into()
            } else {
                return client.send(&self.socket, now, Message::ReplayUnavailable);
            };
            (tick, bytes)
        };
        let id = self.next_id();
        let client = &mut self.clients[index];
        client.history = Some(Transfer::new(id, tick, bytes, now)?);
        client.last_history = Some(now);
        Ok(())
    }

    fn recorded_window(
        &self,
        round: u32,
        through: u64,
        count: usize,
    ) -> Option<&[crate::replay::RecordedFrame]> {
        let replay = self.replay.as_ref()?;
        let authority = self.authority.as_ref()?;
        if round != self.replay_round
            || replay.initial.config != *authority.config()
            || replay.last_tick() != authority.tick()
            || replay.frames.last()?.hash != authority.hash()
        {
            return None;
        }
        let start = usize::try_from(through.checked_sub(replay.initial.tick)?).ok()?;
        let frames = replay.frames.get(start..start.checked_add(count)?)?;
        frames
            .iter()
            .enumerate()
            .all(|(i, frame)| through.checked_add(i as u64 + 1) == Some(frame.tick))
            .then_some(frames)
    }

    fn repair(
        &mut self,
        index: usize,
        through: u64,
        missing: &[u8],
        now: Instant,
    ) -> io::Result<()> {
        let Some(authority) = &self.authority else {
            return Ok(());
        };
        let client = &mut self.clients[index];
        if client.transfer.is_some()
            || self.next_tick.is_none()
            || through < client.through
            || missing.is_empty()
            || missing.len() > FRAME_WINDOW as usize
            || missing[0] == 0
            || !missing.windows(2).all(|pair| pair[0] < pair[1])
        {
            return Ok(());
        }
        let last = *missing.last().unwrap();
        let lag = authority.tick().saturating_sub(through);
        if last as usize > HISTORY_TICKS || u64::from(last) > lag {
            return Ok(());
        }
        if lag > HISTORY_TICKS as u64 {
            return self.catch_up(index, through, now);
        }
        let Some(frames) = missing
            .iter()
            .map(|&offset| authority.frame(through + u64::from(offset)).cloned())
            .collect::<Option<Vec<_>>>()
        else {
            return self.sync(index, through, now);
        };
        client.through = through;
        client.catching_up = false;
        client.recovery_window = None;
        client.backup_until = Some(now + FRAME_BACKUP_DURATION);
        client.send_frames(&self.socket, now, &frames)
    }

    fn catch_up(&mut self, index: usize, through: u64, now: Instant) -> io::Result<()> {
        let Some(authority) = &self.authority else {
            return Ok(());
        };
        let client = &mut self.clients[index];
        if client.transfer.is_some()
            || self.next_tick.is_none()
            || through > authority.tick()
            || through < client.through
        {
            return Ok(());
        }
        client.through = through;
        let lag = authority.tick() - through;
        if lag == 0 {
            client.catching_up = false;
            client.recovery_window = None;
            return Ok(());
        }
        if !client.catching_up {
            if lag > HISTORY_TICKS as u64 {
                return self.sync(index, through, now);
            }
            if let Some(frame) = authority.frame(authority.tick()) {
                return client.send(&self.socket, now, Message::Frame(frame.clone()));
            }
            return Ok(());
        }
        if client
            .recovery_window
            .is_some_and(|(end, retry)| through < end && now < retry)
        {
            return Ok(());
        }
        let count = lag.min(TICK_RATE);
        client.recovery_window = Some((through + count, now + RETRY));
        client.catching_up = lag > count;
        let count = count as usize;
        let round = client.link.round;
        let recovery = if authority
            .frames_since(through)
            .next()
            .is_some_and(|f| f.tick == through + 1)
        {
            authority
                .frames_since(through)
                .take(count)
                .cloned()
                .collect::<Vec<_>>()
        } else if let Some(frames) = self.recorded_window(round, through, count) {
            frames.iter().map(|frame| frame.to_frame()).collect()
        } else {
            return self.sync(index, through, now);
        };
        for group in recovery.chunks(FRAME_WINDOW as usize) {
            self.clients[index].send_frames(&self.socket, now, group)?;
        }
        Ok(())
    }

    fn client_message(&mut self, index: usize, message: Message, now: Instant) -> io::Result<()> {
        match message {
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
            Message::RequestReplay => self.send_history(index, now, None)?,
            Message::RequestReplaySince { through, hash } => {
                self.send_history(index, now, Some((through, hash)))?
            }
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
                            if self.input_grace.accepts(input.tick, now) {
                                let _ = authority.submit(input);
                            }
                        }
                    }
                }
            }
            Message::Progress { through } => self.catch_up(index, through, now)?,
            Message::MissingFrames { through, missing } => {
                self.repair(index, through, &missing, now)?
            }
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
                    if client.pending_bonus.len() == EngineSimulation::BONUS_KEY_CAPACITY {
                        break;
                    }
                    client.pending_bonus.push(key);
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
            Message::RequestSnapshot { through } if through >= self.clients[index].through => {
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
            return match message {
                Message::Room(cmd) if self.lobby.is_some() && self.authority.is_none() => {
                    self.room_command(index, cmd, now, relay)
                }
                _ => self.client_message(index, message, now),
            };
        }
        if round != 0 && !matches!(message, Message::Join | Message::Progress { .. }) {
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
            if relay
                || pending.link.broker.is_some()
                || round != 0
                || !matches!(message, Message::Join)
            {
                return Ok(());
            }
            pending.challenge = random_token()?;
            pending.link.update_peer(Some(from));
        }
        pending.link.observe(now, &message, relay);
        match message {
            Message::Leave => {
                self.pending.remove(&ticket);
            }
            Message::Probe(sequence) if !relay => send(
                &self.socket,
                from,
                &Packet::Direct {
                    ticket,
                    round,
                    message: Message::ProbeAck(sequence),
                },
            )?,
            Message::Join | Message::Progress { .. } => {
                let reply = if round == 0 && matches!(message, Message::Join) {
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
            let opening = if self.config.countdown && self.replay_round == 0 {
                MATCH_START_CUE
            } else {
                Duration::ZERO
            };
            self.next_tick = Some(now + opening + self.config.tick_duration());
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
            let paused = self
                .clients
                .iter()
                .filter(|client| client.paused)
                .fold(0u8, |mask, client| mask | client.seat_mask());
            if !self.end_requested
                && paused == 0
                && authority.phase() == Phase::Playing
                && authority.countdown().is_none()
            {
                let active = self
                    .clients
                    .iter()
                    .filter(|c| !c.detached && !c.catching_up && c.transfer.is_none())
                    .fold(0u8, |mask, client| mask | client.seat_mask());
                if self.input_grace.wait(authority, active, next, now) {
                    break;
                }
            } else {
                self.input_grace = InputGrace::default();
            }
            if std::mem::take(&mut self.end_requested) {
                authority
                    .schedule(authority.tick() + 1, Command::End)
                    .map_err(invalid)?;
            } else {
                if self.clients.len() > 1 && paused != authority.pause_mask() {
                    authority
                        .schedule(authority.tick() + 1, Command::PauseSlots(paused))
                        .map_err(invalid)?;
                }
                if paused == 0
                    && authority.phase() != Phase::Lobby
                    && authority.countdown().is_none()
                {
                    for client in &mut self.clients {
                        for key in client.pending_bonus.drain(..) {
                            let command = Command::BonusKey {
                                source: client.slot,
                                key,
                            };
                            authority
                                .schedule(authority.tick() + 1, command)
                                .map_err(invalid)?;
                        }
                    }
                }
            }
            if authority.tick() != 0 && authority.tick().is_multiple_of(REPLAY_PART_TICKS) {
                self.previous_part = self.replay.take();
                self.replay = Some(Arc::new(Replay::new(authority.snapshot())));
            } else if self.previous_part.as_ref().is_some_and(|part| {
                authority.tick().saturating_sub(part.last_tick())
                    >= crate::lockstep::RECOVERY_TICKS as u64
            }) {
                self.previous_part = None;
            }
            let frame = authority.advance().map_err(invalid)?;
            if self
                .replay
                .as_mut()
                .is_some_and(|replay| Arc::make_mut(replay).record(frame.clone()).is_err())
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
            if Self::part_complete(authority) {
                self.publish_recording();
            }
            let authority = self.authority.as_ref().unwrap();
            for client in &self.clients {
                if !client.catching_up
                    || frame.tick.saturating_sub(client.through) <= HISTORY_TICKS as u64
                {
                    client.send_live(&self.socket, now, authority, &frame)?;
                }
            }
        }
        Ok(())
    }

    pub fn poll(&mut self) -> io::Result<()> {
        self.poll_at(Instant::now())
    }

    fn poll_at(&mut self, now: Instant) -> io::Result<()> {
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
            let stalled = client
                .transfer
                .as_ref()
                .is_some_and(|s| now.duration_since(s.progress) >= SESSION_TIMEOUT);
            if stalled || now.duration_since(client.link.last_seen) >= timeout {
                let reason = if stalled {
                    "Game state transfer timed out"
                } else {
                    "Connection timed out"
                };
                client.close(&self.socket, reason);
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lockstep::{Predictor, Snapshot, RECOVERY_TICKS};
    use std::net::Ipv4Addr;

    fn pending(transfer: &mut Transfer, now: Instant) -> Vec<usize> {
        std::iter::from_fn(|| transfer.next_chunk(now, Route::Direct))
            .take(TRANSFER_WINDOW + 1)
            .collect()
    }

    pub(super) fn finish_snapshot(host: &mut GameHost, index: usize, now: Instant) {
        while let Some(transfer) = &mut host.clients[index].transfer {
            let id = transfer.id;
            let packets = pending(transfer, now);
            assert!(!packets.is_empty());
            for chunk in packets.into_iter().rev() {
                host.client_message(
                    index,
                    Message::ChunkAck {
                        id,
                        index: chunk as u32,
                    },
                    now,
                )
                .unwrap();
            }
        }
    }

    fn read_frame(socket: &UdpSocket, expected_round: u32) -> AuthoritativeFrame {
        let mut bytes = [0; DATAGRAM_LIMIT];
        loop {
            let (n, _) = socket.recv_from(&mut bytes).unwrap();
            if let Packet::Direct {
                round,
                message: Message::Frame(frame),
                ..
            } = Packet::decode(&bytes[..n]).unwrap()
            {
                assert_eq!(round, expected_round);
                return frame;
            }
        }
    }

    #[test]
    fn first_match_waits_for_the_start_cue_after_the_last_participant_is_ready() {
        let local = SocketAddr::from((Ipv4Addr::LOCALHOST, 0));
        let mut host = GameHost::bind(
            local,
            "Start cue",
            MatchConfig {
                countdown: true,
                ..Default::default()
            },
        )
        .unwrap();
        let now = Instant::now();
        let sockets = ["First", "Second"].map(|name| {
            let socket = UdpSocket::bind(local).unwrap();
            let link = Link::new(
                random_token().unwrap(),
                Some(socket.local_addr().unwrap()),
                None,
                now,
            );
            host.admit(link, vec![LocalPlayer::new(name)], None, now)
                .unwrap();
            socket
        });
        finish_snapshot(&mut host, 0, now);
        host.advance(now).unwrap();
        assert!(host.next_tick.is_none());
        let joiner = host.clients[1].transfer.as_mut().unwrap();
        let id = joiner.id;
        let initial = pending(joiner, now);
        assert!(!initial.is_empty());
        let ready = now + Duration::from_millis(600);
        let mut retries = 0;
        let mut poll = now + RETRY;
        while poll < ready {
            retries += pending(joiner, poll).len();
            poll += RETRY;
        }
        assert_eq!(retries, 2 * initial.len());
        for index in initial.into_iter().rev() {
            host.client_message(
                1,
                Message::ChunkAck {
                    id,
                    index: index as u32,
                },
                ready,
            )
            .unwrap();
        }
        finish_snapshot(&mut host, 1, ready);
        host.advance(ready).unwrap();
        let cue_end = ready + MATCH_START_CUE;
        host.advance(cue_end).unwrap();
        assert_eq!(host.authority.as_ref().unwrap().tick(), 0);
        assert!(host.replay.as_ref().unwrap().is_empty());
        host.advance(cue_end + host.config.tick_duration()).unwrap();
        assert_eq!(host.authority.as_ref().unwrap().countdown(), Some(0));
        assert_eq!(host.replay.as_ref().unwrap().len(), 1);
        for socket in sockets {
            socket
                .set_read_timeout(Some(Duration::from_secs(2)))
                .unwrap();
            assert_eq!(read_frame(&socket, 0).tick, 1);
        }
    }

    #[test]
    fn archived_parts_join_at_the_checkpoint_and_cleanup_never_repeats_a_part() -> anyhow::Result<()>
    {
        for interrupted in [false, true] {
            let (mut host, _sockets, _) = late_snapshot(0);
            let mut initial = host.authority().unwrap().snapshot();
            initial.tick = REPLAY_PART_TICKS - 1;
            initial.hash = initial.state_hash()?;
            host.authority = Some(Authority::from_snapshot(initial.clone())?);
            host.replay = Some(Arc::new(Replay::new(initial)));
            let (parts, saved) = std::sync::mpsc::channel();
            host.on_recording(move |part| parts.send(part).unwrap());
            host.advance(host.next_tick.unwrap())?;
            let first = saved.try_recv()?;
            assert_eq!(first.last_tick(), REPLAY_PART_TICKS);
            assert!(Arc::ptr_eq(&first, host.replay.as_ref().unwrap()));
            let checkpoint = first.verify()?;
            host.end_requested = !interrupted;
            host.advance(host.next_tick.unwrap())?;
            if interrupted {
                assert!(saved.try_recv().is_err());
            }
            let last = host.authority().unwrap().snapshot();
            let prefix = Replay::new(first.initial.clone());
            host.send_history(0, Instant::now(), Some(prefix.cursor()))?;
            let transfer = host.clients[0].history.as_ref().unwrap();
            assert_eq!(transfer.tick, REPLAY_PART_TICKS);
            assert_eq!(prefix.resume(&transfer.bytes)?, *first);
            host.send_history(1, Instant::now(), None)?;
            let current = host.clients[1].history.as_ref().unwrap();
            assert_eq!(current.tick, last.tick);
            assert_eq!(Replay::decode(&current.bytes)?.verify()?, last);
            host.shutdown();
            host.shutdown();
            let second = saved.try_recv()?;
            assert_eq!(second.initial, checkpoint);
            assert_eq!(second.verify()?, last);
            assert_eq!(last.phase == Phase::Ended, !interrupted);
            assert!(saved.try_recv().is_err());
        }
        Ok(())
    }

    fn late_snapshot(delay: usize) -> (GameHost, [UdpSocket; 2], Predictor) {
        let start = Instant::now();
        let local = SocketAddr::from((Ipv4Addr::LOCALHOST, 0));
        let mut host = GameHost::bind(local, "Recovery", MatchConfig::default()).unwrap();
        let sockets = ["Slow", "Live"].map(|name| {
            let socket = UdpSocket::bind(local).unwrap();
            socket
                .set_read_timeout(Some(Duration::from_secs(2)))
                .unwrap();
            let link = Link::new(
                random_token().unwrap(),
                Some(socket.local_addr().unwrap()),
                None,
                start,
            );
            host.admit(link, vec![LocalPlayer::new(name)], None, start)
                .unwrap();
            socket
        });
        for i in 0..2 {
            finish_snapshot(&mut host, i, start);
        }
        host.advance(start).unwrap();
        host.advance(host.next_tick.unwrap()).unwrap();
        let round = host.clients[0].link.round;
        for socket in &sockets {
            assert_eq!(read_frame(socket, round).tick, 1);
        }
        let requested = start + KEEPALIVE;
        host.sync(0, 0, requested).unwrap();
        let transfer = host.clients[0].transfer.as_ref().unwrap();
        let snapshot = Snapshot::decode(&transfer.bytes).unwrap();
        let predictor = Predictor::new(snapshot).unwrap();
        for _ in 0..delay {
            let frame = host.authority.as_mut().unwrap().advance().unwrap();
            Arc::make_mut(host.replay.as_mut().unwrap())
                .record(frame)
                .unwrap();
        }
        let completed = requested + Duration::from_secs(delay as u64 / TICK_RATE);
        finish_snapshot(&mut host, 0, completed);
        host.next_tick = Some(completed);
        (host, sockets, predictor)
    }

    fn receive_group(socket: &UdpSocket, expected_round: u32) -> Vec<AuthoritativeFrame> {
        let mut bytes = [0; DATAGRAM_LIMIT + 1];
        let (size, _) = socket.recv_from(&mut bytes).unwrap();
        assert!(size <= DATAGRAM_LIMIT);
        let Some(Packet::Direct { round, message, .. }) = Packet::decode(&bytes[..size]) else {
            panic!("expected direct delivery")
        };
        assert_eq!(round, expected_round);
        match message {
            Message::Frame(frame) => vec![frame],
            Message::Frames(frames) => {
                assert!((2..=FRAME_WINDOW as usize).contains(&frames.len()));
                frames
            }
            _ => panic!("expected gameplay frames"),
        }
    }

    #[test]
    fn only_the_lossy_connection_receives_backups_and_only_requested_ticks_are_repaired() {
        let (mut host, [slow, fast], _) = late_snapshot(80);
        let round = host.clients[0].link.round;
        let now = host.next_tick.unwrap();
        let through = 2;
        for missing in [
            vec![],
            vec![0],
            vec![1, 1],
            vec![2, 1],
            vec![80],
            (1..=FRAME_WINDOW as u8 + 1).collect(),
        ] {
            host.client_message(0, Message::MissingFrames { through, missing }, now)
                .unwrap();
        }
        assert_eq!(host.clients[0].through, 1);
        assert!(host.clients[0].backup_until.is_none());
        let missing = vec![1, 9, 68, 79];
        host.client_message(
            0,
            Message::MissingFrames {
                through,
                missing: missing.clone(),
            },
            now,
        )
        .unwrap();
        let expected = missing
            .iter()
            .map(|&offset| {
                host.authority()
                    .unwrap()
                    .frame(through + u64::from(offset))
                    .unwrap()
                    .clone()
            })
            .collect::<Vec<_>>();
        assert_eq!(receive_group(&slow, round), expected);
        host.advance(now).unwrap();
        let latest = host.authority().unwrap().tick();
        let repeated = receive_group(&slow, round);
        assert_eq!(
            repeated,
            host.authority()
                .unwrap()
                .frames_since(latest - FRAME_BACKUPS - 1)
                .cloned()
                .collect::<Vec<_>>()
        );
        assert_eq!(receive_group(&fast, round), &repeated[repeated.len() - 1..]);
        let resumed = now + FRAME_BACKUP_DURATION;
        host.next_tick = Some(resumed);
        host.advance(resumed).unwrap();
        assert_eq!(receive_group(&slow, round), receive_group(&fast, round));
        host.client_message(0, Message::Progress { through }, resumed)
            .unwrap();
        let tail = host.authority().unwrap().tick();
        assert_eq!(
            receive_group(&slow, round),
            [host.authority().unwrap().frame(tail).unwrap().clone()]
        );
        slow.set_nonblocking(true).unwrap();
        assert!(receive(&slow, &mut [0; DATAGRAM_LIMIT + 1])
            .unwrap()
            .is_none());
    }

    #[test]
    fn recovery_packets_split_at_the_wire_limit_and_preserve_every_command() {
        let (host, [slow, _], _) = late_snapshot(FRAME_WINDOW as usize);
        let round = host.clients[0].link.round;
        let mut frames = host
            .authority()
            .unwrap()
            .frames_since(1)
            .cloned()
            .collect::<Vec<_>>();
        for frame in &mut frames {
            frame.commands.push(Command::Join(RosterEntry {
                id: 1,
                name: "X".repeat(MAX_NAME),
                team: 1,
            }));
        }
        host.clients[0]
            .send_frames(&host.socket, host.next_tick.unwrap(), &frames)
            .unwrap();
        let mut delivered = receive_group(&slow, round);
        assert!(delivered.len() < frames.len());
        while delivered.len() < frames.len() {
            delivered.extend(receive_group(&slow, round));
        }
        assert_eq!(delivered, frames);
    }

    #[test]
    fn stalled_split_snapshot_releases_both_slots_and_retries_the_close_on_renewal() {
        let local = SocketAddr::from((Ipv4Addr::LOCALHOST, 0));
        let [owner, pair, survivor, replacement, broker] = std::array::from_fn(|_| {
            let socket = UdpSocket::bind(local).unwrap();
            socket
                .set_read_timeout(Some(Duration::from_secs(2)))
                .unwrap();
            socket
        });
        let mut host = GameHost::bind(
            local,
            "Recovery",
            MatchConfig {
                capacity: 4,
                ..Default::default()
            },
        )
        .unwrap();
        let relay = broker.local_addr().unwrap();
        host.register(relay, "drop").unwrap();
        let start = Instant::now();
        let link = |socket: &UdpSocket, broker, at| {
            Link::new(
                random_token().unwrap(),
                Some(socket.local_addr().unwrap()),
                broker,
                at,
            )
        };
        let pair_link = link(&pair, Some(relay), start);
        let ticket = pair_link.ticket;
        let profiles = |names: &[&str]| names.iter().map(|name| LocalPlayer::new(name)).collect();
        host.admit(link(&owner, None, start), profiles(&["P1"]), None, start)
            .unwrap();
        host.admit(pair_link, profiles(&["P2", "P3"]), None, start)
            .unwrap();
        host.admit(link(&survivor, None, start), profiles(&["P4"]), None, start)
            .unwrap();
        finish_snapshot(&mut host, 0, start);
        finish_snapshot(&mut host, 2, start);
        let canceled = host.clients[1].transfer.as_ref().unwrap().id;
        let timeout = start + SESSION_TIMEOUT;
        for participant in &mut host.clients {
            participant.link.observe(timeout, &Message::Ping(1), false);
        }
        host.poll_at(timeout).unwrap();
        assert!(host.authority().is_none());
        assert_eq!(host.canceled_through, canceled);
        assert_eq!(host.clients.len(), 2);
        assert_eq!(host.clients[1].slot, 1);
        assert_eq!(host.clients[1].players[0].name, "P4");

        let closed = |socket: &UdpSocket, relayed: bool| {
            let mut messages = Vec::new();
            let mut bytes = [0; DATAGRAM_LIMIT + 1];
            socket.set_nonblocking(true).unwrap();
            while let Some((n, _)) = receive(socket, &mut bytes).unwrap() {
                match Packet::decode(&bytes[..n]).unwrap() {
                    Packet::Direct {
                        ticket: id,
                        message: Message::Closed(reason),
                        ..
                    } if !relayed && id == ticket => messages.push(reason),
                    Packet::Relay {
                        ticket: id,
                        message: Message::Closed(reason),
                        ..
                    } if relayed && id == ticket => messages.push(reason),
                    _ => {}
                }
            }
            messages
        };
        for (socket, relayed) in [(&pair, false), (&broker, true)] {
            let notices = closed(socket, relayed);
            assert!(!notices.is_empty());
            assert!(notices
                .iter()
                .all(|text| text.contains("transfer timed out")));
        }
        let offer = Packet::Offer {
            key: host.registration.as_ref().unwrap().key,
            ticket,
            peer: None,
        };
        host.receive_packet(offer, relay, timeout).unwrap();
        for round in [0, 1] {
            host.route(
                relay,
                ticket,
                round,
                Message::Progress { through: 0 },
                true,
                timeout,
            )
            .unwrap();
            assert_eq!(closed(&broker, true), ["Your reservation expired"]);
        }
        host.admit(
            link(&replacement, None, timeout),
            profiles(&["New A", "New B"]),
            None,
            timeout,
        )
        .unwrap();
        assert_eq!(host.clients[2].slot, 2);
        for index in 0..3 {
            finish_snapshot(&mut host, index, timeout);
        }
        host.advance(timeout).unwrap();
        host.advance(host.next_tick.unwrap()).unwrap();
        let first = read_frame(&owner, 0);
        assert_eq!(first.tick, 1);
        assert_eq!(first.inputs.len(), 4);
        assert_eq!(read_frame(&survivor, 0), first);
        assert_eq!(read_frame(&replacement, 0), first);
    }

    #[test]
    fn late_snapshots_catch_up_from_the_same_round_after_both_history_windows() {
        for delay in [HISTORY_TICKS, RECOVERY_TICKS + 48] {
            let (mut host, sockets, mut predictor) = late_snapshot(delay);
            let round = host.clients[0].link.round;
            let completed = host.next_tick.unwrap();
            host.advance(completed).unwrap();
            let current = host.authority().unwrap().tick();
            assert_eq!(read_frame(&sockets[1], round).tick, current);
            assert!(current - predictor.confirmed_tick() > HISTORY_TICKS as u64);
            host.client_message(0, Message::RequestSnapshot { through: 0 }, completed)
                .unwrap();
            assert!(host.clients[0].transfer.is_none());
            let through = predictor.confirmed_tick();
            assert!(host
                .recorded_window(round.wrapping_add(1), through, 1)
                .is_none());
            assert!(host.recorded_window(round, current, 1).is_none());
            if delay <= RECOVERY_TICKS {
                host.replay = None;
            } else {
                assert!(host.recorded_window(round, through, 1).is_some());
                let index = through as usize;
                Arc::make_mut(host.replay.as_mut().unwrap()).frames[index].tick += 1;
                assert!(host.recorded_window(round, through, 1).is_none());
                Arc::make_mut(host.replay.as_mut().unwrap()).frames[index].tick -= 1;
            }
            while predictor.confirmed_tick() < current {
                let through = predictor.confirmed_tick();
                host.client_message(0, Message::Progress { through }, completed)
                    .unwrap();
                assert!(host.clients[0].transfer.is_none());
                let until = current.min(through + TICK_RATE);
                let mut next = through + 1;
                while next <= until {
                    for frame in receive_group(&sockets[0], round) {
                        assert_eq!(frame.tick, next);
                        predictor.receive(frame).unwrap();
                        next += 1;
                    }
                }
                assert_eq!(predictor.confirmed_tick(), until);
            }
            assert_eq!(predictor.confirmed_hash(), host.authority().unwrap().hash());
            assert!(!host.clients[0].catching_up);
            host.client_message(0, Message::Progress { through }, completed)
                .unwrap();
            host.client_message(0, Message::RequestSnapshot { through }, completed)
                .unwrap();
            assert!(host.clients[0].transfer.is_none());
            host.advance(host.next_tick.unwrap()).unwrap();
            assert_eq!(read_frame(&sockets[0], round).tick, current + 1);
        }
    }

    #[test]
    fn late_snapshot_catches_a_moving_host_at_600ms_rtt_after_a_lost_burst() {
        let (mut host, [slow, live], mut predictor) =
            late_snapshot(HISTORY_TICKS + TICK_RATE as usize);
        slow.set_nonblocking(true).unwrap();
        let round = host.clients[0].link.round;
        let one_way = TICK_RATE * 300 / 1000;
        let retry_ticks = (RETRY.as_millis() as u64 * TICK_RATE).div_ceil(1000);
        let mut requests = VecDeque::new();
        let mut replies = VecDeque::new();
        let mut next_retry = 0;
        let mut next_progress = 0;
        let mut lost = 0;
        for step in 0..TICK_RATE * 20 {
            let now = host.next_tick.unwrap();
            host.advance(now).unwrap();
            let tick = host.authority().unwrap().tick();
            assert_eq!(read_frame(&live, round).tick, tick);
            if let Some(&(due, through)) = requests.front() {
                if step == due {
                    requests.pop_front();
                    host.client_message(0, Message::Progress { through }, now)
                        .unwrap();
                    if step == one_way {
                        host.client_message(0, Message::Progress { through }, now)
                            .unwrap();
                    }
                    assert!(host.clients[0].transfer.is_none());
                }
            }
            let mut sent = 0;
            let mut bytes = [0; DATAGRAM_LIMIT + 1];
            while let Some((n, _)) = receive(&slow, &mut bytes).unwrap() {
                let Some(Packet::Direct { message, .. }) = Packet::decode(&bytes[..n]) else {
                    panic!("unexpected recovery packet");
                };
                let group = match message {
                    Message::Frame(frame) => vec![frame],
                    Message::Frames(frames) => frames,
                    _ => panic!("unexpected recovery content"),
                };
                sent += 1;
                if lost < 3 && group[0].tick > FRAME_WINDOW {
                    lost += 1;
                } else {
                    replies.extend(group.into_iter().map(|frame| (step + one_way, frame)));
                }
            }
            assert!(sent <= TICK_RATE.div_ceil(FRAME_WINDOW) + 1);
            while replies.front().is_some_and(|(due, _)| step == *due) {
                let (_, frame) = replies.pop_front().unwrap();
                predictor.receive(frame).unwrap();
            }
            let through = predictor.confirmed_tick();
            if through + one_way == tick && !host.clients[0].catching_up {
                assert_eq!(lost, 3);
                assert!(tick - through < crate::lockstep::MAX_PREDICTION);
                let frame = host.authority().unwrap().frame(through).unwrap();
                assert_eq!(predictor.confirmed_hash(), frame.hash);
                return;
            }
            if through >= next_progress || step >= next_retry {
                requests.push_back((step + one_way, through));
                next_progress = through + FRAME_WINDOW;
                next_retry = step + retry_ticks;
            }
        }
        panic!("client did not catch up to the moving host");
    }

    #[test]
    fn pending_chunks_follow_relay_fallback_and_recovered_direct_route() {
        let endpoint = SocketAddr::from((Ipv4Addr::LOCALHOST, 0));
        let sender = UdpSocket::bind(endpoint).unwrap();
        let peer = UdpSocket::bind(endpoint).unwrap();
        let relay = UdpSocket::bind(endpoint).unwrap();
        let start = Instant::now();
        let ticket = random_token().unwrap();
        let mut link = Link::new(
            ticket,
            Some(peer.local_addr().unwrap()),
            Some(relay.local_addr().unwrap()),
            start,
        );
        link.round = 3;
        let mut bytes = vec![42; 2 * CHUNK_BYTES + 7];
        bytes[..REPLAY_MAGIC.len()].copy_from_slice(REPLAY_MAGIC);
        let mut transfer = Transfer::new(17, 200, bytes.into(), start).unwrap();
        let confirm_route = |link: &mut Link, now| {
            let (
                _,
                Packet::Direct {
                    message: Message::Probe(id),
                    ..
                },
            ) = link.probe(now).unwrap()
            else {
                panic!("expected direct probe")
            };
            link.observe(now, &Message::ProbeAck(id), false);
            assert_eq!(link.route(now), Route::Direct);
        };
        let receive_indices = |socket: &UdpSocket, relayed: bool, count: usize| {
            socket
                .set_read_timeout(Some(Duration::from_secs(2)))
                .unwrap();
            let mut indices = Vec::new();
            let mut buffer = [0; DATAGRAM_LIMIT];
            for _ in 0..count {
                let (length, _) = socket.recv_from(&mut buffer).unwrap();
                let (key, message) = match Packet::decode(&buffer[..length]).unwrap() {
                    Packet::Direct {
                        ticket,
                        round: 3,
                        message,
                    } if !relayed => (ticket, message),
                    Packet::Relay {
                        ticket,
                        round: 3,
                        message,
                    } if relayed => (ticket, message),
                    _ => panic!("unexpected route or round"),
                };
                assert_eq!(key, ticket);
                let Message::ReplayChunk {
                    id: 17,
                    tick: 200,
                    count: 3,
                    index,
                    data,
                } = message
                else {
                    panic!("expected replay chunk")
                };
                assert_eq!(data.len(), if index == 2 { 7 } else { CHUNK_BYTES });
                indices.push(index);
            }
            indices.sort_unstable();
            indices
        };
        confirm_route(&mut link, start);
        transfer.send_pending(&sender, &link, 0, start).unwrap();
        assert_eq!(receive_indices(&peer, false, 3), [0, 1, 2]);
        assert!(!transfer.acknowledge(1, start));
        let fallback = start + DIRECT_TIMEOUT;
        assert_eq!(link.route(fallback), Route::Relay);
        transfer.send_pending(&sender, &link, 0, fallback).unwrap();
        assert_eq!(receive_indices(&relay, true, 2), [0, 2]);
        assert!(!transfer.acknowledge(0, fallback));
        transfer
            .send_pending(&sender, &link, 0, fallback + RETRY)
            .unwrap();
        assert_eq!(receive_indices(&relay, true, 1), [2]);
        let restored = fallback + RETRY * 2;
        confirm_route(&mut link, restored);
        transfer.send_pending(&sender, &link, 0, restored).unwrap();
        assert_eq!(receive_indices(&peer, false, 1), [2]);
        assert!(transfer.acknowledge(2, restored));
    }

    #[test]
    fn stalled_payloads_retry_both_paths_without_extending_the_transfer_timeout() {
        let start = Instant::now();
        let endpoint = SocketAddr::from((Ipv4Addr::LOCALHOST, DEFAULT_PORT));
        let broker = SocketAddr::from((Ipv4Addr::LOCALHOST, BROKER_PORT));
        let mut link = Link::new(random_token().unwrap(), Some(endpoint), Some(broker), start);
        let mut transfer = Transfer::new(1, 0, vec![0; CHUNK_BYTES].into(), start).unwrap();
        for (now, expected) in [
            (start, Route::Direct),
            (start + DIRECT_TIMEOUT, Route::Relay),
            (start + DIRECT_TIMEOUT * 2, Route::Direct),
        ] {
            let (
                _,
                Packet::Direct {
                    message: Message::Probe(id),
                    ..
                },
            ) = link.probe(now).unwrap()
            else {
                panic!("expected direct probe")
            };
            link.observe(now, &Message::ProbeAck(id), false);
            assert_eq!(link.route(now), Route::Direct);
            let route = transfer.path.route(&link, now);
            assert_eq!(route, expected);
            assert_eq!(transfer.next_chunk(now, route), Some(0));
            assert_eq!(transfer.next_chunk(now, route), None);
            assert_eq!(transfer.progress, start);
        }
        assert!(transfer.acknowledge(0, start + DIRECT_TIMEOUT * 2));
    }

    #[test]
    fn out_of_order_acks_open_slots_without_resetting_other_retry_deadlines() {
        let start = Instant::now();
        let count = TRANSFER_WINDOW * 2;
        let bytes = vec![0; CHUNK_BYTES * count - 1].into();
        let mut transfer = Transfer::new(1, 200, bytes, start).unwrap();
        assert_eq!(
            pending(&mut transfer, start),
            (0..TRANSFER_WINDOW).collect::<Vec<_>>()
        );
        let ack_time = start + RETRY / 2;
        for index in (1..TRANSFER_WINDOW).rev() {
            assert!(!transfer.acknowledge(index, ack_time));
        }
        let now = ack_time + Duration::from_millis(1);
        for index in [1, TRANSFER_WINDOW, usize::MAX] {
            assert!(!transfer.acknowledge(index, now));
        }
        assert_eq!(transfer.progress, ack_time);
        assert_eq!(
            pending(&mut transfer, now),
            (TRANSFER_WINDOW..count - 1).collect::<Vec<_>>()
        );
        assert!(pending(&mut transfer, now).is_empty());
        assert_eq!(pending(&mut transfer, start + RETRY), [0]);
        assert!(!transfer.acknowledge(0, start + RETRY));
        assert_eq!(pending(&mut transfer, start + RETRY), [count - 1]);
        assert_eq!(
            pending(&mut transfer, now + RETRY),
            (TRANSFER_WINDOW..count - 1).collect::<Vec<_>>()
        );
        for index in TRANSFER_WINDOW..count - 1 {
            assert!(!transfer.acknowledge(index, now + RETRY));
        }
        assert!(transfer.acknowledge(count - 1, now + RETRY));
        assert!(pending(&mut transfer, start + SESSION_TIMEOUT).is_empty());
    }

    #[test]
    fn a_stalled_chunk_never_delays_the_first_retry_for_a_new_slot() {
        let start = Instant::now();
        let bytes = vec![0; CHUNK_BYTES * (TRANSFER_WINDOW + 1)].into();
        let mut transfer = Transfer::new(1, 200, bytes, start).unwrap();
        assert_eq!(pending(&mut transfer, start).len(), TRANSFER_WINDOW);
        let first_retry = start + RETRY;
        assert_eq!(pending(&mut transfer, first_retry).len(), TRANSFER_WINDOW);
        for index in 1..TRANSFER_WINDOW {
            assert!(!transfer.acknowledge(index, first_retry));
        }
        assert_eq!(pending(&mut transfer, first_retry), [TRANSFER_WINDOW]);
        let second_retry = first_retry + RETRY;
        assert_eq!(pending(&mut transfer, second_retry), [TRANSFER_WINDOW]);
        assert!(!transfer.acknowledge(TRANSFER_WINDOW, second_retry));
        assert_eq!(pending(&mut transfer, second_retry + RETRY), [0]);
        assert!(transfer.acknowledge(0, second_retry + RETRY));
    }

    #[test]
    fn a_large_snapshot_keeps_sending_during_bursts_of_lost_and_reordered_acks() {
        let start = Instant::now();
        let count = 2049;
        let bytes = vec![0; count * CHUNK_BYTES - 17].into();
        let mut transfer = Transfer::new(7, 42_000, bytes, start).unwrap();
        let outage = Duration::from_secs(6);
        let mut attempts = vec![0u32; count];
        let mut complete = false;
        for step in 0..800 {
            let now = start + Duration::from_millis(step * 10);
            let batch = pending(&mut transfer, now);
            assert!(transfer.in_flight.len() <= TRANSFER_WINDOW);
            for index in batch.into_iter().rev() {
                attempts[index] += 1;
                if (index == 0 && now < start + outage) || (index % 7 == 0 && attempts[index] == 1)
                {
                    continue;
                }
                complete = transfer.acknowledge(index, now);
            }
            if step == 590 {
                assert_eq!(transfer.next, count);
                assert_eq!(transfer.in_flight.len(), 1);
                assert!(!complete);
            }
            if complete {
                assert!(now <= start + outage + KEEPALIVE);
                break;
            }
        }
        assert!(complete);
        assert!(RETRY * attempts[0] * 2 < outage);
        for (index, attempts) in attempts.into_iter().enumerate().skip(1) {
            assert_eq!(attempts, if index % 7 == 0 { 2 } else { 1 });
        }
    }

    #[test]
    fn split_controls_survive_a_lost_burst_without_repeating_a_weapon_switch() -> anyhow::Result<()>
    {
        use crate::{FrameInputs, RoundRules, Weapon, WeaponMode};

        let local = SocketAddr::from((Ipv4Addr::LOCALHOST, 0));
        let mut host = GameHost::bind(
            local,
            "Split",
            MatchConfig {
                capacity: 3,
                seed: 2689,
                rules: RoundRules {
                    weapon_mode: WeaponMode::BasicWeapons,
                    ..Default::default()
                },
                ..Default::default()
            },
        )?;
        let start = Instant::now();
        let split = UdpSocket::bind(local)?;
        let remote = UdpSocket::bind(local)?;
        for (socket, names) in [
            (&split, &["First", "Second"][..]),
            (&remote, &["Third"][..]),
        ] {
            socket.set_read_timeout(Some(Duration::from_secs(2)))?;
            let link = Link::new(random_token()?, Some(socket.local_addr()?), None, start);
            host.admit(
                link,
                names.iter().map(|name| LocalPlayer::new(name)).collect(),
                None,
                start,
            )?;
        }
        for index in 0..2 {
            finish_snapshot(&mut host, index, start);
        }
        host.poll_at(start)?;
        host.poll_at(host.next_tick.unwrap())?;
        let first = read_frame(&split, 0);
        assert_eq!(read_frame(&remote, 0), first);
        let initial = host.authority().unwrap().snapshot();
        let mut reference = Authority::from_snapshot(initial.clone())?;
        let mut predicted = Predictor::new(initial)?;
        let resume = 4 + INPUT_BACKUP_TICKS;
        let end = resume + 1;
        let mut delivered = Vec::new();
        for tick in 2..=end {
            for player in 0..2 {
                let held = (3..=resume).contains(&tick);
                let input = InputFrame {
                    player,
                    tick,
                    inputs: FrameInputs {
                        left: player == 0 && tick == 2,
                        next_weapon: player == 0 && held,
                        down: player == 1 && held,
                        shoot: player == 1 && tick == 3,
                        ..Default::default()
                    },
                };
                predicted.predict(input.clone())?;
                reference.submit(input.clone())?;
                if !(4..resume).contains(&tick) {
                    delivered.push(input);
                }
            }
        }
        predicted.advance_to(end)?;
        let ticket = host.clients[0].link.ticket;
        let destination = host.local_addr()?;
        let send_inputs = |inputs| {
            send(
                &split,
                destination,
                &Packet::Direct {
                    ticket,
                    round: 0,
                    message: Message::Inputs(inputs),
                },
            )
        };
        delivered.reverse();
        send_inputs(delivered.clone())?;
        send_inputs(delivered)?;
        let mut late = false;
        for step in 2..=end + TICK_RATE {
            host.poll_at(start + host.config.tick_duration() * step as u32)?;
            let tick = host.authority().unwrap().tick();
            if tick >= 4 && !late {
                late = true;
                send_inputs(vec![InputFrame {
                    player: 0,
                    tick: 4,
                    inputs: FrameInputs::default(),
                }])?;
            }
            if tick >= end {
                break;
            }
        }
        assert!(late);
        assert!(host.authority().unwrap().tick() >= end);
        for tick in 2..=end {
            let frame = read_frame(&split, 0);
            assert_eq!(frame, read_frame(&remote, 0));
            assert_eq!(frame, reference.advance()?, "tick {tick}");
            predicted.receive(frame)?;
        }
        let holder = reference.simulation().player(0).unwrap();
        assert!(holder.holds_shotgun);
        assert_eq!(holder.weapon, Weapon::Pistol);
        assert_eq!(predicted.rollbacks(), 0);
        assert_eq!(predicted.confirmed_hash(), reference.hash());
        assert_eq!(
            host.replay.as_ref().unwrap().verify()?,
            host.authority().unwrap().snapshot()
        );
        Ok(())
    }
}
