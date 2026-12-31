use super::super::packs::{title, Browser, Button, ROWS};
use super::*;

fn package(d: &mut Deck, x: i32, y: i32, color: Color) {
    for h in [-4, 0, 4] {
        for n in 0..=7 {
            let at = y + h - n / 2;
            d.fill(x + n, at, 1, 2, color);
            d.fill(x - n, at, 1, 2, color);
            if h == -4 {
                d.fill(x + n, at - 2 * (3 - n / 2), 1, 2, color);
                d.fill(x - n, at - 2 * (3 - n / 2), 1, 2, color);
            }
        }
    }
}

fn identity() -> String {
    let [a, b, c, d, ..] = content::id();
    format!("{a:02x}{b:02x}{c:02x}{d:02x}")
}

impl Lobby {
    pub(super) fn draw_pack_button(&self, d: &mut Deck) {
        let (a, tint) = self.button(d, Target::Packs, false);
        package(d, a.x + 21, a.cy() + 3, AQUA);
        let name = title(content::mounted_path());
        d.text(a.x + 41, a.cy(), &d.fit(&name, 151), tint);
        let n = Map::count();
        let noun = if n == 1 { "map" } else { "maps" };
        d.center(a.x + 238, a.cy(), &format!("{n} {noun}"), PALE);
        d.fill(a.x + 282, a.y + 9, 1, 20, LINE);
        d.center(a.x + 327, a.cy(), "Packs   O", GOLD);
    }
}

impl Browser {
    fn button(&self, d: &mut Deck, button: Button, caption: &str) {
        let a = button.area();
        let (bg, fg) = if !self.enabled(button) {
            (DARK, MUTED)
        } else if self.hover == Some(button) {
            (WHITE, DARK)
        } else if button == Button::Open {
            (GOLD, DARK)
        } else {
            (REST, WHITE)
        };
        d.panel(a.x, a.y, a.w, a.h, bg);
        d.center(a.cx(), a.cy(), caption, fg);
    }

    pub(in crate::competition::lobby) fn draw(&self, d: &mut Deck) {
        d.fill(0, 0, 800, 600, Color::new(4, 9, 15, 168));
        d.panel(86, 50, 628, 500, PAPER);
        label(d, 108, 76, "Arena packs", WHITE);
        d.text(318, 92, &format!("Active    {}", identity()), AQUA);
        d.center(
            534,
            92,
            &format!("{} / {}", self.page() + 1, self.page_count()),
            PALE,
        );
        self.button(d, Button::Earlier, "<");
        self.button(d, Button::Later, ">");
        d.fill(108, 122, 584, 1, LINE);
        let start = self.page() * ROWS;
        for (i, item) in self.files.iter().skip(start).take(ROWS).enumerate() {
            let at = Button::Row(i);
            let area = at.area();
            let selected = start + i == self.selected;
            let active = start + i == self.current;
            let mid = area.cy();
            let hot = self.hover == Some(at);
            let bg = if hot {
                SOFT
            } else if selected {
                REST
            } else {
                DARK
            };
            d.panel(area.x, area.y, area.w, area.h, bg);
            if selected {
                d.fill(area.x, area.y + 2, 3, area.h - 4, GOLD);
            }

            package(d, area.x + 24, mid + 4, if active { AQUA } else { MUTED });
            let name = title(item.path.as_deref());
            d.text(
                156,
                mid,
                &d.fit(&name, 329),
                if selected { WHITE } else { PALE },
            );
            if active {
                d.center(528, mid, "Active", AQUA);
            }
            if let Some(size) = item.bytes {
                d.center(630, mid, &format!("{:.1} MB", size as f64 / 1e6), PALE);
            } else if item.path.is_none() {
                d.center(630, mid, "Included", MUTED);
            }
        }
        if self.files.len() == 1 {
            d.center(
                400,
                248,
                "Drop a .pack file here to add it to the list",
                PALE,
            );
            d.center(
                400,
                281,
                "Studio saves compiled packs beside your map sources.",
                MUTED,
            );
        }
        let info = match &self.error {
            Some(error) => (format!("Unable to load   /   {error}"), RED),
            None => (
                self.files[self.selected].path.as_ref().map_or_else(
                    || "Original arena collection".to_string(),
                    |path| path.display().to_string(),
                ),
                PALE,
            ),
        };
        d.text(108, 433, &d.fit(&info.0, 584), info.1);
        d.text(
            108,
            458,
            "Drop a .pack here or put it in the Maps or Packs folder.",
            MUTED,
        );
        self.button(d, Button::Back, "Esc    Back");
        self.button(
            d,
            Button::Open,
            if self.busy() {
                "Checking..."
            } else if self.selected == self.current && self.selected == 0 {
                "Enter    Return"
            } else {
                "Enter    Open pack"
            },
        );
    }
}
