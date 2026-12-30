use super::layout::{Control, Field, PageButton, Target, ACTIONS};
use super::{ColorSet, Lobby, Menus, Mode, Network, Page};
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

fn control_opacity(enabled: bool, focused: bool) -> u8 {
    if !enabled {
        48
    } else if focused {
        STATIC_TEXT.a
    } else {
        133
    }
}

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
        ControlLeft => "Left Ctrl".into(),
        ControlRight => "Right Ctrl".into(),
        AltLeft => "Left Alt".into(),
        AltRight => "Right Alt".into(),
        ShiftLeft => "Left Shift".into(),
        ShiftRight => "Right Shift".into(),
        SuperLeft => "Left Win".into(),
        SuperRight => "Right Win".into(),
        Escape => "Esc".into(),
        Backquote => "`".into(),
        Backslash => "BackSlash".into(),
        CapsLock => "Capital".into(),
        ScrollLock => "Scroll".into(),
        PrintScreen => "SysRq".into(),
        ContextMenu => "Apps".into(),
        KanaMode => "Kana".into(),
        NonConvert => "NoConvert".into(),
        IntlYen => "Yen".into(),
        Equal => "=".into(),
        Minus => "-".into(),
        Semicolon => ";".into(),
        BracketLeft => "[".into(),
        BracketRight => "]".into(),
        Quote => "'".into(),
        Comma => "),".into(),
        Period => ".".into(),
        Slash => "/".into(),
        Numpad1 => "Num 1".into(),
        NumpadAdd => "Num +".into(),
        NumpadSubtract => "Num -".into(),
        NumpadMultiply => "*".into(),
        NumpadDivide => "Num /".into(),
        NumpadDecimal => "Num .".into(),
        NumpadEnter => "Num Enter".into(),
        NumpadEqual => "Num =".into(),
        NumpadComma => "Num ,".into(),
        PageUp => "PgUp".into(),
        PageDown => "PgDn".into(),
        Backspace => "Back".into(),
        _ => {
            let name = format!("{code:?}");
            if let Some(num) = name.strip_prefix("Numpad") {
                return format!("Num{num}");
            }
            name.strip_prefix("Key")
                .or_else(|| name.strip_prefix("Digit"))
                .unwrap_or(&name)
                .to_owned()
        }
    }
}

#[test]
fn controls_use_original_scan_code_labels_for_special_keys() {
    use KeyCode::*;
    for (key, name) in [
        (Backslash, "BackSlash"),
        (CapsLock, "Capital"),
        (PrintScreen, "SysRq"),
        (NumpadComma, "Num ,"),
        (Numpad1, "Num 1"),
        (Numpad0, "Num0"),
        (Space, "mezerník"),
    ] {
        assert_eq!(key_label(key), name);
    }
}

