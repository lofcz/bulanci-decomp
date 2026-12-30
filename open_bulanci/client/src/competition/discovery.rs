use bulanci_core::arena::{lan::Listing, DEFAULT_PORT};
use bulanci_core::transport::Token;
use std::net::SocketAddr;
use std::time::Duration;

pub(super) const ROWS: usize = 4;

#[derive(Clone)]
pub(super) struct Game {
    pub listing: Listing,
    pub addr: SocketAddr,
    pub latency: Duration,
    #[cfg(not(target_arch = "wasm32"))]
    sent: std::time::Instant,
}

pub(super) struct Discovery {
    pub port: u16,
    pub games: Vec<Game>,
    pub error: Option<String>,
    selected: Option<Token>,
    #[cfg(not(target_arch = "wasm32"))]
    worker: Option<native::Worker>,
}

impl Default for Discovery {
    fn default() -> Self {
        Self {
            port: DEFAULT_PORT,
            games: Vec::new(),
            error: None,
            selected: None,
            #[cfg(not(target_arch = "wasm32"))]
            worker: None,
        }
    }
}

impl Discovery {
    pub fn reset(&mut self, port: u16) {
        *self = Self {
            port,
            ..Self::default()
        };
    }

    pub fn poll(&mut self) {
        #[cfg(not(target_arch = "wasm32"))]
        {
            if self.worker.is_none() && self.error.is_none() {
                match native::Worker::start(self.port) {
                    Ok(worker) => self.worker = Some(worker),
                    Err(error) => self.error = Some(error.to_string()),
                }
            }
            if let Some(worker) = &self.worker {
                if let Some((games, error)) = worker.update() {
                    self.games = games;
                    self.error = error;
                }
            }
        }
        if self.selected.is_none() {
            self.select(0);
        }
    }

    pub fn index(&self) -> Option<usize> {
        let id = self.selected?;
        self.games.iter().position(|g| g.listing.instance == id)
    }

    pub fn current(&self) -> Option<&Game> {
        self.index().and_then(|i| self.games.get(i))
    }

    pub fn first(&self) -> usize {
        self.index().unwrap_or_default() / ROWS * ROWS
    }

    pub fn select(&mut self, index: usize) {
        if let Some(game) = self.games.get(index) {
            self.selected = Some(game.listing.instance);
        }
    }

