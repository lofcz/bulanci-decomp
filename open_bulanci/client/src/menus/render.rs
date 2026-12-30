use super::layout::{Control, Field, PageButton, Target, ACTIONS};
use super::{Lobby, Menus, Mode, Network, Page};
use crate::arena::{player_color, RetailAssets};
use crate::font::{utf32_to_cp1250, BitmapFont, BitmapFontProvider};
use crate::gfx::{Canvas, Color, Rect, Texture};
use winit::keyboard::KeyCode;

const TEXT: Color = Color::new(214, 214, 214, 255);
const DIM: Color = Color::new(164, 164, 164, 255);
const LIGHT: Color = Color::new(248, 248, 248, 255);
const PANEL: Color = Color::new(22, 22, 22, 247);
const LINE: Color = Color::new(120, 120, 120, 255);
const FIELD: Color = Color::new(12, 12, 12, 210);
const HOVER: Color = Color::new(90, 90, 90, 155);
const SELECTED: Color = Color::new(100, 100, 100, 218);
const WARNING: Color = Color::new(255, 202, 143, 255);
const GLYPH: Color = Color::new(206, 206, 206, 255);
pub(super) const STATIC_TEXT: Color = Color::new(206, 206, 206, 144);

pub(crate) fn draw_poem_line(
    canvas: &mut Canvas,
    font: &BitmapFont,
    text: &str,
    x: f32,
    y: f32,
    tint: Color,
    spacing: i32,
) {
    const TOP: i32 = 384;
    const BOTTOM: i32 = 550;
    const FADE: i32 = 40;
    const STEP: i32 = 256 / FADE;
    let top = y.round() as i32;
    if top >= TOP + FADE && top + font.line_height as i32 <= BOTTOM - FADE {
        font.draw_cell_top(canvas, text, x, y, tint, spacing);
        return;
    }
    let mut left = x.round();
    let advances = font.advances();
    for character in text.chars() {
        let index = utf32_to_cp1250(character as u32) as usize;
        let glyph = font.glyphs[index];
        let width = glyph.width as f32;
        for row in glyph.offset_y..glyph.height {
            let screen_y = top + row as i32;
            if !(TOP..BOTTOM).contains(&screen_y) {
                continue;
            }
            let opacity = if screen_y < TOP + FADE {
                (screen_y - TOP + 1) * STEP
            } else if screen_y >= BOTTOM - FADE {
                256 - (screen_y - (BOTTOM - FADE) + 1) * STEP
            } else {
                255
            };
            let source = Rect::new(glyph.offset_x as f32, row as f32, width, 1.);
            let area = Rect::new(left, screen_y as f32, width, 1.);
            let alpha = (opacity * tint.a as i32 / 255) as u8;
            canvas.sprite(&font.atlas, Some(source), area, Color { a: alpha, ..tint });
        }
        left += (advances[index] + spacing) as f32;
    }
}

pub(super) struct Art {
    start: Texture,
    history: Texture,
    buttons: [Texture; 3],
    radio: [Texture; 2],
}

impl Art {
    pub fn new() -> Self {
        macro_rules! image {
            ($file:literal) => {
                Texture::decode(include_bytes!(concat!("../../../assets/images/", $file)))
                    .expect($file)
            };
        }
        Self {
            start: image!("bg_start.jpg"),
            history: image!("bg_history.jpg"),
            buttons: [
                image!("btn_dialog_normal.png"),
                image!("btn_dialog_hover.png"),
                image!("btn_dialog_pressed.png"),
            ],
            radio: [image!("radio_unselected.png"), image!("radio_selected.png")],
        }
    }
}

fn tint(id: u8) -> Color {
    let [r, g, b] = player_color(id);
    Color::new(r, g, b, 255)
}

fn key_label(code: KeyCode) -> String {
    use KeyCode::*;
    match code {
        ArrowLeft => "šipka vlevo".into(),
        ArrowRight => "šipka vpravo".into(),
        ArrowUp => "šipka nahoru".into(),
        ArrowDown => "šipka dolů".into(),
        Space => "mezerník".into(),
        _ => {
            let name = format!("{code:?}");
            if let Some(num) = name.strip_prefix("Numpad") {
                return format!("Num {num}");
            }
            name.strip_prefix("Key")
                .or_else(|| name.strip_prefix("Digit"))
                .unwrap_or(&name)
                .to_owned()
        }
    }
}

