use crate::input::Input;
use std::net::SocketAddr;

use bulanci_core::engine::MAX_LOCAL_PLAYERS;
use bulanci_core::levels::{LevelDescriptor, STOCK_LEVELS};
use bulanci_core::lockstep::MAX_PLAYERS;
use bulanci_core::scene::host::LobbyOptions;
use bulanci_core::transport::{valid_room, valid_text, BROKER_PORT, DEFAULT_PORT, MAX_NAME};
use bulanci_core::WeaponMode;
use serde::{Deserialize, Serialize};
use winit::keyboard::KeyCode;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LocalPlayer {
    pub name: String,
    pub color: u8,
    pub keys: [KeyCode; 6],
}

pub(super) struct PlayerEntry {
    pub name: String,
    pub color: u8,
}

impl From<&LocalPlayer> for PlayerEntry {
    fn from(player: &LocalPlayer) -> Self {
        Self {
            name: player.name.clone(),
            color: player.color,
        }
    }
}

impl PlayerEntry {
    pub fn invalid(players: &[Self], local: std::ops::Range<usize>) -> Option<(usize, String)> {
        for i in local {
            let name = players[i].name.trim();
            if !valid_text(name, MAX_NAME) {
                return Some((i, format!("Zadejte jméno hráče číslo {}.", i + 1)));
            }
            if players
                .iter()
                .enumerate()
                .any(|(slot, other)| slot != i && other.name.trim() == name)
            {
                return Some((i, format!("Jméno \"{name}\" je již použito.")));
            }
        }
        None
    }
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
            Self::Kills => format!("Kdo {limit}-krát zasáhne soupeře, vyhrál."),
            Self::Time => format!("Hra končí po {limit} vteřinách."),
            Self::Lives => format!("Kdo bude {limit}-krát zabit, skončil."),
        }
    }
}

#[derive(Clone, Copy)]
pub(super) struct RoundSelection {
    pub level: u32,
    pub mode: Mode,
    pub weapon_mode: WeaponMode,
    pub limits: [u32; 3],
}

impl From<&Settings> for RoundSelection {
    fn from(settings: &Settings) -> Self {
        Self {
            level: settings.level,
            mode: settings.mode,
            weapon_mode: settings.weapon_mode,
            limits: settings.limits,
        }
    }
}

impl RoundSelection {
    pub fn set_rules(&mut self, mode: Mode, limit: u32) {
        self.mode = mode;
        self.limits[mode as usize] = limit;
    }

    pub fn limit(self) -> u32 {
        self.limits[self.mode as usize]
    }
}

pub(super) struct RuleEditor {
    pub mode: Mode,
    limits: [String; 3],
    pub entry: LineEdit,
}

impl RuleEditor {
    pub fn new(round: RoundSelection) -> Self {
        Self {
            mode: round.mode,
            limits: round.limits.map(|value| value.to_string()),
            entry: LineEdit::default(),
        }
    }

    pub fn text(&self) -> &str {
        &self.limits[self.mode as usize]
    }

    pub fn limit(&self) -> Option<u32> {
        self.text()
            .parse()
            .ok()
            .filter(|value| self.mode.range().contains(value))
    }

    pub fn focus(&mut self, now_ms: u64) {
        self.entry.focus(self.text().len(), now_ms, false);
    }

    pub fn edit(&mut self, input: &Input, now_ms: u64) {
        let digits = self.mode.range().end().ilog10() as usize + 1;
        self.entry.edit(
            &mut self.limits[self.mode as usize],
            input,
            now_ms,
            |ch| ch.is_ascii_digit(),
            |text| text.len() <= digits,
        );
    }
}

#[derive(Default)]
pub(crate) struct LineEdit {
    pub cursor: usize,
    overwrite: bool,
    pub selected: bool,
    blink_start: u64,
}

impl LineEdit {
    pub fn focus(&mut self, end: usize, now_ms: u64, selected: bool) {
        self.cursor = end;
        self.overwrite = false;
        self.selected = selected;
        self.blink_start = now_ms;
    }

