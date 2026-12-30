use super::{render::Painter, scroll::Bar, Control, MenuAction, Menus, Target};
use crate::arena::player_color;
use crate::font::{utf32_to_cp1250, BitmapFont};
use crate::gfx::{Canvas, Color, Rect};
use crate::input::Input;
use crate::network::NetworkClient;
use bulanci_core::transport::MAX_CHAT;
use std::cell::{Cell, OnceCell};
use std::collections::VecDeque;
use winit::keyboard::KeyCode;

const LIST_WIDTH: i32 = 260;
const LIST_HEIGHT: i32 = 140;
const ROW: i32 = 15;
const SCROLLBAR: i32 = 13;
const NORMAL: u8 = 133;
const FOCUS: u8 = 144;
const COLOR_STRIP: u32 = 0x10014;

#[derive(Clone, Copy, Default)]
struct Scroll {
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    right: i32,
    bottom: i32,
}

impl Scroll {
    fn layout(&mut self, width: i32, height: i32) {
        let w = LIST_WIDTH - 6;
        let h = LIST_HEIGHT - 6;
        self.width = w;
        self.height = h;
        for _ in 0..2 {
            let horizontal = width > self.width;
            let vertical = height > self.height;
            self.width = w - i32::from(vertical) * SCROLLBAR;
            self.height = h - i32::from(horizontal) * SCROLLBAR;
        }
        self.right = (width - self.width).max(0);
        self.bottom = (height - self.height).max(0);
        self.x = self.x.clamp(0, self.right);
        self.y = self.y.clamp(0, self.bottom);
    }
}

#[derive(Default)]
pub(super) struct Chat {
    round: Option<u32>,
    players: Vec<(u8, u8)>,
    selected: usize,
    messages: VecDeque<String>,
    advances: OnceCell<[i32; 256]>,
    line_width: Cell<Option<i32>>,
    scroll: Cell<Scroll>,
    list_focus: bool,
    draft: String,
    caret: usize,
    overwrite: bool,
    blink: Cell<Option<u32>>,
}

#[cfg(any(test, target_os = "android"))]
#[derive(PartialEq, Eq)]
pub(crate) struct TextEdit {
    page: super::Page,
    target: Target,
    pub mode: &'static str,
    pub text: String,
}

#[cfg(any(test, target_os = "android"))]
impl Menus {
    pub(crate) fn text_edit(&self) -> Option<TextEdit> {
        let target = self.focus?;
        let mut mode = self.text_input_mode()?;
        let text = match target {
            Target::Limit => self.rules.text(),
            Target::Field(field) => self.field(field),
            Target::Chat => {
                mode = "chat";
                &self.chat.draft
            }
            _ => return None,
        };
        Some(TextEdit {
            page: self.page()?,
            target,
            mode,
            text: text.to_owned(),
        })
    }

    pub(crate) fn commit_text(&mut self, field: &TextEdit, text: String, input: &mut Input) {
        if self.text_edit().as_ref() != Some(field) {
            return;
        }
        let chat = field.target == Target::Chat;
        match field.target {
            Target::Limit => self.rules.entry.selected = true,
            Target::Field(_) => self.entry.selected = true,
            Target::Chat => {
                self.chat.draft.clear();
                self.chat.caret = 0;
            }
            _ => return,
        }
        input.pressed.push(if chat {
            KeyCode::Enter
        } else {
            KeyCode::Delete
        });
        input.text = text;
    }
}