pub(super) struct Painter<'a> {
    pub(super) canvas: &'a mut Canvas,
    pub(super) fonts: &'a BitmapFontProvider,
    pub(super) retail: Option<&'a RetailAssets>,
    actor_tracks: [usize; 4],
    pub(super) now: u32,
}

impl Painter<'_> {
    pub(super) fn image(&mut self, texture: &Texture, x: i32, y: i32, opacity: u8) {
        let dest = Rect::new(
            x as f32,
            y as f32,
            texture.width() as f32,
            texture.height() as f32,
        );
        self.canvas
            .sprite(texture, None, dest, Color::new(255, 255, 255, opacity));
    }

    pub(super) fn resource(&mut self, id: u32, x: i32, y: i32, opacity: u8) -> bool {
        let Some(texture) = self.retail.and_then(|assets| assets.texture(id, 0)) else {
            return false;
        };
        self.image(&texture, x, y, opacity);
        true
    }

    fn actor(&mut self, x: i32, y: i32, place: usize, slot: usize, color: u8) {
        let sequence = 0x100b4 + 4 * place as u32 + self.actor_tracks[slot] as u32;
        if let Some(texture) = self.retail.and_then(|assets| {
            assets.tinted(sequence, assets.frame_once(sequence, self.now), color)
        }) {
            self.image(&texture, x, y, 255);
        } else {
            self.canvas.draw_circle(x + 27, y + 22, 21., tint(color));
            self.center(x + 27, y + 14, &(slot + 1).to_string(), 16, LIGHT);
        }
    }

    fn label(&mut self, x: i32, y: i32, text: &str, size: u16, color: Color) {
        let baseline = self.fonts.pick(size).baseline;
        self.fonts.draw_text(
            self.canvas,
            text,
            x as f32,
            y as f32 + baseline,
            size,
            color,
            1,
        );
    }

    fn center(&mut self, x: i32, y: i32, text: &str, size: u16, color: Color) {
        let width = self.fonts.pick(size).measure(text, 1) as i32;
        self.label(x - width / 2, y, text, size, color);
    }

    fn fit<'a>(&self, mut text: &'a str, size: u16, width: i32, tail: bool) -> &'a str {
        let font = self.fonts.pick(size);
        while !text.is_empty() && font.measure(text, 1) as i32 > width {
            let mut chars = text.chars();
            if tail {
                chars.next();
            } else {
                chars.next_back();
            }
            text = chars.as_str();
        }
        text
    }

    fn frame(&mut self, x: i32, y: i32, w: i32, h: i32, fill: Color, outline: Color) {
        self.canvas.draw_rectangle(x, y, w, h, fill);
        self.canvas.draw_rectangle_lines(x, y, w, h, outline);
    }

    fn dialog(&mut self, w: i32, h: i32, title: &str) {
        let (x, y) = (400 - w / 2, 300 - h / 2);
        self.canvas
            .draw_rectangle(0, 0, 800, 600, Color::new(0, 0, 0, 130));
        self.frame(x, y, w, h, PANEL, TEXT);
        self.canvas
            .draw_rectangle_lines(x + 3, y + 3, w - 6, h - 6, LINE);
        self.center(400, y + 19, title, 16, LIGHT);
    }

    fn bezel(&mut self, x: i32, y: i32, w: i32, h: i32, opacity: u8, fill: bool) {
        let edge = Color::new(183, 183, 183, opacity);
        let groove = Color::new(87, 87, 87, opacity);
        self.canvas.draw_rectangle_lines(x, y, w, h, edge);
        self.canvas
            .draw_rectangle_lines(x + 1, y + 1, w - 2, h - 2, groove);
        self.canvas
            .draw_rectangle_lines(x + 2, y + 2, w - 4, h - 4, edge);
        if fill {
            self.canvas
                .draw_rectangle(x + 3, y + 3, w - 6, h - 6, Color::new(0, 0, 0, opacity));
        }
    }

    fn list_label(
        &mut self,
        list: super::layout::ListView,
        row: usize,
        text: &str,
        selected: bool,
    ) {
        let Control { x, y, w, h, .. } = list.area;
        let font = self.fonts.pick(14);
        let y0 =
            y + row as i32 * list.pitch - list.top + (list.pitch - font.line_height as i32) / 2;
        let mut pen = x + 5 - list.left;
        let color = Color {
            a: if selected { 255 } else { 133 },
            ..GLYPH
        };
        if pen >= x
            && y0 >= y
            && y0 + font.line_height as i32 <= y + h
            && pen + font.measure(text, 1) as i32 <= x + w
        {
            font.draw_cell_top(self.canvas, text, pen as f32, y0 as f32, color, 1);
            return;
        }
        let advances = font.advances();
        for ch in text.chars() {
            if pen >= x + w {
                break;
            }
            let index = utf32_to_cp1250(ch as u32) as usize;
            let glyph = font.glyphs[index];
            let top = (y0 + glyph.offset_y as i32).max(y);
            let bottom = (y0 + glyph.height as i32).min(y + h);
            let left = pen.max(x);
            let right = (pen + glyph.width as i32).min(x + w);
            if top < bottom && left < right {
                let area = Rect::new(
                    left as f32,
                    top as f32,
                    (right - left) as f32,
                    (bottom - top) as f32,
                );
                let source = Rect::new(
                    (glyph.offset_x as i32 + left - pen) as f32,
                    (top - y0) as f32,
                    area.width,
                    area.height,
                );
                self.canvas.sprite(&font.atlas, Some(source), area, color);
            }
            pen += advances[index] + 1;
        }
    }

    fn list_frame(&mut self, list: super::layout::ListView, focused: bool) {
        let Control { x, y, w, h, .. } = list.area;
        let width = w + if list.bottom() > 0 {
            super::layout::SCROLL_WIDTH
        } else {
            0
        };
        let height = h + if list.right() > 0 {
            super::layout::SCROLL_WIDTH
        } else {
            0
        };
        let opacity = if focused { 144 } else { 133 };
        self.bezel(x - 3, y - 3, width + 6, height + 6, opacity, false);
        self.canvas
            .draw_rectangle(x, y, w, h, Color::new(0, 0, 0, opacity));
    }

    fn pause_dialog(&mut self, chat: bool) {
        let height = if chat { 290 } else { 90 };
        let top = (600 - height) / 2;
        self.bezel(247, top, 306, height, 191, true);
        let title = "Hra je pozastavena";
        let font = self.fonts.pick(16);
        let width = font.measure(title, 2) as i32 - 2;
        let x = (800 - width) / 2;
        let y = top + 12 + (23 - font.line_height as i32) / 2;
        font.draw_cell_top(self.canvas, title, x as f32, y as f32, STATIC_TEXT, 2);
    }
}