    pub fn caret(&self, now_ms: u64) -> Option<(usize, bool)> {
        const BLINK_MS: u64 = 1000;
        let phase = now_ms.saturating_sub(self.blink_start) / BLINK_MS;
        (!self.selected && phase % 2 == 0).then_some((self.cursor, self.overwrite))
    }

    pub fn edit(
        &mut self,
        text: &mut String,
        input: &Input,
        now_ms: u64,
        accepts: impl Fn(char) -> bool,
        fits: impl Fn(&str) -> bool,
    ) {
        use KeyCode::*;
        if input.down(ControlLeft) || input.down(ControlRight) {
            if input.just_pressed(KeyA) {
                self.selected = true;
                self.cursor = text.len();
            }
            return;
        }
        for key in &input.edit_keys {
            match key {
                Backspace | Delete if self.selected => {
                    text.clear();
                    self.cursor = 0;
                }
                ArrowLeft if self.selected => self.cursor = 0,
                Backspace | ArrowLeft if self.cursor > 0 => {
                    self.cursor = text[..self.cursor].char_indices().next_back().unwrap().0;
                    if *key == Backspace {
                        text.remove(self.cursor);
                    }
                }
                Delete if self.cursor < text.len() => {
                    text.remove(self.cursor);
                }
                ArrowRight if self.cursor < text.len() => {
                    self.cursor += text[self.cursor..].chars().next().unwrap().len_utf8();
                }
                ArrowRight | End if self.selected => self.cursor = text.len(),
                Home if self.cursor > 0 => self.cursor = 0,
                End if self.cursor < text.len() => self.cursor = text.len(),
                Insert => self.overwrite = !self.overwrite,
                _ => continue,
            }
            self.selected = false;
            self.blink_start = now_ms;
        }
        for ch in input.text.chars().filter(|ch| accepts(*ch)) {
            let at = if self.selected { 0 } else { self.cursor };
            let mut proposed = if self.selected {
                String::new()
            } else {
                text.clone()
            };
            if self.overwrite && at < proposed.len() {
                proposed.remove(at);
            }
            proposed.insert(at, ch);
            if fits(&proposed) {
                *text = proposed;
                self.selected = false;
                self.cursor = at + ch.len_utf8();
                self.blink_start = now_ms;
            }
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub music: u8,
    pub effects: u8,
    pub fullscreen: bool,
    pub lobby: LobbyOptions,
    #[serde(deserialize_with = "Settings::read_profiles")]
    pub profiles: [LocalPlayer; 6],
    pub level: u32,
    pub level_guid: String,
    pub mode: Mode,
    pub weapon_mode: WeaponMode,
    pub limits: [u32; 3],
    pub history_page: usize,
    pub lan_address: String,
    pub broker: String,
    pub room: String,
    pub records: std::collections::BTreeMap<String, Vec<ScoreRow>>,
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
            fullscreen: cfg!(target_os = "android"),
            lobby: LobbyOptions::default(),
            profiles: [
                player("Bulík", 0, arrows),
                player("Bulík", 0, esdf),
                player("Uzlík", 2, numpad),
                player("Bulík", 0, esdf),
                player("Uzlík", 2, ijkl),
                player("Mazlík", 4, numpad),
            ],
            level: 0x10140,
            level_guid: String::new(),
            mode: Mode::Time,
            weapon_mode: WeaponMode::AllWeapons,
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
    fn read_profiles<'de, D: serde::Deserializer<'de>>(
        source: D,
    ) -> Result<[LocalPlayer; 6], D::Error> {
        let rows = serde_json::Value::deserialize(source)?;
        let mut settings = Self::default();
        let mut controls = [[None; 6]; 6];
        for (index, player) in settings.profiles.iter_mut().enumerate() {
            let row = &rows[index];
            if let Some(name) = row["name"].as_str().filter(|s| valid_text(s, MAX_NAME)) {
                player.name = name.to_owned();
            }
            if let Some(color) = row["color"]
                .as_u64()
                .filter(|&c| c < u64::from(super::ColorSet::COUNT))
            {
                player.color = color as u8;
            }
            controls[index] =
                std::array::from_fn(|action| KeyCode::deserialize(&row["keys"][action]).ok());
        }
        settings.restore_controls(controls);
        Ok(settings.profiles)
    }

    pub(crate) fn restore_controls(&mut self, saved: [[Option<KeyCode>; 6]; 6]) {
        let mut saved = saved.into_iter();
        for count in 1..=MAX_LOCAL_PLAYERS {
            let mut available = self
                .players(count)
                .iter()
                .flat_map(|player| player.keys)
                .collect::<std::collections::BTreeSet<_>>();
            let mut missing = Vec::new();
            for (player, keys) in self.players_mut(count).iter_mut().zip(&mut saved) {
                for (binding, key) in player.keys.iter_mut().zip(keys) {
                    if let Some(key) = key {
                        *binding = key;
                        available.remove(&key);
                    } else {
                        missing.push(binding);
                    }
                }
            }
            missing.retain(|binding| !available.remove(&**binding));
            for (binding, key) in missing.into_iter().zip(available) {
                *binding = key;
            }
        }
    }

    pub(crate) fn remember_lobby(&mut self, route: &str) -> bool {
        let Some(options) = Lobby::options(route) else {
            return false;
        };
        if self.lobby == options {
            return false;
        }
        self.lobby = options;
        true
    }

    pub(crate) fn normalize_lobby(&mut self) {
        let options = &mut self.lobby;
        options.total = options.total.clamp(1, MAX_PLAYERS);
        options.local = options.local.clamp(1, MAX_LOCAL_PLAYERS);
        if !options.join {
            options.local = options.local.min(options.total as usize);
        }
    }

    pub(crate) fn installed_level<'a>(
        &self,
        levels: &'a [LevelDescriptor],
    ) -> Option<&'a LevelDescriptor> {
        levels
            .iter()
            .find(|level| level.key == self.level)
            .map(|level| crate::library::current_revision(levels, level))
            .or_else(|| {
                if self.level_guid.is_empty() {
                    return None;
                }
                levels
                    .iter()
                    .filter(|level| level.guid == self.level_guid)
                    .max_by_key(|level| level.version)
            })
            .or_else(|| {
                levels
                    .iter()
                    .min_by_key(|level| (!STOCK_LEVELS.contains(&level.key), level.version))
            })
    }

