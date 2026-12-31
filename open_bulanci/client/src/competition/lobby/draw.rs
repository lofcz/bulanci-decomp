mod icons;

use super::super::hud::widgets::{Deck, AQUA, BLUE, GOLD, LINE, PALE, RED, WHITE};
use super::super::world::{Camera, Scene};
use super::{layout::*, *};
use crate::font::utf32_to_cp1250;
use crate::gfx::{Color, Rect};
use bulanci_core::arena::{content, map::Map, Frame};

const PAPER: Color = Color::new(13, 20, 29, 245);
const DARK: Color = Color::new(11, 17, 25, 255);
const REST: Color = Color::new(36, 47, 60, 238);
const MUTED: Color = Color::new(129, 147, 164, 255);
const SOFT: Color = Color::new(58, 72, 86, 255);

fn wordmark() -> Option<Texture> {
    let splash =
        Texture::decode(include_bytes!("../../../../assets/images/intro_splash.jpg")).ok()?;
    let mut logo = Vec::with_capacity(234 * 37 * 4);
    for y in 179..216 {
        for x in 186..420 {
            let at = (y * splash.width() as usize + x) * 4;
            let alpha = splash.0.rgba[at].saturating_sub(96).saturating_mul(2);
            logo.extend([255, 255, 255, alpha]);
        }
    }
    Texture::from_rgba(234, 37, logo).ok()
}

fn label(d: &mut Deck, mut x: i32, y: i32, text: &str, color: Color) {
    let face = d.font.0;
    for ch in text.chars() {
        let glyph = face.glyphs[utf32_to_cp1250(ch as u32) as usize];
        let h = glyph.height.saturating_sub(glyph.offset_y);
        if glyph.width > 0 && h > 0 {
            let src = Rect::new(
                glyph.offset_x as f32,
                glyph.offset_y as f32,
                glyph.width as f32,
                h as f32,
            );
            let dst = Rect::new(
                x as f32,
                y as f32 + src.y * 2.,
                src.width * 2.,
                src.height * 2.,
            );
            d.canvas.sprite(&face.atlas, Some(src), dst, color);
        }
        x += if glyph.width == 0 {
            face.default_width as i32 / 2
        } else {
            2 * i32::from(glyph.width)
        };
    }
}

fn accent(mode: Mode) -> Color {
    match mode {
        Mode::Tdm => BLUE,
        Mode::Ctf => RED,
        Mode::Competitive => GOLD,
        Mode::Lives => Color::new(255, 154, 192, 255),
        Mode::BattleRoyale => AQUA,
    }
}

fn map_color(id: u8) -> Color {
    content::info(id).badge.as_ref().map_or(BLUE, |icon| {
        let [r, g, b] = icon.color;
        Color::new(r, g, b, 255)
    })
}

impl Lobby {
    fn preview(&self) -> Scene {
        let map = Map::get(self.settings().map);
        let t = self.clock.as_secs_f32();
        let center = [map.width as f32 * 0.5, map.height as f32 * 0.5, 42.];
        let view = map.preview.unwrap_or(bulanci_core::arena::map::View {
            center,
            zoom: 0.8,
            pitch: 44.,
            yaw: 18.,
            orbit: 2.,
        });
        let [x, y, z] = view.center;
        let mut camera = Camera {
            center: [x, y, z],
            pitch: view.pitch.to_radians(),
            yaw: (view.yaw + view.orbit * t).to_radians(),
            zoom: view.zoom,
        };
        let [x, y] = camera.unproject([590., 365.], z);
        camera.center = [x, y, z];
        Scene::new(
            camera,
            &Frame {
                map: map.id,
                ..Default::default()
            },
        )
    }

