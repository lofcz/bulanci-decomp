mod collection;
mod icons;
pub(super) mod images;
mod logic;
mod overlay;
mod panel;
mod probe;
mod routes;

use super::browser::{Filter, Target, ROWS as FILE_ROWS};
use super::document::Kind;
use super::project::Location;
use super::tools::Tool;
use super::view::Pixel;
use super::{Cmd, Editor, Font, Modal, Tab};
use crate::gfx::{Canvas, Color};

pub(super) const PANEL: i32 = 586;
const TOP: i32 = 46;
const BOTTOM: i32 = 572;
const ROW: i32 = 26;
const FIRST: i32 = 124;
const VISIBLE: usize = 15;
const INK: Color = Color::new(16, 23, 31, 255);
const FRAME: Color = Color::new(24, 33, 44, 255);
const PLATE: Color = Color::new(35, 47, 61, 255);
const RIM: Color = Color::new(55, 71, 86, 255);
const OVER: Color = Color::new(56, 81, 98, 255);
const ACCENT: Color = Color::new(110, 233, 193, 255);
const BLUE: Color = Color::new(108, 192, 255, 255);
const GOLD: Color = Color::new(255, 199, 97, 255);
const RED: Color = Color::new(255, 124, 112, 255);
const PAPER: Color = Color::new(236, 243, 250, 255);
const MUTED: Color = Color::new(165, 188, 203, 255);
const SHADE: Color = Color::new(6, 10, 19, 130);
const BACK: Color = Color::new(0, 0, 0, 0);

struct Button {
    rect: [i32; 4],
    label: String,
    cmd: Cmd,
    tip: &'static str,
    active: bool,
    enabled: bool,
}

fn contains([x, y, w, h]: [i32; 4], [a, b]: Pixel) -> bool {
    a >= x as f32 && a < (x + w) as f32 && b >= y as f32 && b < (y + h) as f32
}

fn trim(font: &Font, label: &str, width: i32) -> String {
    if font.width(label) <= width {
        return label.to_string();
    }
    let mut label = label.to_string();
    while !label.is_empty() && font.width(&label) + font.width("..") > width {
        label.pop();
    }
    format!("{label}..")
}

fn fill(c: &mut Canvas, [x, y, w, h]: [i32; 4], color: Color) {
    c.draw_rectangle(x, y, w, h, color);
}

fn panel(c: &mut Canvas, [x, y, w, h]: [i32; 4]) {
    fill(c, [x + 2, y + 3, w, h], SHADE);
    fill(c, [x, y, w, h], FRAME);
    c.draw_rectangle_lines(x, y, w, h, RIM);
}

impl Button {
    fn new(rect: [i32; 4], label: impl Into<String>, cmd: Cmd, tip: &'static str) -> Self {
        Self {
            rect,
            label: label.into(),
            cmd,
            tip,
            active: false,
            enabled: true,
        }
    }
    fn on(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }
    fn active(mut self, value: bool) -> Self {
        self.active = value;
        self
    }
    fn draw(&self, c: &mut Canvas, f: &Font, mouse: Pixel) {
        use super::project::collection::Edit;
        if matches!(
            self.cmd,
            Cmd::PackEdit(Edit::Name | Edit::Toggle(_))
                | Cmd::Probe(super::probe::Action::Inspect(_))
                | Cmd::Route(super::routes::Action::Seek)
        ) {
            return;
        }
        let [x, y, w, h] = self.rect;
        let over = self.enabled && contains(self.rect, mouse);
        let danger = matches!(self.cmd, Cmd::Delete | Cmd::Confirm | Cmd::Locate);
        let primary = matches!(
            self.cmd,
            Cmd::Play | Cmd::Accept | Cmd::Confirm | Cmd::Sprite | Cmd::PackEdit(Edit::Export)
        );
        let tab = matches!(self.cmd, Cmd::Tab(_));
        let color = if !self.enabled {
            FRAME
        } else if primary && over {
            PAPER
        } else if primary && danger {
            RED
        } else if primary {
            ACCENT
        } else if over {
            OVER
        } else if tab {
            FRAME
        } else if self.active {
            Color::new(29, 78, 78, 255)
        } else if self.label.is_empty() && matches!(self.cmd, Cmd::Tool(_)) {
            BACK
        } else if matches!(self.cmd, Cmd::Property(_, 0)) {
            INK
        } else {
            PLATE
        };
        let fg = if !self.enabled {
            RIM
        } else if primary {
            INK
        } else if danger {
            RED
        } else if self.active {
            ACCENT
        } else if matches!(self.cmd, Cmd::Compile | Cmd::Pack) {
            BLUE
        } else if tab && !over {
            MUTED
        } else {
            PAPER
        };
        fill(c, self.rect, color);
        if tab && self.active {
            fill(c, [x + 5, y + h - 2, w - 10, 2], ACCENT);
        }
        let mid = [x + w / 2, y + h / 2];
        if self.label.is_empty() {
            icons::draw(c, self.cmd, mid, fg);
        } else if matches!(
            self.cmd,
            Cmd::Select(_) | Cmd::Asset(_) | Cmd::Image(_) | Cmd::Load(_)
        ) {
            let label = trim(f, &self.label, w - 22);
            c.draw_circle(x + 9, mid[1], 2.5, if self.active { ACCENT } else { MUTED });
            f.text(c, x + 17, mid[1] - f.height() / 2, &label, fg);
        } else {
            let label = trim(f, &self.label, w - 4);
            f.center(c, mid[0], mid[1] - f.height() / 2, &label, fg);
        }
    }
}