impl Menus {
    pub(crate) fn text_input_mode(&self) -> Option<&'static str> {
        use super::Field;
        if self.focus == Some(Target::Limit) {
            return Some("numeric");
        }
        if let Some(field) = self.editing {
            return Some(match field {
                Field::Broker | Field::Address => "url",
                Field::Name(_) | Field::Room | Field::Search => "text",
            });
        }
        (self.focus == Some(Target::Chat)
            && !self.chat.list_focus
            && self.chat_origin(self.page()?).is_some())
        .then_some("text")
    }

    pub fn set_network_chat(&mut self, client: Option<&NetworkClient>) {
        let Some(client) = client else {
            if self.chat.enabled() {
                self.chat = Chat::default();
            }
            return;
        };
        if self.chat.round != client.chat_round() {
            self.chat = Chat {
                round: client.chat_round(),
                ..Chat::default()
            };
        }
        let players = client.local_slots().iter().filter_map(|&slot| {
            client
                .roster()
                .get(usize::from(slot))
                .map(|player| (slot, player.color))
        });
        if !self.chat.players.iter().copied().eq(players.clone()) {
            self.chat.set_players(players.collect());
        }
    }

    pub fn push_chat(&mut self, sender: &str, text: String) {
        self.chat.push(sender, &text);
    }

    pub(super) fn draw_chat(&self, p: &mut Painter<'_>, origin: (i32, i32), active: bool) {
        self.chat
            .draw(p, origin, active && self.focus == Some(Target::Chat));
        for control in self.chat.scrollbars(origin) {
            self.draw_scroll(p, control, active);
        }
    }

    pub(super) fn chat_input(
        &mut self,
        input: &Input,
        origin: (i32, i32),
        now: u64,
    ) -> Option<MenuAction> {
        let bars = self.chat.scrollbars(origin);
        if input.left_pressed {
            if let Some(control) = bars.iter().find(|c| c.contains(super::press_point(input))) {
                self.chat.focus_list();
                self.press = Some(control.target);
            }
        }
        if matches!(self.press, Some(Target::Scroll(Bar::ChatX | Bar::ChatY))) {
            self.scroll_pointer(input, now, &bars);
            return None;
        }
        if input.left_released {
            self.press = None;
        }
        if input.wheel != 0. {
            self.scroll_key(
                &bars,
                Bar::ChatY,
                (-input.wheel * ROW as f32).round() as i32,
            );
        }
        if self.chat.list_focus {
            let step = if input.down(KeyCode::ControlLeft) || input.down(KeyCode::ControlRight) {
                super::scroll::PAGE_STEP
            } else {
                1
            };
            for (bar, back, forward) in [
                (Bar::ChatX, KeyCode::ArrowLeft, KeyCode::ArrowRight),
                (Bar::ChatY, KeyCode::ArrowUp, KeyCode::ArrowDown),
            ] {
                let direction =
                    i32::from(input.just_pressed(forward)) - i32::from(input.just_pressed(back));
                if direction != 0 {
                    self.scroll_key(&bars, bar, direction * step);
                }
            }
        }
        self.chat.input(input, origin)
    }
}

impl Chat {
    #[cfg(test)]
    pub(super) fn last_message(&self) -> Option<&str> {
        self.messages.back().map(String::as_str)
    }

    pub(super) fn set_players(&mut self, players: Vec<(u8, u8)>) {
        self.players = players;
        if self.selected >= self.players.len() {
            self.selected = 0;
        }
    }

    pub(super) fn enabled(&self) -> bool {
        !self.players.is_empty()
    }

    fn push(&mut self, sender: &str, body: &str) {
        self.messages.push_back(format!("{sender}: {body}"));
        if body == "dormancy6363" {
            self.messages.extend(
                [
                    "DeepSlumber: Tuto hru vyvíjeli:",
                    "   Jaroslav Wagner",
                    "   Kamila Hurníková",
                    "   Lubor Kopecký",
                    "   Radek Matějka",
                ]
                .map(str::to_owned),
            );
        }
        while self.messages.len() > 1024 {
            self.messages.pop_front();
        }
        self.line_width.set(None);
        self.scroll.get_mut().y = i32::MAX;
    }

    pub(super) fn hit(&self, input: &Input, (x, y): (i32, i32)) -> bool {
        let (mx, my) = super::press_point(input);
        self.enabled() && (x..x + 270).contains(&mx) && (y..y + 206).contains(&my)
    }

    pub(super) fn blur(&mut self) {
        self.list_focus = false;
        self.caret = self.draft.len();
        self.overwrite = false;
        self.blink.set(None);
    }

