mod draw;
mod input;
mod layout;
#[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
mod packs;
mod picker;
use picker::Picker;
const MAPS_PER_PAGE: u8 = 12;
#[cfg(test)]
use bulanci_core::arena::map::MAP_COUNT;
#[cfg(test)]
mod tests;

use super::{
    discovery::{Discovery, ROWS},
    Font,
};
use crate::gfx::{Canvas, Texture};
use crate::input::Input;
use crate::menus::LineEdit;
use bulanci_core::arena::{
    map::Map as Level, rules::default_limit, Mode, Settings, DEFAULT_PORT, MAX_LIMIT, MAX_PLAYERS,
    NAME_LIMIT,
};
use bulanci_core::transport::{valid_room, BROKER_PORT};
use std::cell::OnceCell;
use std::time::Duration;

#[derive(Debug)]
pub(super) enum Action {
    Back,
    #[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
    EditMap(u8),
    Start {
        settings: Settings,
        name: String,
        watch: bool,
        host: Option<String>,
        join: Option<String>,
        room: Option<String>,
    },
    Replay,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Route {
    Local,
    Host,
    Lan,
    Join,
}

impl Route {
    fn setup(self) -> bool {
        matches!(self, Self::Local | Self::Host)
    }

    fn manual(self) -> bool {
        matches!(self, Self::Join | Self::Host)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Field {
    Name,
    Address,
    Room,
    Players,
    Limit,
    Search,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Target {
    Tab(Route),
    Game(usize),
    Page(i8),
    Edit(Field),
    Step(Field, i8),
    Economy,
    Mode(Mode),
    Map(u8),
    MapPage(i8),
    Result(usize),
    SearchPage(i8),
    CloseSearch,
    Skill,
    #[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
    EditMap,
    #[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
    Packs,
    Play,
    Broadcast,
    RoomAction,
    Back,
    Replay,
    #[cfg(target_os = "android")]
    Open,
}

struct Editing {
    field: Field,
    draft: String,
    line: LineEdit,
}

pub(super) struct Lobby {
    #[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
    packs: Option<packs::Browser>,
    #[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
    pub(super) switch: Option<packs::Switch>,
    #[cfg(target_os = "android")]
    pub(super) open_replay: bool,
    pub(super) last_replay: bool,
    pub(super) error: Option<String>,
    route: Route,
    name: String,
    bind: String,
    server: String,
    lan: Discovery,
    room: String,
    broker: String,
    presets: [Settings; Mode::ALL.len()],
    selected: usize,
    focus: Target,
    hover: Option<Target>,
    pressed: Option<Target>,
    held: Duration,
    editing: Option<Editing>,
    picker: Picker,
    clock: Duration,
    logo: OnceCell<Option<Texture>>,
}

impl Default for Lobby {
    fn default() -> Self {
        Self {
            #[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
            packs: None,
            #[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
            switch: None,
            #[cfg(target_os = "android")]
            open_replay: false,
            last_replay: false,
            error: None,
            route: Route::Local,
            lan: Discovery::default(),
            name: "Bulík".to_owned(),
            #[cfg(not(target_arch = "wasm32"))]
            bind: std::net::SocketAddr::new(crate::network::lan_host_ip(), DEFAULT_PORT)
                .to_string(),
            #[cfg(target_arch = "wasm32")]
            bind: String::new(),
            room: String::new(),
            broker: if cfg!(target_arch = "wasm32") {
                format!("ws://127.0.0.1:{}", BROKER_PORT + 1)
            } else {
                format!("127.0.0.1:{BROKER_PORT}")
            },
            server: if cfg!(target_arch = "wasm32") {
                format!("ws://127.0.0.1:{}", DEFAULT_PORT + 1)
            } else {
                format!("127.0.0.1:{DEFAULT_PORT}")
            },
            presets: Mode::ALL.map(|mode| Settings {
                limit: default_limit(mode),
                ..Settings::new(mode)
            }),
            selected: 0,
            focus: Target::Play,
            hover: None,
            pressed: None,
            held: Duration::ZERO,
            editing: None,
            picker: Picker::default(),
            clock: Duration::ZERO,
            logo: OnceCell::new(),
        }
    }
}

impl Lobby {
    fn maps(&self) -> std::ops::Range<u8> {
        let id = self.settings().map;
        let start = id - id % MAPS_PER_PAGE;
        start..Level::count().min(start.saturating_add(MAPS_PER_PAGE))
    }

    pub(super) fn configure(&mut self, options: &crate::options::Options) -> anyhow::Result<()> {
        for preset in &mut self.presets {
            preset.bot_skill = options.bot_skill;
        }
        if options.arenas {
            if let Some(name) = options.name.as_deref() {
                self.name = bulanci_core::arena::Pilot::human(0, name).name;
            }
            if let Some(label) = &options.level {
                self.presets[self.selected].map = bulanci_core::arena::map_id(label)?;
            }
        }
        Ok(())
    }

    fn settings(&self) -> Settings {
        if self.route == Route::Lan {
            if let Some(game) = self.lan.current() {
                return game.listing.settings;
            }
        }
        self.presets[self.selected]
    }

    fn set_mode(&mut self, mode: Mode) {
        self.selected = Mode::ALL.iter().position(|&m| m == mode).unwrap();
    }

    fn managed_host(&self) -> bool {
        self.route == Route::Host && cfg!(target_arch = "wasm32")
    }

    fn via_broker(&self) -> bool {
        self.managed_host() || !self.room.is_empty()
    }

    fn address(&self) -> &str {
        match self.route {
            Route::Local | Route::Lan => "",
            _ if self.via_broker() => &self.broker,
            Route::Host => &self.bind,
            Route::Join => &self.server,
        }
    }

    fn value(&self, field: Field) -> String {
        match field {
            Field::Search => String::new(),
            Field::Name => self.name.clone(),
            Field::Address if self.route == Route::Lan => self.lan.port.to_string(),
            Field::Address => self.address().to_owned(),
            Field::Room => self.room.clone(),
            Field::Players => self.settings().seats.to_string(),
            Field::Limit => self.settings().limit.to_string(),
        }
    }

    fn start(&mut self, watch: bool) -> Option<Action> {
        if self.name.trim().is_empty() {
            self.begin(Field::Name);
            self.error = Some("Enter your player name.".into());
            return None;
        }
        if self.route == Route::Lan {
            let game = self.lan.current().filter(|g| g.listing.available(watch))?;
            let action = Action::Start {
                settings: game.listing.settings,
                name: self.name.trim().to_owned(),
                watch,
                host: None,
                join: Some(game.addr.to_string()),
                room: None,
            };
            self.lan.reset(self.lan.port);
            return Some(action);
        }
        let room = (self.route.manual() && !self.room.is_empty()).then(|| self.room.clone());
        if self.managed_host() && room.is_none() {
            self.begin(Field::Room);
            self.error = Some("Enter a room code or select New code.".into());
            return None;
        }
        if room.as_ref().is_some_and(|s| !valid_room(s)) {
            self.begin(Field::Room);
            self.error = Some("Room codes use 1 to 32 letters, digits, - or _.".into());
            return None;
        }
        let address = self.address().trim();
        if self.route != Route::Local && address.is_empty() {
            self.begin(Field::Address);
            self.error = Some("Enter a server address.".into());
            return None;
        }
        let settings = self.settings();
        if let Err(e) = settings.validate() {
            self.error = Some(e.to_string());
            return None;
        }
        Some(Action::Start {
            settings,
            name: self.name.trim().to_owned(),
            watch,
            host: (self.route == Route::Host).then(|| address.to_owned()),
            join: (self.route == Route::Join).then(|| address.to_owned()),
            room,
        })
    }

    #[cfg(target_os = "android")]
    pub fn text_edit(&self) -> Option<(&'static str, String)> {
        Some((
            self.text_input_mode()?,
            self.editing.as_ref()?.draft.clone(),
        ))
    }

    pub fn text_input_mode(&self) -> Option<&'static str> {
        Some(match self.editing.as_ref()?.field {
            Field::Name | Field::Room | Field::Search => "text",
            Field::Address if self.route == Route::Lan => "numeric",
            Field::Address => "url",
            Field::Players | Field::Limit => "numeric",
        })
    }
}