impl Menus {
    pub fn draw_exit(&self, canvas: &mut Canvas, assets: Option<&RetailAssets>, now: u64) {
        let Some(assets) = assets else {
            self.exit_start.set(None);
            return;
        };
        let start = self.exit_start.get().unwrap_or(now);
        self.exit_start.set(Some(start));
        let elapsed = now.saturating_sub(start) as u32;
        for (track, x, y) in [(0x10131, 415., 46.), (0x10132, 534., 306.)] {
            if let Some(frame) = assets.texture(track, assets.frame_at(track, elapsed)) {
                let area = Rect::new(x, y, frame.width() as f32, frame.height() as f32);
                canvas.sprite(&frame, None, area, Color::WHITE);
            }
        }
    }

    fn paint_control(&self, p: &mut Painter, control: Control, active: bool) {
        let Control {
            target,
            x,
            y,
            w,
            h,
            label,
        } = control;
        let enabled = self.enabled(target);
        let active = enabled && active;
        let hovered = active && control.contains(self.cursor);
        let focused = enabled
            && if active {
                self.focus == Some(target)
            } else {
                self.parent_focus.last() == Some(&Some(target))
            };
        let hot = hovered || focused;
        let pressed = hovered && self.press == Some(target);
        let outline = if hot { LIGHT } else { LINE };
        let ink = if hot { LIGHT } else { TEXT };
        match target {
            Target::Back if self.showing_history() => {}
            Target::Chat => self.draw_chat(p, (x, y), active),
            Target::Field(field) => {
                let edit = active && self.editing == Some(field);
                let value = match field {
                    Field::Address => &self.settings.lan_address,
                    Field::Broker => &self.settings.broker,
                    Field::Room => &self.settings.room,
                    Field::Limit => &self.limit,
                    Field::Search => &self.search,
                    Field::Name(slot) => {
                        &self.settings.players(self.lobby().unwrap().local)[slot].name
                    }
                };
                let opacity = if edit { 144 } else { 133 };
                p.bezel(x, y, w, h, opacity, true);
                if edit && self.select_all {
                    p.canvas
                        .draw_rectangle(x + 3, y + 3, w - 6, h - 6, SELECTED);
                }
                let text = p.fit(value, 14, w - 12, edit);
                let width = (p.fonts.pick(14).measure(text, 1) as i32 - 1).max(0);
                let tx = if matches!(field, Field::Name(_)) {
                    x + (w - width) / 2
                } else {
                    x + 5
                };
                if field == Field::Search && value.is_empty() && !edit {
                    p.label(tx, y + (h - 13) / 2, "Hledat...", 14, DIM);
                } else {
                    let face = p.fonts.pick(14);
                    let top = y + (h - face.line_height as i32) / 2;
                    face.draw_cell_top(
                        p.canvas,
                        text,
                        tx as f32,
                        top as f32,
                        Color {
                            a: opacity,
                            ..GLYPH
                        },
                        1,
                    );
                }
                if edit && p.now % 1000 < 520 {
                    p.canvas
                        .draw_rectangle(tx + width + 1, y + 4, 1, h - 8, LIGHT);
                }
            }
            Target::Key(action) => {
                let Some(Page::Keys(slot)) = self.page() else {
                    return;
                };
                let player = &self.settings.players(self.lobby().unwrap().local)[slot];
                let capture = self.capture == Some(action);
                let name = if capture {
                    "Stiskněte klávesu".into()
                } else {
                    key_label(player.keys[action])
                };
                p.frame(x, y, w, h, if hot { HOVER } else { FIELD }, outline);
                p.center(
                    x + w / 2,
                    y + 5,
                    p.fit(&name, 14, w - 8, false),
                    14,
                    if capture { WARNING } else { ink },
                );
            }
            Target::Color(slot) => {
                let player = &self.settings.players(self.lobby().unwrap().local)[slot];
                let opacity = if focused { 144 } else { 133 };
                if !p.resource(0x10013, x + 1, y + 1, opacity) {
                    for i in 0..8 {
                        p.canvas.draw_rectangle(
                            x + 2 + i % 4 * 21,
                            y + 2 + i / 4 * 16,
                            17,
                            12,
                            tint(i as u8),
                        );
                    }
                }
                let id = player.color as i32;
                p.canvas.draw_rectangle_lines(
                    x + id % 4 * 21,
                    y + id / 4 * 16,
                    20,
                    15,
                    Color::new(238, 238, 238, opacity),
                );
            }
            Target::Scroll(_) => self.draw_scroll(p, control, active),
            Target::Rule(mode) => {
                let checked = self.settings.mode == mode;
                let text = match mode {
                    Mode::Kills => "Na zásahy",
                    Mode::Time => "Na čas",
                    Mode::Lives => "Na životy",
                };
                p.image(
                    &self.art.radio[checked as usize],
                    x,
                    y + 3,
                    if hot { 255 } else { 190 },
                );
                p.label(x + 23, y + 4, text, 14, ink);
            }
            Target::Levels | Target::Servers => {
                let list = if target == Target::Levels {
                    self.level_list()
                } else {
                    self.server_list()
                };
                for row in list.visible() {
                    if target == Target::Levels {
                        let map = &self.levels[self.visible_levels[row]];
                        p.list_label(list, row, &map.title, self.settings.level == map.key);
                    } else {
                        let game = &self.games[row];
                        let name = p.fit(&game.name, 14, 169, false);
                        let text = format!(
                            "{name}    {} / {}    {}",
                            game.players, game.capacity, game.address
                        );
                        p.list_label(
                            list,
                            row,
                            &text,
                            self.settings.lan_address == game.address.to_string(),
                        );
                    }
                }
            }
            Target::History(button) => {
                let (id, text) = match button {
                    PageButton::First => (0x10038, "<<"),
                    PageButton::Previous => (0x1003b, "<"),
                    PageButton::Next => (0x1003e, ">"),
                    PageButton::Last => (0x10041, ">>"),
                };
                let frame = if pressed {
                    id + 1
                } else if hot {
                    id - 1
                } else {
                    id
                };
                if !p.resource(frame, x, y, if enabled { 255 } else { 128 }) {
                    p.label(x, y + 5, text, 14, if enabled { ink } else { DIM });
                }
            }
            _ => {
                let state = if pressed {
                    2
                } else if hovered {
                    1
                } else {
                    0
                };
                let opacity = if !enabled {
                    48
                } else if focused {
                    255
                } else {
                    133
                };
                p.image(&self.art.buttons[state], x, y, opacity);
                let size = if p.fonts.pick(16).measure(label, 1) <= w as f32 - 6. {
                    16
                } else {
                    14
                };
                let face = p.fonts.pick(size);
                let tx = x + (w - (face.measure(label, 1) as i32 - 1)) / 2;
                let top = y + (h - face.line_height as i32) / 2 + pressed as i32;
                p.fonts.draw_text(
                    p.canvas,
                    label,
                    tx as f32,
                    top as f32 + face.baseline,
                    size,
                    Color::new(206, 206, 206, opacity),
                    1,
                );
            }
        }
    }