    fn switch_width(&self) -> i32 {
        if self.players.len() > 1 {
            7 * self.players.len() as i32 + 1
        } else {
            0
        }
    }

    fn editor_width(&self) -> i32 {
        let switch = self.switch_width();
        if switch > 0 {
            LIST_WIDTH - switch - 3
        } else {
            LIST_WIDTH
        }
    }

    fn next_char(&self) -> usize {
        self.caret
            + self.draft[self.caret..]
                .chars()
                .next()
                .map_or(0, char::len_utf8)
    }

    fn previous_char(&self) -> usize {
        self.draft[..self.caret]
            .char_indices()
            .next_back()
            .map_or(0, |(pos, _)| pos)
    }

    fn type_char(&mut self, ch: char) {
        let end = if self.overwrite {
            self.next_char()
        } else {
            self.caret
        };
        let mut proposed = self.draft.clone();
        proposed.replace_range(self.caret..end, ch.encode_utf8(&mut [0; 4]));
        if proposed.encode_utf16().count() > MAX_CHAT {
            return;
        }
        if let Some(advances) = self.advances.get() {
            let width = proposed
                .chars()
                .map(|c| advances[utf32_to_cp1250(c as u32) as usize] + 1)
                .sum::<i32>()
                - 1;
            if width + 15 > self.editor_width() {
                return;
            }
        }
        self.draft = proposed;
        self.caret += ch.len_utf8();
        self.blink.set(None);
    }

    fn edit(&mut self, key: KeyCode) {
        use KeyCode::*;
        match key {
            Home => self.caret = 0,
            End => self.caret = self.draft.len(),
            ArrowLeft => self.caret = self.previous_char(),
            ArrowRight => self.caret = self.next_char(),
            Insert => self.overwrite = !self.overwrite,
            Delete if self.caret < self.draft.len() => {
                self.draft.remove(self.caret);
            }
            Backspace if self.caret > 0 => {
                self.caret = self.previous_char();
                self.draft.remove(self.caret);
            }
            _ => return,
        }
        self.blink.set(None);
    }

    fn focus_list(&mut self) {
        self.blur();
        self.list_focus = true;
    }

    fn scrollbars(&self, (x, y): (i32, i32)) -> [Control; 2] {
        let s = self.scroll.get();
        let (x, y) = (x + 13, y + 29);
        [
            Control::new(
                Target::Scroll(Bar::ChatX),
                x,
                y + s.height,
                s.width,
                if s.right > 0 { SCROLLBAR } else { 0 },
            ),
            Control::new(
                Target::Scroll(Bar::ChatY),
                x + s.width,
                y,
                if s.bottom > 0 { SCROLLBAR } else { 0 },
                s.height,
            ),
        ]
    }

    pub(super) fn scroll_position(&self, horizontal: bool) -> (i32, i32) {
        let s = self.scroll.get();
        if horizontal {
            (s.x, s.right)
        } else {
            (s.y.min(s.bottom), s.bottom)
        }
    }

    pub(super) fn set_scroll(&mut self, horizontal: bool, value: i32) {
        let s = self.scroll.get_mut();
        if horizontal {
            s.x = value;
        } else {
            s.y = value;
        }
    }

    fn input(&mut self, input: &Input, (x, y): (i32, i32)) -> Option<MenuAction> {
        if input.left_pressed {
            let (left, top) = super::press_point(input);
            let (mx, my) = (left - x, top - y);
            let strip = (270 - self.switch_width())..270;
            if strip.contains(&mx) && (178..193).contains(&my) {
                self.selected = (((mx - strip.start) / 7) as usize).min(self.players.len() - 1);
            } else if (10..270).contains(&mx) && (26..166).contains(&my) {
                self.focus_list();
            } else if (174..197).contains(&my) && self.list_focus {
                self.blur();
            }
        }
        if self.list_focus || input.down(KeyCode::AltLeft) || input.down(KeyCode::AltRight) {
            return None;
        }
        if !input.down(KeyCode::ControlLeft) && !input.down(KeyCode::ControlRight) {
            for &key in &input.pressed {
                self.edit(key);
            }
            for ch in input.text.chars().filter(|ch| !ch.is_control()) {
                self.type_char(ch);
            }
        }
        if input.just_pressed(KeyCode::Enter) || input.just_pressed(KeyCode::NumpadEnter) {
            let slot = self.players.get(self.selected)?.0;
            let text = std::mem::take(&mut self.draft);
            self.caret = 0;
            self.blink.set(None);
            if text == "clearchat" {
                self.messages.clear();
                self.line_width.set(None);
                self.scroll.set(Scroll::default());
            } else if !text.is_empty() {
                return Some(MenuAction::SendChat { slot, text });
            }
        }
        None
    }