    pub fn draw(&self, canvas: &mut Canvas, font: &Font) {
        canvas.world = Some(self.preview());
        let mut d = Deck { canvas, font };
        self.hero(&mut d);
        d.panel(416, 18, 364, 564, PAPER);
        for route in TABS {
            let t = Target::Tab(route);
            let (a, tint) = self.button(&mut d, t, self.route == route);
            d.center(
                a.cx(),
                a.cy(),
                match route {
                    Route::Local => "Local",
                    Route::Host => "Host",
                    Route::Lan => "LAN",
                    Route::Join => "Join",
                },
                tint,
            );
        }
        self.field(&mut d, Field::Name, "Name");
        if self.route == Route::Local {
            d.canvas.draw_circle(448, 152, 4., AQUA);
            d.text(462, 152, "Offline match   /   Bots fill empty seats", PALE);
        } else if self.route == Route::Lan {
            self.field(&mut d, Field::Address, "UDP port");
            self.browse(&mut d);
        } else {
            self.field(&mut d, Field::Room, "Room");
            let (a, tint) = self.button(&mut d, Target::RoomAction, false);
            d.center(
                a.cx(),
                a.cy(),
                if self.room.is_empty() || self.managed_host() {
                    if self.route == Route::Host {
                        "New code"
                    } else {
                        "Direct"
                    }
                } else {
                    "Clear"
                },
                tint,
            );
            d.panel(24, 132, 372, 31, PAPER);
            let room_hint = match (self.route, self.room.is_empty()) {
                (Route::Host, true) if self.managed_host() => "Enter a code or select New code.",
                (_, true) => "Leave the code blank for a direct connection.",
                (Route::Host, false) => "Share the room code and broker address.",
                _ => "Use the host's room code and broker address.",
            };
            d.text(38, 147, room_hint, PALE);
            self.field(
                &mut d,
                Field::Address,
                if self.via_broker() {
                    "Broker"
                } else if self.route == Route::Host {
                    "Bind to"
                } else {
                    "Server"
                },
            );
        }
        if self.route == Route::Join {
            self.connect(&mut d);
        } else if self.route.setup() {
            self.modes(&mut d);
        }
        self.actions(&mut d);
        if self.searching() {
            self.map_picker(&mut d);
            return;
        }
        if let Some(message) = &self.error {
            d.panel(24, 171, 372, 70, PAPER);
            d.fill(24, 173, 3, 66, RED);
            d.text(40, 191, "Unable to continue", RED);
            d.text(40, 218, &d.fit(message, 337), WHITE);
        }
    }

    fn highlight(&self, t: Target) -> bool {
        self.hover.unwrap_or(self.focus) == t
    }

    fn button(&self, d: &mut Deck, t: Target, active: bool) -> (Area, Color) {
        let a = t.area();
        let enabled = self.enabled(t);
        let hot = enabled && self.highlight(t);
        let (bg, fg) = if !enabled {
            (DARK, MUTED)
        } else if active {
            (if hot { WHITE } else { GOLD }, DARK)
        } else if hot {
            (SOFT, WHITE)
        } else {
            (REST, PALE)
        };
        d.panel(a.x, a.y, a.w, a.h, bg);
        if hot {
            d.fill(
                a.x + 2,
                a.y + a.h - 2,
                a.w - 4,
                2,
                if active { GOLD } else { AQUA },
            );
        }
        if self.pressed == Some(t) {
            d.fill(a.x, a.y, a.w, a.h, Color::new(0, 0, 0, 56));
        }
        (a, fg)
    }

    fn map_picker(&self, d: &mut Deck) {
        d.fill(0, 0, 800, 600, Color::new(4, 9, 15, 137));
        d.panel(14, 78, 392, 450, DARK);
        self.field(d, Field::Search, "Find map");
        for (t, key) in [
            (Target::CloseSearch, "X"),
            (Target::SearchPage(-1), "<"),
            (Target::SearchPage(1), ">"),
        ] {
            let (a, ink) = self.button(d, t, false);
            d.center(a.cx(), a.cy(), key, ink);
        }
        let count = self.picker.len();
        if count == 0 {
            d.text(35, 160, "No maps found", GOLD);
            d.center(210, 302, "Try a title, file name or map number.", PALE);
            d.center(210, 326, "Accents are optional.", MUTED);
            return;
        }
        let page = self.picker.page();
        let start = page * picker::ROWS;
        let end = start + self.picker.rows().len();
        let summary = if count == 1 {
            "1 map".into()
        } else {
            format!("{} - {end} of {count} maps", start + 1)
        };
        d.text(35, 160, &summary, PALE);
        for (row, &id) in self.picker.rows().iter().enumerate() {
            let t = Target::Result(row);
            let a = t.area();
            let level = content::info(id);
            let on = self.picker.selected() == Some(id);
            let hot = self.highlight(t);
            let tint = map_color(id);
            d.panel(a.x, a.y, a.w, a.h, if hot || on { SOFT } else { REST });
            icons::map(d.canvas, a.x + 40, a.cy(), level.badge.as_ref(), tint);
            d.text(103, a.cy() - 9, &d.fit(&level.name, 274), WHITE);
            d.text(
                103,
                a.cy() + 10,
                &d.fit(&format!("#{id}     {}", level.slug), 274),
                PALE,
            );
            if on {
                d.fill(a.x, a.y + 2, 3, a.h - 4, GOLD);
            }
        }
    }