    pub fn advance(&mut self, delta: i32) {
        if !self.games.is_empty() {
            let first = if delta < 0 { self.games.len() - 1 } else { 0 };
            let next = self.index().map_or(first, |current| {
                (current as i32 + delta).rem_euclid(self.games.len() as i32) as usize
            });
            self.select(next);
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod native {
    use super::*;
    use crate::network::{LanBrowser, LanProbe};
    use bulanci_core::arena::lan::query;
    use bulanci_core::transport::{random_token, receive, DATAGRAM_LIMIT};
    use std::{
        collections::VecDeque,
        io,
        sync::{Arc, Mutex},
        thread,
        time::Instant,
    };

    const REFRESH: Duration = Duration::from_secs(1);
    const EXPIRY: Duration = Duration::from_secs(3);
    const MAX_GAMES: usize = 128;
    const RECEIVE_BUDGET: usize = 64;

    type Update = (Vec<Game>, Option<String>);

    pub(super) struct Worker {
        latest: Arc<Mutex<Option<Update>>>,
    }

    impl Worker {
        pub fn start(port: u16) -> io::Result<Self> {
            let latest = Arc::new(Mutex::new(None));
            let target = Arc::downgrade(&latest);
            thread::Builder::new()
                .name("arena-lan".into())
                .spawn(move || {
                    let mut scan = Scan::default();
                    let mut games = Vec::new();
                    let mut error = None;
                    while target.strong_count() > 0 {
                        if scan.poll(port, &mut games, &mut error) {
                            let Some(slot) = target.upgrade() else { return };
                            *slot.lock().unwrap() = Some((games.clone(), error.clone()));
                        }
                        let elapsed = scan.last.unwrap().elapsed();
                        let ms = if elapsed < Duration::from_millis(100) {
                            2
                        } else {
                            25
                        };
                        thread::sleep(Duration::from_millis(ms));
                    }
                })?;
            Ok(Self { latest })
        }

        pub fn update(&self) -> Option<Update> {
            self.latest.lock().unwrap().take()
        }
    }

    #[derive(Default)]
    struct Scan {
        probes: Vec<LanProbe>,
        queries: VecDeque<(Token, Instant)>,
        last: Option<Instant>,
    }

    impl Scan {
        fn poll(&mut self, port: u16, games: &mut Vec<Game>, error: &mut Option<String>) -> bool {
            let now = Instant::now();
            let mut changed = false;
            if self.last.is_none_or(|t| now.duration_since(t) >= REFRESH) {
                let addresses = LanBrowser::destinations(port);
                let sent = Instant::now();
                self.expire(games, sent);
                self.last = Some(sent);
                *error = self.send(&addresses, sent).err().map(|e| e.to_string());
                changed = true;
            }
            match self.read(games, Instant::now()) {
                Ok(received) => changed || received,
                Err(e) => {
                    *error = Some(e.to_string());
                    self.probes.clear();
                    true
                }
            }
        }

        fn expire(&mut self, games: &mut Vec<Game>, now: Instant) {
            self.queries
                .retain(|&(_, t)| now.duration_since(t) < EXPIRY);
            games.retain(|g| now.duration_since(g.sent) < EXPIRY);
        }

        fn send(&mut self, addresses: &[SocketAddr], now: Instant) -> io::Result<()> {
            let token = random_token()?;
            let bytes = query(token);
            let mut sent = false;
            let mut failure = None;
            for ipv6 in [false, true] {
                let mut family = addresses.iter().filter(|a| a.is_ipv6() == ipv6).peekable();
                let Some(&&first) = family.peek() else {
                    continue;
                };
                if !self.probes.iter().any(|probe| probe.ipv6 == ipv6) {
                    match LanProbe::new(first) {
                        Ok(probe) => self.probes.push(probe),
                        Err(e) => {
                            failure = Some(e);
                            continue;
                        }
                    }
                }
                let probe = self.probes.iter().find(|p| p.ipv6 == ipv6).unwrap();
                for addr in family {
                    match probe.socket.send_to(&bytes, addr) {
                        Ok(_) => sent = true,
                        Err(e) => failure = Some(e),
                    }
                }
            }
            if !sent {
                return Err(failure.unwrap_or_else(|| io::Error::other("LAN unavailable")));
            }
            self.queries.push_back((token, now));
            Ok(())
        }

        fn read(&self, games: &mut Vec<Game>, now: Instant) -> io::Result<bool> {
            let mut bytes = [0; DATAGRAM_LIMIT + 1];
            let mut received = false;
            for probe in &self.probes {
                for _ in 0..RECEIVE_BUDGET {
                    let Some((n, addr)) = receive(&probe.socket, &mut bytes)? else {
                        break;
                    };
                    self.accept(games, now, addr, &bytes[..n]);
                    received = true;
                }
            }
            Ok(received)
        }

        fn accept(&self, games: &mut Vec<Game>, now: Instant, addr: SocketAddr, packet: &[u8]) {
            let Some((nonce, listing)) = Listing::decode(packet) else {
                return;
            };
            let Some(&(_, sent)) = self.queries.iter().find(|(id, _)| *id == nonce) else {
                return;
            };
            let previous = games
                .iter()
                .position(|g| g.listing.instance == listing.instance);
            if let Some(i) = previous {
                let old = &games[i];
                if sent < old.sent
                    || (sent == old.sent
                        && (old.addr.ip().is_loopback() || !addr.ip().is_loopback()))
                {
                    return;
                }
            }
            if games
                .iter()
                .any(|g| g.addr == addr && g.listing.instance != listing.instance && g.sent >= sent)
            {
                return;
            }
            games.retain(|g| g.addr != addr || g.listing.instance == listing.instance);
            let id = listing.instance;
            let hide = listing.phase == bulanci_core::arena::Phase::Finished;
            let game = Game {
                listing,
                addr,
                sent,
                latency: now.duration_since(sent),
            };
            if hide {
                games.retain(|g| g.listing.instance != id);
            } else if let Some(slot) = games.iter_mut().find(|g| g.listing.instance == id) {
                *slot = game;
            } else if games.len() < MAX_GAMES {
                games.push(game);
            }
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        use bulanci_core::arena::{
            host::Host,
            wire::{Link, Update},
            Mode, Settings,
        };
        use std::net::{Ipv4Addr, Ipv6Addr, UdpSocket};

        fn receive_reply(scan: &Scan, host: &mut Host) -> Vec<u8> {
            let socket = &scan.probes[0].socket;
            let mut buf = [0; DATAGRAM_LIMIT + 1];
            let until = Instant::now() + Duration::from_secs(2);
            loop {
                host.poll().unwrap();
                if let Some((n, _)) = receive(socket, &mut buf).unwrap() {
                    return buf[..n].to_vec();
                }
                assert!(Instant::now() < until);
                std::thread::yield_now();
            }
        }

        #[test]
        fn only_live_queries_can_refresh_or_replace_listings() {
            let mut scan = Scan::default();
            let mut games = Vec::new();
            let mut host = Host::bind(
                (Ipv4Addr::LOCALHOST, 0).into(),
                Settings::new(Mode::Tdm),
                None,
                false,
            )
            .unwrap();
            let addr = host.local_addr().unwrap();
            host.advertise("Morning", 1).unwrap();
            let start = Instant::now();
            scan.send(&[addr], start).unwrap();
            let packet = receive_reply(&scan, &mut host);
            Scan::default().accept(&mut games, start, addr, &packet);
            assert!(games.is_empty());
            let alias = (Ipv4Addr::new(192, 0, 2, 1), addr.port()).into();
            scan.accept(&mut games, start, alias, &packet);
            scan.accept(&mut games, start, addr, &packet);
            scan.accept(&mut games, start, alias, &packet);
            assert_eq!(games.len(), 1);
            assert_eq!(games[0].addr, addr);
            host.advertise("Evening", 2).unwrap();
            let now = start + REFRESH;
            scan.send(&[addr], now).unwrap();
            let second = receive_reply(&scan, &mut host);
            scan.accept(&mut games, now, addr, &second);
            scan.accept(&mut games, now, addr, &packet);
            assert_eq!(games.len(), 1);
            assert_eq!(games[0].listing.name, "Evening");
            scan.expire(&mut games, start + EXPIRY);
            assert_eq!(games.len(), 1);
            scan.expire(&mut games, now + EXPIRY);
            scan.accept(&mut games, now + EXPIRY, addr, &second);
            assert!(games.is_empty());
        }

        #[test]
        fn paging_tracks_the_selected_host_when_listings_move_or_expire() {
            let mut view = Discovery::default();
            let mut scan = Scan::default();
            let mut host = Host::bind(
                (Ipv4Addr::LOCALHOST, 0).into(),
                Settings::new(Mode::Tdm),
                None,
                false,
            )
            .unwrap();
            let addr = host.local_addr().unwrap();
            let now = Instant::now();
            for index in 0..=ROWS {
                host.advertise(&format!("Server {index}"), 1).unwrap();
                scan.send(&[addr], now).unwrap();
                let packet = receive_reply(&scan, &mut host);
                let peer = (Ipv4Addr::new(192, 0, 2, 1 + index as u8), addr.port()).into();
                scan.accept(&mut view.games, now, peer, &packet);
            }
            assert_eq!(view.games.len(), ROWS + 1);
            view.select(0);
            view.advance(-1);
            assert_eq!(view.first(), ROWS);
            let id = view.current().unwrap().listing.instance;
            view.games.remove(0);
            assert_eq!(view.first(), 0);
            assert_eq!(view.current().unwrap().listing.instance, id);
            view.games.pop();
            assert!(view.current().is_none());
            view.advance(1);
            assert_eq!(view.index(), Some(0));
        }

        #[test]
        fn discovery_joins_actual_ipv4_and_ipv6_games_and_detects_full_seats() {
            let mut scan = Scan::default();
            let mut games = Vec::new();
            let mut settings = Settings::new(Mode::Lives);
            settings.seats = 2;
            let mut hosts = vec![Host::bind(
                (Ipv4Addr::LOCALHOST, 0).into(),
                settings,
                Some("Red"),
                false,
            )
            .unwrap()];
            if UdpSocket::bind((Ipv6Addr::LOCALHOST, 0)).is_ok() {
                hosts.push(
                    Host::bind(
                        (Ipv6Addr::LOCALHOST, 0).into(),
                        settings,
                        Some("Blue"),
                        false,
                    )
                    .unwrap(),
                );
            }
            let addresses: Vec<_> = hosts
                .iter_mut()
                .map(|host| {
                    host.advertise("Pillows", 0).unwrap();
                    host.local_addr().unwrap()
                })
                .collect();
            for step in 0..=1 {
                let now = Instant::now() + REFRESH * step;
                scan.send(&addresses, now).unwrap();
                let until = Instant::now() + Duration::from_secs(2);
                while games.len() != hosts.len() || games.iter().any(|g: &Game| g.sent < now) {
                    for host in &mut hosts {
                        host.poll().unwrap();
                    }
                    scan.read(&mut games, now).unwrap();
                    assert!(Instant::now() < until);
                }
                for host in &mut hosts {
                    let game = games
                        .iter()
                        .find(|g| g.addr == host.local_addr().unwrap())
                        .unwrap();
                    assert!(game.listing.available(true));
                    assert_eq!(game.listing.available(false), step == 0);
                    if step != 0 {
                        continue;
                    }
                    assert_eq!(host.connections(), 0);
                    let socket = UdpSocket::bind((game.addr.ip(), 0)).unwrap();
                    socket.connect(game.addr).unwrap();
                    socket
                        .set_read_timeout(Some(Duration::from_secs(1)))
                        .unwrap();
                    let mut link = Link::new(random_token().unwrap(), "Visitor", false);
                    for expected in [Update::Challenge, Update::Accepted] {
                        socket.send(&link.join().unwrap()).unwrap();
                        host.poll().unwrap();
                        let mut buf = [0; DATAGRAM_LIMIT + 1];
                        let n = socket.recv(&mut buf).unwrap();
                        assert_eq!(link.receive(&buf[..n]).unwrap(), expected);
                    }
                    assert_eq!(link.seat, Some(1));
                    assert_eq!(host.connections(), 1);
                }
            }
        }
    }
}