    fn draw(&self, p: &mut Painter<'_>, (x, y): (i32, i32), focused: bool) {
        let title = p.fonts.pick(16);
        title.draw_cell_top(p.canvas, "Chat:", x as f32, y as f32, text_tint(FOCUS), 2);
        let font = p.fonts.pick(14);
        self.advances.get_or_init(|| font.advances());
        self.draw_list(p, x + 10, y + 26, focused && self.list_focus);
        let editing = focused && !self.list_focus;
        let alpha = if editing { FOCUS } else { NORMAL };
        let width = self.editor_width();
        frame(p.canvas, (x + 10, y + 174), (width, 23), alpha);
        let ty = y + 174 + (23 - font.line_height as i32) / 2;
        font.draw_cell_top(
            p.canvas,
            &self.draft,
            (x + 15) as f32,
            ty as f32,
            text_tint(alpha),
            1,
        );
        if editing {
            let start = self.blink.get().unwrap_or(p.now);
            self.blink.set(Some(start));
            if (p.now.wrapping_sub(start) / 1000).is_multiple_of(2) {
                let left = x + 14 + font.measure(&self.draft[..self.caret], 1) as i32;
                let glyph = self.draft[self.caret..].chars().next().unwrap_or(' ');
                let span = self.advances.get().unwrap()[utf32_to_cp1250(glyph as u32) as usize] + 2;
                let height = if self.overwrite {
                    font.line_height as i32 + 2
                } else {
                    2
                };
                p.canvas.draw_rectangle(
                    left,
                    ty + font.line_height as i32 + 1 - height,
                    span.min(x + 10 + width - 3 - left),
                    height,
                    text_tint(160),
                );
            }
        }
        if self.players.len() > 1 {
            let strip = p.retail.and_then(|assets| assets.texture(COLOR_STRIP, 0));
            let (left, top) = (x + 270 - self.switch_width(), y + 178);
            for (index, &(_, color)) in self.players.iter().enumerate() {
                let x = left + 1 + index as i32 * 7;
                if let Some(image) = &strip {
                    let source = Rect::new(f32::from(color) * 6., 0., 6., 13.);
                    let dest = Rect::new(x as f32, (top + 1) as f32, 6., 13.);
                    p.canvas.sprite(image, Some(source), dest, Color::WHITE);
                } else {
                    let [r, g, b] = player_color(color);
                    p.canvas
                        .draw_rectangle(x, top + 1, 6, 13, Color::new(r, g, b, 255));
                }
            }
            p.canvas.draw_rectangle_lines(
                left + self.selected as i32 * 7,
                top,
                8,
                15,
                Color::new(255, 255, 255, FOCUS),
            );
        }
    }