    fn find_button(&self, d: &mut Deck) {
        let t = Target::Edit(Field::Search);
        if !self.enabled(t) {
            return;
        }
        let (a, tint) = self.button(d, t, false);
        let short = Map::count() > MAPS_PER_PAGE;
        let x = if short { a.x + 17 } else { a.x + 26 };
        let y = a.cy() - 2;
        d.canvas.draw_circle(x, y, 7., tint);
        d.canvas
            .draw_circle(x, y, 5., if self.highlight(t) { SOFT } else { REST });
        d.canvas
            .line((x + 4) as f32, (y + 4) as f32, 6., 6., 2., tint);
        if short {
            d.text(a.x + 38, a.cy(), "F", tint);
        } else {
            d.text(a.x + 50, a.cy(), "Find map", tint);
            d.text(a.x + a.w - 22, a.cy(), "F", MUTED);
        }
    }

    fn hero(&self, d: &mut Deck) {
        for i in 0..32 {
            let dark = |v: i32| Color::new(7, 12, 19, v as u8);
            d.fill(0, i * 4, 800, 4, dark(211 - i * 6));
            d.fill(0, 248 + i * 8, 800, 8, dark(21 + i * 7));
        }
        d.fill(0, 504, 800, 96, Color::new(7, 12, 19, 244));
        if let Some(logo) = self.logo.get_or_init(wordmark) {
            d.canvas
                .sprite(logo, None, Rect::new(22., 27., 234., 37.), WHITE);
        } else {
            label(d, 24, 28, "BULÁNCI", WHITE);
        }
        d.fill(276, 34, 1, 25, Color::new(255, 255, 255, 110));
        d.text(297, 47, "A R E N A S", GOLD);
        let map = Map::get(self.settings().map);
        let color = map_color(map.id);
        let title_y = if self.route.setup() {
            Gallery::new(Map::count()).top - 66
        } else {
            356
        };
        d.fill(24, title_y, 4, 58, color);
        let title = d.fit(&map.name, 172);
        label(d, 41, title_y, &title, DARK);
        label(d, 40, title_y - 2, &title, WHITE);
        let sub = if self.route == Route::Join {
            "Preview    /    The host chooses the map".to_owned()
        } else {
            format!(
                "{} x {}    /    {} lights",
                map.width,
                map.height,
                map.lights.len()
            )
        };
        d.text(40, title_y + 47, &sub, PALE);
        if self.route == Route::Lan {
            if let Some(game) = self.lan.current() {
                d.panel(24, 440, 372, 64, PAPER);
                d.fill(24, 442, 3, 60, color);
                d.text(40, 458, &d.fit(&game.addr.to_string(), 340), WHITE);
                let info = &game.listing;
                let slots = if !info.available(false) {
                    "Full".to_owned()
                } else if info.waiting_for > info.players {
                    format!("Waiting for {} more", info.waiting_for - info.players)
                } else if info.open == 1 {
                    "1 open seat".to_owned()
                } else {
                    format!("{} open seats", info.open)
                };
                d.text(
                    40,
                    484,
                    &format!("{slots}    /    Spectators   {}", info.spectators),
                    PALE,
                );
            }
        } else if self.route.setup() {
            let (button, ink) = self.button(d, Target::Skill, false);
            let bots = match self.settings().bot_skill {
                0 => "Mixed".into(),
                100 => "Rookie".into(),
                200 => "Regular".into(),
                300 => "Skilled".into(),
                400 => "Veteran".into(),
                500 => "Expert".into(),
                value => format!("{:.1}", f32::from(value) / 100.),
            };
            d.text(button.x + 12, button.cy(), "Bots", PALE);
            d.fill(button.x + 55, button.y + 9, 1, 22, LINE);
            d.text(button.x + 70, button.cy(), &bots, ink);
            d.text(button.x + button.w - 21, button.cy(), ">", MUTED);
            self.find_button(d);
            if Map::count() > MAPS_PER_PAGE {
                let page = 1 + map.id / MAPS_PER_PAGE;
                let total = Map::count().div_ceil(MAPS_PER_PAGE);
                d.panel(240, button.y, 60, button.h, PAPER);
                d.center(270, button.cy(), &format!("{page}/{total}"), WHITE);
                for (dir, key) in [(-1, "<"), (1, ">")] {
                    let (a, tint) = self.button(d, Target::MapPage(dir), false);
                    d.center(a.cx(), a.cy(), key, tint);
                }
            }
            for id in self.maps() {
                let t = Target::Map(id);
                let a = t.area();
                let level = content::info(id);
                let tint = map_color(id);
                let selected = id == map.id;
                let hot = self.highlight(t);
                d.panel(a.x, a.y, a.w, a.h, if hot { SOFT } else { REST });
                let mark = if selected || hot { tint } else { MUTED };
                icons::map(d.canvas, a.cx(), a.y + 13, level.badge.as_ref(), mark);
                let title = d.fit(level.title(), a.w - 6);
                d.center(
                    a.cx(),
                    a.y + 33,
                    &title,
                    if selected { WHITE } else { PALE },
                );
                if selected {
                    d.fill(a.x + 2, a.y + a.h - 3, a.w - 4, 3, tint);
                }
            }
        }
        #[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
        {
            let (a, tint) = self.button(d, Target::EditMap, false);
            d.center(a.cx(), a.cy(), "Studio", tint);
        }
        let (a, color) = self.button(d, Target::Back, false);
        d.center(a.cx(), a.cy(), "Esc   Back", color);
        #[cfg(target_os = "android")]
        {
            let (a, color) = self.button(d, Target::Open, false);
            d.center(a.cx(), a.cy(), "Open", color);
        }
        let (a, color) = self.button(d, Target::Replay, false);
        d.center(
            a.cx(),
            a.cy(),
            if self.last_replay {
                "R   Replay last match"
            } else {
                "No saved replay"
            },
            color,
        );
    }