pub(super) struct Painter<'a> {
    pub(super) canvas: &'a mut Canvas,
    pub(super) fonts: &'a BitmapFontProvider,
    pub(super) retail: Option<&'a RetailAssets>,
    portraits: &'a super::portraits::Portraits,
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

    fn actor(&mut self, x: i32, y: i32, slot: usize, color: u8) {
        if let Some(texture) = self
            .retail
            .and_then(|assets| self.portraits.image(slot, color, assets))
        {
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

    fn fit<'a>(&self, text: &'a str, size: u16, width: i32, tail: bool) -> &'a str {
        self.fit_spaced(text, size, width, tail, 1)
    }

    fn fit_spaced<'a>(
        &self,
        mut text: &'a str,
        size: u16,
        width: i32,
        tail: bool,
        spacing: i32,
    ) -> &'a str {
        let font = self.fonts.pick(size);
        while !text.is_empty() && font.measure(text, spacing) as i32 > width {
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
        let pen = x + 5 - list.left;
        let color = Color {
            a: if selected { 255 } else { 133 },
            ..GLYPH
        };
        self.clipped_label(text, (pen, y0), (x, y, w, h), color);
    }

    fn score_label(
        &mut self,
        text: &str,
        bounds: (i32, i32, i32, i32),
        color: Color,
        centered: bool,
    ) {
        let (x, y, w, h) = bounds;
        let font = self.fonts.pick(14);
        let width = (font.measure(text, 1) as i32 - 1).max(0);
        let left = if centered { x + (w - width) / 2 } else { x };
        let top = y + (h - font.line_height as i32) / 2;
        self.clipped_label(text, (left, top), bounds, color);
    }

    fn clipped_label(
        &mut self,
        text: &str,
        (mut pen, y0): (i32, i32),
        (x, y, w, h): (i32, i32, i32, i32),
        color: Color,
    ) {
        let font = self.fonts.pick(14);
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

    fn list_frame(&mut self, list: super::layout::ListView, enabled: bool, focused: bool) {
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
        let opacity = control_opacity(enabled, focused);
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
    pub(crate) fn update_credits(&mut self, showing: bool, previous: u64) {
        if showing {
            self.credits_started.get_or_insert(previous);
        } else {
            self.credits_started = None;
        }
    }

    pub(crate) fn draw_loading_progress(
        &self,
        canvas: &mut Canvas,
        fonts: &BitmapFontProvider,
        loaded: usize,
        total: usize,
    ) {
        const WIDTH: i32 = 250;
        const HEIGHT: i32 = 75;
        const MARGIN: i32 = 20;
        const X: i32 = (crate::gfx::WIDTH as i32 - WIDTH) / 2;
        const Y: i32 = (crate::gfx::HEIGHT as i32 - HEIGHT) / 2;
        const BAR_HEIGHT: i32 = 5;
        const BAR_WIDTH: i32 = WIDTH - 2 * MARGIN;
        const FILL: Color = Color::new(160, 160, 160, 255);
        let mut p = Painter {
            canvas,
            fonts,
            retail: None,
            portraits: &self.portraits,
            now: 0,
        };
        p.bezel(X, Y, WIDTH, HEIGHT, 191, true);
        let left = X + MARGIN;
        let top = Y + HEIGHT - MARGIN - BAR_HEIGHT;
        fonts.pick(16).draw_cell_top(
            p.canvas,
            "Načítá se level...",
            left as f32,
            (Y + MARGIN) as f32,
            STATIC_TEXT,
            2,
        );
        p.canvas
            .draw_rectangle_lines(left, top, BAR_WIDTH, BAR_HEIGHT, Color::BLACK);
        if total != 0 {
            let fill = (BAR_WIDTH - 2) as usize * loaded.min(total) / total;
            p.canvas
                .draw_rectangle(left + 1, top + 1, fill as i32, BAR_HEIGHT - 2, FILL);
        }
    }

    pub fn draw_exit(&self, canvas: &mut Canvas, assets: Option<&RetailAssets>, now: u64) {
        let Some((assets, start)) = assets.zip(self.credits_started) else {
            return;
        };
        let elapsed = now.saturating_sub(start) as u32;
        const UPPER: u32 = 0x10131;
        const LOWER: u32 = 0x10132;
        for (track, x, y) in [(UPPER, 415., 46.), (LOWER, 534., 306.)] {
            if let Some(frame) = assets.texture(track, assets.frame_at(track, elapsed)) {
                let area = Rect::new(x, y, frame.width() as f32, frame.height() as f32);
                canvas.sprite(&frame, None, area, Color::WHITE);
            }
        }
    }

    fn paint_control(&self, p: &mut Painter, control: Control, page: Page, now_ms: u64) {
        let Control {
            target,
            x,
            y,
            w,
            h,
            label,
        } = control;
        let enabled = self.enabled(target);
        let active = enabled && self.page() == Some(page);
        let hovered = active && self.hovered == Some((page, target));
        let focused = enabled
            && if active {
                self.focus == Some(target)
            } else {
                !matches!(self.page(), Some(Page::Rules | Page::Keys(_)))
                    && self.parent_focus.last() == Some(&Some(target))
            };
        let hot = hovered || focused;
        let pressed = active && self.press == Some(target);
        let ink = if hot { LIGHT } else { TEXT };
        match target {
            Target::Back if self.showing_history() => {}
            Target::Chat => self.draw_chat(p, (x, y), active),
            Target::Limit | Target::Field(_) => {
                let (value, editor, edit, center) = match target {
                    Target::Field(field) => (
                        self.field(field),
                        &self.entry,
                        active && self.editing == Some(field),
                        matches!(field, Field::Name(_)),
                    ),
                    _ => (self.rules.text(), &self.rules.entry, focused, false),
                };
                let opacity = control_opacity(enabled, edit);
                p.bezel(x, y, w, h, opacity, true);
                if edit && editor.selected {
                    p.canvas
                        .draw_rectangle(x + 3, y + 3, w - 6, h - 6, SELECTED);
                }
                let face = p.fonts.pick(14);
                let top = y + (h - face.line_height as i32) / 2;
                let spacing = if matches!(page, Page::LanAddress(_)) {
                    2
                } else {
                    1
                };
                let available = w - 12;
                let offset = if edit && !editor.selected {
                    let before = &value[..editor.cursor];
                    before.len() - p.fit_spaced(before, 14, available, true, spacing).len()
                } else {
                    0
                };
                let text = p.fit_spaced(&value[offset..], 14, available, false, spacing);
                let width = (face.measure(text, spacing) as i32 - spacing).max(0);
                let left = if center { x + (w - width) / 2 } else { x + 5 };
                if target == Target::Field(Field::Search) && value.is_empty() && !edit {
                    p.label(left, top, "Hledat...", 14, DIM);
                } else {
                    face.draw_cell_top(
                        p.canvas,
                        text,
                        left as f32,
                        top as f32,
                        Color {
                            a: opacity,
                            ..GLYPH
                        },
                        spacing,
                    );
                }
                if edit {
                    if let Some((cursor, overwrite)) = editor.caret(now_ms) {
                        let position = left + face.measure(&value[offset..cursor], spacing) as i32;
                        let next = value[cursor..].chars().next().unwrap_or(' ');
                        let width = face.measure(next.encode_utf8(&mut [0; 4]), 0) as i32 + 2;
                        let bottom = top + face.line_height as i32 + 1;
                        let start = if overwrite { top - 1 } else { bottom - 2 };
                        p.canvas.draw_rectangle(
                            position - 1,
                            start,
                            width.min(x + w - position - 2),
                            bottom - start,
                            Color { a: 160, ..GLYPH },
                        );
                    }
                }
            }
            Target::Key(action) => {
                let Some(Page::Keys(slot)) = self.page() else {
                    return;
                };
                let player = &self.settings.players(self.lobby().unwrap().local)[slot];
                let capture = self.capture == Some(action);
                let name = if capture {
                    "Klávesa?".into()
                } else {
                    key_label(player.keys[action])
                };
                if hot {
                    p.canvas.draw_rectangle(x - 4, y, w + 8, h, HOVER);
                }
                let color = if capture {
                    WARNING
                } else if hot {
                    GLYPH
                } else {
                    STATIC_TEXT
                };
                p.fonts.pick(16).draw_cell_top(
                    p.canvas,
                    ACTIONS[action],
                    x as f32,
                    y as f32,
                    color,
                    2,
                );
                p.fonts.pick(14).draw_cell_top(
                    p.canvas,
                    &name,
                    (x + 135) as f32,
                    (y + 1) as f32,
                    color,
                    2,
                );
            }
            Target::Color(slot) => {
                let player = &self.entries[slot];
                let opacity = control_opacity(enabled, focused);
                if !p.resource(0x10013, x + 1, y + 1, opacity) {
                    for i in 0..ColorSet::COUNT {
                        let (x, y) = ColorSet::origin(control, i);
                        p.canvas.draw_rectangle(
                            x + 2,
                            y + 2,
                            ColorSet::WIDTH - 3,
                            ColorSet::HEIGHT - 3,
                            tint(i),
                        );
                    }
                }
                let (x, y) = ColorSet::origin(control, player.color);
                p.canvas.draw_rectangle_lines(
                    x,
                    y,
                    ColorSet::WIDTH,
                    ColorSet::HEIGHT,
                    Color::new(238, 238, 238, opacity),
                );
            }
            Target::Scroll(_) => self.draw_scroll(p, control, active),
            Target::Rule(mode) => {
                let group_focus = matches!(self.focus, Some(Target::Rule(_)));
                let opacity = if group_focus { 255 } else { 133 };
                let checked = self.rules.mode == mode;
                let text = match mode {
                    Mode::Kills => "na zásahy",
                    Mode::Time => "na čas",
                    Mode::Lives => "na životy",
                };
                let image = if pressed {
                    0x1007b
                } else if hovered {
                    0x10077 + checked as u32
                } else {
                    0x10079 + checked as u32
                };
                if !p.resource(image, x, y, opacity) {
                    p.image(&self.art.radio[checked as usize], x, y, opacity);
                }
                let face = p.fonts.pick(14);
                let top = y + (15 - face.line_height as i32) / 2;
                face.draw_cell_top(
                    p.canvas,
                    text,
                    (x + 26) as f32,
                    top as f32,
                    Color {
                        a: opacity,
                        ..GLYPH
                    },
                    2,
                );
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
                        p.list_label(
                            list,
                            row,
                            &map.title,
                            self.selected_round().level == map.key,
                        );
                    } else {
                        let game = &self.games[row];
                        let name = p.fit(&game.name, 14, 169, false);
                        let text = format!(
                            "{name}    {} / {}    {}",
                            game.players, game.capacity, game.address
                        );
                        p.list_label(list, row, &text, self.lan_selected == Some(game.instance));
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
                } else if hovered {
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
                let opacity = if focused {
                    255
                } else {
                    control_opacity(enabled, false)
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

    fn paint_lobby(&self, p: &mut Painter, lobby: Lobby, now_ms: u64) {
        for (i, player) in self.entries.iter().enumerate() {
            let x = 264 + i as i32 * 130;
            p.resource(0x1001b, x, 103, 128);
            p.actor(x + 10, 118, i, player.color);
        }
        if !lobby.join || self.room.is_some() {
            for slot in self.entries.len()..lobby.total as usize {
                let x = 264 + slot as i32 * 130;
                p.resource(0x1001b, x, 103, 90);
                p.center(x + 38, 133, "?", 16, DIM);
                p.center(x + 38, 191, "Volné místo", 14, DIM);
            }
        }
        if lobby.join && self.room.is_none() {
            p.label(260, 265, "Level a pravidla vybírá hostitel.", 14, TEXT);
        } else {
            let round = self.selected_round();
            if lobby.total == 1 || lobby.join {
                p.fonts
                    .pick(16)
                    .draw_cell_top(p.canvas, "Typ hry:", 250., 260., STATIC_TEXT, 2);
            }
            let caption = round.mode.caption(round.limit());
            p.fonts
                .pick(14)
                .draw_cell_top(p.canvas, &caption, 351., 262., STATIC_TEXT, 2);
        }
        if !lobby.join || self.room.is_some() {
            p.fonts
                .pick(16)
                .draw_cell_top(p.canvas, "Levely:", 250., 294., STATIC_TEXT, 2);
            p.list_frame(
                self.level_list(),
                self.enabled(Target::Levels),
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
                if self.room.is_none()
                    && lobby.network != Network::Internet
                    && (large_catalog || !stock)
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
        if self.room.is_some() {
            if self.page() == Some(Page::Lobby(lobby)) {
                let notice = if self.message.is_empty() {
                    self.room_notice(now_ms)
                } else {
                    self.message.clone()
                };
                p.fonts
                    .pick(14)
                    .draw_cell_top(p.canvas, &notice, 270., 545., STATIC_TEXT, 2);
            }
            return;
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
            if lobby.browser {
                p.label(260, 294, "Hry v místní síti", 16, TEXT);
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
                p.label(260, 294, "Název nebo IP adresa počítače", 16, STATIC_TEXT);
            }
        }
        if self.page() == Some(Page::Lobby(lobby)) {
            let message = if self.lan_unavailable() && self.message.is_empty() {
                "Vybraná hra už není dostupná. Čekám na hostitele..."
            } else {
                &self.message
            };
            p.label(270, 495, p.fit(message, 14, 460, false), 14, WARNING);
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
        for (i, (place, row)) in super::portraits::standings(&self.scores).enumerate() {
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
            p.actor(x + 33, y, i, row.color);
            p.score_label(&row.name, (x, y - 28, 118, 18), GLYPH, true);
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
        if let Some(board) = self
            .score_level
            .as_ref()
            .and_then(|key| self.settings.records.get(key))
        {
            if !p.resource(0x10095, 330, 190, 128) {
                p.frame(330, 190, 350, 184, PANEL, LINE);
            }
            let columns = [(3, 49), (57, 150), (158, 217), (222, 281), (286, 345)];
            let mut cell = |column: usize, y, text: &str, color, centered| {
                let (left, right) = columns[column];
                p.score_label(text, (330 + left, y, right - left, 23), color, centered);
            };
            for (column, title) in ["Pořadí", "Jméno", "Zabil", "Mrtev", "Rozdíl"]
                .into_iter()
                .enumerate()
            {
                cell(column, 191, title, GLYPH, true);
            }
            let highlight = self
                .record_index
                .and_then(|index| board.get(index))
                .and_then(|retained| board.iter().position(|row| row.matches_record(retained)));
            let mut rank = 0;
            let mut previous = None;
            for (i, row) in board.iter().take(6).enumerate() {
                let diff = row.difference();
                if previous != Some(diff) {
                    rank += 1;
                }
                previous = Some(diff);
                let selected = highlight == Some(i);
                let values = [
                    rank.to_string(),
                    row.name.clone(),
                    row.kills.to_string(),
                    row.deaths.to_string(),
                    diff.to_string(),
                ];
                let color = if selected { GLYPH } else { STATIC_TEXT };
                let y = 217 + i as i32 * 26;
                for (column, text) in values.iter().enumerate() {
                    cell(column, y, text, color, column != 1);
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
        self.advances.get_or_init(|| fonts.pick(14).advances());
        let start = self.animation_start.get().unwrap_or(now_ms);
        self.animation_start.set(Some(start));
        let mut p = Painter {
            canvas,
            fonts,
            retail,
            portraits: &self.portraits,
            now: now_ms.saturating_sub(start) as u32,
        };
        for &page in &self.pages {
            if page == Page::History {
                let backdrop = &self.art.history;
                p.image(
                    backdrop,
                    800 - backdrop.width() as i32,
                    600 - backdrop.height() as i32,
                    255,
                );
            }
            self.paint_page(&mut p, page, now_ms);
            for control in self.controls(page) {
                self.paint_control(&mut p, control, page, now_ms);
            }
        }
    }

    fn paint_page(&self, p: &mut Painter, page: Page, now_ms: u64) {
        match page {
            Page::Lobby(lobby) => self.paint_lobby(p, lobby, now_ms),
            Page::LanAddress(_) => {
                p.bezel(300, 220, 312, 160, 191, true);
                let font = p.fonts.pick(16);
                let lines = if self.message.is_empty() {
                    [
                        "Zadejte název nebo IP adresu počítače.",
                        "Nezadá-li se nic, bude se počítač hledat.",
                    ]
                } else {
                    ["Neplatná adresa nebo port.", "Zadejte např. 192.168.1.5."]
                };
                for (line, text) in lines.into_iter().enumerate() {
                    let width = font.measure(text, 1) as i32 - 1;
                    let top = 244 + line as i32 * font.line_height as i32;
                    font.draw_cell_top(
                        p.canvas,
                        text,
                        ((912 - width) / 2) as f32,
                        top as f32,
                        STATIC_TEXT,
                        1,
                    );
                }
            }
            Page::LanGames(_) => {
                p.bezel(300, 178, 335, 244, 191, true);
                let initializing = self.games.is_empty()
                    && self.last_tick.unwrap_or(0).saturating_sub(self.lan_started) < 1000;
                let heading = if initializing {
                    "Inicializuje se hledání..."
                } else {
                    "Hledám hry v místní síti..."
                };
                p.fonts
                    .pick(16)
                    .draw_cell_top(p.canvas, heading, 320., 198., STATIC_TEXT, 2);
                p.list_frame(
                    self.server_list(),
                    self.enabled(Target::Servers),
                    matches!(
                        self.focus,
                        Some(Target::Servers | Target::Scroll(super::scroll::Bar::Servers))
                    ),
                );
            }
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
                let info = if cfg!(target_os = "android") && self.replay {
                    "Poslední zápas nebo záznam ze souboru"
                } else if cfg!(target_os = "android") {
                    "Otevřít záznam ze souboru?"
                } else if self.replay {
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
            Page::Keys(_) => {
                p.bezel(355, 215, 280, 180, 191, true);
                let hint = if !self.message.is_empty() {
                    self.message.as_str()
                } else if self.capture.is_some() {
                    "Stiskněte klávesu. Esc zruší změnu."
                } else if matches!(self.focus, Some(Target::Key(_)))
                    || (375..617).contains(&self.cursor.0) && (235..331).contains(&self.cursor.1)
                {
                    "Kliknutím změnit. F5 obnoví výchozí."
                } else {
                    ""
                };
                if !hint.is_empty() {
                    p.center(
                        495,
                        335,
                        p.fit(hint, 14, 266, false),
                        14,
                        if self.message.is_empty() {
                            TEXT
                        } else {
                            WARNING
                        },
                    );
                }
            }
            Page::Rules => {
                p.bezel(335, 196, 320, 218, 191, true);
                let label = match self.rules.mode {
                    Mode::Kills => "Počet zásahů k výhře:",
                    Mode::Time => "Délka hry ve vteřinách:",
                    Mode::Lives => "Počet životů:",
                };
                let font = p.fonts.pick(16);
                font.draw_cell_top(p.canvas, "Typ hry:", 355., 216., STATIC_TEXT, 2);
                font.draw_cell_top(p.canvas, label, 355., 314., STATIC_TEXT, 1);
            }
            Page::InvalidName(_) => {
                let font = p.fonts.pick(16);
                let width = font.measure(&self.message, 2) as i32 - 2 + 60;
                let x = (800 - width) / 2;
                p.bezel(x, 262, width, 76, 191, true);
                font.draw_cell_top(
                    p.canvas,
                    &self.message,
                    (x + 30) as f32,
                    272.,
                    STATIC_TEXT,
                    2,
                );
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
                let [left, right, up, down, shoot, switch] =
                    self.settings.players(1)[0].keys.map(key_label);
                let horizontal = format!("Vlevo: {left}     Vpravo: {right}");
                let vertical = format!("Nahoru: {up}     Dolů: {down}");
                let weapons = format!("Střelba: {shoot}     Změna zbraně: {switch}");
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
                        "Ovládání v tréninku",
                        [horizontal.as_str(), vertical.as_str(), weapons.as_str()],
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
                p.label(
                    199,
                    324,
                    "Esc otevře nabídku hry. Klávesy změníte v Ovládání pod hráčem.",
                    14,
                    TEXT,
                );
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