    fn draw_list(&self, p: &mut Painter<'_>, x: i32, y: i32, focused: bool) {
        let alpha = if focused { FOCUS } else { NORMAL };
        frame(p.canvas, (x, y), (LIST_WIDTH, LIST_HEIGHT), alpha);
        let font = p.fonts.pick(14);
        let width = self.line_width.get().unwrap_or_else(|| {
            let w = self
                .messages
                .iter()
                .map(|line| font.measure(line, 1) as i32 - 1)
                .max()
                .unwrap_or(0)
                .max(LIST_WIDTH * 3 / 4)
                + 4;
            self.line_width.set(Some(w));
            w
        });
        let mut visible = self.scroll.get();
        visible.layout(width, self.messages.len() as i32 * ROW);
        self.scroll.set(visible);
        let (left, top) = (x + 3, y + 3);
        let start = (visible.y / ROW) as usize;
        let mut row_y = top - visible.y % ROW;
        for text in self.messages.iter().skip(start) {
            if row_y >= top + visible.height {
                break;
            }
            draw_row(p.canvas, font, text, (left, top), visible, row_y);
            row_y += ROW;
        }
    }
}

fn text_tint(alpha: u8) -> Color {
    Color::new(206, 206, 206, alpha)
}

fn frame(canvas: &mut Canvas, (x, y): (i32, i32), (width, height): (i32, i32), alpha: u8) {
    for (inset, shade) in [183, 87, 183].into_iter().enumerate() {
        let d = inset as i32;
        canvas.draw_rectangle_lines(
            x + d,
            y + d,
            width - 2 * d,
            height - 2 * d,
            Color::new(shade, shade, shade, alpha),
        );
    }
    canvas.draw_rectangle(
        x + 3,
        y + 3,
        width - 6,
        height - 6,
        Color::new(0, 0, 0, alpha),
    );
}

fn draw_row(
    canvas: &mut Canvas,
    font: &BitmapFont,
    text: &str,
    (left, top): (i32, i32),
    visible: Scroll,
    row_y: i32,
) {
    let mut x = left + 2 - visible.x;
    let y = row_y + (ROW - font.line_height as i32) / 2;
    for ch in text.chars() {
        if x >= left + visible.width {
            break;
        }
        let glyph = font.glyphs[utf32_to_cp1250(ch as u32) as usize];
        if glyph.width == 0 {
            x += (font.default_width as i32 >> 2) + 1;
            continue;
        }
        let x0 = left.max(x);
        let x1 = (left + visible.width).min(x + i32::from(glyph.width));
        let y0 = top.max(y + i32::from(glyph.offset_y));
        let y1 = (top + visible.height).min(y + i32::from(glyph.height));
        if x1 > x0 && y1 > y0 {
            let (w, h) = ((x1 - x0) as f32, (y1 - y0) as f32);
            let source = Rect::new(
                (i32::from(glyph.offset_x) + x0 - x) as f32,
                (y0 - y) as f32,
                w,
                h,
            );
            canvas.sprite(
                &font.atlas,
                Some(source),
                Rect::new(x0 as f32, y0 as f32, w, h),
                text_tint(NORMAL),
            );
        }
        x += i32::from(glyph.width) + 1;
    }
}

#[test]
fn chat_arrows_repeat_while_held_and_release_outside_the_list() {
    let mut menu = Menus::new(Default::default(), Vec::new());
    menu.chat.set_players(vec![(0, 0)]);
    menu.waiting(vec!["Bulík".to_owned()], 4);
    let origin = menu.chat_origin(super::Page::Waiting).unwrap();
    menu.chat.scroll.get_mut().layout(420, ROW * 18);
    for control in menu.chat.scrollbars(origin) {
        let horizontal = control.target == Target::Scroll(Bar::ChatX);
        let mut input = Input::default();
        input.mouse = (
            (control.x + control.w - 6) as f32,
            (control.y + control.h - 6) as f32,
        );
        input.button(true);
        for (now, value) in [(0, 1), (299, 1), (300, 2), (570, 3)] {
            assert!(menu.update_at(&input, now).is_none());
            assert_eq!(menu.chat.scroll_position(horizontal).0, value);
            assert_eq!(menu.volume_preview(), None);
            input.reset();
        }
        input.button(false);
        input.mouse = (0., 0.);
        assert!(menu.update_at(&input, 650).is_none());
        assert_eq!(menu.press, None);
        input.reset();
        menu.update_at(&input, 1200);
        assert_eq!(menu.chat.scroll_position(horizontal).0, 3);
    }
}