    fn field(&self, d: &mut Deck, field: Field, title: &str) {
        let t = Target::Edit(field);
        let a = if field == Field::Search {
            Area::new(24, 88, 322, 44)
        } else {
            t.area()
        };
        let highlighted = self.highlight(t);
        d.panel(a.x, a.y, a.w, a.h, if highlighted { SOFT } else { REST });
        let numeric = matches!(field, Field::Limit | Field::Players);
        let left = if numeric {
            a.x + 5
        } else {
            d.text(a.x + 14, a.cy(), title, PALE);
            d.fill(a.x + 80, a.y + 10, 1, a.h - 20, LINE);
            a.x + 94
        };
        let width = a.x + a.w - left - 9;
        let x = |s: &str| {
            if numeric {
                a.cx() - d.font.width(s) / 2
            } else {
                left
            }
        };
        if let Some(edit) = self.editing.as_ref().filter(|e| e.field == field) {
            let mut start = 0;
            let mut end = edit.draft.len();
            while start < edit.line.cursor
                && d.font.width(&edit.draft[start..edit.line.cursor]) > width
            {
                start += edit.draft[start..].chars().next().unwrap().len_utf8();
            }
            while end > edit.line.cursor && d.font.width(&edit.draft[start..end]) > width {
                end = edit.draft[..end].char_indices().next_back().unwrap().0;
            }
            let display = &edit.draft[start..end];
            let tx = x(display);
            if edit.line.selected {
                d.fill(
                    tx - 2,
                    a.cy() - 11,
                    d.font.width(display) + 4,
                    22,
                    Color::new(30, 100, 137, 255),
                );
            } else if let Some((caret, over)) = edit.line.caret(self.clock.as_millis() as u64) {
                let cx = tx + d.font.width(&edit.draft[start..caret]);
                d.fill(cx, a.cy() - 9, if over { 6 } else { 1 }, 18, GOLD);
            }
            d.text(tx, a.cy(), display, WHITE);
            d.fill(a.x + 2, a.y + a.h - 2, a.w - 4, 2, GOLD);
        } else {
            let display = if field == Field::Room && self.room.is_empty() {
                if self.managed_host() {
                    "Room code"
                } else {
                    "Optional code"
                }
                .into()
            } else {
                d.fit(&self.value(field), width)
            };
            d.text(
                x(&display),
                a.cy(),
                &display,
                if self.enabled(t) { WHITE } else { MUTED },
            );
            if highlighted {
                d.fill(a.x + 2, a.y + a.h - 2, a.w - 4, 2, AQUA);
            }
        }
    }

