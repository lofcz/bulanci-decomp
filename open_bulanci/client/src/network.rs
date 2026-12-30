use bulanci_core::engine::{EngineSimulation, TICK_RATE};
use bulanci_core::levels::LevelSource;
use bulanci_core::lockstep::{
    AuthoritativeFrame, Command, InputFrame, MatchConfig, Phase, Predictor, Snapshot,
    HISTORY_TICKS, MAX_ADAPTIVE_DELAY, MAX_FRAME_GAP, MAX_INPUT_LEAD, MAX_PLAYERS,
};
use bulanci_core::replay::{Replay, REPLAY_TAIL_MAGIC};
use bulanci_core::transport::{
    invalid, valid_chat, valid_room, valid_text, validate_players, HostedGame, Link, Message,
    Packet, Token, CHAT_QUEUE, CHUNK_BYTES, DATAGRAM_LIMIT, FRAME_WINDOW, INPUT_BACKUP_TICKS,
    KEEPALIVE, LEASE_REFRESH, MAX_CHUNKS, MAX_INPUTS, MAX_NAME, MAX_REPLAY_CHUNKS, RETRY,
    SESSION_TIMEOUT, TRANSFER_WINDOW,
};
#[cfg(not(target_arch = "wasm32"))]
use bulanci_core::transport::{random_token, receive, send, GameHost};
pub use bulanci_core::transport::{LocalPlayer, Route, AUTO_COLOR, BROKER_PORT, DEFAULT_PORT};
use bulanci_core::FrameInputs;
use std::collections::{BTreeMap, VecDeque};
use std::io;
#[cfg(not(target_arch = "wasm32"))]
use std::net::{IpAddr, SocketAddrV6, UdpSocket};
use std::net::{Ipv4Addr, Ipv6Addr, SocketAddr};
use std::time::Duration;
#[cfg(not(target_arch = "wasm32"))]
use std::time::Instant;
#[cfg(target_arch = "wasm32")]
use web_time::Instant;

#[cfg(target_arch = "wasm32")]
use browser::{random_token, receive, BrowserSocket as Socket};
#[cfg(target_arch = "wasm32")]
fn send(socket: &Socket, _: SocketAddr, packet: &Packet) -> io::Result<()> {
    browser::send(socket, packet)
}
#[cfg(not(target_arch = "wasm32"))]
type Socket = UdpSocket;