impl Editor {
    fn draw_input(
        &self,
        c: &mut Canvas,
        f: &Font,
        [x, y, w, h]: [i32; 4],
        line: &crate::menus::LineEdit,
        draft: &str,
    ) {
        fill(c, [x, y, w, h], INK);
        let caret = line.cursor.min(draft.len());
        let start = draft
            .char_indices()
            .map(|(i, _)| i)
            .find(|&i| i == caret || f.width(&draft[i..caret]) < w - 23)
            .unwrap_or(caret);
        let visible = trim(f, &draft[start..], w - 20);
        if line.selected {
            fill(c, [x + 8, y + 6, f.width(&visible) + 4, 22], OVER);
        }
        f.text(c, x + 10, y + 10, &visible, PAPER);
        if line.caret(self.clock.as_millis() as u64).is_some() {
            fill(
                c,
                [x + 10 + f.width(&draft[start..caret]), y + 8, 2, 19],
                ACCENT,
            );
        }
    }

    fn timeline_visible(&self) -> bool {
        if self.tab == Tab::Routes {
            return false;
        }
        let map = &self.doc.map;
        self.running
            || self.logic.preview
            || self.timeline > 0.
            || !map.interactions.animations.is_empty()
            || !map.interactions.currents.is_empty()
            || !map.interactions.pulses.is_empty()
            || !map.interactions.mines.is_empty()
            || self.view.logic
            || map
                .cutouts
                .iter()
                .any(|c| c.fx != bulanci_core::arena::scenery::CutoutFx::None)
    }

    pub(super) fn over_world(&self, point: Pixel) -> bool {
        contains([0, TOP, PANEL, BOTTOM - TOP], point)
            && !contains([8, 59, 40, 507], point)
            && !contains([56, 530, 520, 36], point)
            && !(self.timeline_visible() && contains([371, 494, 201, 34], point))
    }

    pub(super) fn button_at(&self, at: Pixel) -> Option<Cmd> {
        self.buttons()
            .into_iter()
            .find(|b| b.enabled && contains(b.rect, at))
            .map(|b| b.cmd)
    }