    fn modes(&self, d: &mut Deck) {
        let active = self.settings().mode;
        for (i, mode) in Mode::ALL.into_iter().enumerate() {
            let t = Target::Mode(mode);
            let a = t.area();
            let tint = accent(mode);
            let selected = mode == active;
            let hot = self.highlight(t);
            if selected || hot {
                d.panel(a.x, a.y, a.w, a.h, if hot { SOFT } else { REST });
            }
            if selected {
                d.fill(a.x, a.y + 2, 3, a.h - 4, tint);
                d.canvas.draw_circle(a.x + a.w - 18, a.cy(), 4., tint);
            } else {
                d.text(a.x + a.w - 22, a.cy(), &(i + 1).to_string(), MUTED);
            }
            icons::mode(
                d.canvas,
                a.x + 22,
                a.cy(),
                mode,
                if selected || hot { tint } else { MUTED },
            );
            d.text(
                a.x + 48,
                a.cy(),
                mode.name(),
                if selected || hot { WHITE } else { PALE },
            );
        }
        let (goal, unit) = match active {
            Mode::Tdm => ("Reach the kill target as a team.", "Team kills"),
            Mode::Ctf => ("Bring the enemy flag back to your base.", "Captures"),
            Mode::Competitive if self.settings().economy => (
                "Buy gear each round. Keep it if you survive.",
                "Rounds to win",
            ),
            Mode::Competitive => ("Plant the bomb or protect both sites.", "Rounds to win"),
            Mode::Lives => ("Last pillow standing wins.", "Lives each"),
            Mode::BattleRoyale => ("Stay inside the shrinking safe zone.", "Time in seconds"),
        };
        d.text(440, 403, goal, accent(active));
        for (field, title) in [(Field::Players, "Players"), (Field::Limit, unit)] {
            if field == Field::Players && active == Mode::Competitive {
                let buy = self.settings().economy;
                let (a, tint) = self.button(d, Target::Economy, buy);
                d.center(a.cx(), 431, "Loadout", PALE);
                d.center(
                    a.cx(),
                    a.cy(),
                    if buy { "Round buys" } else { "Full arsenal" },
                    tint,
                );
                d.center(a.x + 14, a.cy(), "<", tint);
                d.center(a.x + a.w - 14, a.cy(), ">", tint);
                continue;
            }
            let a = Target::Edit(field).area();
            d.center(a.cx(), 431, title, PALE);
            self.field(d, field, "");
            for dir in [-1, 1] {
                let (step, tint) = self.button(d, Target::Step(field, dir), false);
                d.fill(step.cx() - 6, step.cy() - 1, 12, 2, tint);
                if dir > 0 {
                    d.fill(step.cx() - 1, step.cy() - 6, 2, 12, tint);
                }
            }
        }
    }

