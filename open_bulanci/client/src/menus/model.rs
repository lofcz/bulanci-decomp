use std::net::SocketAddr;

use bulanci_core::transport::{valid_room, valid_text, BROKER_PORT, DEFAULT_PORT, MAX_NAME};
use serde::{Deserialize, Serialize};
use winit::keyboard::KeyCode;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LocalPlayer {
    pub name: String,
    pub color: u8,
    pub keys: [KeyCode; 6],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Mode {
    Kills,
    Time,
    Lives,
}

impl Mode {
    pub(super) fn range(self) -> std::ops::RangeInclusive<u32> {
        match self {
            Self::Time => 10..=9999,
            Self::Kills | Self::Lives => 5..=999,
        }
    }

    pub(super) fn caption(self, limit: u32) -> String {
        match self {
            Self::Kills => format!("Kdo {limit}krát zasáhne soupeře, vyhrál."),
            Self::Time => format!("Hra končí po {limit} vteřinách."),
            Self::Lives => format!("Kdo bude {limit}krát zabit, skončil."),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub music: u8,
    pub effects: u8,
    pub fullscreen: bool,
    pub profiles: [LocalPlayer; 6],
    pub level: u32,
    pub mode: Mode,
    pub limits: [u32; 3],
    pub history_page: usize,
    pub lan_address: String,
    pub broker: String,
    pub room: String,
    pub records: std::collections::BTreeMap<u32, Vec<ScoreRow>>,
}

impl Default for Settings {
    fn default() -> Self {
        use KeyCode::*;
        let arrows = [ArrowLeft, ArrowRight, ArrowUp, ArrowDown, Space, KeyC];
        let esdf = [KeyS, KeyF, KeyE, KeyD, KeyA, KeyQ];
        let ijkl = [KeyJ, KeyL, KeyI, KeyK, KeyM, KeyN];
        let numpad = [Numpad4, Numpad6, Numpad8, Numpad5, Numpad0, Numpad1];
        let player = |name: &str, color, keys| LocalPlayer {
            name: name.into(),
            color,
            keys,
        };
        Self {
            music: 50,
            effects: 50,
            fullscreen: false,
            profiles: [
                player("Bulík", 0, arrows),
                player("Bulík", 0, esdf),
                player("Uzlík", 2, numpad),
                player("Bulík", 0, esdf),
                player("Uzlík", 2, ijkl),
                player("Mazlík", 4, numpad),
            ],
            level: 0x10140,
            mode: Mode::Time,
            limits: [30, 180, 30],
            history_page: 0,
            lan_address: format!("127.0.0.1:{DEFAULT_PORT}"),
            broker: format!("127.0.0.1:{BROKER_PORT}"),
            room: String::new(),
            records: std::collections::BTreeMap::new(),
        }
    }
}

impl Settings {
    pub(crate) fn players(&self, count: usize) -> &[LocalPlayer] {
        let start = count * (count - 1) / 2;
        &self.profiles[start..start + count]
    }

    pub(super) fn players_mut(&mut self, count: usize) -> &mut [LocalPlayer] {
        let start = count * (count - 1) / 2;
        &mut self.profiles[start..start + count]
    }

    pub(crate) fn limit(&self) -> u32 {
        self.limits[self.mode as usize]
    }

    pub(super) fn record(&mut self, player: &ScoreRow) -> bool {
        let board = self.records.entry(self.level).or_insert_with(|| {
            ["Žezlík", "Kapslík", "Čmelík", "Uhlík", "Terčík", "Cvalík"]
                .into_iter()
                .zip([30, 25, 20, 15, 10, 5])
                .map(|(name, kills)| ScoreRow {
                    name: name.into(),
                    color: 0,
                    kills,
                    deaths: 10,
                    score: kills - 10,
                    tallies: Vec::new(),
                })
                .collect()
        });
        let retained = board.len() < 6
            || board
                .iter()
                .any(|existing| existing.difference() < player.difference());
        board.push(player.clone());
        board.sort_by_key(|row| std::cmp::Reverse(row.difference()));
        board.truncate(6);
        retained
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Network {
    Local,
    Lan,
    Internet,
}

#[derive(Clone, Debug)]
pub struct MatchSetup {
    pub level: u32,
    pub players: Vec<LocalPlayer>,
    pub total: u8,
    pub mode: Mode,
    pub limit: u32,
    pub network: Network,
    pub address: String,
    pub room: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LanGame {
    pub address: SocketAddr,
    pub name: String,
    pub players: u8,
    pub capacity: u8,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ScoreRow {
    pub name: String,
    pub color: u8,
    pub kills: i32,
    pub deaths: i32,
    pub score: i32,
    #[serde(skip)]
    pub(super) tallies: Vec<(u8, u32)>,
}

impl ScoreRow {
    pub fn from_world(world: &bulanci_core::WorldState) -> Vec<Self> {
        world
            .players
            .iter()
            .filter(|player| !player.is_bot())
            .map(|player| {
                let tallies = player
                    .kills_by_victim
                    .iter()
                    .enumerate()
                    .filter(|(_, count)| **count != 0)
                    .filter_map(|(id, count)| {
                        let victim = world.players.iter().find(|other| other.id as usize == id)?;
                        Some((victim.color, *count))
                    })
                    .collect();
                Self {
                    name: player.name.clone(),
                    color: player.color,
                    kills: player.kills,
                    deaths: player.deaths,
                    score: world.round.ranking_score(player),
                    tallies,
                }
            })
            .collect()
    }

    pub(super) fn difference(&self) -> i32 {
        self.kills.saturating_sub(self.deaths)
    }
}

#[derive(Clone, Debug)]
pub enum MenuAction {
    StartLocal(MatchSetup),
    Host(MatchSetup),
    Join(MatchSetup),
    Resume,
    Restart,
    Replay,
    LeaveMatch,
    ApplySettings,
    Quit,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Lobby {
    pub join: bool,
    pub total: u8,
    pub local: usize,
    pub network: Network,
}

impl Lobby {
    pub fn parse(route: &str) -> Option<Self> {
        let mut parts = route.split('/');
        if parts.next()? != "setup" {
            return None;
        }
        let join = match parts.next()? {
            "create" => false,
            "join" => true,
            _ => return None,
        };
        let total: u8 = parts.next()?.parse().ok()?;
        let local: usize = parts.next()?.parse().ok()?;
        let mut network = match parts.next()? {
            "lan" => Network::Lan,
            "internet" => Network::Internet,
            _ => return None,
        };
        if parts.next().is_some() || !(1..=4).contains(&total) || !(1..=3).contains(&local) {
            return None;
        }
        if !join {
            if local > total as usize {
                return None;
            }
            if local == total as usize {
                network = Network::Local;
            }
        }
        Some(Self {
            join,
            total: if join { 4 } else { total },
            local,
            network,
        })
    }

    pub fn setup(self, settings: &Settings) -> Result<MatchSetup, String> {
        let mut players = settings.players(self.local).to_vec();
        for player in &mut players {
            player.name = player.name.trim().to_owned();
        }
        for (i, player) in players.iter().enumerate() {
            if !valid_text(&player.name, MAX_NAME) {
                return Err(format!("Zadejte jméno hráče číslo {}.", i + 1));
            }
            if players[..i].iter().any(|other| other.name == player.name) {
                return Err(format!("Jméno „{}“ je již použito.", player.name));
            }
        }
        let (address, room) = match self.network {
            Network::Local => (String::new(), String::new()),
            Network::Lan if !self.join => (format!("0.0.0.0:{DEFAULT_PORT}"), String::new()),
            Network::Lan => (
                endpoint(&settings.lan_address, DEFAULT_PORT)?,
                String::new(),
            ),
            Network::Internet => {
                let room = settings.room.trim();
                if !valid_room(room) {
                    return Err("Zadejte název místnosti.".into());
                }
                (endpoint(&settings.broker, BROKER_PORT)?, room.to_owned())
            }
        };
        Ok(MatchSetup {
            level: settings.level,
            players,
            total: self.total,
            mode: settings.mode,
            limit: settings.limit(),
            network: self.network,
            address,
            room,
        })
    }
}

fn endpoint(input: &str, port: u16) -> Result<String, String> {
    let address = input.trim();
    if let Ok(ip) = address.parse::<std::net::IpAddr>() {
        return Ok(SocketAddr::new(ip, port).to_string());
    }
    if let Ok(socket) = address.parse::<SocketAddr>() {
        if socket.port() != 0 {
            return Ok(socket.to_string());
        }
    }
    let (host, port) = match address.rsplit_once(':') {
        Some((host, value)) => (host, value.parse().unwrap_or(0)),
        None => (address, port),
    };
    if port == 0
        || !host.chars().any(|c| c.is_ascii_alphabetic())
        || !host.split('.').all(|label| {
            !label.is_empty()
                && label
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || c == b'-')
        })
    {
        return Err("Zadejte název nebo IP adresu počítače a platný port.".into());
    }
    Ok(format!("{host}:{port}"))
}
