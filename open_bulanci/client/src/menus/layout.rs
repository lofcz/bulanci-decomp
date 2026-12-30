use super::{Lobby, Menus, Mode, Network, Page};
use std::net::SocketAddr;

pub(super) const LEVEL_ROWS: usize = 9;
pub(super) const LAN_ROWS: usize = 5;
pub(super) const VOLUME_X: i32 = 300;
pub(super) const VOLUME_WIDTH: i32 = 200;
pub(super) const ACTIONS: [&str; 6] = [
    "Vlevo",
    "Vpravo",
    "Nahoru",
    "Dolů",
    "Střílení",
    "Změna zbraně",
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Field {
    Address,
    Broker,
    Room,
    Name(usize),
    Limit,
    Search,
}

impl Field {
    pub fn accepts(self, c: char, browser: bool) -> bool {
        match self {
            Self::Name(_) | Self::Search => !c.is_control(),
            Self::Limit => c.is_ascii_digit(),
            Self::Address | Self::Broker if browser => c.is_ascii_graphic() && c != '#',
            Self::Address | Self::Broker => c.is_ascii_alphanumeric() || ".:-[]".contains(c),
            Self::Room => c.is_ascii_alphanumeric() || "-_".contains(c),
        }
    }

    pub fn max_len(self) -> usize {
        match self {
            Self::Name(_) | Self::Search => 40,
            Self::Limit => 4,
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
    Level(u32),
    Step(isize),
    Server(SocketAddr),
    Chat,
    Music,
    Effects,
    Fullscreen,
    History(PageButton),
    Save,
    Resume,
    Restart,
    Replay,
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
    fn new(target: Target, x: i32, y: i32, w: i32, h: i32) -> Self {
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

    pub fn contains(&self, (x, y): (i32, i32)) -> bool {
        (self.x..self.x + self.w).contains(&x) && (self.y..self.y + self.h).contains(&y)
    }
}

impl Menus {
    pub(super) fn chat_origin(&self, page: Page) -> Option<(i32, i32)> {
        if !self.chat.enabled() {
            return None;
        }
        match page {
            Page::Pause => Some((262, 195)),
            Page::Waiting => Some((400, 195)),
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
        match target {
            Target::History(button) => self.destination(button) != self.settings.history_page,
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
            Page::Keys(_) => {
                for i in 0..ACTIONS.len() {
                    controls.push(C::new(Key(i), 410, 195 + i as i32 * 27, 149, 23));
                }
                controls.push(C::button(DefaultKeys, 259, 388, "Výchozí"));
                controls.push(C::button(Save, 359, 388, "OK"));
                controls.push(C::button(Back, 459, 388, "Zrušit"));
            }
            Page::Rules => {
                for (i, mode) in [Mode::Kills, Mode::Time, Mode::Lives]
                    .into_iter()
                    .enumerate()
                {
                    controls.push(C::new(Rule(mode), 269, 234 + i as i32 * 24, 155, 21));
                }
                controls.push(C::new(Field(self::Field::Limit), 474, 313, 62, 24));
                controls.push(C::button(Save, 309, 370, "OK"));
                controls.push(C::button(Back, 409, 370, "Zrušit"));
            }
            Page::Settings => {
                controls.push(C::new(Music, VOLUME_X, 228, VOLUME_WIDTH, 22));
                controls.push(C::new(Effects, VOLUME_X, 282, VOLUME_WIDTH, 22));
                controls.push(C::new(Fullscreen, 277, 323, 255, 24));
                controls.push(C::button(Save, 309, 372, "OK"));
                controls.push(C::button(Back, 409, 372, "Zrušit"));
            }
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
                }
            }
            Page::Waiting if chat.is_some() => controls.push(C::button(Leave, 219, 368, "Zrušit")),
            Page::Waiting => controls.push(C::button(Leave, 359, 368, "Zrušit")),
            Page::Replay if self.replay => {
                controls.push(C::button(Replay, 309, 339, "Přehrát"));
                controls.push(C::button(Back, 409, 339, "Zpět"));
            }
            Page::Replay => controls.push(C::button(Back, 359, 339, "Zpět")),
            Page::History => {
                controls.push(C::new(History(PageButton::First), 270, 516, 16, 23));
                controls.push(C::new(History(PageButton::Previous), 287, 516, 15, 23));
                controls.push(C::new(History(PageButton::Next), 303, 516, 18, 23));
                controls.push(C::new(History(PageButton::Last), 322, 516, 17, 23));
                controls.push(C::button(Back, 652, 516, "Zpět"));
            }
        }
        controls
    }

    fn lobby_controls(&self, lobby: Lobby, controls: &mut Vec<Control>) {
        use Control as C;
        for i in 0..lobby.local {
            let x = 261 + 130 * i as i32;
            controls.push(C::new(Target::Color(i), x, 60, 83, 31));
            controls.push(C::new(Target::Field(Field::Name(i)), x - 9, 187, 100, 21));
            controls.push(C::button(Target::Controls(i), x, 220, "Ovládání"));
        }
        if !lobby.join && lobby.total > 1 {
            controls.push(C::button(Target::Rules, 261, 258, "Typ hry"));
        }
        controls.push(C::button(Target::Options, 630, 260, "Nastavení"));
        if !lobby.join {
            if self.levels.len() > LEVEL_ROWS {
                controls.push(C::new(Target::Field(Field::Search), 304, 292, 100, 22));
            }
            for (i, &index) in self
                .visible_levels
                .iter()
                .skip(self.level_top)
                .take(LEVEL_ROWS)
                .enumerate()
            {
                controls.push(C::new(
                    Target::Level(self.levels[index].key),
                    261,
                    322 + i as i32 * 18,
                    180,
                    18,
                ));
            }
            if self.visible_levels.len() > LEVEL_ROWS {
                controls.push(C::new(Target::Step(-1), 442, 321, 17, 18));
                controls.push(C::new(Target::Step(1), 442, 469, 17, 18));
            }
        }
        if lobby.network == Network::Internet {
            let x = if lobby.join { 260 } else { 480 };
            controls.push(C::new(Target::Field(Field::Broker), x, 322, 240, 24));
            controls.push(C::new(Target::Field(Field::Room), x, 384, 240, 24));
        } else if lobby.join {
            for (i, game) in self
                .games
                .iter()
                .skip(self.game_top)
                .take(LAN_ROWS)
                .enumerate()
            {
                controls.push(C::new(
                    Target::Server(game.address),
                    261,
                    322 + i as i32 * 20,
                    365,
                    20,
                ));
            }
            if self.games.len() > LAN_ROWS {
                controls.push(C::new(Target::Step(-1), 628, 322, 17, 18));
                controls.push(C::new(Target::Step(1), 628, 404, 17, 18));
            }
            controls.push(C::new(Target::Field(Field::Address), 260, 451, 387, 24));
        }
        let start = match (lobby.join, lobby.network) {
            (true, _) => "Připojit",
            (_, Network::Local) => "Start",
            _ => "Vytvořit",
        };
        controls.push(C::button(Target::Start, 270, 516, start));
        controls.push(C::button(Target::Back, 370, 516, "Zrušit"));
        controls.push(C::button(Target::Help, 470, 516, "Nápověda"));
        if self.replay {
            controls.push(C::button(Target::Replay, 570, 516, "Záznam"));
        }
    }
}