    fn paint_lobby(&self, p: &mut Painter, lobby: Lobby) {
        for (i, player) in self.settings.players(lobby.local).iter().enumerate() {
            let x = 264 + i as i32 * 130;
            p.resource(0x1001b, x, 103, 128);
            p.actor(x + 10, 118, 0, i, player.color);
        }
        if !lobby.join {
            for slot in lobby.local..lobby.total as usize {
                let x = 264 + slot as i32 * 130;
                p.resource(0x1001b, x, 103, 90);
                p.center(x + 38, 133, "?", 16, DIM);
                p.center(x + 38, 191, "Volné místo", 14, DIM);
            }
        }
        if lobby.join {
            p.label(260, 265, "Level a pravidla vybírá hostitel.", 14, TEXT);
        } else {
            let caption = if lobby.total == 1 {
                p.fonts
                    .pick(16)
                    .draw_cell_top(p.canvas, "Typ hry:", 250., 260., STATIC_TEXT, 2);
                Mode::Time.caption(bulanci_core::RoundRules::training().limit)
            } else {
                self.settings.mode.caption(self.settings.limit())
            };
            p.fonts
                .pick(14)
                .draw_cell_top(p.canvas, &caption, 351., 262., STATIC_TEXT, 2);
        }
        if !lobby.join {
            p.fonts
                .pick(16)
                .draw_cell_top(p.canvas, "Levely:", 250., 294., STATIC_TEXT, 2);
            p.list_frame(
                self.level_list(),
                matches!(
                    self.focus,
                    Some(
                        Target::Levels
                            | Target::Scroll(
                                super::scroll::Bar::LevelsX | super::scroll::Bar::LevelsY
                            )
                    )
                ),
            );
            let selected = self.level_index();
            if let Some(&index) = self.visible_levels.get(selected) {
                let level = &self.levels[index];
                let large_catalog = self.levels.len() > super::layout::LEVEL_ROWS;
                if large_catalog {
                    p.label(
                        423,
                        297,
                        &format!("{} / {}", selected + 1, self.visible_levels.len()),
                        12,
                        DIM,
                    );
                }
                let stock = bulanci_core::levels::STOCK_LEVELS.contains(&level.key);
                if lobby.network != Network::Internet
                    && (large_catalog || !stock || self.focus == Some(Target::Levels))
                {
                    let preview = if stock {
                        let id = self.previews[index]
                            .get_or_init(|| bulanci_core::levels::preface(level.key).ok());
                        id.and_then(|id| p.retail?.texture(id, 0))
                    } else {
                        self.map_images
                            .iter()
                            .find(|(key, _)| *key == level.key)
                            .map(|(_, texture)| texture.clone())
                    };
                    if let Some(image) = preview {
                        let scale =
                            (218.0 / image.width() as f32).min(160.0 / image.height() as f32);
                        let (w, h) = (image.width() as f32 * scale, image.height() as f32 * scale);
                        p.frame(484, 320, 220, 162, FIELD, LINE);
                        p.canvas.sprite(
                            &image,
                            None,
                            Rect::new(594. - w / 2., 401. - h / 2., w, h),
                            Color::WHITE,
                        );
                    }
                }
            } else {
                p.center(360, 396, "Žádné levely", 14, DIM);
            }
        }
        if lobby.network == Network::Internet {
            let x = if lobby.join { 260 } else { 480 };
            let server = if lobby.browser {
                "Server nebo URL brány"
            } else {
                "Internetový server"
            };
            p.label(x, 294, server, 16, TEXT);
            p.label(x, 359, "Místnost", 16, TEXT);
            p.label(x, 421, "Stejný název pro všechny hráče.", 14, TEXT);
            p.label(x, 440, "Použijte písmena A-Z, číslice, - a _.", 14, DIM);
            if lobby.browser {
                p.label(x, 466, "V prohlížeči se hraje přes server.", 14, TEXT);
            }
        } else if lobby.join {
            p.label(260, 294, "Hry v místní síti", 16, TEXT);
            if lobby.browser {
                p.label(
                    260,
                    332,
                    "V prohlížeči nelze vyhledat hry v místní síti.",
                    14,
                    TEXT,
                );
                p.label(
                    260,
                    353,
                    "Zadejte adresu hostitele nebo URL brány WebSocket.",
                    14,
                    TEXT,
                );
                p.label(260, 385, "Například ws://192.168.1.5:34569", 14, DIM);
                p.label(260, 431, "Adresa hostitele nebo brány", 14, TEXT);
            } else {
                p.list_frame(
                    self.server_list(),
                    matches!(
                        self.focus,
                        Some(Target::Servers | Target::Scroll(super::scroll::Bar::Servers))
                    ),
                );
                if self.games.is_empty() {
                    p.center(454, 364, "Hledám hry v síti LAN...", 14, DIM);
                }
                p.label(260, 431, "Název nebo IP adresa počítače", 14, TEXT);
            }
        }
        if self.page() == Some(Page::Lobby(lobby)) {
            p.label(270, 495, p.fit(&self.message, 14, 460, false), 14, WARNING);
        }
    }

