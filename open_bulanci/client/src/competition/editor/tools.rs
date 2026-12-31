mod model;
use super::audit::CELL;
use super::document::{insert, list, unbind, Id, Kind};
use super::view::{dist, snap, Bounds, Pixel, Vec3};
use super::{Editor, Tab};
use anyhow::{ensure, Context, Result};
use bulanci_core::arena::scenery;
use serde_json::{json, Value};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Tool {
    Select,
    Pan,
    Orbit,
    Block,
    Ramp,
    Deck,
    Breakable,
    Mesh,
    Sprite,
    Light,
    Supply,
    Logic(Kind),
}

impl Tool {
    pub const ALL: [Self; 10] = [
        Self::Select,
        Self::Pan,
        Self::Orbit,
        Self::Block,
        Self::Ramp,
        Self::Deck,
        Self::Breakable,
        Self::Mesh,
        Self::Light,
        Self::Supply,
    ];

    pub fn hint(self) -> &'static str {
        match self {
            Self::Select => "Select or drag to move  ·  Shift adds  ·  Ctrl drags height",
            Self::Pan => "Drag to pan  ·  Hold Space for temporary pan",
            Self::Orbit => "Drag to orbit  ·  Hold Alt for temporary orbit",
            Self::Block => "Block  ·  Drag a rectangle or click for a cube",
            Self::Ramp => "Ramp  ·  Drag from the low end to the high end",
            Self::Deck => "Platform  ·  Drag to add an elevated floor",
            Self::Breakable => "Breakable  ·  Drag to place a destructible part",
            Self::Mesh => "Mesh  ·  Choose an asset, then click the map",
            Self::Sprite => "Sprite  ·  Click to place or drag to scale",
            Self::Light => "Light  ·  Click to place, drag for a custom radius",
            Self::Supply => "Supply  ·  Place a pickup for battle royale",
            Self::Logic(kind) => super::logic::hint(kind),
        }
    }

    pub fn places(self) -> bool {
        !matches!(self, Self::Pan | Self::Orbit | Self::Select)
    }
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Drag {
    Route {
        start: Pixel,
        anchor: Option<usize>,
        floor_only: bool,
    },
    Seek,
    Probe {
        anchor: usize,
        floor_only: bool,
    },
    Handle {
        start: Pixel,
        vertical: bool,
        handle: super::handles::Handle,
    },
    Pan(Pixel),
    Orbit(Pixel),
    Shift {
        start: Pixel,
        vertical: bool,
    },
    Place {
        point: Vec3,
        start: Pixel,
    },
    Box {
        start: Pixel,
        append: bool,
    },
}

pub(super) struct Draft {
    pub kind: Kind,
    pub value: Value,
    pub bounds: Bounds,
    pub walkable: bool,
}

impl Editor {
    pub(super) fn choose_tool(&mut self, tool: Tool) {
        if matches!(self.tab, Tab::Probe | Tab::Routes) {
            self.reset()
        }
        self.tool = tool;
        self.drag = None;
        self.view.logic = matches!(tool, Tool::Logic(_));
        self.view.pins = if let Tool::Logic(kind) = tool {
            Some(kind)
        } else {
            None
        };
        if tool == Tool::Mesh {
            self.tab = Tab::Assets;
            self.browse_images = false;
            self.scroll = self.asset.saturating_sub(3);
        }
    }

    pub(super) fn placement(&self, p: Pixel, force_floor: bool) -> Vec3 {
        if force_floor
            || matches!(
                self.tool,
                Tool::Logic(Kind::Pipe | Kind::Sentry | Kind::Zone | Kind::Flow)
            )
        {
            self.view.at(p, self.doc.floor as f32)
        } else {
            self.view.ground(&self.doc, p)
        }
    }