#[derive(Debug)]
pub enum NetworkEvent {
    Lobby {
        players: Vec<String>,
        capacity: u8,
    },
    Started {
        slot: u8,
        config: MatchConfig,
        players: Vec<String>,
        snapshot: Snapshot,
    },
    Frame(AuthoritativeFrame),
    Snapshot(Snapshot),
    Replay(Replay),
    ReplayUnavailable,
    Chat {
        slot: u8,
        sender: String,
        text: String,
    },
    Disconnected(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LanGame {
    pub instance: Token,
    pub addr: SocketAddr,
    pub name: String,
    pub players: u8,
    pub capacity: u8,
    pub map_key: u32,
    pub config: MatchConfig,
    pub roster: Vec<LocalPlayer>,
}

#[derive(Clone, Copy, Debug)]
pub struct NetworkStats {
    pub route: Route,
    pub rtt_ms: u32,
    pub jitter_ms: u32,
    pub input_delay: u8,
}

#[derive(Default)]
struct Latency {
    sequence: u32,
    last_poll: Option<Instant>,
    next_ping: Option<Instant>,
    pending: VecDeque<(u32, Instant)>,
    samples: VecDeque<u32>,
    jitter_ms: u32,
}

const INPUT_TRIM_INTERVAL: u64 = TICK_RATE / 10;
const PING_INTERVAL: Duration = Duration::from_millis(250);
const RTT_WINDOW: usize = 8;
const FAST_ROUTE_SAMPLES: usize = 3;

impl Latency {
    fn poll_ping(&mut self, now: Instant) -> Option<Message> {
        self.last_poll = Some(now);
        if self.next_ping.is_some_and(|deadline| now < deadline) {
            return None;
        }
        self.next_ping = Some(now + PING_INTERVAL);
        self.sequence = self.sequence.wrapping_add(1);
        self.pending.push_back((self.sequence, now));
        if self.pending.len() > 16 {
            self.pending.pop_front();
        }
        Some(Message::Ping(self.sequence))
    }

    fn pong(&mut self, id: u32, now: Instant) {
        let Some(index) = self.pending.iter().position(|(seq, _)| *seq == id) else {
            return;
        };
        let (_, sent) = self.pending.remove(index).unwrap();
        if self
            .last_poll
            .is_some_and(|last| now.duration_since(last) >= PING_INTERVAL)
        {
            return;
        }
        let ms = now.duration_since(sent).as_millis().min(4000) as u32;
        let faster =
            |old: u32, new: u32| old.saturating_sub(new) > PING_INTERVAL.as_millis() as u32;
        if let Some(&last) = self.samples.back() {
            if self.samples.iter().all(|&old| faster(old, ms)) {
                self.pending.drain(..index);
            } else {
                self.jitter_ms = (self.jitter_ms * 3 + last.abs_diff(ms) + 1) / 4;
            }
        }
        self.samples.push_back(ms);
        if self.samples.len() > RTT_WINDOW {
            self.samples.pop_front();
        }
        let split = self.samples.len().saturating_sub(FAST_ROUTE_SAMPLES);
        if split > 0 {
            let peak = *self.samples.range(split..).max().unwrap();
            if self.samples.range(..split).all(|&old| faster(old, peak)) {
                self.samples.drain(..split);
                self.jitter_ms = peak - *self.samples.iter().min().unwrap();
            }
        }
    }

    fn worst_rtt_ms(&self) -> u32 {
        self.samples.iter().copied().max().unwrap_or_default()
    }

    fn delay(&self, minimum: u8) -> u64 {
        Self::budget(minimum, self.worst_rtt_ms() + self.jitter_ms)
    }

    fn budget(minimum: u8, transit_ms: u32) -> u64 {
        let ticks = (u64::from(transit_ms) * TICK_RATE).div_ceil(1000);
        let retries = (ticks / (TICK_RATE / 10)).min(INPUT_BACKUP_TICKS);
        (ticks + 1 + retries)
            .max(u64::from(minimum))
            .min(MAX_ADAPTIVE_DELAY)
    }

    fn arrival_ticks(&self) -> u64 {
        u64::from(self.worst_rtt_ms()) * TICK_RATE / 1000
    }
}

#[cfg(target_arch = "wasm32")]
pub struct LanBrowser;

#[cfg(not(target_arch = "wasm32"))]
struct LanListing {
    queried: Instant,
    sequence: u64,
    accepting: bool,
    game: LanGame,
}

#[cfg(not(target_arch = "wasm32"))]
pub(crate) struct LanProbe {
    pub(crate) socket: UdpSocket,
    pub(crate) ipv6: bool,
}

#[cfg(not(target_arch = "wasm32"))]
impl LanProbe {
    pub(crate) fn new(destination: SocketAddr) -> io::Result<Self> {
        let socket = bind_local(wildcard(destination))?;
        if destination.is_ipv4() {
            socket.set_broadcast(true)?;
        }
        Ok(Self {
            socket,
            ipv6: destination.is_ipv6(),
        })
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub struct LanBrowser {
    probes: Vec<LanProbe>,
    destinations: Vec<SocketAddr>,
    discovery_port: Option<u16>,
    queries: VecDeque<(Token, Instant)>,
    next_query: Instant,
    games: BTreeMap<Token, LanListing>,
}

#[cfg(not(target_arch = "wasm32"))]
fn lan_interfaces() -> Option<impl Iterator<Item = if_addrs::Interface>> {
    Some(
        if_addrs::get_if_addrs()
            .ok()?
            .into_iter()
            .filter(|interface| interface.is_oper_up() && !interface.is_p2p()),
    )
}

#[cfg(not(target_arch = "wasm32"))]
fn lan_bind_ip(addresses: impl IntoIterator<Item = IpAddr>) -> IpAddr {
    let mut bind = Ipv4Addr::UNSPECIFIED.into();
    for ip in addresses {
        if ip.is_loopback() || ip.is_unspecified() {
            continue;
        }
        if ip.is_ipv4() {
            return Ipv4Addr::UNSPECIFIED.into();
        }
        bind = Ipv6Addr::UNSPECIFIED.into();
    }
    bind
}

#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn lan_host_ip() -> IpAddr {
    lan_bind_ip(
        lan_interfaces()
            .into_iter()
            .flatten()
            .map(|interface| interface.ip()),
    )
}

#[cfg(all(test, not(target_arch = "wasm32")))]
#[test]
fn a_lan_host_uses_ipv6_when_ipv4_only_has_loopback() {
    assert!(lan_host_ip().is_unspecified());
    let local = IpAddr::V4(Ipv4Addr::LOCALHOST);
    let v4 = IpAddr::V4(Ipv4Addr::new(192, 0, 2, 1));
    let v6 = IpAddr::V6("fe80::a".parse().unwrap());
    assert_eq!(lan_bind_ip([local, v6]), IpAddr::V6(Ipv6Addr::UNSPECIFIED));
    for ips in [[v4, v6], [v6, v4], [local, IpAddr::V6(Ipv6Addr::LOCALHOST)]] {
        assert_eq!(lan_bind_ip(ips), IpAddr::V4(Ipv4Addr::UNSPECIFIED));
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn lan_destinations(
    port: u16,
    subnets: impl IntoIterator<Item = (Ipv4Addr, u8)>,
    interfaces: impl IntoIterator<Item = u32>,
) -> Vec<SocketAddr> {
    let mut destinations = vec![
        (Ipv4Addr::LOCALHOST, port).into(),
        (Ipv4Addr::BROADCAST, port).into(),
    ];
    for (ip, prefix) in subnets {
        if ip.is_loopback() || ip.is_unspecified() || !(1..=30).contains(&prefix) {
            continue;
        }
        let broadcast = Ipv4Addr::from(u32::from(ip) | (u32::MAX >> prefix));
        let addr = (broadcast, port).into();
        if !destinations.contains(&addr) {
            destinations.push(addr);
        }
    }
    destinations.push((Ipv6Addr::LOCALHOST, port).into());
    let all_nodes = Ipv6Addr::new(0xff02, 0, 0, 0, 0, 0, 0, 1);
    for index in interfaces {
        let addr = SocketAddr::V6(SocketAddrV6::new(all_nodes, port, 0, index));
        if index != 0 && !destinations.contains(&addr) {
            destinations.push(addr);
        }
    }
    destinations
}

#[cfg(all(test, not(target_arch = "wasm32")))]
#[test]
fn discovery_probes_each_connected_subnet_without_relying_on_a_default_gateway() {
    let subnets = [
        (Ipv4Addr::LOCALHOST, 8),
        (Ipv4Addr::new(192, 0, 2, 1), 24),
        (Ipv4Addr::new(192, 0, 2, 2), 24),
        (Ipv4Addr::new(10, 123, 34, 5), 20),
        (Ipv4Addr::new(169, 254, 2, 3), 16),
        (Ipv4Addr::new(198, 51, 100, 8), 31),
        (Ipv4Addr::new(198, 51, 100, 10), 32),
    ];
    let expected = [
        Ipv4Addr::LOCALHOST,
        Ipv4Addr::BROADCAST,
        Ipv4Addr::new(192, 0, 2, 255),
        Ipv4Addr::new(10, 123, 47, 255),
        Ipv4Addr::new(169, 254, 255, 255),
    ];
    let mut expected = expected
        .map(|ip| SocketAddr::from((ip, DEFAULT_PORT)))
        .to_vec();
    expected.push((Ipv6Addr::LOCALHOST, DEFAULT_PORT).into());
    expected.push(format!("[ff02::1%4]:{DEFAULT_PORT}").parse().unwrap());
    expected.push(format!("[ff02::1%9]:{DEFAULT_PORT}").parse().unwrap());
    assert_eq!(
        lan_destinations(DEFAULT_PORT, subnets, [4, 4, 0, 9]),
        expected
    );
    let port = DEFAULT_PORT + 1;
    let probes = LanBrowser::destinations(port);
    assert!(probes.iter().all(|addr| addr.port() == port));
    for fallback in lan_destinations(port, [], []) {
        assert!(probes.contains(&fallback));
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
#[test]
fn dual_stack_discovery_refreshes_rooms_independently_and_joins_the_ipv6_session() -> io::Result<()>
{
    if UdpSocket::bind((Ipv6Addr::LOCALHOST, 0)).is_err() {
        return Ok(());
    }
    let mut first = GameHost::bind(
        (Ipv4Addr::LOCALHOST, 0).into(),
        "First",
        MatchConfig::default(),
    )?;
    let mut second = GameHost::bind(
        (Ipv6Addr::LOCALHOST, 0).into(),
        "Second",
        MatchConfig::default(),
    )?;
    let v4 = first.local_addr()?;
    let v6 = second.local_addr()?;
    let mut browser = LanBrowser::with_destinations(vec![v4, v6])?;
    let start = Instant::now();
    for step in 0..=4 {
        let now = start + Duration::from_secs(step);
        let both = step == 0 || step == 4;
        browser.poll_with(now, |_| unreachable!())?;
        let deadline = Instant::now() + Duration::from_secs(2);
        let games = loop {
            first.poll()?;
            if both {
                second.poll()?;
            }
            let games = browser.poll_with(now, |_| unreachable!())?;
            let updated = |addr| {
                browser
                    .games
                    .values()
                    .any(|entry| entry.game.addr == addr && entry.queried == now)
            };
            if updated(v4) && (!both || updated(v6)) {
                break games;
            }
            assert!(Instant::now() < deadline, "missing refresh at step {step}");
            std::thread::yield_now();
        };
        assert!(games.iter().any(|g| g.addr == v4 && g.name == "First"));
        assert_eq!(
            games.iter().any(|g| g.addr == v6 && g.name == "Second"),
            step != 3
        );
    }
    let listing = browser.games.values().find(|e| e.game.addr == v6).unwrap();
    let address = socket_literal(&listing.game.addr.to_string(), DEFAULT_PORT).unwrap();
    let mut guest = NetworkClient::join_lan_session(
        address,
        listing.game.instance,
        &[LocalPlayer::new("Guest")],
    )?;
    let deadline = Instant::now() + Duration::from_secs(2);
    while !second.has_players() {
        second.poll()?;
        guest.poll()?;
        assert!(Instant::now() < deadline, "IPv6 admission stalled");
        std::thread::yield_now();
    }
    assert_eq!(second.roster()[0].name, "Guest");
    assert!(!first.has_players());
    Ok(())
}

#[cfg(all(test, not(target_arch = "wasm32")))]
#[test]
fn lan_discovery_tracks_adapter_changes_and_keeps_fixed_destinations() {
    let first = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let second = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let instance = random_token().unwrap();
    let advertise = |socket: &UdpSocket, sequence| {
        socket
            .set_read_timeout(Some(Duration::from_secs(2)))
            .unwrap();
        let mut bytes = [0; DATAGRAM_LIMIT];
        let (n, to) = socket.recv_from(&mut bytes).unwrap();
        let Some(Packet::Discover { query }) = Packet::decode(&bytes[..n]) else {
            panic!("expected discovery query");
        };
        send(
            socket,
            to,
            &Packet::Advertise {
                query,
                instance,
                sequence,
                accepting: true,
                name: "Arena".into(),
                roster: Vec::new(),
                config: MatchConfig {
                    networked: true,
                    ..Default::default()
                },
            },
        )
        .unwrap();
    };
    let mut browser = LanBrowser::with_destinations(vec![first.local_addr().unwrap()]).unwrap();
    browser.discovery_port = Some(DEFAULT_PORT);
    let ipv6 = UdpSocket::bind((Ipv6Addr::LOCALHOST, 0)).ok();
    let mut adapters = vec![&first, &second, &second];
    if let Some(ipv6) = &ipv6 {
        adapters.extend([ipv6, &first]);
    }
    let start = Instant::now();
    for (step, socket) in adapters.into_iter().enumerate() {
        let now = start + Duration::from_secs(step as u64);
        let address = socket.local_addr().unwrap();
        browser
            .poll_with(now, |port| {
                assert_eq!(port, DEFAULT_PORT);
                (step != 2).then_some(vec![address])
            })
            .unwrap();
        advertise(socket, step as u64 + 1);
        let games = browser
            .poll_with(now, |_| panic!("unexpected adapter scan"))
            .unwrap();
        assert_eq!(games.len(), 1);
        assert_eq!(games[0].instance, instance);
        assert_eq!(games[0].addr, address);
    }
    let address = first.local_addr().unwrap();
    let mut fixed = LanBrowser::with_destinations(vec![address]).unwrap();
    let now = Instant::now();
    fixed
        .poll_with(now, |_| panic!("unexpected adapter scan"))
        .unwrap();
    advertise(&first, 1);
    assert_eq!(fixed.poll().unwrap()[0].addr, address);
}

impl LanBrowser {
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn destinations(port: u16) -> Vec<SocketAddr> {
        Self::connected_destinations(port).unwrap_or_else(|| lan_destinations(port, [], []))
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn new(port: u16) -> io::Result<Self> {
        let mut browser = Self::with_destinations(lan_destinations(port, [], []))?;
        browser.discovery_port = Some(port);
        Ok(browser)
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn connected_destinations(port: u16) -> Option<Vec<SocketAddr>> {
        let mut subnets = Vec::new();
        let mut interfaces = Vec::new();
        for interface in lan_interfaces()? {
            match interface.addr {
                if_addrs::IfAddr::V4(addr) => subnets.push((addr.ip, addr.prefixlen)),
                if_addrs::IfAddr::V6(addr) => {
                    if !addr.ip.is_loopback() && !addr.ip.is_unspecified() {
                        interfaces.extend(interface.index);
                    }
                }
            }
        }
        Some(lan_destinations(port, subnets, interfaces))
    }

    #[cfg(target_arch = "wasm32")]
    pub fn new(_: u16) -> io::Result<Self> {
        Self::with_destinations(Vec::new())
    }

    #[cfg(target_arch = "wasm32")]
    pub fn with_destinations(_: Vec<SocketAddr>) -> io::Result<Self> {
        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "Use a WebSocket server address in the browser",
        ))
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn with_destinations(destinations: Vec<SocketAddr>) -> io::Result<Self> {
        let mut browser = Self {
            probes: Vec::new(),
            destinations,
            discovery_port: None,
            queries: VecDeque::new(),
            next_query: Instant::now(),
            games: BTreeMap::new(),
        };
        browser.open_probes()?;
        Ok(browser)
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn open_probes(&mut self) -> io::Result<()> {
        let mut unavailable = None;
        for ipv6 in [false, true] {
            if self.probes.iter().any(|probe| probe.ipv6 == ipv6) {
                continue;
            }
            if let Some(&addr) = self.destinations.iter().find(|addr| addr.is_ipv6() == ipv6) {
                match LanProbe::new(addr) {
                    Ok(probe) => self.probes.push(probe),
                    Err(error) => unavailable = Some(error),
                }
            }
        }
        if self.probes.is_empty() {
            return Err(unavailable.unwrap_or_else(|| invalid("no discovery destinations")));
        }
        Ok(())
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn poll(&mut self) -> io::Result<Vec<LanGame>> {
        self.poll_with(Instant::now(), Self::connected_destinations)
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn poll_with(
        &mut self,
        now: Instant,
        connected: impl FnOnce(u16) -> Option<Vec<SocketAddr>>,
    ) -> io::Result<Vec<LanGame>> {
        const REFRESH: Duration = Duration::from_secs(1);
        const EXPIRY: Duration = Duration::from_secs(3);
        self.queries
            .retain(|(_, sent)| now.duration_since(*sent) < EXPIRY);
        self.games
            .retain(|_, entry| now.duration_since(entry.queried) < EXPIRY);
        let mut bytes = [0; DATAGRAM_LIMIT + 1];
        for probe in &self.probes {
            for _ in 0..64 {
                let Some((n, addr)) = receive(&probe.socket, &mut bytes)? else {
                    break;
                };
                if let Some(Packet::Advertise {
                    query,
                    instance,
                    sequence,
                    accepting,
                    name,
                    roster,
                    config,
                }) = Packet::decode(&bytes[..n])
                {
                    let Some(&(_, queried)) = self.queries.iter().find(|(id, _)| *id == query)
                    else {
                        continue;
                    };
                    if self
                        .games
                        .get(&instance)
                        .is_some_and(|entry| entry.queried > queried || entry.sequence >= sequence)
                        || self.games.values().any(|entry| {
                            entry.game.addr == addr
                                && entry.game.instance != instance
                                && entry.queried >= queried
                        })
                    {
                        continue;
                    }
                    if valid_text(&name, MAX_NAME)
                        && roster.len() <= config.capacity as usize
                        && roster
                            .iter()
                            .all(|p| valid_text(&p.name, MAX_NAME) && p.color < 8)
                        && (2..=4).contains(&config.capacity)
                        && config.networked
                        && config.validate().is_ok()
                    {
                        let game = LanGame {
                            instance,
                            addr,
                            name,
                            players: roster.len() as u8,
                            capacity: config.capacity,
                            map_key: config.map_key,
                            config,
                            roster,
                        };
                        self.games.retain(|_, entry| entry.game.addr != addr);
                        self.games.insert(
                            instance,
                            LanListing {
                                queried,
                                sequence,
                                accepting: accepting && game.players < game.capacity,
                                game,
                            },
                        );
                    }
                }
            }
        }
        if now >= self.next_query {
            if let Some(destinations) = self.discovery_port.and_then(connected) {
                if self.destinations != destinations {
                    self.destinations = destinations;
                    self.open_probes()?;
                }
            }
            let query = random_token()?;
            self.queries.push_back((query, now));
            self.next_query = now + REFRESH;
            let mut sent = false;
            let mut failure = None;
            for probe in &self.probes {
                for &addr in self
                    .destinations
                    .iter()
                    .filter(|addr| addr.is_ipv6() == probe.ipv6)
                {
                    match send(&probe.socket, addr, &Packet::Discover { query }) {
                        Ok(()) => sent = true,
                        Err(error) => failure = Some(error),
                    }
                }
            }
            if !sent {
                if let Some(error) = failure {
                    return Err(error);
                }
            }
        }
        Ok(self
            .games
            .values()
            .filter(|entry| entry.accepting)
            .map(|entry| entry.game.clone())
            .collect())
    }

    #[cfg(target_arch = "wasm32")]
    pub fn poll(&mut self) -> io::Result<Vec<LanGame>> {
        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "Use a WebSocket server address in the browser",
        ))
    }
}

pub(crate) fn socket_literal(address: &str, port: u16) -> Option<SocketAddr> {
    if let Ok(socket) = address.parse() {
        return Some(socket);
    }
    if let Ok(ip) = address.parse() {
        return Some(SocketAddr::new(ip, port));
    }
    let host = address
        .strip_prefix('[')
        .and_then(|host| host.strip_suffix(']'))
        .unwrap_or(address);
    if !host.contains(':') {
        return None;
    }
    format!("[{host}]:{port}").parse().ok()
}

fn wildcard(address: SocketAddr) -> SocketAddr {
    if address.is_ipv4() {
        (Ipv4Addr::UNSPECIFIED, 0).into()
    } else {
        (Ipv6Addr::UNSPECIFIED, 0).into()
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn bind_local(mut endpoint: SocketAddr) -> io::Result<UdpSocket> {
    endpoint.set_port(0);
    let socket = UdpSocket::bind(endpoint)?;
    socket.set_nonblocking(true)?;
    Ok(socket)
}

fn connect_socket(server: SocketAddr) -> io::Result<Socket> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        bind_local(wildcard(server))
    }
    #[cfg(target_arch = "wasm32")]
    {
        Socket::new(server, None, DATAGRAM_LIMIT)
    }
}

struct Rendezvous {
    addr: SocketAddr,
    room: String,
    key: Token,
    refresh: Instant,
    sequence: u64,
    relay_only: bool,
    stalled: Option<(u32, u64)>,
    relay_until: Option<Instant>,
    upload: Option<Vec<u8>>,
}

impl Rendezvous {
    fn prefer_relay(&self, now: Instant) -> bool {
        self.relay_only || self.relay_until.is_some_and(|until| now < until)
    }

    fn retry_frames(&mut self, now: Instant, link: &Link, through: u64) {
        if self.prefer_relay(now) || link.route(now) != Route::Direct {
            return;
        }
        let progress = (link.round, through);
        if self.stalled.replace(progress) == Some(progress) {
            self.stalled = None;
            self.relay_until = Some(now + LEASE_REFRESH);
            self.refresh = now;
        }
    }
}

struct Incoming {
    id: u32,
    tick: u64,
    slot: Option<u8>,
    parts: Vec<Option<Vec<u8>>>,
    missing: usize,
}

struct ReplayRequest {
    retry: Instant,
    deadline: Instant,
    prefix: Option<Box<Replay>>,
}

impl ReplayRequest {
    fn new(now: Instant) -> Self {
        Self {
            retry: now + KEEPALIVE,
            deadline: now + SESSION_TIMEOUT,
            prefix: None,
        }
    }

    fn message(&self) -> Message {
        if let Some(prefix) = &self.prefix {
            let (through, hash) = prefix.cursor();
            Message::RequestReplaySince { through, hash }
        } else {
            Message::RequestReplay
        }
    }
}

#[path = "network/lobby.rs"]
mod lobby;

#[path = "network/clock.rs"]
pub(crate) mod clock;

#[derive(Clone, Copy)]
enum RoundEnd {
    Open,
    Requested(Instant),
    Confirmed,
}

pub struct NetworkClient {
    lobby: lobby::Lobby,
    lobby_sequence: u64,
    socket: Socket,
    #[cfg(not(target_arch = "wasm32"))]
    host: Option<GameHost>,
    link: Option<Link>,
    rendezvous: Option<Rendezvous>,
    profiles: Vec<LocalPlayer>,
    slots: Vec<u8>,
    roster: Vec<LocalPlayer>,
    first_local: usize,
    config: Option<MatchConfig>,
    expected: Option<MatchConfig>,
    expected_session: Option<Token>,
    admission: Option<Token>,
    recovering: bool,
    #[cfg(target_arch = "wasm32")]
    socket_recovery: browser_flow::Recovery,
    opened: Instant,
    next_send: Instant,
    report_progress_through_tick: u64,
    frame_retries: BTreeMap<u64, Instant>,
    next_sync: Option<Instant>,
    closed: bool,
    playing: bool,
    live: bool,
    initial: Option<Snapshot>,
    incoming: Option<Incoming>,
    completed: u32,
    replay_request: Option<ReplayRequest>,
    history: Option<Incoming>,
    history_completed: u32,
    through: u64,
    high_water: u64,
    frames: BTreeMap<u64, AuthoritativeFrame>,
    inputs: Vec<InputFrame>,
    retry_inputs: Instant,
    last_input_tick: u64,
    trim_input_at: Option<u64>,
    last_controls: [Option<InputFrame>; MAX_PLAYERS as usize],
    latency: Latency,
    clock: clock::ServerClock,
    deadlines: clock::InputDeadlines,
    chat_sequence: u32,
    pending_chat: VecDeque<(u32, u8, String)>,
    retry_chat: Instant,
    last_chat: u32,
    pause_sequence: u32,
    pending_pause: Option<(bool, Instant)>,
    round_end: RoundEnd,
    bonus_sequence: u32,
    pending_keys: Vec<u8>,
    retry_keys: Instant,
    next_ready: Option<Instant>,
    rematch_status: Option<(u8, u8)>,
}

impl NetworkClient {
    fn new(socket: Socket, profiles: &[LocalPlayer]) -> io::Result<Self> {
        validate_players(profiles)?;
        let now = Instant::now();
        Ok(Self {
            socket,
            #[cfg(not(target_arch = "wasm32"))]
            host: None,
            link: None,
            rendezvous: None,
            lobby: lobby::Lobby::default(),
            lobby_sequence: 0,
            profiles: profiles.into(),
            slots: Vec::new(),
            roster: Vec::new(),
            first_local: 0,
            config: None,
            expected: None,
            expected_session: None,
            admission: None,
            recovering: false,
            #[cfg(target_arch = "wasm32")]
            socket_recovery: browser_flow::Recovery::default(),
            opened: now,
            next_send: now,
            report_progress_through_tick: 0,
            frame_retries: BTreeMap::new(),
            next_sync: None,
            closed: false,
            playing: false,
            live: false,
            initial: None,
            incoming: None,
            completed: 0,
            replay_request: None,
            history: None,
            history_completed: 0,
            through: 0,
            high_water: 0,
            frames: BTreeMap::new(),
            inputs: Vec::new(),
            retry_inputs: now,
            last_input_tick: 0,
            trim_input_at: None,
            last_controls: std::array::from_fn(|_| None),
            latency: Latency::default(),
            clock: clock::ServerClock::default(),
            deadlines: clock::InputDeadlines::default(),
            chat_sequence: 0,
            pending_chat: VecDeque::new(),
            retry_chat: now,
            last_chat: 0,
            pause_sequence: 0,
            pending_pause: None,
            round_end: RoundEnd::Open,
            bonus_sequence: 0,
            pending_keys: Vec::new(),
            retry_keys: now,
            next_ready: None,
            rematch_status: None,
        })
    }

    pub fn join(server: SocketAddr, name: &str) -> io::Result<Self> {
        Self::join_local(server, &[LocalPlayer::new(name)])
    }

    pub fn join_local(server: SocketAddr, locals: &[LocalPlayer]) -> io::Result<Self> {
        Self::connect(connect_socket(server)?, server, locals, None, false)
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn join_lan_session(
        server: SocketAddr,
        instance: Token,
        locals: &[LocalPlayer],
    ) -> io::Result<Self> {
        let mut client = Self::join_local(server, locals)?;
        client.expected_session = Some(instance);
        Ok(client)
    }

    pub fn host(bind: SocketAddr, name: &str, config: MatchConfig) -> io::Result<Self> {
        Self::host_local(bind, &[LocalPlayer::new(name)], config)
    }

    pub fn host_local(
        bind: SocketAddr,
        locals: &[LocalPlayer],
        config: MatchConfig,
    ) -> io::Result<Self> {
        Self::open_host(bind, locals, config, None, None)
    }

    pub fn host_source(
        bind: SocketAddr,
        locals: &[LocalPlayer],
        config: MatchConfig,
        source: LevelSource,
    ) -> io::Result<Self> {
        Self::open_host(bind, locals, config, Some(source), None)
    }

    pub fn broker_host(
        broker: SocketAddr,
        room: &str,
        name: &str,
        config: MatchConfig,
    ) -> io::Result<Self> {
        Self::broker_host_local(broker, room, &[LocalPlayer::new(name)], config)
    }

    pub fn broker_host_local(
        broker: SocketAddr,
        room: &str,
        locals: &[LocalPlayer],
        config: MatchConfig,
    ) -> io::Result<Self> {
        Self::open_host(wildcard(broker), locals, config, None, Some((broker, room)))
    }

    pub fn broker_host_source(
        broker: SocketAddr,
        room: &str,
        locals: &[LocalPlayer],
        config: MatchConfig,
        source: LevelSource,
    ) -> io::Result<Self> {
        Self::open_host(
            wildcard(broker),
            locals,
            config,
            Some(source),
            Some((broker, room)),
        )
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn host_lan_source(
        bind: SocketAddr,
        locals: &[LocalPlayer],
        config: MatchConfig,
        source: LevelSource,
    ) -> io::Result<Self> {
        validate_players(locals)?;
        let host = GameHost::lan(bind, &locals[0].name, config, source)?;
        Self::attach_host(host, bind, locals, None)
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn open_host(
        bind: SocketAddr,
        locals: &[LocalPlayer],
        config: MatchConfig,
        source: Option<LevelSource>,
        broker: Option<(SocketAddr, &str)>,
    ) -> io::Result<Self> {
        validate_players(locals)?;
        let host = GameHost::with_source(bind, &locals[0].name, config, source)?;
        Self::attach_host(host, bind, locals, broker)
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn attach_host(
        mut host: GameHost,
        bind: SocketAddr,
        locals: &[LocalPlayer],
        broker: Option<(SocketAddr, &str)>,
    ) -> io::Result<Self> {
        let mut server = host.local_addr()?;
        if server.ip().is_unspecified() {
            server.set_ip(if bind.is_ipv4() {
                Ipv4Addr::LOCALHOST.into()
            } else {
                Ipv6Addr::LOCALHOST.into()
            });
        }
        let mut client = Self::new(bind_local(server)?, locals)?;
        let ticket = random_token()?;
        host.seat_host(client.socket.local_addr()?, ticket, locals)?;
        if let Some((addr, room)) = broker {
            host.register(addr, room)?;
        }
        client.link = Some(Link::new(ticket, Some(server), None, Instant::now()));
        client.host = Some(host);
        Ok(client)
    }

    #[cfg(target_arch = "wasm32")]
    fn open_host(
        _: SocketAddr,
        _: &[LocalPlayer],
        _: MatchConfig,
        _: Option<LevelSource>,
        _: Option<(SocketAddr, &str)>,
    ) -> io::Result<Self> {
        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "Use a dedicated host for a browser game",
        ))
    }

    pub fn broker_join(broker: SocketAddr, room: &str, name: &str) -> io::Result<Self> {
        Self::broker_join_local(broker, room, &[LocalPlayer::new(name)])
    }

    pub fn broker_join_local(
        broker: SocketAddr,
        room: &str,
        locals: &[LocalPlayer],
    ) -> io::Result<Self> {
        Self::rendezvous(broker, room, locals, cfg!(target_arch = "wasm32"))
    }

    pub fn rendezvous(
        broker: SocketAddr,
        room: &str,
        locals: &[LocalPlayer],
        relay_only: bool,
    ) -> io::Result<Self> {
        Self::connect(
            connect_socket(broker)?,
            broker,
            locals,
            Some(room),
            relay_only,
        )
    }

    pub fn hosted_room(
        broker: SocketAddr,
        room: &str,
        locals: &[LocalPlayer],
        config: MatchConfig,
        source: LevelSource,
    ) -> io::Result<Self> {
        Self::create_room(
            connect_socket(broker)?,
            broker,
            room,
            locals,
            config,
            source,
            false,
        )
    }

    pub fn hosted_lobby(
        broker: SocketAddr,
        room: &str,
        locals: &[LocalPlayer],
        config: MatchConfig,
        source: LevelSource,
    ) -> io::Result<Self> {
        Self::create_room(
            connect_socket(broker)?,
            broker,
            room,
            locals,
            config,
            source,
            true,
        )
    }

    fn create_room(
        socket: Socket,
        broker: SocketAddr,
        room: &str,
        locals: &[LocalPlayer],
        config: MatchConfig,
        source: LevelSource,
        interactive: bool,
    ) -> io::Result<Self> {
        if !valid_room(room) || locals.len() >= config.capacity as usize {
            return Err(invalid(
                "use a valid room code and leave at least one remote seat",
            ));
        }
        let mut client = Self::new(socket, locals)?;
        client.expected = (!interactive).then(|| config.clone());
        let upload = HostedGame {
            config,
            source,
            interactive,
        }
        .encode()?;
        let now = Instant::now();
        client.rendezvous = Some(Rendezvous {
            addr: broker,
            room: room.into(),
            key: random_token()?,
            refresh: now,
            sequence: 0,
            relay_only: true,
            stalled: None,
            relay_until: None,
            upload: Some(upload),
        });
        client.drive(now)?;
        Ok(client)
    }

    fn connect(
        socket: Socket,
        server: SocketAddr,
        locals: &[LocalPlayer],
        room: Option<&str>,
        relay_only: bool,
    ) -> io::Result<Self> {
        let mut client = Self::new(socket, locals)?;
        let now = Instant::now();
        if let Some(room) = room {
            if !valid_room(room) {
                return Err(invalid("room codes use 1–32 letters, digits, - or _"));
            }
            client.rendezvous = Some(Rendezvous {
                addr: server,
                room: room.into(),
                key: random_token()?,
                refresh: now,
                sequence: 0,
                relay_only,
                stalled: None,
                relay_until: None,
                upload: None,
            });
        } else {
            client.link = Some(Link::new(random_token()?, Some(server), None, now));
        }
        client.drive(now)?;
        Ok(client)
    }

    pub fn local_addr(&self) -> io::Result<SocketAddr> {
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(host) = &self.host {
            return host.local_addr();
        }
        self.socket.local_addr()
    }

    pub fn local_slots(&self) -> &[u8] {
        &self.slots
    }

    pub fn roster(&self) -> &[LocalPlayer] {
        &self.roster
    }

    pub(crate) fn local_players(&self) -> impl Iterator<Item = (u8, &LocalPlayer)> + Clone {
        self.slots
            .iter()
            .copied()
            .zip(self.roster.iter().skip(self.first_local))
    }

    pub fn chat_round(&self) -> Option<u32> {
        self.link
            .as_ref()
            .filter(|_| self.playing)
            .map(|link| link.round)
    }

    pub fn config(&self) -> Option<&MatchConfig> {
        self.config.as_ref()
    }

    pub fn require_source(&mut self, source: &LevelSource) -> io::Result<()> {
        let config = if source.is_stock() {
            MatchConfig::for_map(source.map_key())
        } else {
            MatchConfig::for_source(source)
        }
        .map_err(invalid)?;
        if self
            .config
            .as_ref()
            .is_some_and(|advertised| !advertised.compatible(&config))
        {
            return Err(invalid("selected map does not match the host"));
        }
        self.expected = Some(config);
        Ok(())
    }

    fn validate_config(&self, config: &MatchConfig) -> io::Result<()> {
        config.validate().map_err(invalid)?;
        if !config.networked
            || self
                .expected
                .as_ref()
                .is_some_and(|expected| !expected.compatible(config))
        {
            return Err(invalid(
                "host map or protocol differs from the selected game",
            ));
        }
        Ok(())
    }

    pub fn route(&self) -> Option<Route> {
        self.link.as_ref().map(|link| link.route(Instant::now()))
    }

    pub fn stats(&self) -> Option<NetworkStats> {
        let config = self.config.as_ref()?;
        let queued = self.last_input_tick.saturating_sub(self.through);
        Some(NetworkStats {
            route: self.route()?,
            rtt_ms: self.latency.samples.back().copied().unwrap_or_default(),
            jitter_ms: self.latency.jitter_ms,
            input_delay: queued.max(self.input_lead(config.input_delay)) as u8,
        })
    }

    pub fn interpolation_delay_ticks(&self) -> u64 {
        self.clock.interpolation_delay()
    }

    pub fn missed_input_deadlines(&self) -> u64 {
        self.deadlines.missed()
    }

    fn input_lead(&self, configured: u8) -> u64 {
        let minimum = Latency::budget(configured, self.latency.worst_rtt_ms());
        let budget = self.latency.delay(configured);
        self.deadlines
            .protect(self.clock.input_lead(minimum, budget))
    }

    pub fn next_input_tick(&mut self, predicted_tick: u64, configured_delay: u8) -> Option<u64> {
        #[cfg(target_arch = "wasm32")]
        if !self.socket.writable() {
            return None;
        }
        if self.recovering
            || !matches!(self.round_end, RoundEnd::Open)
            || self.next_sync.is_some()
            || self.incoming.is_some()
            || self.high_water.saturating_sub(self.through) >= MAX_FRAME_GAP
        {
            return None;
        }
        let latest = self.through.max(self.high_water);
        let target = latest.saturating_add(self.input_lead(configured_delay));
        let tick = predicted_tick
            .max(self.last_input_tick)
            .saturating_add(1)
            .max(target);
        if tick.saturating_sub(self.through) > MAX_INPUT_LEAD {
            return None;
        }
        if tick <= target.saturating_add(1) {
            self.trim_input_at = None;
        } else {
            let interval = if tick - target > MAX_FRAME_GAP {
                INPUT_TRIM_INTERVAL / 2
            } else {
                INPUT_TRIM_INTERVAL
            };
            let deadline = self
                .trim_input_at
                .get_or_insert(self.through.saturating_add(interval));
            if self.through >= *deadline {
                self.trim_input_at = None;
                return None;
            }
        }
        Some(tick)
    }

    fn send(&self, message: Message) -> io::Result<()> {
        let link = self
            .link
            .as_ref()
            .filter(|_| !self.closed)
            .ok_or_else(|| io::Error::new(io::ErrorKind::NotConnected, "Not connected"))?;
        let (addr, packet) = link.packet(Instant::now(), message);
        send(&self.socket, addr, &packet)
    }

    pub fn submit_held(&mut self, peer: &mut Predictor, frame: InputFrame) -> io::Result<()> {
        self.submit_controls(peer, [frame], true)
    }

    pub fn submit_predicted(&mut self, peer: &mut Predictor, frame: InputFrame) -> io::Result<()> {
        self.submit_controls(peer, [frame], false)
    }

    pub(crate) fn submit_controls(
        &mut self,
        peer: &mut Predictor,
        frames: impl IntoIterator<Item = InputFrame>,
        held_only: bool,
    ) -> io::Result<()> {
        if matches!(self.round_end, RoundEnd::Confirmed) {
            return Ok(());
        }
        let queued = self.inputs.len();
        let mut presses = Vec::new();
        for mut frame in frames {
            if held_only {
                let held = peer
                    .simulation()
                    .player(frame.player)
                    .map(|player| player.previous_input)
                    .unwrap_or_default();
                frame.inputs = held.held_with(frame.inputs);
                if let Some(Some(previous)) = self.last_controls.get(frame.player as usize) {
                    frame.inputs = previous.inputs.held_with(frame.inputs);
                }
            }
            self.queue_predicted(peer, frame, &mut presses)?;
        }
        self.flush_new_inputs(queued, presses)
    }

    fn queue_predicted(
        &mut self,
        peer: &mut Predictor,
        frame: InputFrame,
        presses: &mut Vec<InputFrame>,
    ) -> io::Result<()> {
        let player = frame.player;
        if !self.playing
            || !self.slots.contains(&player)
            || frame.tick <= self.through
            || frame.tick - self.through > MAX_INPUT_LEAD
        {
            return Err(invalid("invalid local input slot or scheduling deadline"));
        }
        let slot = player as usize;
        if let Some(previous) = &self.last_controls[slot] {
            let first = previous
                .tick
                .max(self.through)
                .max(self.high_water)
                .saturating_add(1);
            let old = previous.inputs;
            let held = old.held_with(frame.inputs);
            if old != FrameInputs::default() {
                for tick in first..frame.tick {
                    let bridge = InputFrame {
                        tick,
                        player,
                        inputs: held,
                    };
                    self.queue_input(bridge.clone(), presses)?;
                    peer.predict(bridge).map_err(invalid)?;
                }
            }
        }
        self.queue_input(frame.clone(), presses)?;
        peer.predict(frame).map_err(invalid)
    }

    pub fn submit(&mut self, input: InputFrame) -> io::Result<()> {
        let queued = self.inputs.len();
        let mut presses = Vec::new();
        self.queue_input(input, &mut presses)?;
        self.flush_new_inputs(queued, presses)
    }

    fn queue_input(&mut self, input: InputFrame, presses: &mut Vec<InputFrame>) -> io::Result<()> {
        if !self.playing || !self.slots.contains(&input.player) {
            return Err(invalid("input slot is not owned by this connection"));
        }
        if input.tick <= self.through || matches!(self.round_end, RoundEnd::Confirmed) {
            return Ok(());
        }
        if input.tick - self.through > MAX_INPUT_LEAD {
            return Err(invalid("input too far ahead"));
        }
        if let Some(previous) = self
            .inputs
            .iter()
            .find(|old| old.tick == input.tick && old.player == input.player)
        {
            return if *previous == input {
                Ok(())
            } else {
                Err(invalid("input already submitted for this tick"))
            };
        }
        let last = &mut self.last_controls[input.player as usize];
        if last.as_ref().is_none_or(|frame| frame.tick < input.tick) {
            let previous = last.as_ref().map(|frame| frame.inputs).unwrap_or_default();
            if !cfg!(target_arch = "wasm32")
                && ((input.inputs.shoot && !previous.shoot)
                    || (input.inputs.next_weapon && !previous.next_weapon))
            {
                presses.push(input.clone());
            }
            *last = Some(input.clone());
        }
        self.last_input_tick = self.last_input_tick.max(input.tick);
        self.deadlines
            .sent(input.tick, self.through.max(self.high_water));
        self.inputs.push(input);
        Ok(())
    }

    fn flush_new_inputs(&mut self, queued: usize, presses: Vec<InputFrame>) -> io::Result<()> {
        let added = self.inputs.len() - queued;
        if added == 0 {
            return Ok(());
        }
        if added > self.slots.len() {
            self.inputs[queued..].sort_unstable_by_key(|input| (input.tick, input.player));
        }
        if added > MAX_INPUTS {
            let fresh = &self.inputs[queued..];
            let older = &fresh[..added - MAX_INPUTS];
            for batch in fresh.chunks(MAX_INPUTS).chain(older.chunks(MAX_INPUTS)) {
                self.send(Message::Inputs(batch.to_vec()))?;
            }
        }
        self.send_inputs(Instant::now(), added)?;
        if added <= MAX_INPUTS && !presses.is_empty() {
            self.send(Message::Inputs(presses))?;
        }
        Ok(())
    }

    fn send_inputs(&mut self, now: Instant, added: usize) -> io::Result<()> {
        self.retry_inputs = now + self.config.as_ref().unwrap().tick_duration() * 2;
        if self.inputs.len() <= MAX_INPUTS {
            return self.send(Message::Inputs(self.inputs.clone()));
        }
        let recent_count = (self.slots.len() * INPUT_BACKUP_TICKS as usize)
            .max(MAX_INPUTS / 2)
            .max(added)
            .min(MAX_INPUTS);
        let recent_start = self.inputs.len() - recent_count;
        let (pending, recent) = self.inputs.split_at_mut(recent_start);
        let retries = MAX_INPUTS - recent.len();
        let mut batch = Vec::with_capacity(MAX_INPUTS);
        batch.extend_from_slice(recent);
        let arrival = self
            .through
            .max(self.high_water)
            .saturating_add(self.latency.arrival_ticks());
        let window = (retries / self.slots.len()) as u64;
        let urgent = |frame: &&InputFrame| frame.tick > arrival && frame.tick - arrival <= window;
        batch.extend(
            pending
                .iter()
                .filter(urgent)
                .chain(pending.iter().filter(|input| !urgent(input)))
                .take(retries)
                .cloned(),
        );
        pending.rotate_left(retries);
        self.send(Message::Inputs(batch))
    }

    pub fn send_chat(&mut self, text: &str) -> io::Result<()> {
        let slot = self
            .slots
            .first()
            .copied()
            .ok_or_else(|| io::Error::new(io::ErrorKind::NotConnected, "Not in a room"))?;
        self.send_chat_as(slot, text)
    }

    pub fn send_chat_as(&mut self, slot: u8, text: &str) -> io::Result<()> {
        if !valid_chat(text) {
            return Err(invalid("empty or oversized chat message"));
        }
        if self.pending_chat.len() >= CHAT_QUEUE {
            return Err(io::Error::new(io::ErrorKind::WouldBlock, "chat queue full"));
        }
        if self.slots.is_empty() || self.closed {
            return Err(io::Error::new(io::ErrorKind::NotConnected, "Not in a room"));
        }
        let local_player = self
            .slots
            .iter()
            .position(|&id| id == slot)
            .ok_or_else(|| invalid("chat slot is not owned by this connection"))?;
        self.chat_sequence = self.chat_sequence.wrapping_add(1);
        self.pending_chat
            .push_back((self.chat_sequence, local_player as u8, text.into()));
        self.flush_chat(Instant::now())
    }

    fn flush_chat(&mut self, now: Instant) -> io::Result<()> {
        if now >= self.retry_chat && !self.lobby.editing() {
            if let Some((sequence, local_player, text)) = self.pending_chat.front() {
                self.send(Message::Chat {
                    sequence: *sequence,
                    local_player: *local_player,
                    text: text.clone(),
                })?;
                self.retry_chat = now + RETRY;
            }
        }
        Ok(())
    }

    pub fn set_paused(&mut self, paused: bool) -> io::Result<()> {
        if !self.playing {
            return Err(invalid("match has not started"));
        }
        if matches!(self.round_end, RoundEnd::Confirmed) {
            return Ok(());
        }
        self.pause_sequence = self.pause_sequence.wrapping_add(1);
        self.pending_pause = Some((paused, Instant::now() + RETRY));
        self.send(Message::Pause {
            sequence: self.pause_sequence,
            paused,
        })
    }

    pub fn end_round(&mut self) -> io::Result<()> {
        if self.closed || !self.playing {
            return Err(invalid("no active match"));
        }
        if matches!(self.round_end, RoundEnd::Open) {
            self.send_end_round(Instant::now())?;
        }
        Ok(())
    }

    fn send_end_round(&mut self, now: Instant) -> io::Result<()> {
        self.round_end = RoundEnd::Requested(now + RETRY);
        self.send(Message::EndRound)
    }

    pub(crate) fn confirm_round_end(&mut self) {
        self.round_end = RoundEnd::Confirmed;
        self.pending_pause = None;
        self.pending_keys.clear();
        self.inputs.clear();
        self.last_input_tick = self.through;
        self.trim_input_at = None;
        self.last_controls.fill(None);
    }

    pub fn send_bonus_key(&mut self, key: u8) -> io::Result<()> {
        if !self.playing || key >= 4 {
            return Err(invalid("invalid bonus key or no active match"));
        }
        if matches!(self.round_end, RoundEnd::Confirmed)
            || self.pending_keys.len() == EngineSimulation::BONUS_KEY_CAPACITY
        {
            return Ok(());
        }
        self.pending_keys.push(key);
        self.flush_bonus_keys(Instant::now())
    }

    fn flush_bonus_keys(&mut self, now: Instant) -> io::Result<()> {
        self.retry_keys = now + RETRY;
        self.send(Message::BonusKeys {
            first: self.bonus_sequence.wrapping_add(1),
            keys: self.pending_keys.clone(),
        })
    }

    pub fn request_snapshot(&mut self) -> io::Result<()> {
        self.next_sync = Some(Instant::now() + KEEPALIVE);
        self.send(Message::RequestSnapshot {
            through: self.through,
        })
    }

    pub fn request_replay(&mut self) -> io::Result<()> {
        self.request_history(&mut None)
    }

    pub(crate) fn request_history(&mut self, prefix: &mut Option<Replay>) -> io::Result<()> {
        if !self.playing {
            return Err(invalid("match has not started"));
        }
        if self.replay_request.is_none() {
            let mut request = ReplayRequest::new(Instant::now());
            request.prefix = prefix.take().map(Box::new);
            let message = request.message();
            self.replay_request = Some(request);
            self.send(message)?;
        }
        Ok(())
    }

    pub(crate) fn cancel_replay(&mut self) {
        if let Some(transfer) = self.history.take() {
            self.history_completed = self.history_completed.max(transfer.id);
        }
        self.replay_request = None;
    }

    fn poll_replay_and_rematch(
        &mut self,
        now: Instant,
        events: &mut Vec<NetworkEvent>,
    ) -> io::Result<()> {
        if self.recovering || self.next_sync.is_some() || self.incoming.is_some() {
            if let Some(request) = &mut self.replay_request {
                request.deadline = now + SESSION_TIMEOUT;
            }
            return Ok(());
        }
        if let Some(request) = &mut self.replay_request {
            if now >= request.deadline {
                self.cancel_replay();
                events.push(NetworkEvent::ReplayUnavailable);
            } else {
                if now >= request.retry {
                    request.retry = now + KEEPALIVE;
                    let message = request.message();
                    self.send(message)?;
                }
                return Ok(());
            }
        }
        if self.next_ready.is_some_and(|retry| now >= retry)
            && !events
                .iter()
                .any(|event| matches!(event, NetworkEvent::Replay(_) | NetworkEvent::Snapshot(_)))
        {
            self.next_ready = Some(now + KEEPALIVE);
            self.send(Message::Rematch)?;
        }
        Ok(())
    }

    pub fn rematch(&mut self) -> io::Result<()> {
        if self.closed || !self.playing {
            return Err(invalid("no active match"));
        }
        let total = self.config.as_ref().unwrap().capacity;
        self.rematch_status.get_or_insert((0, total));
        self.next_ready.get_or_insert(Instant::now());
        Ok(())
    }

    pub fn rematch_requested(&self) -> bool {
        self.next_ready.is_some()
            || self
                .rematch_status
                .is_some_and(|(ready, total)| ready == total)
    }

    pub fn rematch_status(&self) -> Option<(u8, u8)> {
        self.rematch_status
    }

    pub fn reconnect(&mut self) -> io::Result<()> {
        if self.closed {
            return Err(invalid("the room has closed"));
        }
        let now = Instant::now();
        #[cfg(not(target_arch = "wasm32"))]
        {
            if self.host.is_some() {
                return Err(invalid("this connection owns the local authority"));
            }
            let server = self
                .rendezvous
                .as_ref()
                .map(|r| r.addr)
                .or_else(|| self.link.as_ref().and_then(|l| l.peer))
                .ok_or_else(|| invalid("no remote endpoint"))?;
            self.socket = connect_socket(server)?;
        }
        #[cfg(target_arch = "wasm32")]
        {
            self.socket = self.socket.reopen(DATAGRAM_LIMIT)?;
            self.socket_recovery.reopened(now);
        }
        if let Some(link) = &mut self.link {
            link.reset_direct_path();
        }
        self.latency.next_ping = None;
        self.begin_recovery(now);
        self.drive(now)
    }

    fn begin_recovery(&mut self, now: Instant) {
        self.clock = clock::ServerClock::default();
        if let Some(link) = &mut self.link {
            if now.duration_since(link.last_seen) >= KEEPALIVE * 2 {
                link.reset_direct_path();
            }
        }
        self.recovering = true;
        self.frame_retries.clear();
        self.next_send = now;
        self.latency.pending.clear();
        if let Some(broker) = &mut self.rendezvous {
            broker.stalled = None;
            broker.refresh = now;
        }
    }

    pub fn disconnect(&mut self) {
        if self.closed {
            return;
        }
        if let Some(link) = &self.link {
            for (addr, packet) in link.departure_packets(Message::Leave) {
                for _ in 0..3 {
                    let _ = send(&self.socket, addr, &packet);
                }
            }
        }
        if let Some(registration) = &self.rendezvous {
            let _ = send(
                &self.socket,
                registration.addr,
                &Packet::Unregister {
                    key: registration.key,
                },
            );
        }
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(mut host) = self.host.take() {
            host.shutdown();
        }
        self.closed = true;
    }

    fn report_progress(&mut self, now: Instant) -> io::Result<()> {
        let through = self.through;
        let behind = self.playing
            && through < self.high_water
            && self.next_sync.is_none()
            && self.incoming.is_none();
        if !behind {
            self.frame_retries.clear();
            if now >= self.next_send {
                self.next_send = now + KEEPALIVE;
                self.send(Message::Progress { through })?;
            }
            return Ok(());
        }
        let frames = &self.frames;
        self.frame_retries
            .retain(|tick, _| *tick > through && !frames.contains_key(tick));
        if self.frame_retries.len() >= MAX_FRAME_GAP as usize
            && self
                .frame_retries
                .get(&(through + 1))
                .is_some_and(|&due| now >= due)
        {
            if let (Some(broker), Some(link)) = (&mut self.rendezvous, &self.link) {
                broker.retry_frames(now, link, through);
            }
        }
        let transit = self.latency.worst_rtt_ms() + self.latency.jitter_ms;
        let retry = now + RETRY.max(Duration::from_millis(u64::from(transit)));
        if self.high_water - through > HISTORY_TICKS as u64 {
            let first = through + 1;
            if self.frame_retries.get(&first).is_none_or(|&due| now >= due) {
                self.frame_retries.insert(first, retry);
                self.next_send = now + KEEPALIVE;
                self.send(Message::Progress { through })?;
            }
            return Ok(());
        }
        let mut missing = Vec::new();
        for tick in through + 1..=self.high_water {
            if frames.contains_key(&tick)
                || self.frame_retries.get(&tick).is_some_and(|&due| now < due)
            {
                continue;
            }
            missing.push((tick - through) as u8);
            self.frame_retries.insert(tick, retry);
            if missing.len() == FRAME_WINDOW as usize {
                break;
            }
        }
        if !missing.is_empty() {
            self.next_send = now + KEEPALIVE;
            self.send(Message::MissingFrames { through, missing })?;
        }
        Ok(())
    }

    fn drive(&mut self, now: Instant) -> io::Result<()> {
        #[cfg(target_arch = "wasm32")]
        if !self.socket.writable() {
            return Ok(());
        }
        if !self.recovering
            && self
                .link
                .as_ref()
                .is_some_and(|link| now.duration_since(link.last_seen) >= KEEPALIVE * 2)
        {
            self.begin_recovery(now);
        }
        if let Some(broker) = &mut self.rendezvous {
            if now >= broker.refresh {
                let relay_only = broker.prefer_relay(now);
                let switching =
                    relay_only && self.link.as_ref().is_some_and(|link| link.peer.is_some());
                broker.refresh = now
                    + if self.link.is_some() && !self.recovering && !switching {
                        LEASE_REFRESH
                    } else {
                        RETRY
                    };
                let request = match (&broker.upload, &self.link) {
                    (Some(bytes), _) => Packet::Create {
                        room: broker.room.clone(),
                        key: broker.key,
                        chunks: bytes.len().div_ceil(CHUNK_BYTES) as u16,
                    },
                    (None, Some(link)) => {
                        broker.sequence += 1;
                        Packet::Refresh {
                            room: broker.room.clone(),
                            key: broker.key,
                            ticket: link.ticket,
                            relay_only,
                            sequence: broker.sequence,
                        }
                    }
                    (None, None) => Packet::Find {
                        room: broker.room.clone(),
                        key: broker.key,
                        relay_only: broker.relay_only,
                    },
                };
                send(&self.socket, broker.addr, &request)?;
            }
        }
        let Some(link) = &mut self.link else {
            return Ok(());
        };
        if let Some((addr, packet)) = link.probe(now) {
            send(&self.socket, addr, &packet)?;
        }
        if self.slots.is_empty() || self.recovering {
            if now >= self.next_send {
                self.next_send = now + RETRY;
                self.send(Message::Join)?;
            }
        } else {
            self.report_progress(now)?;
        }
        if !self.recovering {
            if let Some(ping) = self.latency.poll_ping(now) {
                self.send(ping)?;
            }
        }
        self.drive_room(now)?;
        self.flush_chat(now)?;
        if !self.pending_keys.is_empty() && now >= self.retry_keys {
            self.flush_bonus_keys(now)?;
        }
        if !self.inputs.is_empty() && now >= self.retry_inputs {
            self.send_inputs(now, 0)?;
        }
        if let Some((paused, retry)) = self.pending_pause {
            if now >= retry {
                self.pending_pause = Some((paused, now + RETRY));
                self.send(Message::Pause {
                    sequence: self.pause_sequence,
                    paused,
                })?;
            }
        }
        if self.next_sync.is_some_and(|retry| now >= retry) {
            self.request_snapshot()?;
        }
        if matches!(self.round_end, RoundEnd::Requested(retry) if now >= retry) {
            self.send_end_round(now)?;
        }
        Ok(())
    }

    fn set_slots(&mut self, first: u8, capacity: u8) -> io::Result<()> {
        let end = first
            .checked_add(self.profiles.len() as u8)
            .ok_or_else(|| invalid("invalid slot"))?;
        if end > capacity || !(2..=4).contains(&capacity) {
            return Err(invalid("invalid slot assignment"));
        }
        self.slots = (first..end).collect();
        Ok(())
    }

    fn buffer_frame(&mut self, frame: AuthoritativeFrame) -> io::Result<()> {
        if frame.tick > self.through {
            self.live = true;
            self.observe_tick(frame.tick, Some(&frame.inputs));
            if frame.tick - self.through <= HISTORY_TICKS as u64 {
                self.frames.entry(frame.tick).or_insert(frame);
            } else if self.next_sync.is_none() {
                self.request_snapshot()?;
            }
        }
        Ok(())
    }

    fn observe_tick(&mut self, tick: u64, inputs: Option<&[InputFrame]>) {
        self.high_water = self.high_water.max(tick);
        for control in &mut self.last_controls {
            if control.as_ref().is_some_and(|last| {
                last.tick < tick
                    || (last.tick == tick && inputs.is_some_and(|frames| !frames.contains(last)))
            }) {
                *control = None;
            }
        }
    }

    fn accept_chunk(
        &mut self,
        message: Message,
        now: Instant,
        events: &mut Vec<NetworkEvent>,
    ) -> io::Result<()> {
        let (id, slot, tick, index, count, data) = match message {
            Message::SnapshotChunk {
                id,
                slot,
                tick,
                index,
                count,
                data,
            } => (id, Some(slot), tick, index, count, data),
            Message::ReplayChunk {
                id,
                tick,
                index,
                count,
                data,
            } => (id, None, tick, index, count, data),
            _ => return Ok(()),
        };
        let limit = if slot.is_some() {
            MAX_CHUNKS
        } else {
            MAX_REPLAY_CHUNKS
        };
        if id == 0
            || count == 0
            || count as usize > limit
            || index >= count
            || data.is_empty()
            || data.len() > CHUNK_BYTES
        {
            return Ok(());
        }
        let incoming = if slot.is_some() {
            if tick < self.through || id <= self.completed {
                return self.send(Message::ChunkAck { id, index });
            }
            &mut self.incoming
        } else {
            if self.replay_request.is_none() || id <= self.history_completed {
                return self.send(Message::ChunkAck { id, index });
            }
            &mut self.history
        };
        if incoming.as_ref().is_none_or(|current| current.id < id) {
            *incoming = Some(Incoming {
                id,
                tick,
                slot,
                parts: vec![None; count as usize],
                missing: count as usize,
            });
        }
        let transfer = incoming.as_mut().unwrap();
        if transfer.id != id
            || transfer.tick != tick
            || transfer.slot != slot
            || transfer.parts.len() != count as usize
        {
            return Ok(());
        }
        if transfer.parts[index as usize].is_none() {
            transfer.parts[index as usize] = Some(data);
            transfer.missing -= 1;
            if let Some(request) = self.replay_request.as_mut().filter(|_| slot.is_none()) {
                request.retry = now + KEEPALIVE;
                request.deadline = now + SESSION_TIMEOUT;
            }
        }
        if transfer.missing == 0 {
            let bytes: Vec<_> = incoming
                .take()
                .unwrap()
                .parts
                .into_iter()
                .flatten()
                .flatten()
                .collect();
            let Some(slot) = slot else {
                self.history_completed = id;
                let prefix = self.replay_request.take().and_then(|req| req.prefix);
                let result = match prefix {
                    Some(prefix) if bytes.starts_with(REPLAY_TAIL_MAGIC) => prefix.resume(&bytes),
                    _ => Replay::decode(&bytes),
                };
                match result {
                    Ok(replay)
                        if replay.last_tick() == tick
                            && self.config.as_ref() == Some(&replay.initial.config) =>
                    {
                        events.push(NetworkEvent::Replay(replay));
                    }
                    _ => events.push(NetworkEvent::ReplayUnavailable),
                }
                return self.send(Message::ChunkAck { id, index });
            };
            let snapshot = Snapshot::decode(&bytes).map_err(invalid)?;
            self.validate_config(&snapshot.config)?;
            if snapshot.tick != tick || !self.accepts_snapshot_config(&snapshot.config) {
                return Err(invalid("inconsistent game snapshot"));
            }
            let first_local = snapshot.roster.partition_point(|entry| entry.id < slot);
            let first = usize::from(slot);
            if (self.playing && self.slots.first() != Some(&slot))
                || snapshot.roster[first_local..]
                    .iter()
                    .take(self.profiles.len())
                    .map(|entry| usize::from(entry.id))
                    .ne(first..first + self.profiles.len())
            {
                return Err(invalid(
                    "snapshot does not contain the assigned local players",
                ));
            }
            self.set_slots(slot, snapshot.config.capacity)?;
            self.completed = id;
            self.config = Some(snapshot.config.clone());
            self.first_local = first_local;
            self.roster = snapshot
                .roster
                .iter()
                .map(|p| LocalPlayer {
                    name: p.name.clone(),
                    color: p.team,
                })
                .collect();
            self.next_sync = None;
            self.clock = clock::ServerClock::default();
            self.observe_tick(tick, None);
            self.through = tick;
            if snapshot.phase == Phase::Ended {
                self.confirm_round_end();
            }
            self.inputs.retain(|input| input.tick > tick);
            self.frames.retain(|&t, _| t > tick);
            self.frame_retries.clear();
            if self.playing {
                self.report_progress_through_tick = tick.saturating_add(HISTORY_TICKS as u64);
                events.push(NetworkEvent::Snapshot(snapshot));
            } else {
                self.report_progress_through_tick = 0;
                self.initial = Some(snapshot);
            }
        }
        self.send(Message::ChunkAck { id, index })
    }

    fn deliver(&mut self, now: Instant, events: &mut Vec<NetworkEvent>) {
        if !self.playing && self.live {
            if let Some(snapshot) = self.initial.take() {
                self.playing = true;
                self.lobby = lobby::Lobby::default();
                self.rematch_status = None;
                events.push(NetworkEvent::Started {
                    slot: self.slots[0],
                    config: snapshot.config.clone(),
                    players: self.roster.iter().map(|p| p.name.clone()).collect(),
                    snapshot,
                });
            }
        }
        if self.playing && self.next_sync.is_none() && self.incoming.is_none() {
            while let Some(frame) = self.frames.remove(&(self.through + 1)) {
                self.through = frame.tick;
                if !self.recovering
                    && self.through == self.high_water
                    && self.through > self.report_progress_through_tick
                {
                    self.next_send = now + KEEPALIVE;
                }
                if frame.commands.contains(&Command::End) {
                    self.confirm_round_end();
                }
                self.deadlines.finish(&frame, &mut self.inputs);
                events.push(NetworkEvent::Frame(frame));
            }
        }
    }

    fn handle(
        &mut self,
        message: Message,
        now: Instant,
        events: &mut Vec<NetworkEvent>,
    ) -> io::Result<()> {
        match message {
            Message::Pong(id) => self.latency.pong(id, now),
            Message::Challenge(challenge) if self.slots.is_empty() => {
                self.admission = Some(challenge);
                self.send(Message::Accept {
                    challenge,
                    instance: self.expected_session,
                    players: self.profiles.clone(),
                    expected: self.expected.clone(),
                })?;
            }
            Message::Challenge(challenge)
                if self.recovering && self.admission.is_some_and(|prior| prior != challenge) =>
            {
                events.push(NetworkEvent::Disconnected(
                    "Your reservation expired".into(),
                ));
                self.disconnect();
                return Ok(());
            }
            Message::ResumeChallenge(challenge) => {
                if let Some(previous) = self.admission {
                    self.send(Message::Resume {
                        challenge,
                        previous,
                    })?;
                }
            }
            Message::SharedMaps { catalog, page } if !self.playing => {
                self.lobby.page(catalog, page)
            }
            Message::SourceAck { revision, next } if !self.playing => {
                self.lobby.acknowledge(revision, next, now)
            }
            Message::Lobby {
                sequence,
                slot,
                roster,
                config,
                room,
                canceled_through,
            } if !self.playing => {
                if canceled_through < self.completed
                    || self
                        .incoming
                        .as_ref()
                        .is_some_and(|transfer| transfer.id > canceled_through)
                {
                    return Ok(());
                }
                if let Some(old) = self.lobby.status() {
                    if room.is_none_or(|new| {
                        new.revision < old.revision
                            || (new.revision == old.revision
                                && ((old.confirmed && !new.confirmed)
                                    || new.acknowledged < old.acknowledged
                                    || new.request < old.request))
                    }) {
                        return Ok(());
                    }
                }
                self.completed = canceled_through;
                self.lobby_sequence = sequence;
                self.initial = None;
                self.incoming = None;
                if self.config.is_none()
                    || room != self.lobby.status()
                    || self.roster != roster
                    || self.slots.first() != Some(&slot)
                {
                    self.validate_config(&config)?;
                    if roster.len() > config.capacity as usize
                        || roster.len() < slot as usize + self.profiles.len()
                        || roster
                            .iter()
                            .any(|entry| entry.color >= 8 || !valid_text(&entry.name, MAX_NAME))
                    {
                        return Err(invalid("invalid lobby roster"));
                    }
                    self.set_slots(slot, config.capacity)?;
                    self.first_local = usize::from(slot);
                    self.config = Some(config.clone());
                    self.roster = roster;
                    if let Some(status) = room {
                        self.lobby.receive(status);
                    }
                    events.push(NetworkEvent::Lobby {
                        players: self
                            .roster
                            .iter()
                            .map(|player| player.name.clone())
                            .collect(),
                        capacity: config.capacity,
                    });
                }
            }
            part @ (Message::SnapshotChunk { .. } | Message::ReplayChunk { .. }) => {
                self.accept_chunk(part, now, events)?
            }
            Message::ReplayUnavailable if self.replay_request.is_some() => {
                self.cancel_replay();
                events.push(NetworkEvent::ReplayUnavailable);
            }
            Message::Live { tick } => {
                self.live = true;
                self.observe_tick(tick, None);
            }
            Message::RoundEnded { tick } if tick >= self.through => {
                self.live = true;
                self.observe_tick(tick, None);
                self.confirm_round_end();
            }
            Message::Frame(frame) => self.buffer_frame(frame)?,
            Message::Frames(frames) if frames.len() <= FRAME_WINDOW as usize => {
                for frame in frames {
                    self.buffer_frame(frame)?;
                }
            }
            Message::ChatLine(line)
                if line.slot < MAX_PLAYERS
                    && valid_text(&line.sender, MAX_NAME)
                    && valid_chat(&line.text) =>
            {
                if line.sequence > self.last_chat {
                    self.last_chat = line.sequence;
                    events.push(NetworkEvent::Chat {
                        slot: line.slot,
                        sender: line.sender,
                        text: line.text,
                    });
                }
                self.send(Message::ChatAck {
                    sequence: line.sequence,
                })?;
            }
            Message::ChatAck { sequence } => {
                if self
                    .pending_chat
                    .front()
                    .is_some_and(|(id, ..)| *id == sequence)
                {
                    self.pending_chat.pop_front();
                    self.retry_chat = now;
                }
            }
            Message::PauseAck { sequence } if self.pause_sequence == sequence => {
                self.pending_pause = None
            }
            Message::BonusAck { through } => {
                let count = through.wrapping_sub(self.bonus_sequence) as usize;
                if count <= self.pending_keys.len() {
                    self.pending_keys.drain(..count);
                    self.bonus_sequence = through;
                }
            }
            Message::RematchStatus { ready, total }
                if self.playing
                    && ready <= total
                    && self
                        .config
                        .as_ref()
                        .is_some_and(|config| config.capacity == total)
                    && self.rematch_status.is_none_or(|(seen, _)| ready > seen) =>
            {
                self.rematch_status = Some((ready, total));
            }
            Message::Closed(reason) => {
                events.push(NetworkEvent::Disconnected(reason));
                self.disconnect();
                return Ok(());
            }
            _ => {}
        }
        self.deliver(now, events);
        Ok(())
    }

    fn receive_packet(
        &mut self,
        packet: Packet,
        from: SocketAddr,
        now: Instant,
        events: &mut Vec<NetworkEvent>,
    ) -> io::Result<()> {
        if let Packet::Denied { key, reason } = &packet {
            if !self.playing
                && self.link.as_ref().is_some_and(|link| {
                    link.ticket == *key && (link.peer == Some(from) || link.broker == Some(from))
                })
            {
                self.closed = true;
                events.push(NetworkEvent::Disconnected(reason.clone()));
                return Ok(());
            }
        }
        if let Some(broker) = &mut self.rendezvous {
            if from == broker.addr {
                match packet {
                    Packet::UploadRequest {
                        key,
                        transfer,
                        first,
                    } if key == broker.key => {
                        if let Some(bytes) = &broker.upload {
                            let first = first as usize;
                            let end = bytes
                                .len()
                                .div_ceil(CHUNK_BYTES)
                                .min(first + TRANSFER_WINDOW);
                            for index in first..end {
                                let start = index * CHUNK_BYTES;
                                let data =
                                    bytes[start..(start + CHUNK_BYTES).min(bytes.len())].to_vec();
                                send(
                                    &self.socket,
                                    from,
                                    &Packet::Upload {
                                        transfer,
                                        index: index as u16,
                                        data,
                                    },
                                )?;
                            }
                            self.opened = now;
                            broker.refresh = now + RETRY;
                        }
                        return Ok(());
                    }
                    Packet::Offer { key, ticket, peer } if key == broker.key => {
                        if peer.is_some() && self.link.is_some() && broker.prefer_relay(now) {
                            return Ok(());
                        }
                        let peer = peer.filter(|_| !broker.relay_only);
                        if let Some(link) = &mut self.link {
                            if link.ticket == ticket && link.peer != peer {
                                link.update_peer(peer);
                                self.frame_retries.clear();
                                broker.stalled = None;
                                broker.refresh = now;
                                self.next_send = now;
                                self.retry_inputs = now;
                            }
                        } else {
                            if broker.upload.take().is_some() {
                                broker.refresh = now;
                            }
                            self.link = Some(Link::new(ticket, peer, Some(from), now));
                            self.next_send = now;
                        }
                        return Ok(());
                    }
                    Packet::Denied { key, reason } if key == broker.key => {
                        let terminal = match &self.link {
                            Some(link) => self.recovering && link.peer.is_none(),
                            None => {
                                reason != "Room not found"
                                    || now.duration_since(self.opened) >= Duration::from_secs(2)
                            }
                        };
                        if terminal {
                            self.closed = true;
                            events.push(NetworkEvent::Disconnected(reason));
                        }
                        return Ok(());
                    }
                    _ => {}
                }
            }
        }
        let (ticket, round, message, relay) = match packet {
            Packet::Direct {
                ticket,
                round,
                message,
            } => (ticket, round, message, false),
            Packet::Relay {
                ticket,
                round,
                message,
            } => (ticket, round, message, true),
            _ => return Ok(()),
        };
        let Some(link) = self.link.as_mut() else {
            return Ok(());
        };
        if ticket != link.ticket || !link.accepts(from, relay) {
            return Ok(());
        }
        if round != link.round && !message.session_control() {
            if self.next_ready.is_none()
                || round != link.round.wrapping_add(1)
                || !matches!(message, Message::SnapshotChunk { tick: 0, .. })
            {
                return Ok(());
            }
            link.round = round;
            self.playing = false;
            self.live = false;
            self.initial = None;
            self.incoming = None;
            self.next_sync = None;
            self.history = None;
            self.replay_request = None;
            self.through = 0;
            self.high_water = 0;
            self.clock = clock::ServerClock::default();
            self.deadlines = clock::InputDeadlines::default();
            self.frame_retries.clear();
            self.frames.clear();
            self.inputs.clear();
            self.last_input_tick = 0;
            self.trim_input_at = None;
            self.last_controls.fill(None);
            self.pending_pause = None;
            self.round_end = RoundEnd::Open;
            self.bonus_sequence = 0;
            self.pending_keys.clear();
            self.pending_chat.clear();
            self.next_ready = None;
            self.rematch_status = self
                .config
                .as_ref()
                .map(|config| (config.capacity, config.capacity));
        }
        if matches!(&message, Message::Lobby { sequence, .. } if *sequence <= self.lobby_sequence) {
            return Ok(());
        }
        link.observe(now, &message, relay);
        if self.recovering {
            let latest = self.high_water.max(self.through);
            let current = match &message {
                Message::Lobby { .. } => !self.playing,
                Message::Live { tick } | Message::RoundEnded { tick } => *tick >= latest,
                Message::Frame(frame) => frame.tick > latest,
                Message::Frames(frames) => {
                    frames.len() <= FRAME_WINDOW as usize
                        && frames.iter().any(|frame| frame.tick > latest)
                }
                Message::SnapshotChunk { id, tick, .. } => *id > self.completed && *tick >= latest,
                _ => false,
            };
            if current {
                self.recovering = false;
                self.next_send = now;
            }
        }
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
        self.handle(message, now, events)
    }

    pub fn poll(&mut self) -> io::Result<Vec<NetworkEvent>> {
        let mut events = Vec::new();
        if self.closed {
            return Ok(events);
        }
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(host) = &mut self.host {
            host.poll()?;
        }
        let now = Instant::now();
        let resumed = self.playing
            && !self.recovering
            && self
                .latency
                .last_poll
                .is_some_and(|last| now.duration_since(last) >= KEEPALIVE);
        let mut bytes = [0; DATAGRAM_LIMIT + 1];
        for _ in 0..256 {
            let Some((n, from)) = receive(&self.socket, &mut bytes)? else {
                break;
            };
            if let Some(packet) = Packet::decode(&bytes[..n]) {
                self.receive_packet(packet, from, now, &mut events)?;
                if self.closed {
                    return Ok(events);
                }
            }
        }
        if resumed {
            self.begin_recovery(now);
        }
        if self.playing && !self.recovering && self.next_sync.is_none() && self.incoming.is_none() {
            self.clock.observe(now, self.high_water, self.through);
        }
        let last = self
            .link
            .as_ref()
            .map_or(self.opened, |link| link.last_seen);
        if now.duration_since(last) >= SESSION_TIMEOUT {
            self.disconnect();
            events.push(NetworkEvent::Disconnected("Connection timed out".into()));
        } else {
            #[cfg(target_arch = "wasm32")]
            if self.socket_recovery.should_reopen(
                now,
                self.socket.state(),
                self.playing.then_some(last),
                self.latency.worst_rtt_ms(),
            ) {
                self.reconnect()?;
            }
            self.drive(now)?;
            self.poll_replay_and_rematch(now, &mut events)?;
        }
        Ok(events)
    }
}

impl Drop for NetworkClient {
    fn drop(&mut self) {
        self.disconnect();
    }
}

#[test]
fn latency_distinguishes_stalled_polling_from_a_slow_connection() {
    let mut latency = Latency::default();
    let now = Instant::now();
    let start_ping = |latency: &mut Latency, at| {
        let Some(Message::Ping(id)) = latency.poll_ping(at) else {
            panic!("expected ping")
        };
        id
    };
    let first = start_ping(&mut latency, now);
    latency.pong(first, now + Duration::from_millis(32));
    let before_stall = now + Duration::from_secs(1);
    let stalled = start_ping(&mut latency, before_stall);
    let after_stall = before_stall + Duration::from_millis(720);
    latency.pong(stalled, after_stall);
    assert_eq!(latency.samples, [32]);
    assert_eq!(latency.jitter_ms, 0);
    let slow = start_ping(&mut latency, after_stall);
    for step in 1..=6 {
        let _ = latency.poll_ping(after_stall + Duration::from_millis(step * 100));
    }
    latency.pong(slow, after_stall + Duration::from_millis(720));
    assert_eq!(latency.samples, [32, 720]);
}

#[cfg(all(test, not(target_arch = "wasm32")))]
#[test]
fn a_rebound_client_keeps_its_input_lead_until_the_new_route_is_measured() {
    let server = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let addr = server.local_addr().unwrap();
    let mut guest = NetworkClient::join(addr, "Guest").unwrap();
    let config = MatchConfig::default();
    guest.config = Some(config.clone());
    guest.playing = true;
    guest.set_slots(1, config.capacity).unwrap();
    guest.through = 120;
    guest.high_water = guest.through;
    guest.latency.samples.push_back(600);
    let stale = guest.latency.sequence;
    guest.reconnect().unwrap();
    let mut events = Vec::new();
    let now = Instant::now();
    let ticket = guest.link.as_ref().unwrap().ticket;
    let packet = |message| Packet::Direct {
        ticket,
        round: 0,
        message,
    };
    let live = packet(Message::Live {
        tick: guest.through,
    });
    let delayed = packet(Message::Pong(stale));
    guest.receive_packet(live, addr, now, &mut events).unwrap();
    guest.drive(now).unwrap();
    guest
        .receive_packet(delayed, addr, now + Duration::from_millis(5), &mut events)
        .unwrap();
    assert_eq!(guest.stats().unwrap().rtt_ms, 600);
    let tick = guest
        .next_input_tick(guest.through, config.input_delay)
        .unwrap();
    assert!(tick > guest.through + TICK_RATE * 600 / 1000);
    let mut at = now;
    for _ in 0..8 {
        let pong = packet(Message::Pong(guest.latency.sequence));
        guest
            .receive_packet(pong, addr, at + Duration::from_millis(20), &mut events)
            .unwrap();
        at += PING_INTERVAL;
        guest.drive(at).unwrap();
    }
    assert!(guest.latency.delay(config.input_delay) < tick - guest.through);
}

#[cfg(all(test, not(target_arch = "wasm32")))]
fn split_guest(locals: u8) -> (bulanci_core::lockstep::Authority, NetworkClient, UdpSocket) {
    use bulanci_core::lockstep::{Authority, RosterEntry};

    let config = MatchConfig {
        capacity: locals + 1,
        networked: true,
        ..Default::default()
    };
    let roster = (0..config.capacity)
        .map(|id| RosterEntry {
            id,
            name: format!("P{id}"),
            team: id,
        })
        .collect();
    let host = Authority::new(config.clone(), config.simulation().unwrap(), roster).unwrap();
    let socket = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    socket.set_nonblocking(true).unwrap();
    let mut guest = NetworkClient::join_local(
        socket.local_addr().unwrap(),
        &["P1", "P2", "P3"].map(LocalPlayer::new)[..usize::from(locals)],
    )
    .unwrap();
    guest.playing = true;
    guest.set_slots(1, config.capacity).unwrap();
    guest.config = Some(config);
    (host, guest, socket)
}

#[cfg(all(test, not(target_arch = "wasm32")))]
#[test]
fn a_missing_split_input_before_respawn_does_not_turn_a_hold_into_a_shot() {
    use bulanci_core::GameEvent;

    let (mut host, mut guest, socket) = split_guest(2);
    let shoot = |player, tick| InputFrame {
        tick,
        player,
        inputs: FrameInputs {
            shoot: true,
            ..Default::default()
        },
    };
    host.schedule(1, Command::Start).unwrap();
    host.submit(shoot(0, 2)).unwrap();
    while host.tick() < TICK_RATE && host.simulation().player(1).unwrap().is_alive {
        host.advance().unwrap();
    }
    let respawn = host.simulation().player(1).unwrap().respawn_ms.unwrap();
    while host.simulation().elapsed_ms() + u64::from(host.simulation().next_tick_ms()) < respawn {
        host.submit(shoot(1, host.tick() + 1)).unwrap();
        host.advance().unwrap();
    }
    guest.through = host.tick();
    let mut peer = Predictor::new(host.snapshot()).unwrap();
    let tick = host.tick() + 2;
    guest
        .submit_controls(&mut peer, [shoot(1, tick), shoot(2, tick)], false)
        .unwrap();
    let mut bytes = [0; DATAGRAM_LIMIT + 1];
    while let Some((n, _)) = receive(&socket, &mut bytes).unwrap() {
        if let Some(Packet::Direct {
            message: Message::Inputs(inputs),
            ..
        }) = Packet::decode(&bytes[..n])
        {
            for input in inputs {
                host.submit(input).unwrap();
            }
        }
    }
    peer.advance_to(tick).unwrap();
    let gap = host.advance().unwrap();
    let resumed = host.advance().unwrap();
    assert!(host
        .world()
        .events
        .contains(&GameEvent::Respawn { player: 1 }));
    let fired: Vec<_> = host
        .world()
        .events
        .iter()
        .filter_map(|event| match event {
            GameEvent::Fired { player, .. } => Some(*player),
            _ => None,
        })
        .collect();
    assert_eq!(fired, [2]);
    assert_eq!(gap.inputs[1], shoot(1, tick - 1));
    assert_eq!(gap.inputs[2].inputs, FrameInputs::default());
    peer.receive_batch_with([gap, resumed], |_, _| {}).unwrap();
    assert_eq!(peer.rollbacks(), 0);
    assert_eq!(peer.snapshot(), host.snapshot());
}

#[cfg(all(test, not(target_arch = "wasm32")))]
#[test]
fn sudden_delay_growth_batches_split_controls_and_recovers_lost_packets() {
    let (mut host, mut guest, socket) = split_guest(3);
    host.schedule(1, Command::Start).unwrap();
    host.advance().unwrap();
    let mut peer = Predictor::new(host.snapshot()).unwrap();
    guest.through = host.tick();
    guest.high_water = host.tick();
    let delay = host.config().input_delay;
    let controls = |player, tick, tap| InputFrame {
        player,
        tick,
        inputs: FrameInputs {
            right: true,
            next_weapon: tap && player == 3,
            ..Default::default()
        },
    };
    let first = guest.next_input_tick(peer.tick(), delay).unwrap();
    let mut bytes = [0; DATAGRAM_LIMIT + 1];
    let mut last = first;
    let mut lost_bridge = [false; MAX_PLAYERS as usize];
    let mut lost_tap = false;
    let mut burst = 0;
    for jump in [false, true] {
        if jump {
            guest.latency.samples.push_back(1600);
            last = guest.next_input_tick(peer.tick(), delay).unwrap();
            assert_eq!(last - host.tick(), MAX_INPUT_LEAD - MAX_FRAME_GAP);
        }
        for player in 1..host.config().capacity {
            guest
                .submit_predicted(&mut peer, controls(player, last, jump))
                .unwrap();
        }
        while let Some((n, _)) = receive(&socket, &mut bytes).unwrap() {
            let Some(Packet::Direct {
                message: Message::Inputs(inputs),
                ..
            }) = Packet::decode(&bytes[..n])
            else {
                continue;
            };
            assert!((1..=MAX_INPUTS).contains(&inputs.len()));
            if jump {
                burst += 1;
                let player = inputs[0].player as usize;
                if inputs[0].tick == first + 1 && !lost_bridge[player] {
                    lost_bridge[player] = true;
                    continue;
                }
                if !lost_tap && inputs.iter().any(|input| input.inputs.next_weapon) {
                    lost_tap = true;
                    continue;
                }
            }
            for input in inputs {
                host.submit(input).unwrap();
            }
        }
    }
    assert!(lost_tap && lost_bridge[1..].iter().all(|lost| *lost));
    let batches = (last - first).div_ceil(MAX_INPUTS as u64);
    assert!(burst <= 3 * (2 * batches + 1) + 1);
    while host.tick() < last {
        peer.advance().unwrap();
        let frame = host.advance().unwrap();
        if frame.tick >= first {
            for player in 1..host.config().capacity {
                assert_eq!(
                    frame.inputs[player as usize],
                    controls(player, frame.tick, frame.tick == last)
                );
            }
        }
        assert_eq!(peer.hash(), frame.hash);
        peer.receive(frame).unwrap();
    }
    assert_eq!(peer.rollbacks(), 0);
}

#[cfg(all(test, not(target_arch = "wasm32")))]
#[test]
fn resubmitting_a_split_command_does_not_undo_a_later_release() {
    let (mut host, mut guest, _socket) = split_guest(2);
    host.schedule(1, Command::Start).unwrap();
    host.advance().unwrap();
    guest.through = host.tick();
    let mut peer = Predictor::new(host.snapshot()).unwrap();
    let right = |tick, right| InputFrame {
        player: 2,
        tick,
        inputs: FrameInputs {
            right,
            ..Default::default()
        },
    };
    for frame in [
        right(4, true),
        right(5, false),
        right(4, true),
        right(9, true),
    ] {
        guest.submit_predicted(&mut peer, frame).unwrap();
    }
    assert_eq!(
        guest.inputs,
        [right(4, true), right(5, false), right(9, true)]
    );
    guest.through = 5;
    assert!(guest.submit_predicted(&mut peer, right(4, true)).is_err());
    assert!(guest.submit_predicted(&mut peer, right(9, false)).is_err());
    assert_eq!(guest.last_controls[2], Some(right(9, true)));
}

#[cfg(all(test, not(target_arch = "wasm32")))]
#[test]
fn split_lead_jump_repeats_held_and_released_controls_after_a_lost_relay_burst() {
    let (mut host, mut guest, socket) = split_guest(3);
    guest.link = Some(Link::new(
        [3; 16],
        None,
        Some(socket.local_addr().unwrap()),
        Instant::now(),
    ));
    host.schedule(1, Command::Start).unwrap();
    host.advance().unwrap();
    guest.through = host.tick();
    guest.high_water = host.tick();
    let mut peer = Predictor::new(host.snapshot()).unwrap();
    let delay = host.config().input_delay;
    let first = guest.next_input_tick(peer.tick(), delay).unwrap();
    let controls = |player, tick, changed| InputFrame {
        tick,
        player,
        inputs: FrameInputs {
            right: player == 1,
            shoot: if changed { player == 3 } else { player == 1 },
            next_weapon: !changed && player == 2,
            left: player == 3,
            ..Default::default()
        },
    };
    let drain = || {
        let mut bytes = [0; DATAGRAM_LIMIT + 1];
        let mut packets = Vec::new();
        while let Some((n, _)) = receive(&socket, &mut bytes).unwrap() {
            if let Some(Packet::Relay {
                message: Message::Inputs(inputs),
                ..
            }) = Packet::decode(&bytes[..n])
            {
                assert!((1..=MAX_INPUTS).contains(&inputs.len()));
                packets.push(inputs);
            }
        }
        packets
    };
    let initial = [1, 2, 3].map(|player| controls(player, first, false));
    guest
        .submit_controls(&mut peer, initial.clone(), false)
        .unwrap();
    assert_eq!(drain(), [initial.to_vec(), initial[..2].to_vec()]);
    for frame in initial {
        host.submit(frame).unwrap();
    }
    guest.latency.samples.push_back(1600);
    let last = guest.next_input_tick(first, delay).unwrap();
    let current = [1, 2, 3].map(|player| controls(player, last, true));
    guest.submit_controls(&mut peer, current, false).unwrap();
    let burst = drain();
    let packets = (3 * (last - first) as usize).div_ceil(MAX_INPUTS);
    assert_eq!(burst.len(), 2 * packets);
    for frame in burst.into_iter().skip(packets).flatten() {
        assert!(host.submit(frame).unwrap());
    }
    peer.advance_to(last).unwrap();
    while host.tick() < last {
        let frame = host.advance().unwrap();
        if frame.tick >= first {
            for player in 1..=3 {
                let mut expected = controls(player, frame.tick, frame.tick == last);
                if frame.tick > first && frame.tick < last {
                    expected.inputs.shoot = false;
                    expected.inputs.next_weapon = false;
                }
                assert_eq!(frame.inputs[player as usize], expected);
            }
        }
        peer.receive(frame).unwrap();
    }
    assert_eq!(peer.rollbacks(), 0);
    assert_eq!(peer.confirmed_hash(), host.hash());
}

#[cfg(all(test, not(target_arch = "wasm32")))]
#[test]
fn single_submission_sends_immediately_and_retries_without_another_seat() {
    let (mut host, mut guest, socket) = split_guest(3);
    host.schedule(1, Command::Start).unwrap();
    host.advance().unwrap();
    guest.through = host.tick();
    let mut peer = Predictor::new(host.snapshot()).unwrap();
    let shot = InputFrame {
        player: 2,
        tick: 4,
        inputs: FrameInputs {
            shoot: true,
            ..Default::default()
        },
    };
    let drain = || {
        let mut bytes = [0; DATAGRAM_LIMIT + 1];
        let mut sent = Vec::new();
        while let Some((n, _)) = receive(&socket, &mut bytes).unwrap() {
            if let Some(Packet::Direct {
                message: Message::Inputs(inputs),
                ..
            }) = Packet::decode(&bytes[..n])
            {
                sent.extend(inputs);
            }
        }
        sent
    };
    guest.submit_predicted(&mut peer, shot.clone()).unwrap();
    assert_eq!(drain(), [shot.clone(), shot.clone()]);
    let deadline = guest.retry_inputs;
    guest
        .drive(deadline - host.config().tick_duration())
        .unwrap();
    assert!(drain().is_empty());
    guest.drive(deadline).unwrap();
    assert_eq!(drain(), [shot]);
}

#[cfg(all(test, not(target_arch = "wasm32")))]
#[test]
fn split_taps_are_predicted_immediately_and_reach_the_authority_after_burst_loss() {
    use bulanci_core::GameEvent;

    for (rtt, last, jitter) in [
        (350, 350, 0),
        (600, 600, 0),
        (600, 350, 200),
        (1500, 1500, 0),
    ] {
        let (mut host, mut guest, socket) = split_guest(3);
        let config = host.config().clone();
        let mut replay = Replay::new(host.snapshot());
        let mut peer = Predictor::new(host.snapshot()).unwrap();
        guest.latency.samples.extend([rtt, last]);
        guest.latency.jitter_ms = jitter;
        host.schedule(1, Command::Start).unwrap();
        let flight = u64::from(rtt) * TICK_RATE / 1000;
        for _ in 0..flight {
            host.advance().unwrap();
        }
        let mut shot = None;
        let mut bytes = [0; DATAGRAM_LIMIT + 1];
        let mut events = Vec::new();
        let tap = TICK_RATE;
        for visible in 1..=tap + flight {
            host.advance().unwrap();
            let frame = host.frame(visible).unwrap().clone();
            guest
                .handle(Message::Frame(frame), Instant::now(), &mut events)
                .unwrap();
            let Some(NetworkEvent::Frame(frame)) = events.pop() else {
                panic!()
            };
            peer.receive(frame).unwrap();
            let tick = guest
                .next_input_tick(peer.tick(), config.input_delay)
                .unwrap();
            let controls = (1..config.capacity).map(|player| InputFrame {
                player,
                tick,
                inputs: FrameInputs {
                    shoot: player == 1 && visible == tap,
                    next_weapon: player == 2 && visible == tap,
                    right: player == 3 && visible == tap,
                    ..Default::default()
                },
            });
            guest.submit_controls(&mut peer, controls, false).unwrap();
            peer.advance_to(tick).unwrap();
            if visible == tap {
                assert_eq!(peer.tick(), tick, "{rtt}ms, {jitter}ms jitter");
                assert!(peer
                    .world()
                    .events
                    .iter()
                    .any(|e| matches!(e, GameEvent::Fired { player: 1, .. })));
                shot = Some((tick, peer.hash()));
            }
            let mut packets = 0;
            while let Some((n, _)) = receive(&socket, &mut bytes).unwrap() {
                if let Some(Packet::Direct {
                    message: Message::Inputs(inputs),
                    ..
                }) = Packet::decode(&bytes[..n])
                {
                    packets += 1;
                    assert!(inputs.len() <= MAX_INPUTS);
                    if (tap..tap + 2).contains(&visible) {
                        continue;
                    }
                    for input in inputs {
                        host.submit(input).unwrap();
                    }
                }
            }
            assert_eq!(
                packets,
                1 + usize::from(visible == tap),
                "tick {visible}, rtt {rtt}, jitter {jitter}"
            );
        }
        let (tick, hash) = shot.unwrap();
        while host.tick() < tick + 1 {
            host.advance().unwrap();
        }
        let confirmed = host.frame(tick).unwrap();
        assert!(confirmed.inputs[1].inputs.shoot);
        assert!(confirmed.inputs[2].inputs.next_weapon);
        assert!(confirmed.inputs[3].inputs.right);
        assert_eq!(confirmed.hash, hash);
        for frame in host.frames_since(peer.confirmed_tick()) {
            peer.receive(frame.clone()).unwrap();
        }
        replay.record_confirmed(&peer).unwrap();
        assert_eq!(replay.verify().unwrap(), host.snapshot());
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
#[test]
fn both_seats_respond_at_peak_delay_and_reconcile_after_a_sudden_drop() {
    let (mut host, mut guest, socket) = split_guest(2);
    let mut peer = Predictor::new(host.snapshot()).unwrap();
    let mut events = Vec::new();
    let mut bytes = [0; DATAGRAM_LIMIT + 1];
    let delay = host.config().input_delay;
    let spike = TICK_RATE;
    let drop = spike + 3 * TICK_RATE;
    let end = drop + MAX_ADAPTIVE_DELAY * (INPUT_TRIM_INTERVAL + 1);
    let mut shots = Vec::new();
    host.schedule(1, Command::Start).unwrap();
    for visible in 1..=end {
        guest
            .handle(
                Message::Frame(host.advance().unwrap()),
                Instant::now(),
                &mut events,
            )
            .unwrap();
        let Some(NetworkEvent::Frame(frame)) = events.pop() else {
            panic!()
        };
        peer.receive(frame).unwrap();
        if visible == spike {
            guest.latency.samples = VecDeque::from([1600]);
        } else if visible == drop {
            guest.latency.samples = VecDeque::from([20]);
        }
        let tap = visible == spike || visible == end;
        let Some(tick) = guest.next_input_tick(peer.tick(), delay) else {
            assert!(!tap && visible > drop);
            continue;
        };
        let controls = (1..=2).map(|player| InputFrame {
            tick,
            player,
            inputs: FrameInputs {
                shoot: tap,
                ..Default::default()
            },
        });
        guest.submit_controls(&mut peer, controls, false).unwrap();
        peer.advance_to(tick).unwrap();
        if tap {
            assert_eq!(peer.tick(), tick);
            for id in 1..=2 {
                let player = peer.simulation().player(id).unwrap();
                assert_eq!(player.firing_since_ms, Some(peer.simulation().elapsed_ms()));
            }
            shots.push((tick, peer.hash()));
        }
        while let Some((n, _)) = receive(&socket, &mut bytes).unwrap() {
            if let Some(Packet::Direct {
                message: Message::Inputs(inputs),
                ..
            }) = Packet::decode(&bytes[..n])
            {
                for input in inputs {
                    host.submit(input).unwrap();
                }
            }
        }
    }
    assert_eq!(shots[0].0 - spike, MAX_ADAPTIVE_DELAY);
    assert!(shots[1].0 - end <= u64::from(delay) + 1);
    while host.tick() < peer.tick() {
        peer.receive(host.advance().unwrap()).unwrap();
    }
    for (tick, hash) in shots {
        let frame = host.frames_since(tick - 1).next().unwrap();
        assert_eq!(frame.tick, tick);
        assert!(frame.inputs[1].inputs.shoot && frame.inputs[2].inputs.shoot);
        assert_eq!(frame.hash, hash);
    }
    assert_eq!(peer.snapshot(), host.snapshot());
}

#[cfg(all(test, not(target_arch = "wasm32")))]
#[test]
fn a_full_prediction_queue_waits_for_a_confirmed_tick_before_accepting_a_tap() {
    let host = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let mut guest = NetworkClient::join(host.local_addr().unwrap(), "Guest").unwrap();
    let config = MatchConfig::default();
    guest.config = Some(config.clone());
    guest.playing = true;
    guest.slots.push(1);
    guest.high_water = MAX_FRAME_GAP - 1;
    guest.latency.samples.push_back(1600);
    for tick in MAX_INPUT_LEAD - 1..=MAX_INPUT_LEAD {
        assert_eq!(guest.next_input_tick(0, config.input_delay), Some(tick));
        guest
            .submit(InputFrame {
                tick,
                player: 1,
                inputs: FrameInputs::default(),
            })
            .unwrap();
    }
    assert_eq!(guest.next_input_tick(0, config.input_delay), None);
    guest.through += 1;
    assert_eq!(
        guest.next_input_tick(1, config.input_delay),
        Some(MAX_INPUT_LEAD + 1)
    );
}

#[cfg(all(test, not(target_arch = "wasm32")))]
pub(crate) fn sparse_guest(
) -> Result<(NetworkClient, UdpSocket, bulanci_core::lockstep::Authority), Box<dyn std::error::Error>>
{
    use bulanci_core::lockstep::{Authority, RosterEntry};
    let config = MatchConfig {
        capacity: 4,
        networked: true,
        ..Default::default()
    };
    let roster = (0..4)
        .map(|id| RosterEntry {
            id,
            team: id + 2,
            name: format!("P{id}"),
        })
        .collect();
    let mut host = Authority::new(config.clone(), config.simulation()?, roster)?;
    host.schedule(1, Command::Start)?;
    host.advance()?;
    host.schedule(2, Command::Leave(1))?;
    host.advance()?;
    let server = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0))?;
    let players = ["Anna", "Petr"].map(LocalPlayer::new);
    let mut guest = NetworkClient::join_local(server.local_addr()?, &players)?;
    guest.handle(
        Message::Live { tick: host.tick() },
        Instant::now(),
        &mut Vec::new(),
    )?;
    let events = accept_snapshot(&mut guest, host.snapshot())?;
    assert!(matches!(
        events.as_slice(),
        [NetworkEvent::Started { slot: 2, .. }]
    ));
    Ok((guest, server, host))
}

#[cfg(all(test, not(target_arch = "wasm32")))]
fn accept_snapshot(
    guest: &mut NetworkClient,
    snapshot: Snapshot,
) -> Result<Vec<NetworkEvent>, Box<dyn std::error::Error>> {
    let bytes = snapshot.encode()?;
    let mut events = Vec::new();
    for (index, chunk) in bytes.chunks(CHUNK_BYTES).enumerate() {
        guest.handle(
            Message::SnapshotChunk {
                id: snapshot.tick as u32,
                slot: 2,
                tick: snapshot.tick,
                index: index as u32,
                count: bytes.len().div_ceil(CHUNK_BYTES) as u32,
                data: chunk.to_vec(),
            },
            Instant::now(),
            &mut events,
        )?;
    }
    Ok(events)
}

#[cfg(all(test, not(target_arch = "wasm32")))]
#[test]
fn sparse_match_snapshots_validate_both_local_seats() -> Result<(), Box<dyn std::error::Error>> {
    use bulanci_core::lockstep::Authority;
    let (mut guest, _server, mut host) = sparse_guest()?;
    assert!(guest
        .local_players()
        .map(|(slot, player)| (slot, player.name.as_str(), player.color))
        .eq([(2, "P2", 4), (3, "P3", 5)]));
    let mut remaining = Authority::from_snapshot(host.snapshot())?;
    host.schedule(3, Command::Leave(3))?;
    host.advance()?;
    assert!(accept_snapshot(&mut guest, host.snapshot()).is_err());
    assert_eq!(guest.through, 2);
    remaining.schedule(3, Command::Leave(0))?;
    remaining.schedule(3, Command::End)?;
    remaining.advance()?;
    let events = accept_snapshot(&mut guest, remaining.snapshot())?;
    assert!(matches!(events.as_slice(), [NetworkEvent::Snapshot(_)]));
    assert_eq!(guest.roster().len(), 2);
    assert!(guest
        .local_players()
        .map(|(slot, player)| (slot, player.color))
        .eq([(2, 4), (3, 5)]));
    Ok(())
}

#[cfg(all(test, not(target_arch = "wasm32")))]
#[test]
fn stalled_replay_releases_a_split_guest_rematch_despite_heartbeats() -> io::Result<()> {
    for partial in [false, true] {
        let (_, mut guest, socket) = split_guest(2);
        guest.confirm_round_end();
        guest.request_replay()?;
        guest.rematch()?;
        let start = Instant::now();
        let ticket = guest.link.as_ref().unwrap().ticket;
        let mut events = Vec::new();
        let chunk = || Message::ReplayChunk {
            id: 1,
            tick: 20,
            index: 0,
            count: 2,
            data: vec![0; CHUNK_BYTES],
        };
        for offset in [
            Duration::ZERO,
            KEEPALIVE,
            SESSION_TIMEOUT - KEEPALIVE,
            SESSION_TIMEOUT,
        ] {
            let now = start + offset;
            guest.receive_packet(
                Packet::Direct {
                    ticket,
                    round: 0,
                    message: Message::Live { tick: 0 },
                },
                socket.local_addr()?,
                now,
                &mut events,
            )?;
            if partial {
                guest.handle(chunk(), now, &mut events)?;
            }
            guest.drive(now)?;
            guest.poll_replay_and_rematch(now, &mut events)?;
            let mut ready = false;
            let mut bytes = [0; DATAGRAM_LIMIT + 1];
            while let Some((n, _)) = receive(&socket, &mut bytes)? {
                ready |= matches!(
                    Packet::decode(&bytes[..n]),
                    Some(Packet::Direct {
                        message: Message::Rematch,
                        ..
                    })
                );
            }
            assert_eq!(ready, offset == SESSION_TIMEOUT);
        }
        guest.handle(chunk(), start + SESSION_TIMEOUT, &mut events)?;
        assert!(matches!(
            events.as_slice(),
            [NetworkEvent::ReplayUnavailable]
        ));
        assert!(guest.playing && !guest.closed);
    }
    Ok(())
}

#[cfg(all(test, not(target_arch = "wasm32")))]
#[test]
fn a_rematch_waits_for_the_session_to_check_a_late_replay() -> Result<(), Box<dyn std::error::Error>>
{
    let (mut host, mut guest, socket) = split_guest(2);
    let mut earlier = Replay::new(host.snapshot());
    host.schedule(1, Command::Start)?;
    earlier.record(host.advance()?)?;
    host.schedule(2, Command::End)?;
    host.advance()?;
    guest.through = host.tick();
    guest.high_water = host.tick();
    guest.confirm_round_end();
    guest.request_replay()?;
    guest.rematch()?;
    let ticket = guest.link.as_ref().unwrap().ticket;
    let to = SocketAddr::from((Ipv4Addr::LOCALHOST, guest.local_addr()?.port()));
    let deliver = |message| {
        send(
            &socket,
            to,
            &Packet::Direct {
                ticket,
                round: 0,
                message,
            },
        )
    };
    let received_ready = || -> io::Result<bool> {
        let mut bytes = [0; DATAGRAM_LIMIT + 1];
        while let Some((n, _)) = receive(&socket, &mut bytes)? {
            if matches!(
                Packet::decode(&bytes[..n]),
                Some(Packet::Direct {
                    message: Message::Rematch,
                    ..
                })
            ) {
                return Ok(true);
            }
        }
        Ok(false)
    };
    let bytes = earlier.encode()?;
    for (index, data) in bytes.chunks(CHUNK_BYTES).enumerate() {
        deliver(Message::ReplayChunk {
            id: 1,
            tick: earlier.last_tick(),
            count: bytes.len().div_ceil(CHUNK_BYTES) as u32,
            index: index as u32,
            data: data.to_vec(),
        })?;
    }
    let events = guest.poll()?;
    assert!(
        matches!(events.as_slice(), [NetworkEvent::Replay(history)] if history.last_tick() < guest.through)
    );
    assert!(!received_ready()?);
    guest.request_replay()?;
    guest.poll()?;
    assert!(!received_ready()?);
    deliver(Message::ReplayUnavailable)?;
    assert!(matches!(
        guest.poll()?.as_slice(),
        [NetworkEvent::ReplayUnavailable]
    ));
    assert!(received_ready()?);
    Ok(())
}

#[cfg(all(test, not(target_arch = "wasm32")))]
#[test]
fn new_replay_chunks_keep_a_long_download_alive() -> Result<(), Box<dyn std::error::Error>> {
    let (mut host, mut guest, _socket) = split_guest(2);
    let mut replay = Replay::new(host.snapshot());
    host.schedule(1, Command::Start)?;
    for _ in 0..100 {
        replay.record(host.advance()?)?;
    }
    let bytes = replay.encode()?;
    let count = bytes.len().div_ceil(CHUNK_BYTES) as u32;
    assert!(count > 2);
    guest.request_replay()?;
    let mut events = Vec::new();
    let start = Instant::now();
    for (index, data) in bytes.chunks(CHUNK_BYTES).enumerate() {
        let now = start + (SESSION_TIMEOUT - KEEPALIVE) * (index as u32 + 1);
        guest.poll_replay_and_rematch(now, &mut events)?;
        assert!(events.is_empty());
        guest.handle(
            Message::ReplayChunk {
                id: 1,
                tick: replay.last_tick(),
                index: index as u32,
                count,
                data: data.to_vec(),
            },
            now,
            &mut events,
        )?;
    }
    assert!(matches!(events.as_slice(), [NetworkEvent::Replay(full)] if full == &replay));
    Ok(())
}

#[cfg(all(test, not(target_arch = "wasm32")))]
#[test]
fn corrupt_replay_is_rejected_without_disconnecting_local_seats() -> io::Result<()> {
    let (_, mut guest, _socket) = split_guest(2);
    guest.request_replay()?;
    let mut events = Vec::new();
    for _ in 0..2 {
        guest.handle(
            Message::ReplayChunk {
                id: 1,
                tick: 20,
                index: 0,
                count: 1,
                data: vec![0],
            },
            Instant::now(),
            &mut events,
        )?;
    }
    assert!(matches!(
        events.as_slice(),
        [NetworkEvent::ReplayUnavailable]
    ));
    assert!(guest.playing && !guest.closed);
    assert_eq!(guest.slots, [1, 2]);
    Ok(())
}

#[cfg(all(test, not(target_arch = "wasm32")))]
#[test]
fn unavailable_history_ends_only_the_requested_transfer() {
    let broker = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let addr = broker.local_addr().unwrap();
    let mut guest = NetworkClient::broker_join(addr, "room", "Guest").unwrap();
    let now = Instant::now();
    guest.playing = true;
    guest.replay_request = Some(ReplayRequest::new(now));
    let mut events = Vec::new();
    for _ in 0..2 {
        guest
            .handle(Message::ReplayUnavailable, now, &mut events)
            .unwrap();
    }
    assert!(matches!(
        events.as_slice(),
        [NetworkEvent::ReplayUnavailable]
    ));
    assert!(guest.replay_request.is_none());
    assert!(guest.playing && !guest.closed);
    guest
        .handle(Message::Live { tick: 40 }, now, &mut events)
        .unwrap();
    assert_eq!(guest.high_water, 40);
}

#[cfg(all(test, not(target_arch = "wasm32")))]
#[test]
fn expired_reservations_end_relay_recovery_without_dropping_direct_peers() {
    let broker = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let addr = broker.local_addr().unwrap();
    let mut guest = NetworkClient::broker_join(addr, "room", "Guest").unwrap();
    let now = Instant::now();
    let mut events = Vec::new();
    let key = guest.rendezvous.as_ref().unwrap().key;
    let denied = Packet::Denied {
        key,
        reason: "Your reservation expired".into(),
    };
    guest.playing = true;
    guest.link = Some(Link::new(random_token().unwrap(), None, Some(addr), now));
    guest
        .receive_packet(denied.clone(), addr, now, &mut events)
        .unwrap();
    assert!(!guest.closed);
    guest.begin_recovery(now);
    let direct = guest.local_addr().unwrap();
    guest.link.as_mut().unwrap().update_peer(Some(direct));
    guest
        .receive_packet(denied.clone(), addr, now, &mut events)
        .unwrap();
    assert!(!guest.closed);
    guest.link.as_mut().unwrap().update_peer(None);
    guest
        .receive_packet(denied, addr, now, &mut events)
        .unwrap();
    assert!(guest.closed);
    assert!(
        matches!(events.as_slice(), [NetworkEvent::Disconnected(reason)] if reason == "Your reservation expired")
    );
}

#[cfg(all(test, not(target_arch = "wasm32")))]
#[test]
fn frame_retries_respect_round_trip_progress_and_explicit_relay_policy() -> io::Result<()> {
    let broker = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0))?;
    let addr = broker.local_addr()?;
    let direct = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0))?;
    let peer = direct.local_addr()?;
    let mut guest = NetworkClient::broker_join(addr, "room", "Guest")?;
    let ticket = random_token()?;
    let start = Instant::now();
    let mut link = Link::new(ticket, Some(peer), Some(addr), start);
    let (
        _,
        Packet::Direct {
            message: Message::Probe(id),
            ..
        },
    ) = link.probe(start).unwrap()
    else {
        unreachable!()
    };
    link.observe(start, &Message::ProbeAck(id), false);
    guest.link = Some(link);
    guest.playing = true;
    guest.high_water = MAX_FRAME_GAP;
    guest.latency.samples.push_back(400);
    let rtt = Duration::from_millis(400);
    let report = |guest: &mut NetworkClient, now| -> io::Result<bool> {
        guest.report_progress(now)?;
        guest.report_progress(now)?;
        Ok(guest.rendezvous.as_ref().unwrap().prefer_relay(now))
    };
    assert!(!report(&mut guest, start)?);
    assert!(!report(&mut guest, start + RETRY)?);
    assert!(!report(&mut guest, start + rtt)?);
    guest.through += 1;
    guest.high_water += 1;
    assert!(!report(&mut guest, start + rtt + RETRY)?);
    assert!(!report(&mut guest, start + rtt * 2)?);
    let switched = start + rtt * 3;
    assert!(report(&mut guest, switched)?);
    let offer = |client: &mut NetworkClient, at, peer| {
        let key = client.rendezvous.as_ref().unwrap().key;
        client.receive_packet(
            Packet::Offer { key, ticket, peer },
            addr,
            at,
            &mut Vec::new(),
        )
    };
    offer(&mut guest, switched, Some(peer))?;
    assert_eq!(guest.link.as_ref().unwrap().peer, Some(peer));
    offer(&mut guest, switched, None)?;
    offer(&mut guest, switched + RETRY, Some(peer))?;
    assert_eq!(guest.route(), Some(Route::Relay));
    offer(&mut guest, switched + LEASE_REFRESH, Some(peer))?;
    assert_eq!(guest.link.as_ref().unwrap().peer, Some(peer));
    let mut forced = NetworkClient::rendezvous(addr, "room", &[LocalPlayer::new("Relay")], true)?;
    offer(&mut forced, start, Some(peer))?;
    offer(&mut forced, switched + LEASE_REFRESH, Some(peer))?;
    assert_eq!(forced.route(), Some(Route::Relay));
    Ok(())
}

#[cfg(all(test, not(target_arch = "wasm32")))]
#[test]
fn silent_direct_play_retries_the_first_recovery_request_over_the_broker() {
    let broker = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    broker.set_nonblocking(true).unwrap();
    let addr = broker.local_addr().unwrap();
    let direct = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let peer = direct.local_addr().unwrap();
    let mut guest = NetworkClient::broker_join(addr, "room", "Guest").unwrap();
    let ticket = random_token().unwrap();
    let now = Instant::now();
    let mut link = Link::new(ticket, Some(peer), Some(addr), now);
    let (
        _,
        Packet::Direct {
            message: Message::Probe(id),
            ..
        },
    ) = link.probe(now).unwrap()
    else {
        unreachable!()
    };
    link.observe(now, &Message::ProbeAck(id), false);
    guest.playing = true;
    guest.slots.push(1);
    guest.link = Some(link);
    guest.drive(now + KEEPALIVE).unwrap();
    assert_eq!(guest.route(), Some(Route::Direct));
    guest.drive(now + KEEPALIVE * 2).unwrap();
    assert!(guest.recovering);
    assert_eq!(guest.route(), Some(Route::Relay));
    let mut bytes = [0; DATAGRAM_LIMIT + 1];
    let mut resumed = false;
    while let Some((n, _)) = receive(&broker, &mut bytes).unwrap() {
        if let Some(Packet::Relay {
            ticket: sent,
            message: Message::Join,
            ..
        }) = Packet::decode(&bytes[..n])
        {
            assert_eq!(sent, ticket);
            resumed = true;
        }
    }
    assert!(resumed);
}

#[cfg(all(test, not(target_arch = "wasm32")))]
fn progress_packets(socket: &UdpSocket) -> Vec<u64> {
    let mut bytes = [0; DATAGRAM_LIMIT + 1];
    let mut requests = Vec::new();
    while let Some((n, _)) = receive(socket, &mut bytes).unwrap() {
        if let Some(Packet::Direct {
            message: Message::Progress { through } | Message::MissingFrames { through, .. },
            ..
        }) = Packet::decode(&bytes[..n])
        {
            requests.push(through);
        }
    }
    requests
}

#[cfg(all(test, not(target_arch = "wasm32")))]
#[test]
fn snapshot_progress_covers_the_history_window() -> Result<(), Box<dyn std::error::Error>> {
    let (mut guest, server, mut host) = sparse_guest()?;
    server.set_nonblocking(true)?;
    host.advance()?;
    accept_snapshot(&mut guest, host.snapshot())?;
    let horizon = host.tick() + HISTORY_TICKS as u64;
    let mut now = Instant::now();
    let mut reports = Vec::new();
    while host.tick() < horizon + TICK_RATE {
        now += host.config().tick_duration_after(host.tick());
        let frame = Message::Frame(host.advance()?);
        guest.link.as_mut().unwrap().observe(now, &frame, false);
        guest.handle(frame, now, &mut Vec::new())?;
        guest.drive(now)?;
        reports.extend(progress_packets(&server));
    }
    assert!(reports.len() > 1);
    assert!((horizon - TICK_RATE..=horizon).contains(reports.last().unwrap()));
    Ok(())
}

#[cfg(all(test, not(target_arch = "wasm32")))]
#[test]
fn selective_repairs_track_new_holes_across_long_reordered_round_trips(
) -> Result<(), Box<dyn std::error::Error>> {
    let (mut guest, server, mut host) = sparse_guest()?;
    server.set_nonblocking(true)?;
    let start = host.tick();
    let mut tape = Replay::new(host.snapshot());
    guest.latency.samples.push_back(1_260);
    let now = Instant::now();
    let mut events = Vec::new();
    let requests = || -> io::Result<Vec<(u64, Vec<u8>)>> {
        let mut bytes = [0; DATAGRAM_LIMIT + 1];
        let mut requests = Vec::new();
        while let Some((n, _)) = receive(&server, &mut bytes)? {
            if let Some(Packet::Direct {
                message: Message::MissingFrames { through, missing },
                ..
            }) = Packet::decode(&bytes[..n])
            {
                requests.push((through, missing));
            }
        }
        Ok(requests)
    };
    let mut lost = Vec::new();
    for offset in 1..=97 {
        let frame = host.advance()?;
        if matches!(offset, 1 | 3 | 72 | 92) {
            lost.push(frame);
        } else {
            guest.handle(Message::Frame(frame), now, &mut events)?;
        }
        if offset == 76 {
            guest.drive(now)?;
            assert_eq!(requests()?, [(start, vec![1, 3, 72])]);
        }
    }
    assert!(events.is_empty());
    guest.drive(now + RETRY)?;
    assert_eq!(requests()?, [(start, vec![92])]);
    let first = lost.remove(0);
    lost.reverse();
    guest.handle(Message::Frames(lost.clone()), now + RETRY, &mut events)?;
    guest.handle(Message::Frames(lost), now + RETRY, &mut events)?;
    assert!(events.is_empty());
    guest.handle(Message::Frame(first), now + RETRY, &mut events)?;
    guest.drive(now + RETRY)?;
    assert!(requests()?.is_empty());
    assert_eq!(guest.through, host.tick());
    assert_eq!(events.len(), 97);
    for event in events {
        let NetworkEvent::Frame(frame) = event else {
            panic!("unexpected event")
        };
        tape.record(frame)?;
    }
    assert_eq!(tape.verify()?.hash, host.hash());
    Ok(())
}

#[cfg(all(test, not(target_arch = "wasm32")))]
#[test]
fn missing_frames_wait_for_the_measured_round_trip_before_retrying() {
    let host = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    host.set_nonblocking(true).unwrap();
    let mut guest = NetworkClient::join(host.local_addr().unwrap(), "Guest").unwrap();
    guest.slots.push(0);
    guest.playing = true;
    guest.latency.samples.push_back(1_260);
    guest.latency.jitter_ms = 24;
    let now = Instant::now();
    let mut events = Vec::new();
    let mut probe = |time| {
        let frame = Message::Live { tick: 1 };
        guest.link.as_mut().unwrap().observe(time, &frame, false);
        guest.handle(frame, time, &mut events).unwrap();
        guest.drive(time).unwrap();
        progress_packets(&host)
    };
    assert_eq!(probe(now), [0]);
    for elapsed in [RETRY, KEEPALIVE, KEEPALIVE * 2, Duration::from_millis(1260)] {
        assert!(
            probe(now + elapsed).is_empty(),
            "duplicate after {elapsed:?}"
        );
    }
    assert_eq!(probe(now + Duration::from_millis(1300)), [0]);
}

#[cfg(all(test, not(target_arch = "wasm32")))]
#[test]
fn recovery_advances_on_full_frame_windows_and_retries_only_stalled_gaps() {
    let host = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    host.set_nonblocking(true).unwrap();
    let mut guest = NetworkClient::join(host.local_addr().unwrap(), "Guest").unwrap();
    guest.slots.push(0);
    guest.playing = true;
    let now = Instant::now();
    let mut events = Vec::new();
    let mut progress = |guest: &mut NetworkClient, time, messages: Vec<Message>| {
        for message in messages {
            guest.link.as_mut().unwrap().observe(time, &message, false);
            guest.handle(message, time, &mut events).unwrap();
        }
        guest.drive(time).unwrap();
        progress_packets(&host)
    };
    let frame = |tick| {
        Message::Frame(AuthoritativeFrame {
            tick,
            inputs: Vec::new(),
            commands: Vec::new(),
            hash: [0; 32],
        })
    };
    let end = FRAME_WINDOW * 2;
    assert_eq!(progress(&mut guest, now, vec![frame(end)]), [0]);
    let first = (1..=FRAME_WINDOW).map(frame).collect();
    assert_eq!(progress(&mut guest, now, first), [FRAME_WINDOW]);
    let partial = (FRAME_WINDOW + 1..end - 1).map(frame).collect();
    assert!(progress(&mut guest, now, partial).is_empty());
    assert_eq!(progress(&mut guest, now + RETRY, vec![]), [end - 2]);
    assert!(progress(&mut guest, now + RETRY, vec![frame(end - 1)]).is_empty());
    assert_eq!(guest.through, end);
    let tail = end + TICK_RATE * 2;
    let config = MatchConfig::default();
    let mut at = now + RETRY;
    for tick in end + 1..=tail {
        at += config.tick_duration_after(tick - 1);
        assert!(progress(&mut guest, at, vec![frame(tick)]).is_empty());
    }
    assert!(progress(&mut guest, at + RETRY, vec![frame(tail)]).is_empty());
    assert_eq!(
        progress(&mut guest, at + KEEPALIVE, vec![frame(tail)]),
        [tail]
    );
    let stale = Message::Live { tick: tail };
    assert_eq!(
        progress(&mut guest, at + KEEPALIVE * 2, vec![stale]),
        [tail]
    );
}

#[cfg(target_arch = "wasm32")]
pub(crate) mod browser;

#[cfg(any(test, target_arch = "wasm32"))]
#[path = "network/browser_flow.rs"]
mod browser_flow;

#[cfg(target_arch = "wasm32")]
impl NetworkClient {
    pub fn host_websocket_local(
        url: &str,
        room: &str,
        locals: &[LocalPlayer],
        config: MatchConfig,
        source: LevelSource,
        interactive: bool,
    ) -> io::Result<Self> {
        let broker = SocketAddr::from((Ipv4Addr::LOCALHOST, BROKER_PORT));
        let socket = Socket::new(broker, Some(url), DATAGRAM_LIMIT)?;
        Self::create_room(socket, broker, room, locals, config, source, interactive)
    }

    pub fn join_websocket(url: &str, name: &str) -> io::Result<Self> {
        Self::join_websocket_local(url, None, &[LocalPlayer::new(name)])
    }

    pub fn join_websocket_local(
        url: &str,
        room: Option<&str>,
        locals: &[LocalPlayer],
    ) -> io::Result<Self> {
        let port = if room.is_some() {
            BROKER_PORT
        } else {
            DEFAULT_PORT
        };
        let server = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
        let socket = Socket::new(server, Some(url), DATAGRAM_LIMIT)?;
        Self::connect(socket, server, locals, room, true)
    }
}