    fn paint_scores(&self, p: &mut Painter) {
        let line_height = p.fonts.pick(14).line_height as i32;
        let text_top = |top: i32, height: i32| top + (height - line_height) / 2;
        if !p.resource(0x100a4, 0, 0, 255) {
            p.canvas.draw_rectangle(0, 0, 800, 600, PANEL);
        }
        if let Some(image) = p
            .retail
            .and_then(|assets| assets.texture(0x1012f, assets.frame_once(0x1012f, p.now)))
        {
            p.image(&image, 120, 50, 255);
        } else {
            p.center(400, 108, "Výsledky hry", 16, LIGHT);
        }
        let mut place = 0;
        for (i, row) in self.scores.iter().enumerate() {
            if i > 0 && row.score != self.scores[i - 1].score {
                place += 1;
            }
            let x = [136, 279, 423, 567][i];
            let y = 240 + 30 * place as i32;
            let stand = 0x10096 + (i * (i + 1) / 2 + place) as u32;
            if !p.resource(stand, x, 229, 255) {
                p.frame(
                    x,
                    y + 52,
                    118,
                    220 - 30 * place as i32,
                    FIELD,
                    tint(row.color),
                );
                p.center(x + 59, y + 66, &format!("{}.", place + 1), 16, LIGHT);
            }
            let animation = if self.scores.len() == 1 && !self.new_record {
                3
            } else {
                place
            };
            p.actor(x + 33, y, animation, i, row.color);
            p.center(
                x + 59,
                text_top(y - 28, 18),
                p.fit(&row.name, 14, 118, false),
                14,
                GLYPH,
            );
            for (j, &(victim, count)) in row.tallies.iter().enumerate() {
                let marker = if victim == 7 {
                    Color::new(47, 47, 47, 255)
                } else {
                    tint(victim)
                };
                let top = text_top(452 - j as i32 * 14, 18);
                p.center(x + 44, top, "\u{1f}", 14, marker);
                p.center(x + 64, top, &count.to_string(), 14, GLYPH);
            }
            p.center(
                x + 59,
                text_top(471, 15),
                &format!("Zabil: {}x", row.kills),
                14,
                GLYPH,
            );
            p.center(
                x + 59,
                text_top(485, 15),
                &format!("Mrtev: {}x", row.deaths),
                14,
                GLYPH,
            );
        }
        if let Some(vote) = &self.rematch {
            let count = format!("Připraveno k odvetě: {} / {}", vote.ready, vote.total);
            p.center(400, 514, &count, 14, LIGHT);
        }
        if let [player] = &self.scores[..] {
            let Some(board) = self.settings.records.get(&self.score_level) else {
                return;
            };
            if !p.resource(0x10095, 330, 190, 128) {
                p.frame(330, 190, 350, 184, PANEL, LINE);
            }
            let positions = [356, 433, 517, 581, 645];
            for (x, title) in positions
                .into_iter()
                .zip(["Pořadí", "Jméno", "Zabil", "Mrtev", "Rozdíl"])
            {
                p.center(x, text_top(191, 23), title, 14, GLYPH);
            }
            let mut rank = 0;
            let mut previous = None;
            let mut highlighted = false;
            for (i, row) in board.iter().take(6).enumerate() {
                let diff = row.difference();
                if previous != Some(diff) {
                    rank += 1;
                }
                previous = Some(diff);
                let selected = self.new_record
                    && !highlighted
                    && row.name == player.name
                    && row.kills == player.kills
                    && row.deaths == player.deaths;
                highlighted |= selected;
                let values = [
                    rank.to_string(),
                    row.name.clone(),
                    row.kills.to_string(),
                    row.deaths.to_string(),
                    diff.to_string(),
                ];
                let color = if selected { GLYPH } else { STATIC_TEXT };
                let y = text_top(217 + i as i32 * 26, 23);
                for (column, (x, text)) in positions.into_iter().zip(values).enumerate() {
                    if column == 1 {
                        p.label(387, y, p.fit(&text, 14, 93, false), 14, color);
                    } else {
                        p.center(x, y, p.fit(&text, 14, 56, false), 14, color);
                    }
                }
            }
        }
    }

