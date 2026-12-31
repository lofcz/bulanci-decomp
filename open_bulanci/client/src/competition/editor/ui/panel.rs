use super::*;
use crate::competition::editor::document::Id;

impl Editor {
    fn art_actions(&self) -> bool {
        self.tab == Tab::Inspect
            && matches!(self.doc.active(), Some(Id(Kind::Mesh | Kind::Cutout, _)))
    }

    fn scene_ids(&self) -> impl Iterator<Item = Id> + '_ {
        self.doc
            .marks
            .iter()
            .map(|(id, _)| *id)
            .filter(|id| self.filter.is_none_or(|k| id.0 == k))
    }

    fn panel_len(&self) -> usize {
        match self.tab {
            Tab::Logic => 14,
            Tab::Probe | Tab::Routes => 1,
            Tab::Scene => self.scene_ids().count(),
            Tab::Inspect => self.rows().len(),
            Tab::Assets if self.browse_images => self.images.len(),
            Tab::Assets => self.meshes.len(),
        }
    }

    pub(in crate::competition::editor) fn scroll_panel(&mut self, by: i32) {
        if let Some(Modal::Open(browser)) = &mut self.modal {
            browser.scroll(by);
        } else {
            self.scroll = (self.scroll as i32 + by)
                .clamp(0, self.panel_len().saturating_sub(VISIBLE) as i32)
                as usize;
        }
    }

    fn offset(&self, n: usize) -> usize {
        self.scroll.min(n.saturating_sub(VISIBLE))
    }

    pub(super) fn panel_buttons(&self, b: &mut Vec<Button>) {
        for (tab, title, x, w) in [
            (Tab::Inspect, "Inspect", 588, 57),
            (Tab::Scene, "Scene", 645, 50),
            (Tab::Logic, "Logic", 695, 48),
            (Tab::Assets, "Assets", 743, 55),
        ] {
            b.push(
                Button::new(
                    [x, 51, w, 32],
                    title,
                    Cmd::Tab(tab),
                    match tab {
                        Tab::Inspect => "Inspect a selection or change map settings",
                        Tab::Logic => "Edit map rules, hazards and markers   I",
                        Tab::Probe => "Test a shot through cover   T",
                        Tab::Routes => "Test routes and spawn points    R",
                        Tab::Scene => "Select and frame an object by name",
                        Tab::Assets => "Browse meshes and textures from this pack",
                    },
                )
                .active(self.tab == tab),
            );
        }
        if matches!(self.tab, Tab::Logic | Tab::Probe | Tab::Routes) {
            b.push(
                Button::new(
                    [596, 91, 93, 25],
                    "Shot test   T",
                    Cmd::Probe(super::super::probe::Action::Open),
                    "Test cover and inspect the objects a shot hits",
                )
                .active(self.tab == Tab::Probe),
            );
            b.push(
                Button::new(
                    [696, 91, 93, 25],
                    "Routes   R",
                    Cmd::Route(super::super::routes::Action::Open),
                    "Compare spawn routes and test the path with one bot",
                )
                .active(self.tab == Tab::Routes),
            );
        }
        if matches!(self.tab, Tab::Scene | Tab::Assets) {
            b.push(Button::new(
                [596, 549, 193, 21],
                "Find   Ctrl+F",
                Cmd::Find,
                "Find objects, tags, models and images",
            ));
        }
        let count = self.panel_len();
        let scroll = self.offset(count);
        let y = |i: usize| FIRST + (i - scroll) as i32 * ROW;
        if count > VISIBLE {
            let top = if self.art_actions() { 91 } else { 521 };
            b.push(
                Button::new([596, top, 29, 25], "<", Cmd::Scroll(-10), "Previous rows")
                    .on(scroll != 0),
            );
            b.push(
                Button::new([760, top, 29, 25], ">", Cmd::Scroll(10), "More rows")
                    .on(scroll + VISIBLE < count),
            );
        }
        match self.tab {
            Tab::Probe => self.probe_buttons(b),
            Tab::Routes => self.route_buttons(b),
            Tab::Logic => self.logic_palette(b),
            Tab::Scene => {
                b.push(Button::new(
                    [596, 91, 24, 24],
                    "<",
                    Cmd::Filter(-1),
                    "Previous category",
                ));
                b.push(Button::new(
                    [765, 91, 24, 24],
                    ">",
                    Cmd::Filter(1),
                    "Next category",
                ));
                for (i, id) in self.scene_ids().enumerate().skip(scroll).take(VISIBLE) {
                    b.push(
                        Button::new(
                            [596, y(i), 193, 24],
                            id.name(&self.doc.source),
                            Cmd::Select(id),
                            "Select and frame   Shift adds",
                        )
                        .active(self.doc.selected.contains(&id)),
                    );
                }
            }
            Tab::Assets => {
                b.push(
                    Button::new(
                        [596, 91, 93, 24],
                        format!("Meshes {}", self.meshes.len()),
                        Cmd::BrowseImages(false),
                        "Place a 3D model",
                    )
                    .active(!self.browse_images),
                );
                b.push(
                    Button::new(
                        [696, 91, 93, 24],
                        format!("Images {}", self.images.len()),
                        Cmd::BrowseImages(true),
                        "Browse art and select sprite regions",
                    )
                    .active(self.browse_images),
                );
                if self.browse_images {
                    for (i, &path) in self.images.iter().enumerate().skip(scroll).take(VISIBLE) {
                        let (parent, name) = path.rsplit_once('/').unwrap_or(("", path));
                        let parent = parent
                            .rsplit('/')
                            .next()
                            .unwrap_or("")
                            .trim_start_matches("retail_");
                        let filename = name.strip_suffix(".png").unwrap_or(name);
                        let title = if parent.is_empty() {
                            filename.to_owned()
                        } else {
                            format!("{parent} / {filename}")
                        };
                        b.push(
                            Button::new([596, y(i), 193, 24], title, Cmd::Image(i), path).active(
                                self.stamp.is_some_and(|s| s.atlas == path)
                                    || self.doc.map.atlas == path
                                    || self.doc.map.ground_texture == path,
                            ),
                        );
                    }
                    return;
                }
                for (i, name) in self.meshes.iter().enumerate().skip(scroll).take(VISIBLE) {
                    b.push(
                        Button::new(
                            [596, y(i), 193, 24],
                            *name,
                            Cmd::Asset(i),
                            "Click on the map to place this mesh",
                        )
                        .active(self.asset == i),
                    );
                }
            }
            Tab::Inspect => {
                for (i, row) in self
                    .rows()
                    .into_iter()
                    .enumerate()
                    .skip(scroll)
                    .take(VISIBLE)
                {
                    if row.heading() {
                        continue;
                    }
                    let tip = if row.automatic && row.label == "Mass (g)" {
                        "Auto mass from volume and density    Enter grams to override"
                    } else if row.automatic && row.label == "Health" {
                        "Auto hit points from surface strength    Enter a value to override"
                    } else if row.label == "Mass (g)" {
                        "Mass in grams   0 computes weight from volume and density"
                    } else if row.label == "Anchored" {
                        "Stay in place when breakable supports collapse"
                    } else if matches!(row.label, "Linked mesh" | "Linked sprite" | "Linked clip") {
                        "Select this part's artwork to edit it"
                    } else if row.label == "Fallback" {
                        "Model used when the linked artwork is removed"
                    } else if row.label == "Resting on" {
                        "Select the support underneath this object"
                    } else if row.label == "Supports" {
                        "Select the supports together to preview a collapse"
                    } else if row.label == "Carries" {
                        "Select the object above this support"
                    } else if row.label == "Preview"
                        && self.doc.active().is_some_and(|id| id.0 == Kind::Part)
                    {
                        "Shift-select supports to break them together   J rewinds"
                    } else if row.label == "Roof" {
                        "Fade foreground art when a player walks behind it"
                    } else if row.label == "Lighting" {
                        "Preview a lighting profile from the active pack"
                    } else if row.label == "Color" {
                        "Auto picks a tint when the opponent spawns"
                    } else if row.label == "Opponent" {
                        "Opponents spawn at free landing points"
                    } else if row.label == "Hits" {
                        "Hits required to defeat this opponent"
                    } else if row.label == "Bank" {
                        "Changing the bank clears the current sound assignments"
                    } else if row.label == "On frame" {
                        "Sound effect on the selected frame"
                    } else if row.label == "Group" {
                        "Start a new variant at this frame or join the previous one"
                    } else if row.label == "Order" {
                        "Remove variant boundaries to play the frames in order"
                    } else if row.label == "Shuffle" {
                        "Preview the next randomized loop"
                    } else if row.label == "Health" {
                        "Hit points   0 uses surface strength"
                    } else if row.label == "Mode" {
                        self.mode.name()
                    } else if row.label == "Lobby" {
                        "Set the lobby camera from the current view"
                    } else if row.label == "Camera" {
                        "Return to the saved lobby view"
                    } else if row.label == "Orbit / s" {
                        "Degrees per second in the lobby"
                    } else if row.editable() {
                        "Click the value to edit it"
                    } else {
                        "Click to cycle"
                    };
                    let value = if row.value.is_empty() {
                        "-"
                    } else if matches!(
                        row.label,
                        "Floor art" | "Atlas" | "Sheet" | "Mesh" | "Linked mesh" | "Fallback"
                    ) {
                        row.value.rsplit('/').next().unwrap_or(&row.value)
                    } else {
                        &row.value
                    };
                    let mut area = [673, y(i), 116, 24];
                    if row.arrows() {
                        area = [694, y(i), 74, 24];
                        b.push(Button::new(
                            [673, y(i), 20, 24],
                            "-",
                            Cmd::Property(i, -1),
                            "Previous value",
                        ));
                        b.push(Button::new(
                            [769, y(i), 20, 24],
                            "+",
                            Cmd::Property(i, 1),
                            "Next value",
                        ));
                    }
                    b.push(
                        Button::new(area, value, Cmd::Property(i, 0), tip).active(row.automatic),
                    );
                }
            }
        }
        let active = self.doc.active();
        if self.tab == Tab::Inspect && active.is_some() {
            let id = active.unwrap();
            if self.art_actions() {
                if id.owner(&self.doc.source).is_some() {
                    b.push(Button::new(
                        [596, 521, 93, 24],
                        "Owner",
                        Cmd::Owner,
                        "Select the parent collision object",
                    ));
                    b.push(Button::new(
                        [696, 521, 93, 24],
                        "Unlink",
                        Cmd::Unlink,
                        "Detach from collision",
                    ));
                } else if self.doc.selected.iter().any(|id| id.0.bind().is_some()) {
                    b.push(Button::new(
                        [596, 521, 193, 24],
                        "Attach to selection",
                        Cmd::Attach,
                        "Follow the selected block, light or part",
                    ));
                } else if self.doc.selected.len() == 1 {
                    b.push(Button::new(
                        [596, 521, 93, 24],
                        "Fit block",
                        Cmd::Collider(Kind::Solid),
                        "Fit a solid block around the artwork",
                    ));
                    b.push(Button::new(
                        [696, 521, 93, 24],
                        "Breakable",
                        Cmd::Collider(Kind::Part),
                        "Fit a breakable part around the artwork",
                    ));
                }
            }
            b.push(Button::new(
                [596, 550, 56, 20],
                "Map",
                Cmd::Map,
                "Back to map settings",
            ));
            b.push(
                Button::new(
                    [656, 550, 61, 20],
                    if id.0.fixed() { "Move" } else { "Clone" },
                    if id.0.fixed() {
                        Cmd::Tool(Tool::Logic(id.0))
                    } else {
                        Cmd::Clone
                    },
                    if id.0.fixed() {
                        "Move this marker to a free floor"
                    } else {
                        "Duplicate   Ctrl+D"
                    },
                )
                .on(id.0 != Kind::Sentry),
            );
            b.push(
                Button::new(
                    [721, 550, 68, 20],
                    "Delete",
                    Cmd::Delete,
                    "Remove this selection",
                )
                .on(!id.0.fixed()),
            );
        }
    }

    pub(super) fn draw_panel(&self, c: &mut Canvas, f: &Font) {
        fill(c, [PANEL - 3, TOP, 3, BOTTOM - TOP], SHADE);
        fill(c, [PANEL, TOP, 800 - PANEL, BOTTOM - TOP], FRAME);
        fill(c, [PANEL, TOP, 1, BOTTOM - TOP], RIM);
        fill(c, [PANEL, 84, 800 - PANEL, 1], RIM);
        let count = self.panel_len();
        let scroll = self.offset(count);
        let mut title = match self.tab {
            Tab::Probe => {
                self.draw_probe(c, f);
                return;
            }
            Tab::Routes => {
                self.draw_route_panel(c, f);
                return;
            }
            Tab::Logic => String::new(),
            Tab::Scene => self.filter.map_or("All items", Kind::label).to_owned(),
            Tab::Assets => String::new(),
            Tab::Inspect => self
                .doc
                .active()
                .map_or_else(|| "Map settings".into(), |id| id.name(&self.doc.source)),
        };
        if self.tab == Tab::Inspect && self.doc.selected.len() > 1 {
            title = format!("{} selected", self.doc.selected.len());
        }
        let max = if self.tab == Tab::Scene || self.art_actions() {
            129
        } else {
            191
        };
        f.center(c, 692, 95, &trim(f, &title, max), ACCENT);
        if count > VISIBLE {
            if !self.art_actions() {
                let range = format!("{} - {}  /  {count}", scroll + 1, scroll + VISIBLE);
                f.center(c, 692, 526, &trim(f, &range, 129), MUTED);
            }
            let height = VISIBLE as i32 * ROW;
            let grip = (height * VISIBLE as i32 / count as i32).max(10);
            let pos = (height - grip) * scroll as i32 / (count - VISIBLE) as i32;
            fill(c, [794, FIRST + pos, 2, grip], ACCENT);
        }
        if count == 0 {
            f.center(c, 692, 236, "No items", MUTED);
        }
        if self.tab == Tab::Inspect {
            for (i, row) in self.rows().iter().skip(scroll).take(VISIBLE).enumerate() {
                let top = FIRST + i as i32 * ROW;
                if row.heading() {
                    fill(c, [596, top, 193, 23], PLATE);
                    f.center(c, 692, top + 4, row.label, BLUE);
                } else {
                    let width = if row.automatic {
                        f.text(c, 657, top + 4, "A", ACCENT);
                        60
                    } else if let Some([r, g, b]) = row.swatch {
                        fill(c, [649, top + 4, 18, 16], RIM);
                        fill(c, [650, top + 5, 16, 14], Color::new(r, g, b, 255));
                        51
                    } else {
                        76
                    };
                    f.text(c, 596, top + 4, &trim(f, row.label, width), MUTED);
                }
            }
        }
        if self.tab != Tab::Inspect || self.doc.active().is_none() {
            let status = match self.tab {
                Tab::Inspect => self
                    .project
                    .path
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .into_owned(),
                Tab::Routes | Tab::Probe | Tab::Logic | Tab::Scene | Tab::Assets => return,
            };
            f.center(c, 692, 551, &trim(f, &status, 193), MUTED);
        }
    }
}
