use super::{Lobby, Menus, Mode, Network, Page, SavedDialog};
pub(super) const ACTIONS: [&str; 6] = [
    "Vlevo:",
    "Vpravo:",
    "Nahoru:",
    "Dolu:",
    "Střílení:",
    "Změna zbraně:",
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Field {
    Address,
    Broker,
    Room,
    Name(usize),
    Search,
}

impl Field {
    pub fn accepts(self, c: char, browser: bool) -> bool {
        match self {
            Self::Name(_) | Self::Search => !c.is_control(),
            Self::Address | Self::Broker if browser => c.is_ascii_graphic() && c != '#',
            Self::Address | Self::Broker => c.is_ascii_alphanumeric() || ".:-[]%".contains(c),
            Self::Room => c.is_ascii_alphanumeric() || "-_".contains(c),
        }
    }

    pub fn max_len(self) -> usize {
        match self {
            Self::Name(_) | Self::Search => 40,
            Self::Address | Self::Broker => 128,
            Self::Room => 32,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum PageButton {
    First,
    Previous,
    Next,
    Last,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Target {
    Start,
    Back,
    Options,
    Help,
    Controls(usize),
    Key(usize),
    DefaultKeys,
    Field(Field),
    Color(usize),
    Rules,
    Rule(Mode),
    Limit,
    Levels,
    Servers,
    Scroll(super::scroll::Bar),
    Chat,
    History(PageButton),
    Save,
    Resume,
    Restart,
    Replay,
    #[cfg(target_os = "android")]
    Document(crate::android::Document),
    Leave,
}

#[derive(Clone, Copy)]
pub(super) struct Control {
    pub target: Target,
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub label: &'static str,
}

impl Control {
    pub(super) fn new(target: Target, x: i32, y: i32, w: i32, h: i32) -> Self {
        Self {
            target,
            x,
            y,
            w,
            h,
            label: "",
        }
    }

    fn button(target: Target, x: i32, y: i32, label: &'static str) -> Self {
        Self {
            label,
            ..Self::new(target, x, y, 82, 25)
        }
    }

    pub fn is_button(&self) -> bool {
        !self.label.is_empty()
    }

    pub fn contains(&self, (x, y): (i32, i32)) -> bool {
        (self.x..self.x + self.w).contains(&x) && (self.y..self.y + self.h).contains(&y)
    }
}

#[derive(Clone, Copy)]
pub(super) struct ListView {
    pub area: Control,
    pub left: i32,
    pub top: i32,
    pub pitch: i32,
    width: i32,
    count: usize,
}

impl ListView {
    pub fn right(self) -> i32 {
        (self.width - self.area.w).max(0)
    }

    pub fn bottom(self) -> i32 {
        (self.count as i32 * self.pitch - self.area.h).max(0)
    }

    pub fn reveal(self, index: usize) -> i32 {
        let start = index as i32 * self.pitch;
        self.top
            .min(start)
            .max(start + self.pitch - self.area.h)
            .clamp(0, self.bottom())
    }

    pub fn row_at(self, y: i32) -> usize {
        ((self.top + y - self.area.y) / self.pitch) as usize
    }

    pub fn visible(self) -> std::ops::Range<usize> {
        self.row_at(self.area.y)..(self.row_at(self.area.y + self.area.h - 1) + 1).min(self.count)
    }

    fn controls(self, controls: &mut Vec<Control>) {
        use super::scroll::Bar;
        let Control {
            target, x, y, w, h, ..
        } = self.area;
        controls.push(self.area);
        if self.right() > 0 {
            controls.push(Control::new(
                Target::Scroll(Bar::LevelsX),
                x,
                y + h,
                w,
                SCROLL_WIDTH,
            ));
        }
        if self.bottom() > 0 {
            let bar = if target == Target::Levels {
                Bar::LevelsY
            } else {
                Bar::Servers
            };
            controls.push(Control::new(Target::Scroll(bar), x + w, y, SCROLL_WIDTH, h));
        }
    }
}

pub(super) const NAME_WIDTH: i32 = 100;
pub(super) const SCROLL_WIDTH: i32 = 13;
const LEVEL_PITCH: i32 = 15;
const LEVEL_HEIGHT: i32 = 164;
pub(super) const LEVEL_ROWS: usize = (LEVEL_HEIGHT / LEVEL_PITCH) as usize;

impl Menus {
    pub(super) fn level_list(&self) -> ListView {
        let count = self.visible_levels.len();
        let scroll = if count > LEVEL_ROWS { SCROLL_WIDTH } else { 0 };
        ListView {
            area: Control::new(
                Target::Levels,
                263,
                323,
                194 - scroll,
                LEVEL_HEIGHT - scroll,
            ),
            left: self.level_left,
            top: self.level_top,
            pitch: LEVEL_PITCH,
            width: 190,
            count,
        }
    }

    pub(super) fn server_list(&self) -> ListView {
        let count = self.games.len();
        let scroll = if count * LEVEL_PITCH as usize > 124 {
            SCROLL_WIDTH
        } else {
            0
        };
        ListView {
            area: Control::new(Target::Servers, 323, 231, 289 - scroll, 124),
            left: 0,
            top: self.game_top,
            pitch: LEVEL_PITCH,
            width: 276,
            count,
        }
    }

    pub(super) fn settings_origin(&self) -> (i32, i32) {
        if self.lobby().is_some() {
            (350, 235)
        } else {
            (255, 230)
        }
    }
    pub(super) fn chat_origin(&self, page: Page) -> Option<(i32, i32)> {
        if !self.chat.enabled() {
            return None;
        }
        match page {
            Page::Pause => Some((262, 195)),
            Page::Waiting => Some((400, 195)),
            Page::Lobby(_) if self.room.is_some() => Some((470, 294)),
            _ => None,
        }
    }

    pub(super) fn destination(&self, button: PageButton) -> usize {
        let current = self.settings.history_page;
        let last = self.history.len() - 1;
        match button {
            PageButton::First => 0,
            PageButton::Previous => current.saturating_sub(1),
            PageButton::Next => (current + 1).min(last),
            PageButton::Last => last,
        }
    }

    pub(super) fn enabled(&self, target: Target) -> bool {
        if let Some(room) = &self.room {
            let owner = room.seats.start == 0;
            match target {
                Target::Color(slot) | Target::Field(Field::Name(slot)) => {
                    return !room.status.started && room.seats.contains(&slot)
                }
                Target::Start => {
                    return room.ready()
                        && self.invalid_player().is_none()
                        && !self.visible_levels.is_empty()
                }
                Target::Rules
                | Target::Levels
                | Target::Field(Field::Search)
                | Target::Scroll(super::scroll::Bar::LevelsX | super::scroll::Bar::LevelsY) => {
                    return owner && !room.status.started
                }
                _ => {}
            }
        }
        match target {
            Target::History(button) => self.destination(button) != self.settings.history_page,
            Target::Start if self.lan_unavailable() => false,
            Target::Save if self.page() == Some(Page::Rules) => self.rules.limit().is_some(),
            Target::Restart => !self.rematch.as_ref().is_some_and(|vote| vote.requested),
            _ => true,
        }
    }

    pub(super) fn controls(&self, page: Page) -> Vec<Control> {
        use Control as C;
        use Target::*;
        let mut controls = Vec::new();
        let chat = self.chat_origin(page);
        if let Some((x, y)) = chat {
            controls.push(C::new(Chat, x, y, 270, 206));
        }
        match page {
            Page::Lobby(lobby) => self.lobby_controls(lobby, &mut controls),
            Page::LanAddress(_) => {
                controls.push(C::new(
                    Target::Field(self::Field::Address),
                    320,
                    290,
                    272,
                    23,
                ));
                controls.push(C::button(Save, 373, 335, "Ok"));
                controls.push(C::button(Back, 463, 335, "Zrušit"));
            }
            Page::LanGames(_) => {
                self.server_list().controls(&mut controls);
                controls.push(C::button(Start, 383, 378, "Připojit"));
                controls.push(C::button(Back, 473, 378, "Zrušit"));
            }
            Page::Keys(slot) => {
                for i in 0..ACTIONS.len() {
                    controls.push(C::new(Key(i), 375, 235 + i as i32 * 16, 242, 16));
                }
                let count = self.lobby().unwrap().local;
                let changed = matches!(
                    &self.saved,
                    Some(SavedDialog::Keys { keys, .. })
                        if *keys != self.settings.players(count)[slot].keys
                );
                let editing = changed || matches!(self.focus, Some(Key(_) | DefaultKeys | Back));
                if editing {
                    controls.push(C::button(DefaultKeys, 364, 355, "Výchozí"));
                }
                controls.push(C::button(Save, 455, 355, "Ok"));
                if editing {
                    controls.push(C::button(Back, 546, 355, "Zrušit"));
                }
            }
            Page::Rules => {
                for (i, mode) in [Mode::Kills, Mode::Time, Mode::Lives]
                    .into_iter()
                    .enumerate()
                {
                    controls.push(C::new(
                        Rule(mode),
                        375,
                        241 + i as i32 * 17,
                        84,
                        if i == 2 { 15 } else { 17 },
                    ));
                }
                controls.push(C::new(Limit, 565, 311, 58, 23));
                controls.push(C::button(Save, 390, 364, "Ok"));
                controls.push(C::button(Back, 515, 364, "Zrušit"));
            }
            Page::Settings => {
                let (x, y) = self.settings_origin();
                controls.push(C::new(
                    Scroll(super::scroll::Bar::Balance),
                    x + 25,
                    y + 42,
                    245,
                    15,
                ));
                controls.push(C::button(Save, x + 55, y + 90, "Ok"));
                controls.push(C::button(Back, x + 155, y + 90, "Zrušit"));
            }
            Page::InvalidName(_) => controls.push(C::button(Back, 359, 298, "Ok")),
            Page::Message | Page::Help => controls.push(C::button(
                Back,
                359,
                if page == Page::Message { 341 } else { 452 },
                "OK",
            )),
            Page::Pause => {
                let caption = if self.pause_owner == super::PauseOwner::Remote {
                    "Pozastav"
                } else {
                    "Pokračuj"
                };
                let top = if chat.is_some() { 405 } else { 305 };
                controls.push(C::button(Resume, 262, top, caption));
                controls.push(C::button(Options, 359, top, "Nastavení"));
                controls.push(C::button(Leave, 456, top, "Konec hry"));
            }
            Page::Scores => {
                let x = if self.replay { 259 } else { 309 };
                controls.push(C::button(Restart, x, 540, "Odveta"));
                controls.push(C::button(Leave, x + 100, 540, "Menu"));
                if self.replay {
                    controls.push(C::button(Replay, x + 200, 540, "Záznam"));
                    #[cfg(target_os = "android")]
                    controls.push(C::button(
                        Document(crate::android::Document::SaveReplay),
                        x + 300,
                        540,
                        "Uložit",
                    ));
                }
            }
            Page::Waiting if chat.is_some() => controls.push(C::button(Leave, 219, 368, "Zrušit")),
            Page::Waiting => controls.push(C::button(Leave, 359, 368, "Zrušit")),
            #[cfg(target_os = "android")]
            Page::Replay => {
                use crate::android::Document::{OpenReplay, SaveReplay};
                if self.replay {
                    controls.push(C::button(Replay, 221, 339, "Přehrát"));
                    controls.push(C::button(Document(OpenReplay), 313, 339, "Otevřít"));
                    controls.push(C::button(Document(SaveReplay), 405, 339, "Uložit"));
                    controls.push(C::button(Back, 497, 339, "Zpět"));
                } else {
                    controls.push(C::button(Document(OpenReplay), 309, 339, "Otevřít"));
                    controls.push(C::button(Back, 409, 339, "Zpět"));
                }
            }
            #[cfg(not(target_os = "android"))]
            Page::Replay if self.replay => {
                controls.push(C::button(Replay, 309, 339, "Přehrát"));
                controls.push(C::button(Back, 409, 339, "Zpět"));
            }
            #[cfg(not(target_os = "android"))]
            Page::Replay => controls.push(C::button(Back, 359, 339, "Zpět")),
            Page::History => {
                controls.push(C::new(History(PageButton::First), 270, 516, 16, 23));
                controls.push(C::new(History(PageButton::Previous), 287, 516, 15, 23));
                controls.push(C::new(History(PageButton::Next), 303, 516, 18, 23));
                controls.push(C::new(History(PageButton::Last), 322, 516, 17, 23));
                controls.push(C::new(Back, 35, 37, 64, 65));
            }
        }
        controls
    }

    fn lobby_controls(&self, lobby: Lobby, controls: &mut Vec<Control>) {
        use Control as C;
        let first = self.room.as_ref().map_or(0, |room| room.seats.start);
        for i in 0..self.entries.len() {
            let x = 261 + 130 * i as i32;
            controls.push(C::new(Target::Color(i), x, 60, 83, 31));
            controls.push(C::new(
                Target::Field(Field::Name(i)),
                x - 9,
                188,
                NAME_WIDTH,
                23,
            ));
            if (first..first + lobby.local).contains(&i) {
                controls.push(C::button(Target::Controls(i - first), x, 220, "Ovládání"));
            }
        }
        if !lobby.join && lobby.total > 1 {
            controls.push(C::button(Target::Rules, 261, 258, "Typ hry"));
        }
        controls.push(C::button(Target::Options, 630, 260, "Nastavení"));
        if !lobby.join || self.room.is_some() {
            if !lobby.join && self.levels.len() > LEVEL_ROWS {
                controls.push(C::new(Target::Field(Field::Search), 318, 292, 100, 22));
            }
            self.level_list().controls(controls);
        }
        if self.room.is_some() {
            controls.push(C::button(Target::Start, 270, 516, "Start"));
            controls.push(C::button(Target::Back, 370, 516, "Zrušit"));
            return;
        }
        if lobby.network == Network::Internet {
            let x = if lobby.join { 260 } else { 480 };
            controls.push(C::new(Target::Field(Field::Broker), x, 322, 240, 24));
            controls.push(C::new(Target::Field(Field::Room), x, 384, 240, 24));
        } else if lobby.join {
            let y = if lobby.browser { 451 } else { 323 };
            controls.push(C::new(Target::Field(Field::Address), 260, y, 387, 24));
        }
        let start = match (lobby.join, lobby.network) {
            (true, _) => "Připojit",
            (_, Network::Local) => "Start",
            _ => "Vytvořit",
        };
        controls.push(C::button(Target::Start, 270, 516, start));
        controls.push(C::button(Target::Back, 370, 516, "Zrušit"));
        if self.touchscreen || self.replay || lobby.network != Network::Local {
            controls.push(C::button(Target::Help, 470, 516, "Nápověda"));
        }
        if self.replay || cfg!(target_os = "android") {
            controls.push(C::button(Target::Replay, 570, 516, "Záznam"));
        }
        #[cfg(target_os = "android")]
        if !lobby.join {
            controls.push(C::button(
                Target::Document(crate::android::Document::OpenMap),
                670,
                516,
                "Mapa...",
            ));
        }
    }
}