    fn buttons(&self) -> Vec<Button> {
        if let Some(modal) = &self.modal {
            let mut b = Vec::with_capacity(FILE_ROWS + 4);
            match modal {
                Modal::Image(sheet) => sheet.buttons(self, &mut b),
                Modal::Pack(pack) => pack.buttons(self, &mut b),
                Modal::Help => b.push(Button::new([337, 491, 126, 30], "Close", Cmd::Cancel, "")),
                Modal::Confirm(_) => {
                    b.push(Button::new([261, 326, 130, 30], "Cancel", Cmd::Cancel, ""));
                    b.push(Button::new(
                        [409, 326, 130, 30],
                        "Discard",
                        Cmd::Confirm,
                        "",
                    ));
                }
                Modal::Edit { field, .. } => {
                    b.push(Button::new([265, 342, 126, 30], "Cancel", Cmd::Cancel, ""));
                    b.push(Button::new(
                        [409, 342, 126, 30],
                        if field.is_some() {
                            "Apply"
                        } else {
                            "Save copy"
                        },
                        Cmd::Accept,
                        "",
                    ));
                }
                Modal::Open(browser) => {
                    let start = browser.start;
                    for (i, _, name) in browser.visible() {
                        let y = 151 + (i - start) * 28;
                        b.push(
                            Button::new([303, y as i32, 300, 26], name, Cmd::Load(i), "")
                                .active(i == browser.selected),
                        );
                    }
                    if browser.filter == Filter::Maps {
                        b.push(Button::new(
                            [197, 473, 118, 30],
                            "New map",
                            Cmd::New,
                            "Start with an empty map",
                        ));
                    } else {
                        b.push(Button::new(
                            [197, 473, 118, 30],
                            format!("{}  >", browser.filter.label()),
                            Cmd::CycleSearch,
                            "Filter by objects, models or images   Tab",
                        ));
                    }
                    b.push(
                        Button::new(
                            [332, 473, 38, 30],
                            "<",
                            Cmd::Scroll(-(FILE_ROWS as i32)),
                            "Previous page",
                        )
                        .on(start > 0),
                    );
                    b.push(
                        Button::new(
                            [379, 473, 38, 30],
                            ">",
                            Cmd::Scroll(FILE_ROWS as i32),
                            "Next page",
                        )
                        .on(start + FILE_ROWS < browser.len()),
                    );
                    b.push(Button::new([485, 473, 118, 30], "Close", Cmd::Cancel, ""));
                }
            }
            return b;
        }
        self.toolbar()
    }

