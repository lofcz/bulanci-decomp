use super::{render::Painter, MenuAction, Menus};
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
const ARROW: i32 = 12;
const THUMB: i32 = 6;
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
    drag: Option<bool>,
    draft: String,
    caret: usize,
    overwrite: bool,
    blink: Cell<Option<u32>>,
}

impl Menus {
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
}

impl Chat {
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
        let (mx, my) = input.mouse;
        self.enabled()
            && (x..x + 270).contains(&(mx.floor() as i32))
            && (y..y + 206).contains(&(my.floor() as i32))
    }

    pub(super) fn blur(&mut self) {
        self.list_focus = false;
        self.drag = None;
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

    fn scroll_input(&mut self, input: &Input, x: i32, y: i32) {
        let s = self.scroll.get_mut();
        if input.left_released || !input.left_down {
            self.drag = None;
        }
        if input.wheel != 0. {
            s.y =
                (s.y.saturating_sub((input.wheel * ROW as f32).round() as i32)).clamp(0, s.bottom);
        }
        for vertical in [true, false] {
            let (at, cross, length, side, offset, maximum) = if vertical {
                (y, x, s.height, s.width, &mut s.y, s.bottom)
            } else {
                (x, y, s.width, s.height, &mut s.x, s.right)
            };
            if maximum == 0 {
                continue;
            }
            let travel = length - ARROW * 2 - THUMB;
            let thumb = ARROW + travel * *offset / maximum;
            if input.left_pressed
                && (side..side + SCROLLBAR).contains(&cross)
                && (0..length).contains(&at)
            {
                let step = if at < ARROW {
                    -1
                } else if at >= length - ARROW {
                    1
                } else if at < thumb {
                    -20
                } else if at >= thumb + THUMB {
                    20
                } else {
                    self.drag = Some(vertical);
                    0
                };
                *offset = (*offset + step).clamp(0, maximum);
            } else if self.drag == Some(vertical) {
                let position = at - ARROW - THUMB / 2 + travel / maximum / 2 + 1;
                *offset = position.clamp(0, travel) * maximum / travel;
            }
            if self.list_focus {
                let (back, forward) = if vertical {
                    (KeyCode::ArrowUp, KeyCode::ArrowDown)
                } else {
                    (KeyCode::ArrowLeft, KeyCode::ArrowRight)
                };
                let step = if input.down(KeyCode::ControlLeft) || input.down(KeyCode::ControlRight)
                {
                    20
                } else {
                    1
                };
                let direction =
                    i32::from(input.just_pressed(forward)) - i32::from(input.just_pressed(back));
                *offset = (*offset + direction * step).clamp(0, maximum);
            }
        }
    }

    pub(super) fn input(&mut self, input: &Input, (x, y): (i32, i32)) -> Option<MenuAction> {
        let mx = input.mouse.0.floor() as i32 - x;
        let my = input.mouse.1.floor() as i32 - y;
        if input.left_pressed {
            let strip = (270 - self.switch_width())..270;
            if strip.contains(&mx) && (178..193).contains(&my) {
                self.selected = (((mx - strip.start) / 7) as usize).min(self.players.len() - 1);
            } else if (10..270).contains(&mx) && (26..166).contains(&my) {
                self.blur();
                self.list_focus = true;
            } else if (174..197).contains(&my) && self.list_focus {
                self.blur();
            }
        }
        self.scroll_input(input, mx - 13, my - 29);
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

    pub(super) fn draw(&self, p: &mut Painter<'_>, (x, y): (i32, i32), focused: bool) {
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
        if visible.right > 0 {
            scrollbar(
                p,
                (left, top + visible.height),
                visible.width,
                visible.x,
                visible.right,
                false,
            );
        }
        if visible.bottom > 0 {
            scrollbar(
                p,
                (left + visible.width, top),
                visible.height,
                visible.y,
                visible.bottom,
                true,
            );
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

fn scrollbar(
    p: &mut Painter<'_>,
    (x, y): (i32, i32),
    length: i32,
    offset: i32,
    maximum: i32,
    vertical: bool,
) {
    let thumb = ARROW + offset * (length - 2 * ARROW - THUMB) / maximum;
    let assets = if vertical {
        [0x1008e, 0x10084, 0x1008b]
    } else {
        [0x1008c, 0x10083, 0x1008d]
    };
    for margin in [2, if vertical { 11 } else { 8 }] {
        for (inset, shade) in [183, 87, 183].into_iter().enumerate() {
            let margin = margin + inset as i32;
            let tint = Color::new(shade, shade, shade, NORMAL);
            if vertical {
                p.canvas
                    .draw_rectangle(x + margin, y + ARROW, 1, length - 2 * ARROW, tint);
            } else {
                p.canvas
                    .draw_rectangle(x + ARROW, y + margin, length - 2 * ARROW, 1, tint);
            }
        }
    }
    for (id, position) in assets.into_iter().zip([0, thumb, length - ARROW]) {
        let cross = i32::from(position == thumb);
        let (left, top) = if vertical {
            (x + cross, y + position)
        } else {
            (x + position, y + cross)
        };
        if let Some(image) = p.retail.and_then(|assets| assets.texture(id, 0)) {
            p.canvas.sprite(
                &image,
                None,
                Rect::new(
                    left as f32,
                    top as f32,
                    image.width() as f32,
                    image.height() as f32,
                ),
                Color::new(255, 255, 255, NORMAL),
            );
        }
    }
}