    pub(super) fn draft(&self, point: Vec3, start: Pixel) -> Result<Draft> {
        let mut b = Bounds::point(point);
        let drag = dist(start, self.cursor) > 4.;
        let end = self.view.at(self.cursor, point[2]);
        let unit = self.view.grid as f32;
        let size = match self.tool {
            Tool::Ramp => [288., 128., 96.],
            Tool::Deck => [256., 192., 16.],
            Tool::Breakable => [64.; 3],
            Tool::Logic(Kind::Zone) => [192., 192., 96.],
            _ => [96.; 3],
        };
        let mut slope = "Flat";
        for axis in 0..2 {
            if drag && end[axis] != point[axis] {
                b.lo[axis] = point[axis].min(end[axis]);
                b.hi[axis] = point[axis].max(end[axis]);
            } else {
                let half = size[axis] / 2.;
                b.lo[axis] = point[axis] - half;
                b.hi[axis] = point[axis] + half;
            }
        }
        if matches!(self.tool, Tool::Block | Tool::Deck | Tool::Ramp) {
            let step = if self.tool == Tool::Block {
                self.view.grid
            } else {
                CELL
            };
            for axis in 0..2 {
                b.lo[axis] = snap(b.lo[axis], step);
                b.hi[axis] = snap(b.hi[axis], step).max(b.lo[axis] + step as f32);
            }
        }
        b.hi[2] += size[2];
        if self.tool == Tool::Ramp {
            let axis = usize::from((end[1] - point[1]).abs() > (end[0] - point[0]).abs());
            let rising = end[axis] >= point[axis];
            let rise = ((b.hi[axis] - b.lo[axis]) / 3.).round().max(1.);
            b.hi[2] = b.lo[2] + rise;
            b.ramp = Some((axis, rising));
            slope = match (axis, rising) {
                (0, true) => "East",
                (0, false) => "West",
                (_, true) => "South",
                _ => "North",
            };
        }
        if self.tool == Tool::Deck {
            b.lo[2] += 80.;
            b.hi[2] += 80.;
        }
        let src = &self.doc.source;
        let material = self
            .doc
            .active()
            .and_then(|id| match id.0 {
                Kind::Solid => Some(&id.value(src)[3]),
                Kind::Part => Some(&id.value(src)["material"]),
                _ => None,
            })
            .or_else(|| list(src, "/surfaces").first().map(|s| &s["material"]))
            .unwrap_or(&src["ground"]);
        let int = |p: Vec3| p.map(|c| c.round() as i32);
        let (kind, value) = match self.tool {
            Tool::Logic(kind) => {
                if kind != Kind::Zone {
                    b = Bounds::point(point);
                }
                (kind, json!({"min":int(b.lo),"max":int(b.hi)}))
            }
            Tool::Breakable => {
                let mesh = self.meshes.get(self.asset).copied().unwrap_or_default();
                let tag = if mesh.is_empty() { "breakable" } else { mesh };
                let mut value = json!({"material":material,"mesh":mesh,"tag":tag,"health":0});
                if let Some(profile) = model::profile(src, mesh, self.doc.active(), b) {
                    if !drag {
                        b = profile.bounds(src);
                        let [x, y, _] = b.center();
                        b = b.translate([point[0] - x, point[1] - y, point[2] - b.lo[2]]);
                    }
                    model::apply_profile(src, profile, b, &mut value);
                }
                value["min"] = json!(int(b.lo));
                value["max"] = json!(int(b.hi));
                (Kind::Part, value)
            }
            Tool::Light => {
                b = Bounds::point([point[0], point[1], point[2] + 96.]);
                let radius = if drag {
                    dist([end[0], end[1]], [point[0], point[1]])
                        .max(unit)
                        .round() as i32
                } else {
                    256
                };
                (Kind::Light, json!([int(b.lo), radius, [255, 210, 137]]))
            }
            Tool::Supply => {
                b = Bounds::point(point);
                (Kind::Loot, json!(int(point)))
            }
            Tool::Sprite => {
                let stamp = self.stamp.context("Choose an image in Assets")?;
                let [w, h] = stamp.size;
                let scale = if drag {
                    dist([end[0], end[1]], [point[0], point[1]]).max(1.) / w
                } else {
                    96. / w.max(h)
                };
                let mut origin = point;
                let camera = self.view.camera;
                if camera.pitch.cos().abs() < 0.001 {
                    origin[2] += 0.5;
                }
                let value = json!({
                    "origin":origin, "size":[w*scale,h*scale], "uv":stamp.uv,
                    "yaw": camera.yaw, "tilt":camera.pitch
                });
                b = super::cutout::bounds(&value);
                (Kind::Cutout, value)
            }
            Tool::Mesh => {
                let (asset, bounds) = self.model_draft(point, drag.then_some(end), size[0])?;
                b = bounds;
                (Kind::Mesh, asset)
            }
            _ => (Kind::Solid, json!([int(b.lo), int(b.hi), slope, material])),
        };
        Ok(Draft {
            kind,
            value,
            bounds: b,
            walkable: matches!(self.tool, Tool::Deck | Tool::Ramp),
        })
    }