    fn toolbar(&self) -> Vec<Button> {
        let mut b = Vec::with_capacity(80);
        for (x, w, label, cmd, tip) in [
            (
                250,
                55,
                "Open",
                Cmd::Open,
                "Open a map or start with a template   Ctrl+O",
            ),
            (309, 55, "Save", Cmd::Save, "Save editable JSON   Ctrl+S"),
            (
                368,
                65,
                "Save as",
                Cmd::SaveAs,
                "Save a copy   Ctrl+Shift+S",
            ),
            (
                437,
                71,
                "Compile",
                Cmd::Compile,
                "Compile a playable .pack from this document   Ctrl+B",
            ),
            (
                512,
                52,
                "Pack",
                Cmd::Pack,
                "Combine several maps into a pack   Ctrl+Shift+B",
            ),
            (
                568,
                86,
                "Playtest",
                Cmd::Play,
                "Test the current map and rules   F5",
            ),
            (670, 51, "Help", Cmd::Help, "Editor shortcuts   F1"),
            (725, 65, "Exit", Cmd::Exit, "Leave the editor   Esc"),
        ] {
            b.push(Button::new([x, 8, w, 30], label, cmd, tip));
        }
        for (i, tool) in Tool::ALL.into_iter().enumerate() {
            let y = 64 + i as i32 * 37 + if i >= 3 { 8 } else { 0 };
            b.push(
                Button::new([12, y, 32, 33], "", Cmd::Tool(tool), tool.hint())
                    .active(tool == self.tool),
            );
        }
        b.push(
            Button::new(
                [12, 528, 32, 33],
                "",
                Cmd::Probe(super::probe::Action::Open),
                "Test a shot through cover    T",
            )
            .active(self.tab == Tab::Probe),
        );
        for (y, cmd, tip, redo) in [
            (451, Cmd::Undo, "Undo   Ctrl+Z", false),
            (488, Cmd::Redo, "Redo   Ctrl+Y", true),
        ] {
            b.push(Button::new([12, y, 32, 33], "", cmd, tip).on(self.doc.can_step(redo)));
        }
        for (x, w, label, cmd, tip, active) in [
            (60, 25, "-".to_owned(), Cmd::Zoom(-1), "Zoom out", false),
            (
                87,
                50,
                format!("{}%", (self.view.camera.zoom * 100.).round() as i32),
                Cmd::Fit,
                "Fit map   Home",
                false,
            ),
            (139, 25, "+".into(), Cmd::Zoom(1), "Zoom in", false),
            (
                173,
                43,
                "Top".into(),
                Cmd::Top,
                "Toggle overhead view   P",
                self.view.camera.pitch == std::f32::consts::FRAC_PI_2,
            ),
            (
                218,
                46,
                "Grid".into(),
                Cmd::Grid,
                "Show the grid   G",
                self.view.draw_grid,
            ),
            (
                266,
                71,
                format!("Snap {}", self.view.grid),
                Cmd::Snap,
                "Change grid spacing   N",
                false,
            ),
            (
                339,
                55,
                "Pins".into(),
                Cmd::Markers,
                "Show gameplay markers   M",
                self.view.markers,
            ),
            (
                403,
                26,
                "-".into(),
                Cmd::Floor(-1),
                "Lower floor   Page Down",
                false,
            ),
            (
                431,
                109,
                if self.doc.sliced {
                    format!("Floor {}", self.doc.floor)
                } else {
                    "All floors".into()
                },
                Cmd::Slice,
                "Hide the floors above this one   L",
                self.doc.sliced,
            ),
            (
                542,
                26,
                "+".into(),
                Cmd::Floor(1),
                "Higher floor   Page Up",
                false,
            ),
        ] {
            b.push(Button::new([x, 534, w, 28], label, cmd, tip).active(active));
        }
        self.panel_buttons(&mut b);
        if self.timeline_visible() {
            let label = if self.running { "Pause" } else { "Play FX" };
            b.push(
                Button::new(
                    [375, 498, 66, 26],
                    label,
                    Cmd::Animate,
                    "Play or pause map effects   K",
                )
                .active(self.running),
            );
            b.push(Button::new(
                [443, 498, 26, 26],
                "<",
                Cmd::Step(-1),
                "Previous tick   [",
            ));
            b.push(Button::new(
                [471, 498, 69, 26],
                format!("{} t", self.timeline as u32),
                Cmd::Rewind,
                "Rewind   J",
            ));
            b.push(Button::new(
                [542, 498, 26, 26],
                ">",
                Cmd::Step(1),
                "Next tick   ]",
            ));
        }
        let count = self.doc.issues.len();
        if count > 0 {
            let label = if count == 1 {
                "1 issue".to_owned()
            } else {
                format!("{count} issues")
            };
            b.push(Button::new(
                [591, 575, 204, 22],
                format!("{label}    /    Locate"),
                Cmd::Locate,
                "Find the next blocked marker or invalid block",
            ));
        }
        b
    }