    fn connect(&self, d: &mut Deck) {
        d.fill(436, 198, 324, 1, LINE);
        let mut y = 228;
        let transport = if !self.room.is_empty() {
            ("Join a room", "The broker connects you to the host.")
        } else if cfg!(target_arch = "wasm32") {
            ("WebSocket", "Enter the server's ws:// or wss:// URL.")
        } else {
            (
                "Direct connection",
                "Enter an IP address or a host and port.",
            )
        };
        d.text(444, y, transport.0, GOLD);
        d.text(444, y + 26, transport.1, PALE);
        d.text(444, y + 49, "The server sets the map and rules.", PALE);
        y += 104;
        for (watch, heading, message) in [
            (false, "Join as a player", "Take an open seat in the match."),
            (
                true,
                "Watch the broadcast",
                "Follow players, rewind and switch cameras.",
            ),
        ] {
            icons::role(d.canvas, 458, y + 10, watch, AQUA);
            d.text(486, y, heading, WHITE);
            d.text(486, y + 26, message, PALE);
            y += 82;
        }
    }

    fn browse(&self, d: &mut Deck) {
        let count = self.lan.games.len();
        let start = self.lan.first();
        let end = (start + ROWS).min(count);
        if count == 0 {
            d.fill(436, 198, 324, 1, LINE);
            let (title, hint) = if let Some(error) = &self.lan.error {
                ("LAN unavailable", d.fit(error, 300))
            } else {
                (
                    "Looking for games on your network",
                    format!("Scanning UDP port {} every second.", self.lan.port),
                )
            };
            d.text(444, 232, title, GOLD);
            d.text(444, 260, &hint, PALE);
            d.text(444, 339, "Host a game", WHITE);
            d.text(444, 366, "On another device, select Host and", PALE);
            d.text(444, 389, "leave the room code blank.", PALE);
            d.text(444, 442, "Know the server address?", WHITE);
            d.text(444, 469, "Select Join to enter it directly.", PALE);
            return;
        }
        let page = if count > ROWS {
            format!("LAN games    {} - {end} of {count}", start + 1)
        } else {
            format!("LAN games    {count}")
        };
        d.canvas.draw_circle(445, 201, 4., AQUA);
        d.text(458, 201, &page, PALE);
        if count > ROWS {
            for dir in [-1, 1] {
                let (a, tint) = self.button(d, Target::Page(dir), false);
                d.center(a.cx(), a.cy(), if dir < 0 { "<" } else { ">" }, tint);
            }
        }
        let current = self.lan.index();
        for (row, game) in self.lan.games[start..end].iter().enumerate() {
            let target = Target::Game(row);
            let a = target.area();
            let active = current == Some(start + row);
            let info = &game.listing;
            let hot = self.highlight(target);
            let color = accent(info.settings.mode);
            let bg = if hot {
                SOFT
            } else if active {
                REST
            } else {
                DARK
            };
            d.panel(a.x, a.y, a.w, a.h, bg);
            if active {
                d.fill(a.x, a.y + 2, 3, a.h - 4, color);
            }
            let seats = if info.available(false) {
                format!("{} / {}", info.players, info.settings.seats)
            } else {
                "Full".into()
            };
            let delay = format!("{} ms", game.latency.as_millis());
            d.text(a.x + 14, a.y + 18, &d.fit(&info.name, 205), WHITE);
            d.text(
                a.x + a.w - 14 - d.font.width(&seats),
                a.y + 18,
                &seats,
                if info.available(false) { AQUA } else { GOLD },
            );
            let map = content::info(info.settings.map).title();
            let label = if info.settings.economy {
                "5v5 with buys"
            } else {
                info.settings.mode.name()
            };
            let mode = format!("{label}  /  {map}");
            d.text(
                a.x + 14,
                a.y + 43,
                &d.fit(&mode, 222),
                if active { color } else { PALE },
            );
            d.text(
                a.x + a.w - 14 - d.font.width(&delay),
                a.y + 43,
                &delay,
                MUTED,
            );
        }
    }

    fn actions(&self, d: &mut Deck) {
        let labels = match self.route {
            Route::Local => ["Play", "Broadcast"],
            Route::Host => ["Host match", "Host as viewer"],
            Route::Join | Route::Lan => ["Join match", "Spectate"],
        };
        for (i, t) in [Target::Play, Target::Broadcast].into_iter().enumerate() {
            let (a, tint) = self.button(d, t, i == 0);
            let x = a.cx() - d.font.width(labels[i]) / 2;
            icons::role(d.canvas, x - 9, a.cy(), i == 1, tint);
            d.text(x + 13, a.cy(), labels[i], tint);
        }
    }
}