    pub(crate) fn select_level(&mut self, level: &LevelDescriptor) {
        self.level = level.key;
        if STOCK_LEVELS.contains(&level.key) {
            self.level_guid.clear();
        } else {
            self.level_guid.clone_from(&level.guid);
        }
    }

    pub(crate) fn players(&self, count: usize) -> &[LocalPlayer] {
        let start = count * (count - 1) / 2;
        &self.profiles[start..start + count]
    }

    pub(super) fn players_mut(&mut self, count: usize) -> &mut [LocalPlayer] {
        let start = count * (count - 1) / 2;
        &mut self.profiles[start..start + count]
    }

    #[cfg(test)]
    pub(crate) fn limit(&self) -> u32 {
        self.limits[self.mode as usize]
    }

    pub(super) fn record(&mut self, level_guid: &str, player: &ScoreRow) -> Option<usize> {
        let board = self.records.entry(level_guid.to_owned()).or_default();
        if board.is_empty() {
            board.extend(ScoreRow::initial_records());
        }
        let mut position = board.len();
        board.push(player.clone());
        bulanci_core::rank_scores(board, ScoreRow::difference, |left, right| {
            if position == left {
                position = right;
            } else if position == right {
                position = left;
            }
        });
        board.truncate(6);
        (position < board.len()).then_some(position)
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
    pub weapon_mode: WeaponMode,
    pub limit: u32,
    pub network: Network,
    pub address: String,
    pub room: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LanGame {
    pub instance: bulanci_core::transport::Token,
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
    victim_counts: [u32; bulanci_core::lockstep::MAX_PLAYERS as usize],
    #[serde(skip)]
    pub(super) tallies: Vec<(u8, u32)>,
}

impl ScoreRow {
    fn initial_records() -> impl Iterator<Item = Self> {
        ["Žezlík", "Kapslík", "Čmelík", "Uhlík", "Terčík", "Cvalík"]
            .into_iter()
            .zip([30, 25, 20, 15, 10, 5])
            .map(|(name, kills)| Self::record(name.into(), kills, 10))
    }

    pub(crate) fn merge_level_records(board: &mut Vec<Self>, mut previous: Vec<Self>) {
        if board.is_empty() {
            *board = previous;
            return;
        }
        for starter in Self::initial_records() {
            if board.iter().any(|row| row.matches_record(&starter)) {
                if let Some(index) = previous.iter().position(|row| row.matches_record(&starter)) {
                    previous.remove(index);
                }
            }
        }
        if !previous.is_empty() {
            board.extend(previous);
            Self::rank(board, Self::difference);
            board.truncate(6);
        }
    }

    pub(crate) fn record(name: String, kills: i32, deaths: i32) -> Self {
        Self {
            name,
            color: 0,
            kills,
            deaths,
            score: kills.saturating_sub(deaths),
            victim_counts: Default::default(),
            tallies: Vec::new(),
        }
    }

    pub(crate) fn rank(rows: &mut [Self], score: fn(&Self) -> i32) {
        bulanci_core::rank_scores(rows, score, |_, _| {});
    }

    pub fn from_world(world: &bulanci_core::WorldState) -> Vec<Self> {
        Self::from_match(world, Default::default())
    }

    pub(super) fn from_match(
        world: &bulanci_core::WorldState,
        mut seat_colors: [Option<u8>; bulanci_core::lockstep::MAX_PLAYERS as usize],
    ) -> Vec<Self> {
        let mut players: Vec<_> = world
            .players
            .iter()
            .filter(|player| !player.is_bot())
            .collect();
        players.sort_by_key(|player| player.id);
        for player in &players {
            seat_colors[player.id as usize] = Some(player.color);
        }
        players
            .into_iter()
            .map(|player| {
                let mut row = Self {
                    name: player.name.clone(),
                    color: player.color,
                    kills: player.kills,
                    deaths: player.deaths,
                    score: world.round.ranking_score(player),
                    victim_counts: player.kills_by_victim,
                    tallies: Vec::new(),
                };
                row.update_tallies(seat_colors);
                row
            })
            .collect()
    }

    pub(super) fn update_tallies(
        &mut self,
        seat_colors: [Option<u8>; bulanci_core::lockstep::MAX_PLAYERS as usize],
    ) {
        self.tallies.clear();
        for (color, count) in seat_colors.into_iter().zip(self.victim_counts) {
            if let Some(color) = color.filter(|_| count != 0) {
                self.tallies.push((color, count));
            }
        }
    }

    pub(crate) fn difference(&self) -> i32 {
        self.kills.saturating_sub(self.deaths)
    }

    pub(super) fn matches_record(&self, other: &Self) -> bool {
        self.kills == other.kills && self.deaths == other.deaths && self.name == other.name
    }
}

#[derive(Clone, Debug)]
pub enum MenuAction {
    StartLocal(MatchSetup),
    Host(MatchSetup),
    Join(MatchSetup),
    StartRoom { map_key: u32, revision: u32 },
    NetworkPause(bool),
    SendChat { slot: u8, text: String },
    Resume,
    Restart,
    Replay,
    EndRound,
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
    pub browser: bool,
}

impl Lobby {
    fn options(route: &str) -> Option<LobbyOptions> {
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
        let internet = match parts.next()? {
            "lan" => false,
            "internet" => true,
            _ => return None,
        };
        if parts.next().is_some()
            || !(1..=MAX_PLAYERS).contains(&total)
            || !(1..=MAX_LOCAL_PLAYERS).contains(&local)
            || (!join && local > total as usize)
        {
            return None;
        }
        Some(LobbyOptions {
            join,
            total,
            local,
            internet,
        })
    }

    pub fn parse(route: &str, browser: bool) -> Option<Self> {
        let LobbyOptions {
            join,
            total,
            local,
            internet,
        } = Self::options(route)?;
        let mut network = if internet {
            Network::Internet
        } else {
            Network::Lan
        };
        if !join {
            if local == total as usize {
                network = Network::Local;
            } else if browser {
                network = Network::Internet;
            }
        }
        Some(Self {
            join,
            total: if join { 4 } else { total },
            local,
            network,
            browser,
        })
    }

    pub fn setup(
        self,
        settings: &Settings,
        round: RoundSelection,
        entries: &[PlayerEntry],
    ) -> Result<MatchSetup, String> {
        let mut players = settings.players(self.local).to_vec();
        for (player, entry) in players.iter_mut().zip(entries) {
            player.name = entry.name.trim().to_owned();
            player.color = entry.color;
        }
        let (address, room) = match self.network {
            Network::Local => (String::new(), String::new()),
            Network::Lan if !self.join => (format!("0.0.0.0:{DEFAULT_PORT}"), String::new()),
            Network::Lan => (self.lan_endpoint(&settings.lan_address)?, String::new()),
            Network::Internet => {
                let room = settings.room.trim();
                if !valid_room(room) {
                    return Err("Zadejte název místnosti.".into());
                }
                (
                    self.endpoint(&settings.broker, BROKER_PORT)?,
                    room.to_owned(),
                )
            }
        };
        Ok(MatchSetup {
            level: round.level,
            players,
            total: self.total,
            mode: round.mode,
            weapon_mode: round.weapon_mode,
            limit: round.limit(),
            network: self.network,
            address,
            room,
        })
    }

    pub fn lan_endpoint(self, address: &str) -> Result<String, String> {
        self.endpoint(address, DEFAULT_PORT)
    }

    fn endpoint(self, input: &str, port: u16) -> Result<String, String> {
        let address = input.trim();
        if self.browser && address.contains("://") {
            return gateway_url(address);
        }
        server_address(address, port)
    }
}

fn gateway_url(address: &str) -> Result<String, String> {
    let error = "Zadejte adresu brány ve tvaru ws://server nebo wss://server.";
    let (scheme, rest) = address.split_once("://").ok_or(error)?;
    if !matches!(scheme, "ws" | "wss")
        || address.contains('#')
        || address.chars().any(|c| c.is_whitespace() || c.is_control())
    {
        return Err(error.into());
    }
    let host = rest.split(['/', '?']).next().unwrap_or_default();
    if let Some(ip) = host.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
        ip.parse::<std::net::Ipv6Addr>().map_err(|_| error)?;
    } else {
        if host.parse::<std::net::Ipv6Addr>().is_ok() {
            return Err(error.into());
        }
        server_address(host, if scheme == "ws" { 80 } else { 443 })?;
    }
    Ok(address.into())
}

fn server_address(address: &str, port: u16) -> Result<String, String> {
    if let Some(socket) = crate::network::socket_literal(address, port) {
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

#[test]
fn browser_gateways_preserve_paths_and_explicit_ports() {
    let browser = Lobby::parse("setup/join/4/1/lan", true).unwrap();
    let native = Lobby::parse("setup/join/4/1/lan", false).unwrap();
    for url in [
        "ws://localhost:34569",
        "wss://games.example/play?room=a-b_2",
        "wss://[::1]/gateway",
        "ws://[::1]:34570/test",
    ] {
        assert_eq!(browser.endpoint(url, BROKER_PORT).unwrap(), url);
        assert!(native.endpoint(url, BROKER_PORT).is_err());
    }
    for invalid in [
        "https://host",
        "ws://",
        "ws:///?test",
        "wss://host:0",
        "wss://host/#bad",
        "ws://::1",
        "ws://[host]",
    ] {
        assert!(gateway_url(invalid).is_err());
    }
}