    pub(super) fn paint(&self, c: &mut Canvas, f: &Font) {
        let mouse = if self.inside && self.job.is_none() && self.drag.is_none() {
            self.cursor
        } else {
            [-1., -1.]
        };
        let buttons = self.buttons();
        let hover = buttons
            .iter()
            .find(|b| b.enabled && contains(b.rect, mouse));
        let world = self.over_world(mouse) && self.modal.is_none();
        let target = if world
            && self.tool == Tool::Select
            && !matches!(self.tab, Tab::Probe | Tab::Routes)
        {
            self.view.under(&self.doc, mouse).first().copied()
        } else {
            None
        };
        self.overlays(c, f, target, world);
        fill(c, [0, TOP, 800, 3], SHADE);
        fill(c, [0, 0, 800, TOP], INK);
        fill(c, [0, TOP - 1, 800, 1], RIM);
        icons::stack(c, [24, 23], ACCENT);
        f.text(c, 45, 15, "Studio", ACCENT);
        fill(c, [108, 12, 1, 22], RIM);
        let title = trim(f, &self.doc.map.name, 113);
        f.text(c, 119, 15, &title, PAPER);
        if self.doc.dirty {
            c.draw_circle(239, 22, 3., GOLD);
        }
        panel(c, [8, 59, 40, 507]);
        for y in [174, 444] {
            fill(c, [15, y, 26, 1], RIM);
        }
        panel(c, [56, 530, 516, 36]);
        if self.timeline_visible() {
            panel(c, [371, 494, 201, 34]);
        }
        self.draw_panel(c, f);
        fill(c, [0, BOTTOM, 800, 600 - BOTTOM], INK);
        fill(c, [0, BOTTOM, 800, 1], RIM);
        let tip = hover.map(|b| b.tip).unwrap_or_else(|| {
            if self.tab == Tab::Routes {
                "Drag a route or either endpoint    Ctrl uses this floor    Escape exits"
            } else if self.tab == Tab::Probe {
                "Drag a line or an endpoint    Ctrl uses this floor    Escape exits"
            } else {
                self.tool.hint()
            }
        });
        let value = match hover.map(|b| b.cmd) {
            Some(Cmd::Property(row, _)) => buttons.iter().find(|b| b.cmd == Cmd::Property(row, 0)),
            _ => None,
        };
        let hint = value
            .filter(|b| f.width(&b.label) > b.rect[2] - 4)
            .map(|b| format!("{}    /    {tip}", b.label));
        f.text(
            c,
            12,
            579,
            &trim(f, hint.as_deref().unwrap_or(tip), 562),
            MUTED,
        );
        let [x, y, z] = self.view.at(self.cursor, self.doc.floor as f32);
        let status = if world {
            format!("X {x:.0}   Y {y:.0}   Z {z:.0}")
        } else {
            format!(
                "{} x {}    /    {} items",
                self.doc.map.width,
                self.doc.map.height,
                self.doc.marks.len()
            )
        };
        f.center(c, 691, 579, &trim(f, &status, 205), PAPER);
        if let Some(modal) = &self.modal {
            for b in self.toolbar() {
                b.draw(c, f, [-1., -1.]);
            }
            self.dialog(c, f, modal);
        }
        for b in buttons {
            b.draw(c, f, mouse);
        }
        if let Some(worker) = &self.job {
            fill(c, [0, 0, 800, 600], SHADE);
            panel(c, [212, 261, 376, 78]);
            let title = if worker.output.is_none() {
                "Preparing playtest"
            } else {
                "Compiling pack"
            };
            f.center(c, 400, 277, title, PAPER);
            let at = (self.clock.as_millis() / 6 % 258) as i32;
            fill(c, [230, 315, 340, 3], PLATE);
            fill(c, [230 + at, 315, 82, 3], ACCENT);
        } else if let Some((msg, error, _)) = &self.notice {
            let col = if *error { RED } else { ACCENT };
            let text = trim(f, msg, 724);
            let w = f.width(&text) + 36;
            let x = (800 - w) / 2;
            panel(c, [x, 49, w, 32]);
            fill(c, [x, 49, 3, 32], col);
            f.center(c, 400, 57, &text, col);
        }
    }

