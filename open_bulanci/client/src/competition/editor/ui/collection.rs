use super::super::project::collection::{Collection, Edit, PAGE};
use super::*;
use bulanci_core::arena::map::Map;

const NAME: [i32; 4] = [193, 111, 450, 32];

fn row(i: usize) -> [i32; 4] {
    [98, 178 + (i as i32) * 28, 604, 26]
}

impl Collection {
    pub(super) fn buttons(&self, editor: &Editor, buttons: &mut Vec<Button>) {
        let command = |rect, label: &str, edit, enabled| {
            Button::new(rect, label, Cmd::PackEdit(edit), "").on(enabled)
        };
        buttons.push(command(NAME, "", Edit::Name, true));
        for (i, item) in self.items.iter().enumerate().skip(self.first).take(PAGE) {
            buttons.push(command(
                row(i - self.first),
                "",
                Edit::Toggle(i),
                item.valid(),
            ));
        }
        if self.includes_draft() && !editor.doc.issues.is_empty() {
            buttons.push(Button::new(
                [390, 464, 143, 28],
                "Locate issue",
                Cmd::Locate,
                "Show the first issue in this draft",
            ));
        }
        let count = self.items.len();
        buttons.extend([
            command([98, 464, 67, 28], "All", Edit::All(true), !self.loading()),
            command(
                [169, 464, 67, 28],
                "None",
                Edit::All(false),
                !self.loading(),
            ),
            command([245, 464, 66, 28], "Up", Edit::Move(-1), self.cursor > 0),
            command(
                [315, 464, 66, 28],
                "Down",
                Edit::Move(1),
                self.cursor + 1 < count,
            ),
            command([546, 464, 31, 28], "<", Edit::Page(-1), self.first > 0),
            command(
                [671, 464, 31, 28],
                ">",
                Edit::Page(1),
                self.first + PAGE < count,
            ),
            Button::new(
                [491, 510, 91, 31],
                "Cancel",
                Cmd::Cancel,
                "Close without compiling",
            ),
            command(
                [588, 510, 114, 31],
                if self.replace {
                    "Replace pack"
                } else {
                    "Build pack"
                },
                Edit::Export,
                self.ready(),
            ),
        ]);
    }

    pub(super) fn draw(&self, editor: &Editor, c: &mut Canvas, f: &Font) {
        panel(c, [78, 47, 644, 510]);
        f.text(c, 98, 63, "Build map pack", ACCENT);
        let picked = self.items.iter().filter(|item| item.picked).count();
        let base = usize::from(Map::count());
        let title = format!("{} selected    /    {} maps in pack", picked, self.total);
        f.text(c, 702 - f.width(&title), 63, &title, PAPER);
        let summary = if self.loading() {
            "Reading map sources...".to_owned()
        } else {
            format!(
                "Mounted pack   {base} maps       Replace   {}       Add   {}",
                self.changed,
                self.total - base
            )
        };
        f.text(c, 98, 86, &summary, MUTED);
        f.text(c, 98, 120, "Filename", PAPER);
        if self.typing {
            editor.draw_input(c, f, NAME, &self.line, &self.stem);
            c.draw_rectangle_lines(NAME[0], NAME[1], NAME[2], NAME[3], ACCENT);
        } else {
            fill(
                c,
                NAME,
                if contains(NAME, editor.cursor) {
                    OVER
                } else {
                    INK
                },
            );
            f.text(
                c,
                NAME[0] + 10,
                120,
                &trim(f, &self.stem, NAME[2] - 22),
                PAPER,
            );
        }
        f.text(c, 650, 120, ".pack", MUTED);
        for (x, text) in [(103, "Use"), (142, "Output"), (234, "Map"), (462, "Source")] {
            f.text(c, x, 155, text, MUTED);
        }
        for (i, item) in self.items.iter().enumerate().skip(self.first).take(PAGE) {
            let frame = row(i - self.first);
            let [x, y, _, h] = frame;
            let active = i == self.cursor && !self.typing;
            let hover = item.valid() && contains(frame, editor.cursor);
            let color = if hover {
                OVER
            } else if active {
                PLATE
            } else {
                INK
            };
            fill(c, frame, color);
            if active {
                fill(c, [x, y, 3, h], ACCENT);
            }
            let fg = if item.picked { PAPER } else { MUTED };
            let on = if item.picked { ACCENT } else { RIM };
            c.draw_rectangle_lines(x + 12, y + 6, 14, 14, on);
            if item.picked {
                fill(c, [x + 15, y + 9, 8, 8], ACCENT);
            }
            if let Some(slot) = item.slot {
                let (action, color) = if slot < base {
                    ("Edit", BLUE)
                } else {
                    ("Add", ACCENT)
                };
                f.text(c, 142, y + 6, &format!("{action}  #{slot}"), color);
            } else if item.picked || !item.valid() {
                f.text(c, 142, y + 6, "Check", RED);
            }
            f.text(c, 234, y + 6, &trim(f, &item.name, 217), fg);
            let file = if item.current() {
                format!("Draft    {}", item.file)
            } else {
                item.file.clone()
            };
            f.text(
                c,
                462,
                y + 6,
                &trim(f, &file, 229),
                if item.current() { GOLD } else { fg },
            );
        }
        let selected = &self.items[self.cursor];
        let (detail, ink) = if self.replace {
            (
                format!("{}.pack already exists. Replace this file?", self.stem),
                GOLD,
            )
        } else if let Some(issue) = &self.issue {
            (issue.clone(), RED)
        } else if !self.valid_name() {
            (
                "Use up to 80 letters, digits, hyphens or underscores".into(),
                GOLD,
            )
        } else if let Some(error) = &self.failure {
            (error.clone(), RED)
        } else if let Some(issue) = editor.doc.issues.first().filter(|_| self.includes_draft()) {
            (format!("Draft    /    {}", issue.message), RED)
        } else if self.typing {
            (
                editor
                    .project
                    .folder()
                    .join(format!("{}.pack", self.stem))
                    .display()
                    .to_string(),
                MUTED,
            )
        } else {
            (
                format!("{}    /    {}", selected.file, selected.slug),
                MUTED,
            )
        };
        f.text(c, 98, 438, &trim(f, &detail, 604), ink);
        f.center(
            c,
            624,
            470,
            &format!("{} / {}", self.cursor + 1, self.items.len()),
            PAPER,
        );
        fill(c, [98, 500, 604, 1], RIM);
        f.text(c, 98, 509, "Space selects    Shift + arrows reorder", MUTED);
        f.text(
            c,
            98,
            530,
            "Ctrl + B builds    JSON files stay unchanged",
            MUTED,
        );
    }
}
