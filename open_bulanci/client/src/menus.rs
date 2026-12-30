mod chat;
#[cfg(any(test, target_os = "android"))]
pub(crate) use chat::TextEdit;
#[cfg(all(test, not(target_arch = "wasm32")))]
mod client_tests;
mod history;
mod layout;
mod model;
mod movie;
mod portraits;
mod render;
mod room;
mod scroll;
#[cfg(test)]
mod tests;

use bulanci_core::levels::{LevelDescriptor, STOCK_LEVELS};
use std::collections::{BTreeSet, VecDeque};
use winit::keyboard::KeyCode;

use crate::audio::MenuCue;
use crate::gfx::Texture;
use crate::input::Input;
use layout::{Control, Field, Target};
pub use model::{LanGame, LocalPlayer, MatchSetup, MenuAction, Mode, Network, ScoreRow, Settings};
use model::{LineEdit, Lobby, PlayerEntry, RoundSelection, RuleEditor};
pub use movie::{MovieAudio, MovieEvent};
use portraits::ColorSet;
pub(crate) use render::draw_poem_line;
use scroll::Bar;

fn press_point(input: &Input) -> (i32, i32) {
    let (x, y) = input.pressed_at.unwrap_or(input.mouse);
    (x.floor() as i32, y.floor() as i32)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Page {
    Lobby(Lobby),
    LanAddress(Lobby),
    LanGames(Lobby),
    InvalidName(usize),
    Keys(usize),
    Rules,
    Settings,
    Help,
    History,
    Pause,
    Scores,
    Waiting,
    Replay,
    Message,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum PauseOwner {
    Offline,
    Local,
    Remote,
}

struct Rematch {
    ready: u8,
    total: u8,
    requested: bool,
}

enum SavedDialog {
    Balance {
        music: u8,
        effects: u8,
    },
    Keys {
        count: usize,
        slot: usize,
        keys: [KeyCode; 6],
    },
}

impl SavedDialog {
    fn restore(&self, settings: &mut Settings) {
        match *self {
            Self::Balance { music, effects } => {
                settings.music = music;
                settings.effects = effects;
            }
            Self::Keys { count, slot, keys } => settings.players_mut(count)[slot].keys = keys,
        }
    }
}

pub struct Menus {
    pub settings: Settings,
    pub(crate) cue: Option<MenuCue>,
    #[cfg(target_os = "android")]
    pub(crate) document: Option<crate::android::Document>,
    levels: Vec<LevelDescriptor>,
    search_titles: Vec<String>,
    visible_levels: Vec<usize>,
    search: String,
    previews: Vec<std::cell::OnceCell<Option<u32>>>,
    map_images: VecDeque<(u32, Texture)>,
    unavailable_images: BTreeSet<u32>,
    pages: Vec<Page>,
    parent_focus: Vec<Option<Target>>,
    pause_owner: PauseOwner,
    pause_button: Target,
    paused_for_settings: bool,
    chat: chat::Chat,
    saved: Option<SavedDialog>,
    lobby_round: RoundSelection,
    history: Vec<Vec<history::Item>>,
    movie: Option<movie::Playback>,
    scores: Vec<ScoreRow>,
    score_level: Option<String>,
    record_index: Option<usize>,
    rematch: Option<Rematch>,
    portraits: portraits::Portraits,
    animation_start: std::cell::Cell<Option<u64>>,
    credits_started: Option<u64>,
    games: Vec<LanGame>,
    lan_query: String,
    lan_selected: Option<bulanci_core::transport::Token>,
    lan_started: u64,
    room: Option<room::Room>,
    roster: Vec<String>,
    capacity: u8,
    level_left: i32,
    level_top: i32,
    game_top: i32,
    scroll_hold: Option<scroll::Hold>,
    replay: bool,
    touchscreen: bool,
    focus: Option<Target>,
    press: Option<Target>,
    cursor: (i32, i32),
    hovered: Option<(Page, Target)>,
    last_tick: Option<u64>,
    capture: Option<usize>,
    editing: Option<Field>,
    entry: LineEdit,
    entries: Vec<PlayerEntry>,
    advances: std::cell::OnceCell<[i32; 256]>,
    rules: RuleEditor,
    message: String,
    art: render::Art,
}

impl Menus {
    pub fn new(mut settings: Settings, mut levels: Vec<LevelDescriptor>) -> Self {
        levels.sort_by_key(|level| level.version);
        settings.music = settings.music.min(100);
        settings.effects = settings.effects.min(100);
        for player in &mut settings.profiles {
            player.color = player.color.min(7);
        }
        for mode in [Mode::Kills, Mode::Time, Mode::Lives] {
            let limit = &mut settings.limits[mode as usize];
            let range = mode.range();
            *limit = (*limit).clamp(*range.start(), *range.end());
        }
        if let Some(level) = settings.installed_level(&levels) {
            settings.select_level(level);
        }
        let lobby_round = RoundSelection::from(&settings);
        Self {
            rules: RuleEditor::new(lobby_round),
            settings,
            cue: None,
            #[cfg(target_os = "android")]
            document: None,
            visible_levels: (0..levels.len()).collect(),
            search: String::new(),
            previews: vec![std::cell::OnceCell::new(); levels.len()],
            search_titles: levels
                .iter()
                .map(|level| level.title.to_lowercase())
                .collect(),
            map_images: VecDeque::new(),
            unavailable_images: BTreeSet::new(),
            levels,
            pages: Vec::new(),
            parent_focus: Vec::new(),
            pause_owner: PauseOwner::Offline,
            pause_button: Target::Resume,
            paused_for_settings: false,
            chat: chat::Chat::default(),
            saved: None,
            lobby_round,
            history: Vec::new(),
            movie: None,
            scores: Vec::new(),
            score_level: None,
            record_index: None,
            rematch: None,
            portraits: portraits::Portraits::default(),
            animation_start: std::cell::Cell::new(None),
            credits_started: None,
            games: Vec::new(),
            lan_query: String::new(),
            lan_selected: None,
            lan_started: 0,
            room: None,
            roster: Vec::new(),
            capacity: 0,
            level_left: 0,
            level_top: 0,
            scroll_hold: None,
            game_top: 0,
            replay: false,
            touchscreen: cfg!(target_os = "android"),
            focus: None,
            press: None,
            cursor: (-1, -1),
            hovered: None,
            last_tick: None,
            capture: None,
            editing: None,
            entry: LineEdit::default(),
            entries: Vec::new(),
            advances: std::cell::OnceCell::new(),
            message: String::new(),
            art: render::Art::new(),
        }
    }

    pub fn active(&self) -> bool {
        !self.pages.is_empty()
    }

    pub(crate) fn showing_history(&self) -> bool {
        self.page() == Some(Page::History)
    }

    pub(crate) fn showing_scores(&self) -> bool {
        self.page() == Some(Page::Scores)
    }

    pub(crate) fn showing_lobby(&self) -> bool {
        self.lobby().is_some()
            || matches!(self.page(), Some(Page::LanAddress(_) | Page::LanGames(_)))
    }

    pub(crate) fn handle_display_shortcut(&mut self, input: &mut Input) -> bool {
        use KeyCode::*;
        let alt_enter = input.just_pressed(Enter) && (input.down(AltLeft) || input.down(AltRight));
        if self.capture.is_some() || !(input.just_pressed(F11) || alt_enter) {
            return false;
        }
        input.pressed.retain(|key| !matches!(key, Enter | F11));
        if !cfg!(target_arch = "wasm32") {
            self.settings.fullscreen = !self.settings.fullscreen;
        }
        true
    }

    pub fn open(&mut self, route: &str) -> bool {
        let page = match route {
            "settings" => Page::Settings,
            "help" => Page::Help,
            "replay" => Page::Replay,
            "history" => {
                if self.history.is_empty() {
                    match history::load() {
                        Ok(pages) => self.history = pages,
                        Err(error) => {
                            self.show_message(format!("Historii nelze načíst. {error}"));
                            return true;
                        }
                    }
                }
                self.settings.history_page = self.settings.history_page.min(self.history.len() - 1);
                Page::History
            }
            _ => match Lobby::parse(route, cfg!(target_arch = "wasm32")) {
                Some(lobby) if lobby.join && lobby.network == Network::Lan && !lobby.browser => {
                    Page::LanAddress(lobby)
                }
                Some(lobby) => Page::Lobby(lobby),
                None => return false,
            },
        };
        self.close();
        self.push(page);
        self.search.clear();
        self.filter_levels();
        true
    }

    pub(crate) fn connect(&mut self, address: String) {
        self.close();
        self.settings.lan_address = address;
        self.push(Page::Lobby(Lobby {
            join: true,
            local: 1,
            total: 4,
            network: Network::Lan,
            browser: cfg!(target_arch = "wasm32"),
        }));
    }

    pub(crate) fn open_at(&mut self, route: &str, mouse: (f32, f32), now_ms: u64) -> bool {
        if !self.open(route) {
            return false;
        }
        if let Some(page) = self.page() {
            if matches!(page, Page::LanAddress(_)) {
                self.focus_field(Field::Address, now_ms);
            }
            self.cursor = (mouse.0.floor() as i32, mouse.1.floor() as i32);
            self.hovered = self
                .controls(page)
                .into_iter()
                .find(|c| self.enabled(c.target) && c.contains(self.cursor))
                .map(|c| (page, c.target));
        }
        true
    }

    pub fn close(&mut self) {
        self.remember_pause_button();
        if self.showing_scores() {
            self.portraits.finish_scores();
        }
        self.portraits.clear();
        self.cancel_dialog();
        if self.room.take().is_some() {
            self.search.clear();
            self.filter_levels();
        }
        self.pages.clear();
        self.games.clear();
        self.lan_selected = None;
        self.hovered = None;
        self.last_tick = None;
        self.parent_focus.clear();
        self.rematch = None;
        self.pause_owner = PauseOwner::Offline;
        self.paused_for_settings = false;
        self.reset_focus();
    }

    pub(crate) fn begin_round(&mut self) {
        self.close();
        self.pause_button = Target::Resume;
    }

    fn remember_pause_button(&mut self) {
        if let (
            Some(Page::Pause),
            Some(button @ (Target::Resume | Target::Options | Target::Leave)),
        ) = (self.page(), self.focus)
        {
            self.pause_button = button;
        }
    }

    pub fn pause(&mut self) {
        self.close();
        self.push(Page::Pause);
        self.focus = Some(self.pause_button);
    }

    pub fn sync_network_pause(&mut self, paused_slots: u8, locals: &[u8]) {
        if paused_slots == 0 {
            if self.pause_owner != PauseOwner::Offline && !self.paused_for_settings {
                self.close();
            }
            return;
        }
        if !self.active() {
            self.pause();
        }
        if self.pages.first() != Some(&Page::Pause) {
            return;
        }
        self.pause_owner = if locals
            .iter()
            .any(|&id| id < 8 && paused_slots & (1 << id) != 0)
        {
            PauseOwner::Local
        } else {
            PauseOwner::Remote
        };
    }

    pub fn score(&mut self, rows: Vec<ScoreRow>) {
        self.show_scores(rows, Some(self.settings.level));
    }

    pub(crate) fn score_match(
        &mut self,
        world: &bulanci_core::WorldState,
        seat_colors: [Option<u8>; bulanci_core::lockstep::MAX_PLAYERS as usize],
    ) {
        let training_level = world.round.rules.training.then_some(world.level_id);
        self.show_scores(ScoreRow::from_match(world, seat_colors), training_level);
    }

    pub(crate) fn update_score_colors(
        &mut self,
        seat_colors: [Option<u8>; bulanci_core::lockstep::MAX_PLAYERS as usize],
    ) {
        if self.pages.first() == Some(&Page::Scores) {
            for row in &mut self.scores {
                row.update_tallies(seat_colors);
            }
        }
    }

    fn show_scores(&mut self, mut rows: Vec<ScoreRow>, training_level: Option<u32>) {
        self.close();
        ScoreRow::rank(&mut rows, |row| row.score);
        rows.truncate(4);
        self.score_level = training_level.filter(|_| rows.len() == 1).map(|key| {
            self.levels
                .iter()
                .find(|level| level.key == key)
                .filter(|level| !level.guid.is_empty())
                .map(|level| level.guid.clone())
                .unwrap_or_else(|| key.to_string())
        });
        self.record_index = self
            .score_level
            .as_ref()
            .and_then(|key| self.settings.record(key, &rows[0]));
        self.scores = rows;
        self.push(Page::Scores);
    }

    pub fn show_message(&mut self, message: impl Into<String>) {
        if self.page() != Some(Page::Message) {
            self.push(Page::Message);
        }
        self.message = message.into();
    }

    pub fn set_replay_available(&mut self, available: bool) {
        self.replay = available;
    }

    pub fn set_rematch_status(&mut self, ready: u8, total: u8, requested: bool) {
        self.rematch =
            (self.pages.first() == Some(&Page::Scores) && total > 0 && (ready > 0 || requested))
                .then_some(Rematch {
                    ready: ready.min(total),
                    total,
                    requested,
                });
    }

    #[cfg(any(test, target_arch = "wasm32"))]
    pub(crate) fn action_still_selected(&self, action: &MenuAction) -> bool {
        match action {
            MenuAction::StartLocal(setup) | MenuAction::Host(setup) => {
                matches!(self.page(), Some(Page::Lobby(_))) && self.lobby_round.level == setup.level
            }
            MenuAction::Replay => matches!(
                self.page(),
                Some(Page::Replay | Page::Scores | Page::Lobby(_))
            ),
            _ => true,
        }
    }

    #[cfg(any(test, target_arch = "wasm32"))]
    pub(crate) fn replace_map(
        &mut self,
        change: crate::library::MapChange,
        pending: Option<&mut MenuAction>,
    ) {
        let crate::library::MapChange {
            old,
            retained,
            replacement,
        } = change;
        let Some(index) = self.levels.iter().position(|level| level.key == old) else {
            return;
        };
        let previous = if retained {
            self.levels[index].clone()
        } else {
            self.search_titles.remove(index);
            self.previews.remove(index);
            self.map_images.retain(|(key, _)| *key != old);
            self.unavailable_images.remove(&old);
            self.levels.remove(index)
        };
        let room_level = self.room.as_ref().map(|_| self.lobby_round.level);
        if let Some(level) = replacement.filter(|new| {
            !self
                .levels
                .iter()
                .any(|entry| entry.key == new.key && entry != new)
        }) {
            let update = !previous.guid.is_empty()
                && previous.guid == level.guid
                && previous.version <= level.version;
            if update {
                if let Some(MenuAction::StartLocal(setup) | MenuAction::Host(setup)) = pending {
                    if setup.level == old {
                        setup.level = level.key;
                    }
                }
            }
            if self.lobby_round.level == old && self.room.is_none() && (!retained || update) {
                self.lobby_round.level = level.key;
            }
            self.insert_level(level);
        }
        if self.settings.level == old {
            self.settings.level_guid = previous.guid;
            if let Some(level) = self.settings.installed_level(&self.levels) {
                self.settings.select_level(level);
            }
        }
        self.filter_levels();
        if let Some(key) = room_level {
            self.lobby_round.level = key;
        }
    }

    pub fn requested_preview(&self) -> Option<u32> {
        let Page::Lobby(lobby) = self.page()? else {
            return None;
        };
        let key = self.selected_round().level;
        if self.room.is_some()
            || lobby.join
            || lobby.network == Network::Internet
            || STOCK_LEVELS.contains(&key)
            || self.visible_levels.is_empty()
            || self.editing == Some(Field::Search)
            || self.unavailable_images.contains(&key)
            || self.map_images.iter().any(|(cached, _)| *cached == key)
        {
            return None;
        }
        Some(key)
    }

    pub fn set_level_preview(&mut self, key: u32, preview: Option<Texture>) {
        self.map_images.retain(|(cached, _)| *cached != key);
        if let Some(texture) = preview {
            self.unavailable_images.remove(&key);
            self.map_images.push_front((key, texture));
            self.map_images.truncate(8);
        } else {
            self.unavailable_images.insert(key);
        }
    }

    pub fn waiting(&mut self, players: Vec<String>, capacity: u8) {
        if self.page() != Some(Page::Waiting) {
            self.close();
            self.push(Page::Waiting);
        }
        self.capacity = capacity.clamp(1, 4);
        self.roster = players;
        self.roster.truncate(self.capacity as usize);
    }

    pub fn browsing_lan(&self) -> bool {
        matches!(self.page(), Some(Page::LanGames(_)))
    }

    pub(crate) fn discovering_lan(&self) -> bool {
        self.discovery_lobby().is_some()
    }

    fn discovery_lobby(&self) -> Option<Lobby> {
        if let Some(Page::LanGames(lobby)) = self.page() {
            return Some(lobby);
        }
        self.lobby().filter(|lobby| {
            lobby.join
                && lobby.network == Network::Lan
                && self.room.is_none()
                && self.lan_selected.is_some()
        })
    }

    fn lan_unavailable(&self) -> bool {
        self.discovering_lan() && self.selected_server().is_none()
    }

    pub fn set_lan_games(&mut self, mut games: Vec<LanGame>) {
        let Some(lobby) = self.discovery_lobby() else {
            return;
        };
        games.retain(|game| game.capacity.saturating_sub(game.players) >= lobby.local as u8);
        games.sort_by_key(|game| game.address);
        games.dedup_by_key(|game| game.address);
        if self.games == games {
            return;
        }
        self.games = games;
        if self.lan_selected.is_none() {
            self.lan_selected = self.games.first().map(|game| game.instance);
        }
        let selected = self.selected_server();
        if selected.is_none() && self.press == Some(Target::Start) {
            self.press = None;
        }
        if !self.browsing_lan() {
            if let Some(address) = self.selected_lan_address() {
                let address = address.to_string();
                if self.settings.lan_address != address {
                    if self.editing == Some(Field::Address)
                        || self
                            .parent_focus
                            .contains(&Some(Target::Field(Field::Address)))
                    {
                        self.entry
                            .focus(address.len(), self.last_tick.unwrap_or(0), true);
                    }
                    self.settings.lan_address = address;
                }
            }
            return;
        }
        self.game_top = self.game_top.min(self.server_list().bottom());
        if let Some(index) = selected {
            self.game_top = self.server_list().reveal(index);
        }
    }

    fn selected_server(&self) -> Option<usize> {
        let instance = self.lan_selected?;
        self.games.iter().position(|game| game.instance == instance)
    }

    fn selected_lan_address(&self) -> Option<std::net::SocketAddr> {
        Some(self.games[self.selected_server()?].address)
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn lan_session(
        &self,
        address: std::net::SocketAddr,
    ) -> Option<bulanci_core::transport::Token> {
        let game = &self.games[self.selected_server()?];
        (game.address == address).then_some(game.instance)
    }

    fn accept_lan(&mut self) {
        let (lobby, address) = match self.page() {
            Some(Page::LanAddress(lobby)) if self.lan_query.is_empty() => {
                self.pop();
                self.push(Page::LanGames(lobby));
                return;
            }
            Some(Page::LanAddress(lobby)) => match lobby.lan_endpoint(&self.lan_query) {
                Ok(address) => (lobby, address),
                Err(message) => {
                    self.message = message;
                    self.focus_field(Field::Address, self.last_tick.unwrap_or(0));
                    return;
                }
            },
            Some(Page::LanGames(lobby)) => {
                let Some(address) = self.selected_lan_address() else {
                    return;
                };
                (lobby, address.to_string())
            }
            _ => return,
        };
        self.pop();
        self.settings.lan_address = address;
        self.push(Page::Lobby(lobby));
    }

    fn page(&self) -> Option<Page> {
        self.pages.last().copied()
    }

    fn lobby(&self) -> Option<Lobby> {
        match self.pages.first()? {
            Page::Lobby(lobby) => Some(*lobby),
            _ => None,
        }
    }

    fn push(&mut self, page: Page) {
        if self.pages.is_empty() {
            match page {
                Page::Lobby(lobby) => {
                    self.lobby_round = (&self.settings).into();
                    if lobby.total == 1 {
                        let training = bulanci_core::RoundRules::training();
                        self.lobby_round
                            .set_rules(training.mode.into(), training.limit);
                        self.lobby_round.weapon_mode = training.weapon_mode;
                    }
                    self.portraits.lobby(if self.room.is_some() {
                        lobby.total as usize
                    } else {
                        lobby.local
                    });
                    self.entries = self
                        .settings
                        .players(lobby.local)
                        .iter()
                        .map(PlayerEntry::from)
                        .collect();
                }
                Page::Scores => {
                    let missed_record = self.score_level.is_some() && self.record_index.is_none();
                    self.portraits.scores(&self.scores, missed_record);
                }
                _ => self.portraits.clear(),
            }
            self.animation_start.set(None);
        }
        match page {
            Page::Settings => {
                self.saved = Some(SavedDialog::Balance {
                    music: self.settings.music,
                    effects: self.settings.effects,
                });
            }
            Page::Keys(slot) => {
                let count = self.lobby().unwrap().local;
                self.saved = Some(SavedDialog::Keys {
                    count,
                    slot,
                    keys: self.settings.players(count)[slot].keys,
                });
            }
            Page::Rules => self.rules = RuleEditor::new(self.selected_round()),
            Page::LanAddress(_) => self.lan_query.clear(),
            Page::LanGames(_) => {
                self.games.clear();
                self.lan_selected = None;
                self.game_top = 0;
                self.lan_started = self.last_tick.unwrap_or(0);
            }
            _ => {}
        }
        self.parent_focus.push(self.focus);
        self.pages.push(page);
        if matches!(page, Page::Help | Page::Settings) && self.focus == Some(Target::Chat) {
            self.focus = None;
        }
        self.reset_focus();
        self.focus = match page {
            Page::Settings | Page::Keys(_) => Some(Target::Save),
            Page::Rules => Some(Target::Rule(self.rules.mode)),
            Page::InvalidName(_) | Page::Message => Some(Target::Back),
            Page::Waiting => Some(Target::Leave),
            Page::LanAddress(_) => {
                self.focus_field(Field::Address, self.last_tick.unwrap_or(0));
                self.focus
            }
            Page::LanGames(_) => Some(Target::Servers),
            Page::Lobby(_) => Some(Target::Color(0)),
            _ => None,
        };
    }

    fn cancel_dialog(&mut self) {
        if let Some(dialog) = self.saved.take() {
            dialog.restore(&mut self.settings);
        }
    }

    pub(crate) fn committed_settings(&self) -> std::borrow::Cow<'_, Settings> {
        let mut settings = std::borrow::Cow::Borrowed(&self.settings);
        if let Some(dialog) = &self.saved {
            dialog.restore(settings.to_mut());
        }
        settings
    }

    fn reset_focus(&mut self) {
        if self.focus == Some(Target::Chat) {
            self.chat.blur();
        }
        self.focus = None;
        self.editing = None;
        self.press = None;
        self.scroll_hold = None;
        self.capture = None;
        self.message.clear();
    }

    fn pop(&mut self) {
        let closed = self.pages.pop();
        if closed == Some(Page::Scores) {
            self.portraits.finish_scores();
            self.rematch = None;
        }
        if self.pages.is_empty() {
            self.portraits.clear();
        }
        self.reset_focus();
        self.focus = self.parent_focus.pop().flatten();
        if matches!(closed, Some(Page::Help | Page::Settings | Page::Message)) {
            if let Some(target @ Target::Field(field)) = self.focus {
                if self.enabled(target) && self.field(field).is_char_boundary(self.entry.cursor) {
                    self.editing = Some(field);
                } else {
                    self.focus = None;
                }
            }
        }
    }

    fn back(&mut self) -> Option<MenuAction> {
        let page = self.page()?;
        if page == Page::Pause {
            self.remember_pause_button();
            match self.pause_owner {
                PauseOwner::Local => return Some(MenuAction::NetworkPause(false)),
                PauseOwner::Remote => return None,
                PauseOwner::Offline => {}
            }
        }
        if matches!(page, Page::Settings | Page::Keys(_)) {
            self.cancel_dialog();
        }
        self.pop();
        if let Page::InvalidName(slot) = page {
            self.focus_field(Field::Name(slot), self.last_tick.unwrap_or(0));
        }
        if page == Page::Settings && std::mem::take(&mut self.paused_for_settings) {
            return Some(MenuAction::NetworkPause(false));
        }
        match page {
            Page::Pause => Some(MenuAction::Resume),
            Page::Lobby(_) if self.room.is_some() => Some(MenuAction::LeaveMatch),
            Page::Scores | Page::Waiting => Some(MenuAction::LeaveMatch),
            _ => None,
        }
    }

    fn selected_round(&self) -> RoundSelection {
        if self.lobby().is_some() {
            self.lobby_round
        } else {
            (&self.settings).into()
        }
    }

    pub(crate) fn remember_level(&mut self, key: u32) {
        if let Some(level) = self.levels.iter().find(|level| level.key == key) {
            self.settings.select_level(level);
        } else {
            self.settings.level = key;
            self.settings.level_guid.clear();
        }
    }

    #[cfg(any(test, target_arch = "wasm32", target_os = "android"))]
    fn insert_level(&mut self, level: LevelDescriptor) {
        if self.levels.iter().any(|entry| entry.key == level.key) {
            return;
        }
        let index = self
            .levels
            .partition_point(|entry| entry.version <= level.version);
        self.search_titles.insert(index, level.title.to_lowercase());
        self.previews.insert(index, Default::default());
        self.levels.insert(index, level);
    }

    #[cfg(target_os = "android")]
    pub(crate) fn select_imported_map(&mut self, level: LevelDescriptor) {
        self.lobby_round.level = level.key;
        self.insert_level(level);
        self.search.clear();
        self.filter_levels();
        self.focus = Some(Target::Levels);
    }

    fn remember_round(&mut self, setup: &MatchSetup) {
        self.remember_level(setup.level);
        self.settings.mode = setup.mode;
        self.settings.limits[setup.mode as usize] = setup.limit;
        if setup.total > 1 {
            self.settings.weapon_mode = setup.weapon_mode;
        }
    }

    fn level_index(&self) -> usize {
        let key = self.selected_round().level;
        self.visible_levels
            .iter()
            .position(|&i| self.levels[i].key == key)
            .unwrap_or_default()
    }

    fn filter_levels(&mut self) {
        let query = self.search.trim().to_lowercase();
        self.visible_levels.clear();
        self.visible_levels
            .extend((0..self.levels.len()).filter(|&i| {
                self.room
                    .as_ref()
                    .is_none_or(|room| room.available(self.levels[i].key))
                    && (query.is_empty() || self.search_titles[i].contains(&query))
            }));
        if let Some(&index) = self.visible_levels.get(self.level_index()) {
            self.lobby_round.level = self.levels[index].key;
        }
        self.level_left = 0;
        self.reveal_level();
        if matches!(self.page(), Some(Page::Lobby(_))) {
            self.message.clear();
        }
    }

    fn select_level(&mut self, row: usize) {
        if !self.enabled(Target::Levels) {
            return;
        }
        if let Some(&index) = self.visible_levels.get(row) {
            self.lobby_round.level = self.levels[index].key;
            self.reveal_level();
            self.focus = Some(Target::Levels);
        }
    }

    fn reveal_level(&mut self) {
        self.level_top = self.level_list().reveal(self.level_index());
    }

    fn select_server(&mut self, index: usize) {
        if let Some(game) = self.games.get(index) {
            self.game_top = self.server_list().reveal(index);
            self.lan_selected = Some(game.instance);
            self.focus = Some(Target::Servers);
        }
    }

    fn step_list(&mut self, direction: isize) {
        if self.browsing_lan() {
            if self.games.is_empty() {
                return;
            }
            let selected = self.selected_server();
            let index = selected.map_or(0, |i| {
                (i as isize + direction).rem_euclid(self.games.len() as isize) as usize
            });
            self.select_server(index);
        } else if self.lobby().is_some_and(|lobby| !lobby.join) && !self.visible_levels.is_empty() {
            let index = (self.level_index() as isize + direction)
                .rem_euclid(self.visible_levels.len() as isize) as usize;
            self.select_level(index);
        }
    }

    fn binding_owner(&self, slot: usize) -> &str {
        let first = self.room.as_ref().map_or(0, |room| room.seats.start);
        &self.entries[first + slot].name
    }

    fn change_key(&mut self, player: usize, action: usize, key: KeyCode) {
        if matches!(key, KeyCode::Pause | KeyCode::F3 | KeyCode::F11)
            || crate::input::bonus_key(key).is_some()
        {
            self.message = format!("Klávesa {key:?} je vyhrazená.");
            return;
        }
        let count = self.lobby().unwrap().local;
        for (slot, profile) in self.settings.players(count).iter().enumerate() {
            if let Some(other) = profile.keys.iter().position(|&k| k == key) {
                if slot != player || other != action {
                    self.message = format!("Tuto klávesu používá {}.", self.binding_owner(slot));
                    return;
                }
            }
        }
        self.settings.players_mut(count)[player].keys[action] = key;
        self.capture = None;
        self.message.clear();
    }

    fn field(&self, field: Field) -> &str {
        match field {
            Field::Name(slot) => &self.entries[slot].name,
            Field::Address if matches!(self.page(), Some(Page::LanAddress(_))) => &self.lan_query,
            Field::Address => &self.settings.lan_address,
            Field::Broker => &self.settings.broker,
            Field::Room => &self.settings.room,
            Field::Search => &self.search,
        }
    }

    fn focus_field(&mut self, field: Field, now_ms: u64) {
        if !self.enabled(Target::Field(field)) {
            return;
        }
        self.focus = Some(Target::Field(field));
        self.editing = Some(field);
        self.entry.focus(
            self.field(field).len(),
            now_ms,
            !matches!(field, Field::Name(_)) && !matches!(self.page(), Some(Page::LanAddress(_))),
        );
    }

    fn edit(&mut self, field: Field, input: &Input, now_ms: u64) {
        use KeyCode::*;
        let browser = self.lobby().is_some_and(|lobby| lobby.browser);
        let text = match field {
            Field::Name(slot) => &mut self.entries[slot].name,
            Field::Address if matches!(self.page(), Some(Page::LanAddress(_))) => {
                &mut self.lan_query
            }
            Field::Address => &mut self.settings.lan_address,
            Field::Broker => &mut self.settings.broker,
            Field::Room => &mut self.settings.room,
            Field::Search => &mut self.search,
        };
        let editing_text = !input.text.is_empty()
            || input.edit_keys.contains(&Backspace)
            || input.edit_keys.contains(&Delete);
        let previous = (editing_text && field == Field::Address && self.lan_selected.is_some())
            .then(|| text.clone());
        self.entry.edit(
            text,
            input,
            now_ms,
            |ch| field.accepts(ch, browser),
            |proposed| {
                if proposed.chars().count() > field.max_len() {
                    return false;
                }
                if matches!(field, Field::Name(_)) {
                    if proposed.len() > bulanci_core::transport::MAX_NAME {
                        return false;
                    }
                    if let Some(advances) = self.advances.get() {
                        let width: i32 = proposed
                            .chars()
                            .map(|ch| {
                                advances[crate::font::utf32_to_cp1250(ch as u32) as usize] + 1
                            })
                            .sum::<i32>()
                            - 1;
                        return width + 15 <= layout::NAME_WIDTH;
                    }
                }
                true
            },
        );
        if previous.is_some_and(|address| address != *text) {
            self.lan_selected = None;
            self.games.clear();
        }
        if field == Field::Search && editing_text {
            self.filter_levels();
        }
    }

    fn invalid_player(&self) -> Option<(usize, String)> {
        let seats = self
            .room
            .as_ref()
            .map_or(0..self.entries.len(), |room| room.seats.clone());
        PlayerEntry::invalid(&self.entries, seats)
    }

    fn start(&mut self) -> Option<MenuAction> {
        let lobby = self.lobby()?;
        if self.lan_unavailable() {
            return None;
        }
        if !lobby.join && self.visible_levels.is_empty() {
            self.message = "Není dostupný žádný level.".into();
            return None;
        }
        if let Some((slot, message)) = self.invalid_player() {
            self.push(Page::InvalidName(slot));
            self.message = message;
            return None;
        }
        if let Some(room) = &self.room {
            return room.ready().then_some(MenuAction::StartRoom {
                map_key: room.status.choice.map_key,
                revision: room.status.revision,
            });
        }
        let setup = match lobby.setup(&self.settings, self.selected_round(), &self.entries) {
            Ok(setup) => setup,
            Err(error) => {
                self.message = error;
                return None;
            }
        };
        self.message.clear();
        Some(if setup.network == Network::Local {
            self.remember_round(&setup);
            self.settings
                .players_mut(lobby.local)
                .clone_from_slice(&setup.players);
            MenuAction::StartLocal(setup)
        } else if lobby.join {
            MenuAction::Join(setup)
        } else {
            MenuAction::Host(setup)
        })
    }

    fn activate(&mut self, target: Target) -> Option<MenuAction> {
        if !self.enabled(target) {
            return None;
        }
        self.editing = None;
        self.message.clear();
        match target {
            Target::Back => return self.back(),
            Target::Start | Target::Save
                if matches!(self.page(), Some(Page::LanAddress(_) | Page::LanGames(_))) =>
            {
                self.accept_lan();
            }
            Target::Start => return self.start(),
            Target::Help => self.push(Page::Help),
            Target::Options => {
                self.paused_for_settings = self.pause_owner == PauseOwner::Remote;
                self.push(Page::Settings);
                if self.paused_for_settings {
                    return Some(MenuAction::NetworkPause(true));
                }
            }
            Target::Controls(slot) => self.push(Page::Keys(slot)),
            Target::Key(action) => self.capture = Some(action),
            Target::Field(field) => self.focus_field(field, self.last_tick.unwrap_or(0)),
            Target::Rules => self.push(Page::Rules),
            Target::Rule(mode) => self.rules.mode = mode,
            Target::Limit
            | Target::Color(_)
            | Target::Levels
            | Target::Servers
            | Target::Scroll(_)
            | Target::Chat => {}
            Target::History(button) => {
                self.settings.history_page = self.destination(button);
                if !self.enabled(target) {
                    self.focus = None;
                }
            }
            Target::DefaultKeys => {
                let count = self.lobby()?.local;
                let Page::Keys(slot) = self.page()? else {
                    return None;
                };
                let keys = Settings::default().players(count)[slot].keys;
                for (i, player) in self.settings.players(count).iter().enumerate() {
                    if i != slot && player.keys.iter().any(|key| keys.contains(key)) {
                        self.message =
                            format!("Některou z kláves již používá {}.", self.binding_owner(i));
                        return None;
                    }
                }
                self.settings.players_mut(count)[slot].keys = keys;
            }
            Target::Save => {
                if self.page() == Some(Page::Rules) {
                    self.lobby_round
                        .set_rules(self.rules.mode, self.rules.limit()?);
                    self.pop();
                    return None;
                }
                self.saved = None;
                self.pop();
                if std::mem::take(&mut self.paused_for_settings) {
                    return Some(MenuAction::NetworkPause(false));
                }
                return Some(MenuAction::ApplySettings);
            }
            Target::Resume => {
                if self.pause_owner != PauseOwner::Offline {
                    return Some(MenuAction::NetworkPause(
                        self.pause_owner == PauseOwner::Remote,
                    ));
                }
                self.close();
                return Some(MenuAction::Resume);
            }
            Target::Restart => return Some(MenuAction::Restart),
            #[cfg(target_os = "android")]
            Target::Replay if matches!(self.page(), Some(Page::Lobby(_))) => {
                self.push(Page::Replay)
            }
            #[cfg(target_os = "android")]
            Target::Document(action) => self.document = Some(action),
            Target::Replay => return Some(MenuAction::Replay),
            Target::Leave => {
                let action = if self.page() == Some(Page::Pause) {
                    MenuAction::EndRound
                } else {
                    MenuAction::LeaveMatch
                };
                self.close();
                return Some(action);
            }
        }
        None
    }

    fn cycle_focus(&mut self, controls: &[Control], direction: isize, now_ms: u64) {
        let next = match controls.iter().position(|c| Some(c.target) == self.focus) {
            Some(i) => (i as isize + direction).rem_euclid(controls.len() as isize) as usize,
            None if direction < 0 => controls.len() - 1,
            None => 0,
        };
        let target = controls[next].target;
        if self.focus == Some(Target::Chat) && target != Target::Chat {
            self.chat.blur();
        }
        if target == Target::Limit {
            self.rules.focus(now_ms);
        }
        self.focus = Some(target);
        self.editing = None;
        if let Target::Field(field) = target {
            self.focus_field(field, now_ms);
        }
    }

    fn button_cue(&self, control: &Control) -> Option<MenuCue> {
        if !control.is_button()
            || self.page() == Some(Page::Scores)
            || (control.target == Target::Start && !self.browsing_lan())
        {
            return None;
        }
        Some(MenuCue::IconClick)
    }

    fn enter(&mut self, target: Target, controls: &[Control]) -> Option<MenuAction> {
        self.cue = controls
            .iter()
            .find(|c| c.target == target)
            .and_then(|c| self.button_cue(c));
        self.activate(target)
    }

    fn pointer(&mut self, input: &Input, controls: &[Control], now_ms: u64) -> Option<MenuAction> {
        if input.left_pressed {
            let point = press_point(input);
            let hit = controls.iter().find(|c| c.contains(point));
            self.press = hit.map(|c| c.target);
            self.cue = match self.press {
                Some(Target::Rule(_)) => Some(MenuCue::RadioPress),
                _ => hit.and_then(|c| self.button_cue(c)),
            };
            if let Some(Target::Field(field)) = self.press {
                if self.editing != Some(field) {
                    self.focus_field(field, now_ms);
                }
                self.press = None;
                return None;
            }
            if matches!(
                self.page(),
                Some(
                    Page::Rules
                        | Page::LanAddress(_)
                        | Page::LanGames(_)
                        | Page::InvalidName(_)
                        | Page::Message
                        | Page::Waiting
                )
            ) {
                if self.press.is_none() {
                    return None;
                }
                if self.press == Some(Target::Limit) && self.focus != self.press {
                    self.rules.focus(now_ms);
                }
            }
            self.focus = self.press;
            self.editing = None;
            self.scroll_hold = None;
            match self.press {
                Some(Target::Color(slot)) => {
                    let color = ColorSet::select(hit?, point);
                    self.entries[slot].color = color;
                    self.press = None;
                }
                Some(Target::Limit) => self.press = None,
                Some(Target::Levels) => self.select_level(self.level_list().row_at(point.1)),
                Some(Target::Servers) => self.select_server(self.server_list().row_at(point.1)),
                _ => {}
            }
        }
        if matches!(self.press, Some(Target::Scroll(_))) {
            self.scroll_pointer(input, now_ms, controls);
            return None;
        }
        if input.left_released {
            let pressed = self.press.take()?;
            controls
                .iter()
                .find(|c| c.target == pressed && c.contains(self.cursor))?;
            if matches!(pressed, Target::History(_)) {
                self.cue = Some(MenuCue::IconClick);
            }
            return self.activate(pressed);
        }
        None
    }

    pub fn update(&mut self, input: &Input) -> Option<MenuAction> {
        self.update_at(input, 0)
    }

    pub fn update_at(&mut self, input: &Input, now_ms: u64) -> Option<MenuAction> {
        self.touchscreen |= input.touch_active();
        self.cue = None;
        #[cfg(any(test, target_arch = "wasm32"))]
        while let Some(mut edit) = crate::input::keyboard::next_edit() {
            if self.text_input_mode().is_none() {
                crate::input::keyboard::clear();
                break;
            }
            edit.mouse = (self.cursor.0 as f32, self.cursor.1 as f32);
            let target = (self.page(), self.focus);
            let action = self.handle_input(&edit, now_ms);
            if (self.page(), self.focus) != target {
                crate::input::keyboard::clear();
                return action;
            }
            if action.is_some() {
                return action;
            }
        }
        self.handle_input(input, now_ms)
    }

    fn handle_input(&mut self, input: &Input, now_ms: u64) -> Option<MenuAction> {
        use KeyCode::*;
        let page = self.page()?;
        if input.pointer_cancelled {
            self.press = None;
            self.scroll_hold = None;
            self.hovered = None;
        }
        let cursor = (input.mouse.0.floor() as i32, input.mouse.1.floor() as i32);
        let moved = input.pointer_moved || self.cursor != cursor;
        self.cursor = cursor;
        let event_ms = self.last_tick.replace(now_ms).unwrap_or(now_ms).min(now_ms);
        let pointer_ms = if input.left_pressed { event_ms } else { now_ms };
        let key = |k| input.just_pressed(k);
        if let (Page::Keys(slot), Some(action)) = (page, self.capture) {
            if input.left_pressed || key(Escape) {
                self.capture = None;
                self.message.clear();
            } else if let Some(&key) = input.pressed.first() {
                self.change_key(slot, action, key);
            }
            if !input.left_pressed {
                return None;
            }
        }
        let enter = key(Enter) || key(NumpadEnter);
        let ctrl = input.down(ControlLeft) || input.down(ControlRight);
        if matches!(
            page,
            Page::Settings
                | Page::Keys(_)
                | Page::Rules
                | Page::Help
                | Page::History
                | Page::InvalidName(_)
                | Page::Message
                | Page::Waiting
                | Page::Lobby(_)
                | Page::LanGames(_)
                | Page::LanAddress(_)
                | Page::Scores
        ) && ((ctrl && enter && page != Page::Scores && self.focus != Some(Target::Chat))
            || ((input.down(AltLeft) || input.down(AltRight))
                && (enter || key(Escape) || key(Tab))))
        {
            return None;
        }
        if matches!(page, Page::Keys(_)) && key(F5) {
            return self.activate(Target::DefaultKeys);
        }
        if key(Escape) || (page == Page::Pause && key(Pause)) {
            if let Some(field) = self.editing.take() {
                if matches!(field, Field::Name(_)) || matches!(page, Page::LanAddress(_)) {
                    return self.back();
                }
                if field == Field::Search {
                    self.search.clear();
                    self.filter_levels();
                }
                self.focus = None;
                return None;
            }
            return self.back();
        }
        let mut controls = self.controls(page);
        controls.retain(|c| self.enabled(c.target));
        if moved || input.left_pressed {
            self.hovered = controls
                .iter()
                .find(|c| c.contains(self.cursor))
                .map(|c| (page, c.target));
        }
        if matches!(page, Page::Lobby(_) | Page::Pause) && !(page == Page::Pause && ctrl) {
            if key(F1) {
                self.push(Page::Help);
                return None;
            }
            if key(F2) && !ctrl && !input.down(AltLeft) && !input.down(AltRight) {
                return self.activate(Target::Options);
            }
        }
        if let Some(origin) = self.chat_origin(page) {
            let over_chat = self.chat.hit(input, origin);
            if input.left_pressed && over_chat {
                self.editing = None;
                self.focus = Some(Target::Chat);
                self.press = Some(Target::Chat);
            } else if input.left_pressed && self.focus == Some(Target::Chat) {
                self.chat.blur();
                self.focus = None;
            }
            if self.press == Some(Target::Chat)
                || (input.wheel != 0. && over_chat)
                || (self.focus == Some(Target::Chat) && !key(Tab))
            {
                return self.chat_input(input, origin, pointer_ms);
            }
        }
        if input.left_pressed || input.left_released || self.press.is_some() {
            return self.pointer(input, &controls, pointer_ms);
        }
        if key(KeyF)
            && (input.down(ControlLeft) || input.down(ControlRight))
            && controls
                .iter()
                .any(|c| c.target == Target::Field(Field::Search))
        {
            return self.activate(Target::Field(Field::Search));
        }
        let button = controls
            .iter()
            .any(|c| Some(c.target) == self.focus && c.is_button());
        let backward = key(ArrowLeft) || key(ArrowUp);
        let forward = key(ArrowRight) || key(ArrowDown);
        let button_arrow = button
            && backward != forward
            && matches!(page, Page::Lobby(_) | Page::LanGames(_) | Page::Rules);
        if key(Tab) || button_arrow {
            if !key(Tab) && (ctrl || input.down(AltLeft) || input.down(AltRight)) {
                return None;
            }
            if matches!(page, Page::Lobby(_)) {
                controls.retain(|c| !matches!(c.target, Target::Help | Target::Replay));
            }
            controls.retain(|c| !matches!(c.target, Target::Rule(mode) if mode != self.rules.mode));
            let reverse = if key(Tab) {
                input.down(ShiftLeft) || input.down(ShiftRight)
            } else {
                backward
            };
            self.cycle_focus(&controls, if reverse { -1 } else { 1 }, event_ms);
            return None;
        }
        if page == Page::Pause && (ctrl || key(Space)) {
            return None;
        }
        if self.focus == Some(Target::Limit) {
            self.rules.edit(input, event_ms);
            return if enter {
                self.enter(Target::Save, &controls)
            } else {
                None
            };
        }
        if let Some(field) = self.editing {
            self.edit(field, input, event_ms);
            if enter && matches!(page, Page::LanAddress(_)) {
                return self.enter(Target::Save, &controls);
            }
            if enter && matches!(field, Field::Name(_) | Field::Address | Field::Room) {
                return self.start();
            }
            if enter {
                self.editing = None;
                self.focus = None;
            }
            return None;
        }
        if key(KeyR) && self.room.is_none() && self.replay && matches!(page, Page::Lobby(_)) {
            return self.activate(Target::Replay);
        }
        if matches!(page, Page::Lobby(lobby) if !lobby.join) || self.browsing_lan() {
            let (last, selected, page_size) = if self.browsing_lan() {
                let list = self.server_list();
                (
                    self.games.len().saturating_sub(1),
                    self.selected_server().unwrap_or(0),
                    (list.area.h / list.pitch) as usize - 1,
                )
            } else {
                (
                    self.visible_levels.len().saturating_sub(1),
                    self.level_index(),
                    layout::LEVEL_ROWS - 1,
                )
            };
            let next = if key(Home) {
                Some(0)
            } else if key(End) {
                Some(last)
            } else if key(PageUp) {
                Some(selected.saturating_sub(page_size))
            } else if key(PageDown) {
                Some((selected + page_size).min(last))
            } else {
                None
            };
            if let Some(index) = next {
                if self.browsing_lan() {
                    self.select_server(index);
                } else {
                    self.select_level(index);
                }
                return None;
            }
        }
        if page == Page::Settings {
            let more_music = key(Minus) || key(NumpadSubtract);
            let more_effects = key(Equal) || key(NumpadAdd);
            if more_music || more_effects {
                self.scroll_key(
                    &controls,
                    Bar::Balance,
                    i32::from(more_effects) - i32::from(more_music),
                );
                self.focus = Some(Target::Scroll(Bar::Balance));
                return None;
            }
        }
        let backward = backward || input.wheel > 0.;
        let forward = forward || input.wheel < 0.;
        let direction = forward as isize - backward as isize;
        if page == Page::History {
            use layout::PageButton;
            let button = if key(Home) {
                Some(PageButton::First)
            } else if key(End) {
                Some(PageButton::Last)
            } else if direction < 0 {
                Some(PageButton::Previous)
            } else if direction > 0 {
                Some(PageButton::Next)
            } else {
                None
            };
            if let Some(button) = button {
                self.focus = None;
                return self.activate(Target::History(button));
            }
        } else if direction != 0 {
            if input.wheel != 0.
                && controls.iter().any(|control| {
                    matches!(control.target, Target::Color(_)) && control.contains(self.cursor)
                })
            {
                return None;
            }
            match (page, self.focus) {
                (Page::Rules, Some(Target::Rule(_))) => {}
                (Page::Settings, _) if ctrl && (key(ArrowLeft) || key(ArrowRight)) => {
                    self.scroll_key(
                        &controls,
                        Bar::Balance,
                        direction as i32 * scroll::PAGE_STEP,
                    );
                    self.focus = Some(Target::Scroll(Bar::Balance));
                }
                (Page::Settings, Some(Target::Scroll(Bar::Balance))) => {}
                (
                    Page::Lobby(_) | Page::LanGames(_),
                    Some(Target::Levels | Target::Servers | Target::Scroll(_)),
                ) if ctrl => {
                    let bar = if self.browsing_lan() {
                        Bar::Servers
                    } else if key(ArrowLeft) || key(ArrowRight) {
                        Bar::LevelsX
                    } else {
                        Bar::LevelsY
                    };
                    self.scroll_key(&controls, bar, direction as i32 * scroll::PAGE_STEP);
                }
                (Page::Lobby(_), Some(Target::Color(_))) if input.wheel == 0. => {}
                (Page::LanGames(_), _) if key(ArrowDown) || key(ArrowUp) || input.wheel != 0. => {
                    self.step_list(direction)
                }
                (Page::Lobby(lobby), _) if !lobby.join => self.step_list(direction),
                _ => self.cycle_focus(&controls, direction, event_ms),
            }
            return None;
        }
        let space_action =
            matches!(page, Page::Scores | Page::Replay) || (self.focus.is_some() && !button);
        if enter || (key(Space) && space_action) {
            let target = match self.focus {
                Some(Target::Rule(_) | Target::Scroll(Bar::Balance)) if enter => Target::Save,
                Some(Target::Rule(mode)) => {
                    let next = match mode {
                        Mode::Kills => Mode::Time,
                        Mode::Time => Mode::Lives,
                        Mode::Lives => Mode::Kills,
                    };
                    self.focus = Some(Target::Rule(next));
                    Target::Rule(next)
                }
                Some(Target::Color(_)) if enter => Target::Start,
                Some(Target::Levels | Target::Servers | Target::Scroll(_)) if enter => {
                    Target::Start
                }
                Some(target) => target,
                None => match page {
                    Page::Lobby(_) | Page::LanGames(_) => Target::Start,
                    Page::LanAddress(_) => Target::Save,
                    Page::Pause => Target::Resume,
                    Page::Waiting => Target::Leave,
                    Page::Scores if !enter => return None,
                    Page::Replay if self.replay => Target::Replay,
                    Page::Settings | Page::Keys(_) | Page::Rules => Target::Save,
                    _ => Target::Back,
                },
            };
            return if enter {
                self.enter(target, &controls)
            } else {
                self.activate(target)
            };
        }
        None
    }
}