    pub(super) fn collider(&mut self, kind: Kind) -> Result<()> {
        let id = self.doc.active().context("Select artwork")?;
        ensure!(
            matches!(id.0, Kind::Mesh | Kind::Cutout) && id.owner(&self.doc.source).is_none(),
            "Select an unlinked mesh or sprite"
        );
        ensure!(
            matches!(kind, Kind::Solid | Kind::Part),
            "Choose a solid or a breakable"
        );
        self.doc.edit("Fit collision", |level, selected| {
            let bounds = id.bounds(level);
            let (mut lo, mut hi) = bounds.envelope(1);
            for (i, key) in ["width", "height"].into_iter().enumerate() {
                lo[i] = lo[i].max(0);
                hi[i] = hi[i].min(level[key].as_i64().unwrap_or_default() as i32);
            }
            lo[2] = lo[2].max(0);
            let material = &level["ground"];
            let value = if kind == Kind::Part {
                let tag = id.value(level)["mesh"]
                    .as_str()
                    .unwrap_or_else(|| id.0.label());
                let mut value = json!({"min":lo,"max":hi,"material":material,"mesh":"","tag":tag});
                if id.0 == Kind::Mesh {
                    if let Some(profile) = model::profile(level, tag, None, bounds) {
                        model::apply_profile(level, profile, bounds, &mut value);
                    }
                }
                value
            } else {
                json!([lo, hi, "Flat", material])
            };
            let owner = insert(level, kind, value)?;
            let art = &mut level.pointer_mut(id.0.path()).context("Missing artwork")?[id.1];
            art[kind.bind().unwrap()] = json!(owner.1);
            if id.0 == Kind::Mesh && kind == Kind::Solid {
                art["replace"] = json!(true);
            }
            *selected = vec![owner];
            Ok(())
        })
    }

    pub(super) fn bind(&mut self, link: bool) -> Result<()> {
        let id = self.doc.active().context("Select a mesh")?;
        self.doc.edit("Link art", |level, selected| {
            ensure!(
                matches!(id.0, Kind::Mesh | Kind::Cutout),
                "Select the art last"
            );
            let path = format!("{}/{}", id.0.path(), id.1);
            let art = level.pointer_mut(&path).context("Missing art")?;
            unbind(art);
            if link {
                let owner = selected
                    .iter()
                    .rev()
                    .copied()
                    .find(|v| v.0.bind().is_some())
                    .context("Shift-select a block and a mesh")?;
                let key = owner.0.bind().unwrap();
                ensure!(
                    id.0 != Kind::Cutout || owner.0 != Kind::Light,
                    "Sprites can bind to blocks or parts"
                );
                art[key] = json!(owner.1);
                if id.0 == Kind::Mesh && owner.0 == Kind::Solid {
                    art["replace"] = json!(true);
                }
            }
            Ok(())
        })
    }

    pub(super) fn horizontal_grid(&self) -> i32 {
        if self
            .doc
            .selected
            .iter()
            .any(|id| id.follows_grid(&self.doc.source))
        {
            self.view.grid.max(CELL)
        } else {
            self.view.grid
        }
    }