    fn dialog(&self, c: &mut Canvas, f: &Font, modal: &Modal) {
        fill(c, [0, 0, 800, 600], Color::new(4, 8, 14, 188));
        match modal {
            Modal::Image(sheet) => sheet.draw(self, c, f),
            Modal::Pack(pack) => pack.draw(self, c, f),
            Modal::Confirm(_) => {
                panel(c, [195, 224, 410, 154]);
                f.center(c, 400, 245, "Unsaved map", GOLD);
                f.center(c, 400, 281, "Discard your changes?", PAPER);
            }
            Modal::Edit {
                title,
                draft,
                field,
                line,
            } => {
                panel(c, [174, 209, 452, 187]);
                f.center(c, 400, 228, title, ACCENT);
                let sub = if field.is_none() {
                    "Filename without the .json extension"
                } else if field.is_some_and(|i| self.rows()[i].textual()) {
                    "Enter text and press Enter to apply"
                } else {
                    "Enter a number and press Enter to apply"
                };
                f.center(c, 400, 252, sub, MUTED);
                self.draw_input(c, f, [195, 282, 410, 35], line, draft);
            }
            Modal::Open(browser) => {
                panel(c, [174, 59, 452, 482]);
                let maps = browser.filter == Filter::Maps;
                f.text(
                    c,
                    197,
                    75,
                    if maps {
                        "Open map"
                    } else {
                        "Find objects and assets"
                    },
                    ACCENT,
                );
                let total = browser.len();
                let range = if total > 0 {
                    format!(
                        "{} - {}  /  {}",
                        browser.start + 1,
                        (browser.start + FILE_ROWS).min(total),
                        total
                    )
                } else {
                    "0 matches".to_owned()
                };
                f.text(c, 603 - f.width(&range), 75, &range, MUTED);
                self.draw_input(c, f, [195, 103, 410, 35], &browser.line, &browser.query);
                if browser.query.is_empty() {
                    let text = if maps {
                        "Filter by name, filename or #ID"
                    } else {
                        "Name, tag, material or #ID    /    Tab filters"
                    };
                    f.text(c, 212, 113, text, MUTED);
                }
                if total == 0 {
                    f.center(
                        c,
                        400,
                        282,
                        if maps {
                            "No matching map"
                        } else {
                            "No results"
                        },
                        PAPER,
                    );
                    f.center(c, 400, 311, "Try a shorter search", MUTED);
                }
                for (i, loc, _) in browser.visible() {
                    let (name, color) = match loc {
                        Target::Map(Location::Template(id)) => (format!("Pack   #{id}"), BLUE),
                        Target::Map(Location::File(_)) => ("Source".to_owned(), GOLD),
                        Target::Object(id) => (id.0.label().to_owned(), BLUE),
                        Target::Mesh(_) => ("Model".to_owned(), GOLD),
                        Target::Image(_) => ("Image".to_owned(), ACCENT),
                    };
                    f.text(c, 197, 156 + (i - browser.start) as i32 * 28, &name, color);
                }
                let detail = match browser.target(browser.selected) {
                    Some(Target::Object(id)) => {
                        let [x, y, z] = id.position(&self.doc.source);
                        format!(
                            "{}   #{}    /    X {x:.0}   Y {y:.0}   Z {z:.0}",
                            id.0.label(),
                            id.1 + 1
                        )
                    }
                    Some(Target::Mesh(i)) => format!("Place model    /    {}", self.meshes[*i]),
                    Some(Target::Image(i)) => self.images[*i].to_owned(),
                    Some(Target::Map(Location::File(path))) => path.display().to_string(),
                    Some(Target::Map(Location::Template(id))) => {
                        format!("maps/{}.json", bulanci_core::arena::content::info(*id).slug)
                    }
                    None if maps => self.project.folder().display().to_string(),
                    None => "Tab switches the search filter".to_owned(),
                };
                f.text(c, 197, 512, &trim(f, &detail, 408), MUTED);
            }
            Modal::Help => {
                panel(c, [107, 56, 586, 487]);
                f.center(c, 400, 77, "Map studio", ACCENT);
                let rows = [
                    ("Click again", "Cycle through overlapping objects"),
                    ("Shift + click", "Extend selection or repeat placement"),
                    ("Drag empty space", "Select a group"),
                    ("Ctrl + drag", "Move vertically or place at floor height"),
                    ("Space + drag", "Pan the view"),
                    ("Alt + drag   /   Q E", "Orbit the scene"),
                    ("Wheel", "Zoom or scroll the inspector"),
                    ("Arrows   /   Shift", "Nudge in plan or change elevation"),
                    ("Home   /   F", "Fit the map or frame the selection"),
                    ("P   /   Tab", "Overhead view or hide editor"),
                    ("Page Up / Down    L", "Change floors or show all"),
                    ("1 to 0    G N M", "Tools, grid, snap and pins"),
                    ("Ctrl + D   /   Del", "Duplicate or remove"),
                    ("Ctrl + Z   /   Ctrl + Y", "Undo or redo"),
                    ("Ctrl + N O S", "New, open and save JSON"),
                    ("Ctrl + B   /   F5", "Compile a .pack or playtest"),
                    ("Ctrl + Shift + B", "Combine several maps into a pack"),
                    ("Ctrl + F    Tab", "Find objects or assets, switch filter"),
                    ("I    V", "Gameplay tools and walkable floors"),
                    ("T    R", "Test cover or run a route with a bot"),
                    ("K    J    [  ]", "Play effects, rewind or step one tick"),
                ];
                for (i, (key, label)) in rows.into_iter().enumerate() {
                    let y = 100 + i as i32 * 18;
                    f.text(c, 130, y, key, BLUE);
                    f.text(c, 323, y, &trim(f, label, 353), PAPER);
                }
            }
        }
    }
}
