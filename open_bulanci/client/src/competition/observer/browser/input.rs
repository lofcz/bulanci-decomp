use super::*;
use winit::keyboard::KeyCode;

#[derive(PartialEq, Eq)]
enum Choice {
    Event(Key),
    Player(Option<Player>),
}

pub(super) struct Gesture {
    x: i32,
    y: i32,
    first: usize,
    moved: bool,
    choice: Option<Choice>,
}

impl Browser {
    fn choice(&self, index: usize) -> Option<Choice> {
        if self.choosing {
            match index {
                0 => Some(Choice::Player(None)),
                i => self
                    .players
                    .get(i - 1)
                    .cloned()
                    .map(|p| Choice::Player(Some(p))),
            }
        } else {
            self.keys.get(index).copied().map(Choice::Event)
        }
    }

    fn row(&self, x: i32, y: i32) -> Option<usize> {
        if !(LEFT..RIGHT).contains(&x) || !(TOP..END).contains(&y) {
            return None;
        }
        let index = self.first + ((y - TOP) / ROW) as usize;
        (index < self.count()).then_some(index)
    }

    fn select_filter(&mut self, filter: Filter, now: u32) {
        self.drag = None;
        self.choosing = false;
        self.filter = filter;
        self.rebuild();
        self.nearest(now);
    }

    fn pick_player(&mut self, now: u32) {
        self.drag = None;
        self.choosing = !self.choosing;
        if self.choosing {
            let selected = self
                .player
                .as_ref()
                .and_then(|p| self.players.iter().position(|q| q == p));
            self.focus(selected.map_or(0, |i| i + 1));
        } else {
            self.nearest(now);
        }
    }

    pub(in super::super) fn scroll(&mut self, delta: isize) {
        self.drag = None;
        self.focus(self.selected.saturating_add_signed(delta));
    }

    pub(super) fn thumb(&self) -> (i32, i32) {
        let span = (END - TOP) as usize;
        let h = (span * ROWS / self.count().max(ROWS)).max(25);
        let y = (span - h) * self.first / self.count().saturating_sub(ROWS).max(1);
        (TOP + y as i32, h as i32)
    }

    pub(in super::super) fn motion(&mut self, x: i32, y: i32) {
        let count = self.count();
        let (_, height) = self.thumb();
        let Some(drag) = &mut self.drag else {
            return;
        };
        let overflow = count.saturating_sub(ROWS);
        if drag.choice.is_none() {
            let length = (END - TOP - height).max(1);
            let offset = (y - TOP - height / 2).clamp(0, length) as usize;
            self.first = (offset * overflow + length as usize / 2) / length as usize;
            self.selected = self.first;
        } else {
            let dy = drag.y - y;
            drag.moved |= dy.abs() > 6 || (x - drag.x).abs() > 8;
            if drag.moved {
                self.first = drag
                    .first
                    .saturating_add_signed((dy as f32 / ROW as f32).round() as isize)
                    .min(overflow);
                self.selected = self.first;
            }
        }
    }
}

impl Observer {
    fn activate(&mut self, choice: Option<Choice>) {
        self.browser.drag = None;
        match choice {
            Some(Choice::Event(key)) => {
                let Some(entry) = self.browser.events.get(&key) else {
                    return;
                };
                if self.recording.is_none()
                    && !self.frame().is_some_and(|f| {
                        f.tick >= key.0 && self.timeline.bounds().0 <= u64::from(key.0)
                    })
                {
                    return;
                }
                let cue = entry.cue;
                self.panel = Panel::None;
                self.highlight(cue);
            }
            Some(Choice::Player(player)) => {
                let now = self.frame().map_or(0, |f| f.tick);
                self.browser.player = player;
                self.browser.choosing = false;
                self.browser.rebuild();
                self.browser.nearest(now);
            }
            _ => (),
        }
    }

    pub(in super::super) fn event_key(&mut self, key: KeyCode) -> bool {
        use KeyCode::*;
        let now = self.frame().map_or(0, |f| f.tick);
        let b = &mut self.browser;
        match key {
            KeyB | Backspace if b.choosing => b.pick_player(now),
            KeyB | Backspace => self.events_panel(),
            KeyP => b.pick_player(now),
            ArrowUp | ArrowDown => b.scroll(if key == ArrowUp { -1 } else { 1 }),
            PageUp | PageDown => b.scroll(if key == PageUp {
                -(ROWS as isize)
            } else {
                ROWS as isize
            }),
            Home => b.focus(0),
            End => b.focus(b.count()),
            ArrowLeft | ArrowRight => {
                let current = TABS
                    .iter()
                    .position(|tab| tab.2 == b.filter)
                    .unwrap_or_default();
                let step = if key == ArrowLeft { TABS.len() - 1 } else { 1 };
                b.select_filter(TABS[(current + step) % TABS.len()].2, now);
            }
            Enter | NumpadEnter => {
                let choice = b.choice(b.selected);
                self.activate(choice);
            }
            _ => return false,
        }
        true
    }

    pub(in super::super) fn event_press(&mut self, x: i32, y: i32) {
        let now = self.frame().map_or(0, |f| f.tick);
        let b = &mut self.browser;
        if (139..179).contains(&y) {
            for (left, width, filter, _) in TABS {
                if (left..left + width).contains(&x) {
                    b.select_filter(filter, now);
                    return;
                }
            }
            if (458..735).contains(&x) {
                b.pick_player(now);
            }
        } else if (TOP..END).contains(&y) && (LEFT..746).contains(&x) {
            let choice = if x >= RIGHT {
                None
            } else if let Some(index) = b.row(x, y) {
                b.selected = index;
                b.choice(index)
            } else {
                return;
            };
            b.drag = Some(Gesture {
                x,
                y,
                first: b.first,
                choice,
                moved: false,
            });
            b.motion(x, y);
        } else if (484..528).contains(&y) {
            if (66..178).contains(&x) {
                b.scroll(-(ROWS as isize));
            } else if (622..734).contains(&x) {
                b.scroll(ROWS as isize);
            } else if (182..618).contains(&x) {
                let choice = b.choice(b.selected);
                self.activate(choice);
            }
        } else if !(52..748).contains(&x) || !(96..532).contains(&y) {
            self.events_panel();
        }
    }

    pub fn release_at(&mut self, x: i32, y: i32) {
        if self.browsing() {
            let b = &mut self.browser;
            b.motion(x, y);
            if let Some(press) = b.drag.take().filter(|d| !d.moved && d.choice.is_some()) {
                let up = b.row(x, y).and_then(|i| b.choice(i));
                if press.choice == up {
                    self.activate(up);
                }
            }
        }
        self.release();
    }

    pub fn hover(&mut self, x: i32, y: i32) {
        if self.browsing() {
            if let Some(index) = self.browser.row(x, y) {
                self.browser.selected = index;
            }
        }
    }
}
