use super::{wire::broker::MAX_SPECTATORS, wire_id, Phase, Settings, NAME_LIMIT};
use crate::transport::{valid_text, Token};
use serde::{Deserialize, Serialize};

const DISCOVER: &[u8; 4] = b"OBL?";
const ANNOUNCE: &[u8; 4] = b"OBL!";
const VERSION_END: usize = DISCOVER.len() + std::mem::size_of::<[u8; 32]>();
const HEADER: usize = VERSION_END + std::mem::size_of::<Token>();
const QUERY_SIZE: usize = 128;

pub fn query(nonce: Token) -> [u8; QUERY_SIZE] {
    let mut packet = [0; QUERY_SIZE];
    packet[..DISCOVER.len()].copy_from_slice(DISCOVER);
    packet[DISCOVER.len()..VERSION_END].copy_from_slice(&wire_id());
    packet[VERSION_END..HEADER].copy_from_slice(&nonce);
    packet
}

fn header(packet: &[u8], kind: &[u8; 4]) -> Option<Token> {
    if !(HEADER..=QUERY_SIZE).contains(&packet.len())
        || !packet.starts_with(kind)
        || packet[kind.len()..VERSION_END] != wire_id()
    {
        return None;
    }
    packet[VERSION_END..HEADER].try_into().ok()
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Listing {
    pub instance: Token,
    pub name: String,
    pub settings: Settings,
    pub phase: Phase,
    pub players: u8,
    pub open: u8,
    pub spectators: u8,
    pub waiting_for: u8,
}

impl Listing {
    pub fn decode(packet: &[u8]) -> Option<(Token, Self)> {
        let token = header(packet, ANNOUNCE)?;
        let (game, tail) = postcard::take_from_bytes::<Self>(&packet[HEADER..]).ok()?;
        if !tail.is_empty()
            || !valid_text(&game.name, NAME_LIMIT)
            || game.settings.validate().is_err()
            || game.players.saturating_add(game.open) > game.settings.seats
            || game.spectators as usize > MAX_SPECTATORS
            || game.waiting_for > game.settings.seats
        {
            return None;
        }
        Some((token, game))
    }

    pub fn available(&self, watch: bool) -> bool {
        self.phase != Phase::Finished
            && if watch {
                (self.spectators as usize) < MAX_SPECTATORS
            } else {
                self.open > 0
            }
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub(super) mod host {
    use super::*;
    use crate::arena::{Frame, MAX_PLAYERS};
    use crate::transport::random_token;
    use anyhow::{ensure, Result};
    use std::time::{Duration, Instant};

    pub struct Advertiser {
        instance: Token,
        name: String,
        wait: u8,
        since: Instant,
        replies: usize,
    }

    impl Advertiser {
        pub fn new(name: &str, wait: u8) -> Result<Self> {
            ensure!(valid_text(name, NAME_LIMIT), "invalid arena name");
            Ok(Self {
                instance: random_token()?,
                name: name.trim().to_owned(),
                wait,
                since: Instant::now(),
                replies: 0,
            })
        }

        pub fn reply(
            &mut self,
            packet: &[u8],
            frame: &Frame,
            spectators: usize,
            now: Instant,
        ) -> Option<Vec<u8>> {
            if packet.len() != QUERY_SIZE {
                return None;
            }
            let token = header(packet, DISCOVER)?;
            if packet != query(token) {
                return None;
            }
            if now.saturating_duration_since(self.since) >= Duration::from_secs(1) {
                self.since = now;
                self.replies = 0;
            }
            if self.replies >= 4 * (MAX_PLAYERS + MAX_SPECTATORS) {
                return None;
            }
            self.replies += 1;
            let mut players = 0;
            let mut open = 0;
            for p in frame.players.iter().filter(|p| p.connected && !p.kicked) {
                if p.bot {
                    open += 1;
                } else {
                    players += 1;
                }
            }
            let listing = Listing {
                instance: self.instance,
                name: self.name.clone(),
                settings: Settings {
                    bot_skill: frame.bot_skill,
                    mode: frame.mode,
                    economy: frame.economy,
                    map: frame.map,
                    seats: frame.players.len() as u8,
                    limit: frame.limit,
                    seed: frame.seed,
                },
                phase: frame.phase,
                players,
                open,
                spectators: spectators as u8,
                waiting_for: if frame.tick == 0 { self.wait } else { 0 },
            };
            let mut response = Vec::with_capacity(QUERY_SIZE);
            response.extend_from_slice(ANNOUNCE);
            response.extend_from_slice(&packet[DISCOVER.len()..HEADER]);
            let response = postcard::to_extend(&listing, response).ok()?;
            (response.len() <= packet.len()).then_some(response)
        }
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    use crate::arena::{Arena, Mode, MAX_LIMIT};
    use std::time::Instant;

    #[test]
    fn maximum_announcement_fits_the_probe_and_tracks_live_seats() {
        let settings = Settings {
            limit: MAX_LIMIT,
            seed: u64::MAX,
            ..Settings::new(Mode::BattleRoyale)
        };
        let mut game = Arena::new(settings).unwrap();
        let name = "š".repeat(NAME_LIMIT / 2);
        let mut host = host::Advertiser::new(&name, settings.seats).unwrap();
        let nonce = [12; 16];
        let request = query(nonce);
        let bytes = host
            .reply(&request, &game.frame, 0, Instant::now())
            .unwrap();
        assert!(bytes.len() <= request.len());
        let (received, listing) = Listing::decode(&bytes).unwrap();
        assert_eq!(received, nonce);
        assert_eq!(listing.name, name);
        assert_eq!(listing.settings, settings);
        assert_eq!(listing.waiting_for, 100);
        assert_eq!(listing.open, 100);
        assert!(listing.available(true) && listing.available(false));
        game.frame.tick = 1;
        game.frame.map = 0;
        for seat in &mut game.frame.players {
            seat.bot = false;
        }
        game.frame.players[0].kicked = true;
        let bytes = host
            .reply(&request, &game.frame, MAX_SPECTATORS, Instant::now())
            .unwrap();
        let (_, updated) = Listing::decode(&bytes).unwrap();
        assert_eq!(updated.instance, listing.instance);
        assert_eq!(updated.settings.map, 0);
        assert_eq!(
            (updated.players, updated.open, updated.waiting_for),
            (99, 0, 0)
        );
        assert!(!updated.available(true) && !updated.available(false));
    }

    #[test]
    fn malformed_or_incompatible_datagrams_are_ignored() {
        let arena = Arena::new(Settings::new(Mode::Tdm)).unwrap();
        let mut host = host::Advertiser::new("Server", 0).unwrap();
        let mut packet = query([23; 16]);
        let now = Instant::now();
        let mut bytes = host.reply(&packet, &arena.frame, 0, now).unwrap();
        for n in 0..packet.len() {
            assert!(host.reply(&packet[..n], &arena.frame, 0, now).is_none());
        }
        for n in 0..bytes.len() {
            assert!(Listing::decode(&bytes[..n]).is_none());
        }
        assert!(host.reply(&bytes, &arena.frame, 0, now).is_none());
        assert!(Listing::decode(&packet).is_none());
        packet[VERSION_END - 1] ^= 1;
        assert!(host.reply(&packet, &arena.frame, 0, now).is_none());
        bytes[VERSION_END - 1] ^= 1;
        assert!(Listing::decode(&bytes).is_none());
        bytes[VERSION_END - 1] ^= 1;
        bytes.push(0);
        assert!(Listing::decode(&bytes).is_none());
    }

    #[test]
    fn public_games_announce_without_reserving_seats_and_rooms_go_private() {
        use crate::arena::host::Host;
        use std::net::{Ipv4Addr, UdpSocket};
        use std::time::Duration;

        let address = (Ipv4Addr::LOCALHOST, 0).into();
        let client = UdpSocket::bind(address).unwrap();
        let broker = UdpSocket::bind(address).unwrap();
        client
            .set_read_timeout(Some(Duration::from_millis(100)))
            .unwrap();
        let mut host = Host::bind(address, Settings::new(Mode::Ctf), Some("Vlna"), false).unwrap();
        let mut response = [0; QUERY_SIZE];
        let mut ask = |host: &mut Host| {
            client
                .send_to(&query([29; 16]), host.local_addr().unwrap())
                .unwrap();
            host.poll().unwrap();
            let size = client.recv(&mut response).ok()?;
            Listing::decode(&response[..size]).map(|(_, game)| game)
        };
        assert!(ask(&mut host).is_none());
        host.advertise("Vlna", 0).unwrap();
        let listing = ask(&mut host).unwrap();
        assert_eq!(listing.name, "Vlna");
        assert_eq!((listing.players, listing.open), (1, 11));
        assert_eq!(host.connections(), 0);
        host.register(broker.local_addr().unwrap(), "Private")
            .unwrap();
        assert!(host.advertise("Vlna", 0).is_err());
        assert!(ask(&mut host).is_none());
    }
}
