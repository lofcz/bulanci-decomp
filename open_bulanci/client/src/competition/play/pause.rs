mod bindings;

use super::*;

const X: i32 = 234;
const WIDTH: i32 = 332;
const ROW_HEIGHT: i32 = 50;
const MARGIN: i32 = 18;

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Action {
    Resume,
    Switch,
    Leave,
}

pub(super) struct Menu {
    actions: &'static [Action],
    selected: usize,
    sheet: Option<bindings::Sheet>,
}

impl Menu {
    pub fn new(source: &Source) -> Self {
        use Action::*;
        let actions: &[_] = if matches!(source, Source::Local(_)) {
            &[Resume, Switch, Leave]
        } else {
            &[Resume, Leave]
        };
        Self {
            actions,
            selected: 0,
            sheet: None,
        }
    }

    fn top(&self) -> i32 {
        300 - (self.actions.len() as i32 * ROW_HEIGHT + 120) / 2
    }

    fn hit(&self, (x, y): (f32, f32)) -> Option<usize> {
        let start = self.top() + 74;
        let y = y.floor() as i32 - start;
        if !(X + MARGIN..X + WIDTH - MARGIN).contains(&(x.floor() as i32))
            || y < 0
            || y % ROW_HEIGHT >= ROW_HEIGHT - 6
        {
            return None;
        }
        let row = (y / ROW_HEIGHT) as usize;
        (row < self.actions.len()).then_some(row)
    }

    pub fn configure(&mut self, bindings: Bindings) {
        self.sheet = Some(bindings::Sheet::new(bindings));
    }

    pub fn assigning(&self) -> bool {
        self.sheet.is_some()
    }

    pub fn input(&mut self, input: &Input, bindings: &mut Bindings) -> Option<Action> {
        if let Some(sheet) = &mut self.sheet {
            if sheet.edit(input, bindings) {
                self.sheet = None;
            }
            return None;
        }
        let (x, y) = input.pressed_at.unwrap_or(input.mouse);
        if input.just_pressed(F2)
            || (input.left_pressed
                && !input.pointer_cancelled
                && (365.0..489.0).contains(&x)
                && (7..40).contains(&(y as i32 - self.top())))
        {
            self.configure(*bindings);
            return None;
        }
        if input.just_pressed(Escape) {
            return Some(Action::Resume);
        }
        if input.left_pressed && !input.pointer_cancelled {
            return self
                .hit(input.pressed_at.unwrap_or(input.mouse))
                .map(|row| self.actions[row]);
        }
        if input.pointer_moved {
            if let Some(row) = self.hit(input.mouse) {
                self.selected = row;
            }
        }
        let count = self.actions.len();
        if input.just_pressed(ArrowUp) {
            self.selected = (self.selected + count - 1) % count;
        }
        if input.just_pressed(ArrowDown) || input.just_pressed(Tab) {
            self.selected = (self.selected + 1) % count;
        }
        if input.just_pressed(F9) && self.actions.contains(&Action::Switch) {
            return Some(Action::Switch);
        }
        (input.just_pressed(Enter) || input.just_pressed(NumpadEnter))
            .then_some(self.actions[self.selected])
    }

    pub fn draw(&self, canvas: &mut Canvas, font: &Font, play: &Play) {
        let Some(frame) = play.source.frame() else {
            return;
        };
        let local = matches!(play.source, Source::Local(_));
        let host = match &play.source {
            Source::Remote(link) => link.managed_owner(),
            #[cfg(not(target_arch = "wasm32"))]
            Source::Host(_) => true,
            _ => false,
        };
        let watching = play.feed.local.is_none();
        let top = self.top();
        let mut d = Deck { canvas, font };
        d.fill(0, 0, 800, 600, Color::new(4, 9, 15, 134));
        if let Some(sheet) = &self.sheet {
            sheet.draw(&mut d, play.online());
            return;
        }
        d.panel(X, top, WIDTH, 600 - 2 * top, INK);
        d.fill(365, top + 8, 124, 31, LINE);
        d.center(427, top + 23, "F2    Controls", WHITE);
        let x = X + MARGIN;
        d.fill(
            x,
            top,
            WIDTH - 2 * MARGIN,
            3,
            if local { GOLD } else { AQUA },
        );
        let state = if frame.phase == Phase::Finished {
            "Match over"
        } else if local {
            "Paused"
        } else if host {
            "Hosting"
        } else {
            "Playing online"
        };
        d.text(x, top + 23, state, if local { GOLD } else { AQUA });
        let elapsed = stamp(frame.tick / HZ);
        d.text(
            X + WIDTH - MARGIN - font.width(&elapsed),
            top + 23,
            &elapsed,
            PALE,
        );
        let label = format!("{}    {}", frame.mode.name(), frame.map().name);
        d.text(x, top + 49, &d.fit(&label, WIDTH - 2 * MARGIN), WHITE);
        for (i, action) in self.actions.iter().enumerate() {
            let y = top + 74 + ROW_HEIGHT * i as i32;
            let (label, key, accent) = match action {
                Action::Resume => ("Resume", "Esc", AQUA),
                Action::Switch => (
                    if watching {
                        "Take control"
                    } else {
                        "Watch match"
                    },
                    "F9",
                    GOLD,
                ),
                Action::Leave => (
                    if host {
                        "End match for all"
                    } else {
                        "Leave match"
                    },
                    "",
                    RED,
                ),
            };
            let lit = i == self.selected;
            d.panel(
                x,
                y,
                WIDTH - 2 * MARGIN,
                ROW_HEIGHT - 6,
                if lit { accent } else { LINE },
            );
            let center = y + (ROW_HEIGHT - 6) / 2;
            d.text(
                x + 14,
                center,
                label,
                if lit {
                    INK
                } else if action == &Action::Leave {
                    RED
                } else {
                    WHITE
                },
            );
            d.text(
                X + WIDTH - MARGIN - 14 - font.width(key),
                center,
                key,
                if lit { INK } else { PALE },
            );
        }
        let hint = if local {
            if watching {
                "A bot controls your player"
            } else {
                "Watch from any camera with F9"
            }
        } else if host {
            "Leaving disconnects all players"
        } else {
            "The match continues online"
        };
        d.center(400, 600 - top - 24, hint, PALE);
    }
}