    pub fn draw(
        &self,
        canvas: &mut Canvas,
        fonts: &BitmapFontProvider,
        retail: Option<&RetailAssets>,
        now_ms: u64,
    ) {
        let start = self.animation_start.get().unwrap_or(now_ms);
        self.animation_start.set(Some(start));
        let mut p = Painter {
            canvas,
            fonts,
            retail,
            actor_tracks: self.actor_tracks,
            now: now_ms.saturating_sub(start) as u32,
        };
        for &page in &self.pages {
            if matches!(page, Page::Lobby(_) | Page::History) {
                let backdrop = if page == Page::History {
                    &self.art.history
                } else {
                    &self.art.start
                };
                p.image(
                    backdrop,
                    800 - backdrop.width() as i32,
                    600 - backdrop.height() as i32,
                    255,
                );
            }
            self.paint_page(&mut p, page);
            for control in self.controls(page) {
                self.paint_control(&mut p, control, self.page() == Some(page));
            }
        }
    }

    fn paint_page(&self, p: &mut Painter, page: Page) {
        match page {
            Page::Lobby(lobby) => self.paint_lobby(p, lobby),
            Page::History => self.paint_history(p),
            Page::Scores => self.paint_scores(p),
            Page::Waiting => {
                let (center, width) = if self.chat.enabled() {
                    p.dialog(570, 290, "Čekám na zbytek hráčů...");
                    (260, 210)
                } else {
                    p.dialog(366, 228, "Čekám na zbytek hráčů...");
                    (400, 244)
                };
                p.center(
                    center,
                    233,
                    &format!("Připojeno {} / {}", self.roster.len(), self.capacity),
                    14,
                    DIM,
                );
                for i in 0..self.capacity as usize {
                    let name = self.roster.get(i).map_or("Volné místo", String::as_str);
                    let y = 257 + i as i32 * 25;
                    p.label(center - width / 2 - 24, y, &format!("{}.", i + 1), 14, DIM);
                    p.label(
                        center - width / 2 + 9,
                        y,
                        p.fit(name, 14, width, false),
                        14,
                        if i < self.roster.len() { LIGHT } else { DIM },
                    );
                }
            }
            Page::Replay => {
                p.dialog(390, 166, "Záznam hry");
                let info = if self.replay {
                    "Přehrát poslední zápas?"
                } else {
                    "Zatím není k dispozici žádný záznam."
                };
                p.center(400, 282, info, 14, TEXT);
            }
            Page::Pause => p.pause_dialog(self.chat.enabled()),
            Page::Settings => {
                let (x, y) = self.settings_origin();
                p.bezel(x, y, 290, 140, 191, true);
                p.label(
                    x + 25,
                    y + 20,
                    &format!(
                        "Vyvážení: {}% hudby a {}% efektů",
                        self.settings.music, self.settings.effects
                    ),
                    16,
                    STATIC_TEXT,
                );
            }
            Page::Keys(slot) => {
                let lobby = self.lobby().unwrap();
                let player = &self.settings.players(lobby.local)[slot];
                let name = p.fit(&player.name, 16, 186, false);
                p.dialog(370, 314, &format!("Ovládání  /  {name}"));
                for (i, action) in ACTIONS.iter().enumerate() {
                    p.label(242, 200 + i as i32 * 27, action, 14, TEXT);
                }
                let hint = if !self.message.is_empty() {
                    &self.message
                } else if self.capture.is_some() {
                    "Stiskněte klávesu. Esc zruší změnu."
                } else {
                    "Kliknutím na klávesu změníte přiřazení."
                };
                p.center(400, 363, p.fit(hint, 14, 340, false), 14, DIM);
            }
            Page::Rules => {
                p.dialog(336, 240, "Typ hry");
                let label = match self.settings.mode {
                    Mode::Kills => "Počet zásahů k výhře",
                    Mode::Time => "Délka hry ve vteřinách",
                    Mode::Lives => "Počet životů",
                };
                p.label(268, 318, label, 14, TEXT);
                p.center(400, 345, &self.message, 14, WARNING);
            }
            Page::Message => {
                p.dialog(408, 164, "Zpráva");
                let mut rest = self.message.as_str();
                for i in 0..4 {
                    let mut line = p.fit(rest, 14, 365, false);
                    if line.len() < rest.len() {
                        line = line.rsplit_once(' ').map_or(line, |(part, _)| part);
                    }
                    p.center(400, 265 + 16 * i, line, 14, TEXT);
                    rest = rest[line.len()..].trim_start();
                }
            }
            Page::Help => {
                p.dialog(454, 390, "Nápověda");
                for (i, (heading, lines)) in [
                    (
                        "Trénink a hra u jednoho počítače",
                        [
                            "Vyberte Vytvořit a počet hráčů. Pro trénink zvolte 1 hráče.",
                            "Počet na tomto počítači určuje počet sad kláves.",
                            "V dalším kroku vyberte level a stiskněte Start.",
                        ],
                    ),
                    (
                        "Ovládání",
                        [
                            "Tlačítko Ovládání pod hráčem otevře jeho klávesy.",
                            "V tréninku se pohybujete šipkami, mezerníkem střílíte",
                            "a klávesou C měníte zbraň. Esc otevře nabídku hry.",
                        ],
                    ),
                    (
                        "Hra po síti",
                        [
                            "Hostitel nastaví více hráčů celkem než na svém počítači.",
                            "V síti LAN vyberte nalezenou hru nebo zadejte adresu.",
                            "Na internetu všichni zadají stejný server a místnost.",
                        ],
                    ),
                ]
                .iter()
                .enumerate()
                {
                    let top = 159 + i as i32 * 94;
                    p.label(199, top, heading, 16, TEXT);
                    for (line, text) in lines.iter().enumerate() {
                        p.label(199, top + 23 + line as i32 * 16, text, 14, TEXT);
                    }
                }
                p.center(
                    400,
                    425,
                    "F1  nápověda     F2  zvuk     R  záznam     F11  celá obrazovka",
                    14,
                    DIM,
                );
            }
        }
    }
}
