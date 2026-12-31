use super::super::*;
use crate::competition::controls::bindings::{Action, Bindings};

const ROWS: usize = Action::ROWS.len() / 2;
const WHEEL: usize = Action::ROWS.len();
const WALK: usize = WHEEL + 1;
const SCOPE: usize = WALK + 1;
const RESET: usize = SCOPE + 1;
const CANCEL: usize = RESET + 1;
const APPLY: usize = CANCEL + 1;

pub(super) struct Sheet {
    draft: Bindings,
    focus: usize,
    assign: bool,
    reserved: bool,
}

fn bounds(i: usize) -> [i32; 4] {
    if i < WHEEL {
        [
            100 + 304 * (i / ROWS) as i32,
            110 + 37 * (i % ROWS) as i32,
            296,
            33,
        ]
    } else if i < RESET {
        [100 + 202 * (i - WHEEL) as i32, 383, 196, 42]
    } else {
        [100 + 202 * (i - RESET) as i32, 486, 196, 40]
    }
}

fn hit((x, y): (f32, f32)) -> Option<usize> {
    (0..=APPLY).find(|&i| {
        let [left, top, w, h] = bounds(i);
        (left as f32..(left + w) as f32).contains(&x) && (top as f32..(top + h) as f32).contains(&y)
    })
}

impl Sheet {
    pub fn new(bindings: Bindings) -> Self {
        Self {
            draft: bindings,
            focus: Action::Jump as usize,
            assign: false,
            reserved: false,
        }
    }

    fn move_focus(&mut self, input: &Input) {
        let key = |k| input.just_pressed(k);
        let i = self.focus;
        let next = if key(Tab) {
            if input.down(ShiftLeft) || input.down(ShiftRight) {
                (i + APPLY) % (APPLY + 1)
            } else {
                (i + 1) % (APPLY + 1)
            }
        } else if key(ArrowRight) || key(ArrowLeft) {
            if i < WHEEL {
                (i + ROWS) % WHEEL
            } else {
                let left = if i < RESET { WHEEL } else { RESET };
                left + (i - left + if key(ArrowRight) { 1 } else { 2 }) % 3
            }
        } else if key(ArrowDown) {
            match i {
                _ if i >= RESET => {
                    if i == RESET {
                        0
                    } else {
                        ROWS
                    }
                }
                _ if i >= WHEEL => i + 3,
                _ if i + 1 == ROWS => WHEEL,
                _ if i + 1 == WHEEL => SCOPE,
                _ => i + 1,
            }
        } else if key(ArrowUp) {
            match i {
                0 => RESET,
                ROWS => APPLY,
                WHEEL | WALK => ROWS - 1,
                SCOPE => WHEEL - 1,
                _ if i >= RESET => i - 3,
                _ => i - 1,
            }
        } else if input.pointer_moved {
            hit(input.mouse).unwrap_or(i)
        } else {
            i
        };
        self.focus = next;
    }

    pub fn edit(&mut self, input: &Input, bindings: &mut Bindings) -> bool {
        let click = input.left_pressed && !input.pointer_cancelled;
        if input.just_pressed(Escape) {
            self.reserved = false;
            return !std::mem::take(&mut self.assign);
        }
        if input.focus_lost {
            self.assign = false;
            self.reserved = false;
            return false;
        }
        if self.assign && !click {
            if let Some(&key) = input.pressed.last() {
                let action = Action::ROWS[self.focus].0;
                self.reserved = !self.draft.assign(action, key);
                self.assign = self.reserved;
            }
            return false;
        }
        self.assign = false;
        self.reserved = false;
        if click {
            let Some(i) = hit(input.pressed_at.unwrap_or(input.mouse)) else {
                return false;
            };
            self.focus = i;
        } else {
            self.move_focus(input);
            if !input.just_pressed(Enter) && !input.just_pressed(NumpadEnter) {
                return false;
            }
        }
        match self.focus {
            WHEEL => self.draft.wheel = self.draft.wheel.next(),
            WALK => self.draft.toggle_walk ^= true,
            SCOPE => self.draft.hold_scope ^= true,
            RESET => self.draft = Bindings::default(),
            CANCEL => return true,
            APPLY => {
                *bindings = self.draft;
                return true;
            }
            _ => self.assign = true,
        }
        false
    }

    pub fn draw(&self, d: &mut Deck, online: bool) {
        d.panel(80, 52, 640, 495, INK);
        d.fill(100, 52, 600, 3, AQUA);
        d.text(100, 82, "Keyboard and mouse", WHITE);
        let status = if online {
            "LIVE     Match continues"
        } else {
            "PAUSED"
        };
        d.text(
            700 - d.font.width(status),
            82,
            status,
            if online { GOLD } else { AQUA },
        );
        for i in 0..=APPLY {
            let [x, y, w, h] = bounds(i);
            let active = self.focus == i;
            let bg = if active {
                GOLD
            } else if i == APPLY {
                AQUA
            } else {
                LINE
            };
            let fg = if active || i == APPLY { INK } else { WHITE };
            d.fill(x, y, w, h, bg);
            let cy = y + h / 2;
            if let Some(&(action, caption, _)) = Action::ROWS.get(i) {
                let key = if active && self.assign {
                    "Press key"
                } else {
                    self.draft.name(action)
                };
                d.text(x + 12, cy, caption, fg);
                d.fill(x + w - 89, y + 5, 76, h - 10, INK);
                d.center(x + w - 51, cy, key, if active { GOLD } else { AQUA });
            } else if i < RESET {
                let (name, value) = match i {
                    WHEEL => ("Wheel", self.draft.wheel.name()),
                    WALK => (
                        "Walk",
                        if self.draft.toggle_walk {
                            "Toggle"
                        } else {
                            "Hold"
                        },
                    ),
                    _ => (
                        "Scope",
                        if self.draft.hold_scope {
                            "Hold"
                        } else {
                            "Toggle"
                        },
                    ),
                };
                d.text(x + 12, cy, name, fg);
                d.text(
                    x + w - 12 - d.font.width(value),
                    cy,
                    value,
                    if active { INK } else { AQUA },
                );
            } else {
                let label = match i {
                    RESET => "Restore defaults",
                    CANCEL => "Esc    Cancel",
                    _ => "Apply",
                };
                d.center(x + w / 2, cy, label, fg);
            }
        }
        let (hint, ink) = if self.reserved {
            ("That key is reserved. Try another key or press Esc.", RED)
        } else if self.assign {
            (
                "Press a key to assign it. Using a bound key swaps the two actions.",
                GOLD,
            )
        } else if self.focus == WHEEL {
            (
                "Alt and wheel always zoom. Each scroll input requests one jump.",
                AQUA,
            )
        } else {
            (
                "Select a binding to change it. Arrow keys move and left click always fires.",
                PALE,
            )
        };
        d.center(400, 454, hint, ink);
    }
}