    pub(super) fn translation(&self, start: Pixel, vertical: bool) -> Vec3 {
        if dist(start, self.cursor) < 3. {
            return [0.; 3];
        }
        let cam = self.view.camera;
        if vertical {
            return [
                0.,
                0.,
                snap((start[1] - self.cursor[1]) / cam.zoom, self.view.grid),
            ];
        }
        let [a, b] = cam.unproject(start, 0.);
        let [c, d] = cam.unproject(self.cursor, 0.);
        [
            snap(c - a, self.horizontal_grid()),
            snap(d - b, self.horizontal_grid()),
            0.,
        ]
    }

    pub(super) fn pick(&mut self, at: Pixel, append: bool, vertical: bool) {
        if !append {
            if let Some(handle) = self.handle_at(at) {
                self.grab_handle(handle);
                self.drag = Some(Drag::Handle {
                    start: at,
                    vertical,
                    handle,
                });
                return;
            }
        }
        if let Some(id) = self.view.pick(&self.doc, at) {
            let group = id.group(&self.doc.source);
            let selected = &mut self.doc.selected;
            if append && selected.contains(&id) {
                selected.retain(|v| !group.contains(v));
                return;
            }
            if !append && !group.iter().any(|member| selected.contains(member)) {
                selected.clear();
            }
            selected.retain(|v| !group.contains(v));
            selected.extend(group);
            self.reset();
            self.drag = Some(Drag::Shift {
                start: at,
                vertical,
            });
        } else {
            self.drag = Some(Drag::Box { start: at, append });
        }
    }

    pub(super) fn end_drag(&mut self, drag: Drag, repeat: bool) -> Result<()> {
        match drag {
            Drag::Route {
                start,
                anchor,
                floor_only,
            } => self.end_route(start, anchor, floor_only)?,
            Drag::Place { point, start } => {
                let draft = self.draft(point, start)?;
                if let Tool::Logic(kind) = self.tool {
                    self.place_logic(kind, point, draft.bounds)?;
                } else if draft.kind == Kind::Cutout {
                    let stamp = self.stamp.context("Choose an image in Assets")?;
                    self.doc.edit("Place sprite", |level, selected| {
                        ensure!(
                            Kind::Cutout.list(level).is_empty() || level["atlas"] == stamp.atlas,
                            "Choose the current sprite atlas"
                        );
                        level["atlas"] = json!(stamp.atlas);
                        *selected = vec![insert(level, Kind::Cutout, draft.value)?];
                        Ok(())
                    })?;
                } else {
                    self.doc.put(draft.kind, draft.value, draft.walkable)?;
                }
                if !repeat {
                    self.reset();
                }
            }
            Drag::Box { start, append } => {
                if !append {
                    self.doc.selected.clear();
                }
                if dist(start, self.cursor) > 3. {
                    for &(id, b) in &self.doc.marks {
                        if id.0.logic() && !self.view.logic {
                            continue;
                        }
                        if b.lo == b.hi && !self.view.marker(id) {
                            continue;
                        }
                        let p = self.view.camera.project_f32(b.center());
                        if (0..2).all(|i| {
                            (start[i].min(self.cursor[i])..=start[i].max(self.cursor[i]))
                                .contains(&p[i])
                        }) && !self.doc.selected.contains(&id)
                        {
                            self.doc.selected.push(id);
                        }
                    }
                }
                self.reset();
            }
            Drag::Handle {
                start,
                vertical,
                handle,
            } => {
                self.move_handle(handle, self.translation(start, vertical))?;
            }
            Drag::Shift { start, vertical } => {
                let delta = self.translation(start, vertical);
                self.doc.translate(delta)?;
            }
            _ => {}
        }
        Ok(())
    }

    pub(super) fn reveal(&mut self, id: Id) -> Result<()> {
        if self.doc.sliced && !self.doc.marks.iter().any(|&(other, _)| id == other) {
            self.doc.change_layer(0, true)?;
        }
        self.select(id, false);
        Ok(())
    }

    pub(super) fn select(&mut self, id: Id, append: bool) {
        if !append {
            self.doc.selected.clear();
        }
        if self.doc.selected.contains(&id) {
            self.doc.selected.retain(|v| *v != id);
        } else {
            self.doc.selected.push(id);
        }
        self.reset();
        if !append {
            self.view.frame_selection(&self.doc);
        }
    }
}
