use super::layout::{Control, Target};
use super::render::Painter;
use super::{Input, Menus};
use crate::gfx::Color;

const INITIAL_DELAY: u64 = 300;
const MINIMUM_DELAY: u64 = 40;
const ACCELERATION: u64 = 30;
pub(super) const PAGE_STEP: i32 = 20;
const THUMB: i32 = 6;
const TRACK: i32 = 9;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Bar {
    Balance,
    LevelsX,
    LevelsY,
    Servers,
    ChatX,
    ChatY,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Part {
    Arrow(i32),
    Page(i32),
    Thumb,
}

#[derive(Clone, Copy)]
pub(super) struct Hold {
    part: Part,
    last_position: i32,
    delay: u64,
    next: u64,
}

#[derive(Clone, Copy)]
struct Scrollbar {
    bar: Bar,
    control: Control,
    value: i32,
    maximum: i32,
}

impl Scrollbar {
    fn horizontal(self) -> bool {
        matches!(self.bar, Bar::Balance | Bar::LevelsX | Bar::ChatX)
    }

    fn arrow(self) -> i32 {
        if self.bar == Bar::Balance {
            16
        } else {
            12
        }
    }

    fn length(self) -> i32 {
        if self.horizontal() {
            self.control.w
        } else {
            self.control.h
        }
    }

    fn span(self) -> i32 {
        self.length() - 2 * self.arrow() - THUMB
    }

    fn axis(self, cursor: (i32, i32)) -> i32 {
        if self.horizontal() {
            cursor.0 - self.control.x
        } else {
            cursor.1 - self.control.y
        }
    }

    fn thumb(self) -> i32 {
        self.arrow()
            + (i64::from(self.value) * i64::from(self.span()) / i64::from(self.maximum)) as i32
    }

    fn dragged_value(self, position: i32) -> i32 {
        let span = self.span();
        let start = position - self.arrow() - THUMB / 2 + span / self.maximum / 2 + 1;
        (i64::from(start.clamp(0, span)) * i64::from(self.maximum) / i64::from(span)) as i32
    }

    fn hit(self, position: i32) -> Part {
        if position < self.arrow() {
            Part::Arrow(-1)
        } else if position >= self.length() - self.arrow() {
            Part::Arrow(1)
        } else if position < self.thumb() {
            Part::Page(-1)
        } else if position >= self.thumb() + THUMB {
            Part::Page(1)
        } else {
            Part::Thumb
        }
    }

    fn set(self, menu: &mut Menus, value: i32) {
        let value = value.clamp(0, self.maximum);
        match self.bar {
            Bar::Balance => {
                menu.settings.effects = value as u8;
                menu.settings.music = 100 - menu.settings.effects;
            }
            Bar::LevelsX => menu.level_left = value,
            Bar::LevelsY => menu.level_top = value,
            Bar::Servers => menu.game_top = value,
            Bar::ChatX | Bar::ChatY => menu.chat.set_scroll(self.horizontal(), value),
        }
    }

    fn pointer(self, menu: &mut Menus, input: &Input, now: u64) {
        let position = self.axis(menu.cursor);
        if input.left_pressed {
            let start = self.axis(super::press_point(input));
            let part = self.hit(start);
            menu.scroll_hold = Some(Hold {
                part,
                last_position: position,
                delay: INITIAL_DELAY,
                next: now.saturating_add(INITIAL_DELAY),
            });
            match part {
                Part::Arrow(direction) => self.set(menu, self.value + direction),
                Part::Page(direction) => self.set(menu, self.value + direction * PAGE_STEP),
                Part::Thumb if position != start => self.set(menu, self.dragged_value(position)),
                Part::Thumb => {}
            }
        } else if let Some(hold) = &mut menu.scroll_hold {
            match hold.part {
                Part::Thumb if input.pointer_moved || hold.last_position != position => {
                    hold.last_position = position;
                    self.set(menu, self.dragged_value(position));
                }
                Part::Arrow(direction) if input.left_down && now >= hold.next => {
                    hold.delay = hold.delay.saturating_sub(ACCELERATION).max(MINIMUM_DELAY);
                    hold.next = hold.next.saturating_add(hold.delay);
                    self.set(menu, self.value + direction);
                }
                _ => {}
            }
        }
        if input.left_released || !input.left_down {
            menu.scroll_hold = None;
            menu.press = None;
        }
    }

    fn draw(self, p: &mut Painter, menu: &Menus, active: bool) {
        let Control {
            x, y, w, h, target, ..
        } = self.control;
        let held = (active && menu.press == Some(target))
            .then_some(menu.scroll_hold)
            .flatten();
        let hover = active && self.control.contains(menu.cursor);
        let state = |part| {
            if let Some(hold) = held {
                if part == hold.part {
                    2
                } else {
                    0
                }
            } else if hover && self.hit(self.axis(menu.cursor)) == part {
                1
            } else {
                0
            }
        };
        let images = match self.bar {
            Bar::Balance => [
                [0x10072, 0x10071, 0x10073],
                [0x10083, 0x10081, 0x10085],
                [0x1007e, 0x1007d, 0x1007f],
            ],
            Bar::LevelsX | Bar::ChatX => [
                [0x1008c, 0x10088, 0x10090],
                [0x10083, 0x10081, 0x10085],
                [0x1008d, 0x10089, 0x10091],
            ],
            _ => [
                [0x1008e, 0x1008a, 0x10092],
                [0x10084, 0x10082, 0x10086],
                [0x1008b, 0x10087, 0x1008f],
            ],
        };
        let tint = if active && menu.focus == Some(target) {
            144
        } else {
            133
        };
        let horizontal = self.horizontal();
        let margin = ((if horizontal { h } else { w }) - TRACK) / 2;
        let gap = if horizontal { 6 } else { 9 };
        let arrow = self.arrow();
        let part = |p: &mut Painter, index: usize, kind, along: i32, cross: i32| {
            let (left, top) = if horizontal {
                (x + along, y + cross)
            } else {
                (x + cross, y + along)
            };
            if !p.resource(images[index][state(kind)], left, top, tint) {
                let (pw, ph) = if kind == Part::Thumb {
                    (THUMB, TRACK + 2)
                } else {
                    (arrow, if horizontal { h } else { w })
                };
                let (pw, ph) = if horizontal { (pw, ph) } else { (ph, pw) };
                p.canvas
                    .draw_rectangle_lines(left, top, pw, ph, Color::new(183, 183, 183, tint));
            }
        };
        part(p, 0, Part::Arrow(-1), 0, 0);
        part(p, 2, Part::Arrow(1), self.length() - arrow, 0);
        for start in [margin, margin + gap] {
            for i in 0..3 {
                let c = if i == 1 { 87 } else { 183 };
                let color = Color::new(c, c, c, tint);
                if horizontal {
                    p.canvas
                        .draw_rectangle(x + arrow, y + start + i, w - 2 * arrow, 1, color);
                } else {
                    p.canvas
                        .draw_rectangle(x + start + i, y + arrow, 1, h - 2 * arrow, color);
                }
            }
        }
        part(p, 1, Part::Thumb, self.thumb(), margin - 1);
    }
}

impl Menus {
    pub fn volume_preview(&self) -> Option<bool> {
        if self.press != Some(Target::Scroll(Bar::Balance)) {
            return None;
        }
        Some(!matches!(self.scroll_hold?.part, Part::Page(_)))
    }

    fn scrollbar(&self, control: Control) -> Option<Scrollbar> {
        let Target::Scroll(bar) = control.target else {
            return None;
        };
        let (value, maximum) = match bar {
            Bar::Balance => (self.settings.effects.into(), 100),
            Bar::LevelsX => (self.level_left, self.level_list().right()),
            Bar::LevelsY => (self.level_top, self.level_list().bottom()),
            Bar::Servers => (self.game_top, self.server_list().bottom()),
            Bar::ChatX | Bar::ChatY => self.chat.scroll_position(bar == Bar::ChatX),
        };
        (maximum > 0).then_some(Scrollbar {
            bar,
            control,
            value,
            maximum,
        })
    }

    pub(super) fn scroll_pointer(&mut self, input: &Input, now: u64, controls: &[Control]) {
        if let Some(scroll) = controls
            .iter()
            .find(|c| Some(c.target) == self.press)
            .and_then(|c| self.scrollbar(*c))
        {
            scroll.pointer(self, input, now);
        } else {
            self.press = None;
            self.scroll_hold = None;
        }
    }

    pub(super) fn scroll_key(&mut self, controls: &[Control], bar: Bar, amount: i32) -> bool {
        if let Some(scroll) = controls
            .iter()
            .find(|c| c.target == Target::Scroll(bar))
            .and_then(|c| self.scrollbar(*c))
        {
            scroll.set(self, scroll.value.saturating_add(amount));
            return true;
        }
        false
    }

    pub(super) fn draw_scroll(&self, p: &mut Painter, control: Control, active: bool) {
        if let Some(scroll) = self.scrollbar(control) {
            scroll.draw(p, self, active);
        }
    }
}
