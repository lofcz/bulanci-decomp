mod gameplay;
mod roster;
use super::document::{list, resize, Kind};
use super::Editor;
use anyhow::{ensure, Context, Result};
use bulanci_core::arena::Mode;
use gameplay::Control;
use serde_json::{json, Value};

enum Field {
    Control(Control),
    Position(usize),
    Size(usize),
    Number(String, f32),
    Time(String),
    Mass(String),
    Angle(String),
    Text(String),
    Choice(String, Vec<String>),
    Toggle(String),
    Walkable,
    Play,
    Surface(usize),
    Rival(roster::Edit),
    Pulse(usize),
    SetView,
    RecallView,
    NativeSize,
    Heading,
}

pub(super) struct Row {
    pub label: &'static str,
    pub value: String,
    pub swatch: Option<[u8; 3]>,
    pub automatic: bool,
    field: Field,
}

fn number(n: f32) -> String {
    if n.fract() == 0. {
        format!("{n:.0}")
    } else {
        format!("{n:.3}")
            .trim_end_matches('0')
            .trim_end_matches('.')
            .into()
    }
}

impl Row {
    fn new(label: &'static str, value: impl Into<String>, field: Field) -> Self {
        Self {
            label,
            value: value.into(),
            swatch: None,
            automatic: false,
            field,
        }
    }
    fn automatic(mut self, enabled: bool) -> Self {
        self.automatic = enabled;
        self
    }
    fn title(label: &'static str) -> Self {
        Self::new(label, "", Field::Heading)
    }
    fn numeric(label: &'static str, n: f32, path: String, step: f32) -> Self {
        Self::new(label, number(n), Field::Number(path, step))
    }
    fn text(label: &'static str, path: String, src: &Value) -> Self {
        Self::new(
            label,
            src.pointer(&path)
                .and_then(Value::as_str)
                .unwrap_or_default(),
            Field::Text(path),
        )
    }
    fn choice(label: &'static str, path: String, src: &Value, choices: Vec<String>) -> Self {
        let text = src
            .pointer(&path)
            .and_then(Value::as_str)
            .unwrap_or_default();
        Self::new(
            label,
            if text.is_empty() { "None" } else { text },
            Field::Choice(path, choices),
        )
    }
    fn toggle(label: &'static str, enabled: bool, field: Field) -> Self {
        Self::new(label, if enabled { "Yes" } else { "No" }, field)
    }
    pub fn heading(&self) -> bool {
        matches!(self.field, Field::Heading)
    }
    pub fn arrows(&self) -> bool {
        !matches!(
            self.field,
            Field::Text(_)
                | Field::Walkable
                | Field::Toggle(_)
                | Field::Pulse(_)
                | Field::Rival(roster::Edit::Add | roster::Edit::Remove)
                | Field::SetView
                | Field::RecallView
                | Field::NativeSize
                | Field::Control(Control::Button(_))
                | Field::Heading
        )
    }
    pub fn editable(&self) -> bool {
        matches!(
            self.field,
            Field::Position(_)
                | Field::Size(_)
                | Field::Text(_)
                | Field::Number(_, _)
                | Field::Time(_)
                | Field::Mass(_)
                | Field::Angle(_)
        )
    }
    pub fn textual(&self) -> bool {
        matches!(self.field, Field::Text(_))
    }
}

fn names(items: impl IntoIterator<Item = impl ToString>) -> Vec<String> {
    items.into_iter().map(|n| n.to_string()).collect()
}

fn step<T: PartialEq + Clone>(items: &[T], value: &T, dir: i32) -> Result<T> {
    ensure!(!items.is_empty(), "No choices available in this pack");
    let i = items
        .iter()
        .position(|v| v == value)
        .map(|i| (i as i32 + dir).rem_euclid(items.len() as i32) as usize)
        .unwrap_or_default();
    Ok(items[i].clone())
}

fn write(src: &mut Value, path: &str, value: Value) -> Result<()> {
    if let Some(slot) = src.pointer_mut(path) {
        *slot = value;
    } else {
        let (parent, key) = path.rsplit_once('/').context("Missing attribute path")?;
        if let Ok(index) = key.parse::<usize>() {
            let (base, attr) = parent.rsplit_once('/').context("Missing attribute")?;
            let target = src.pointer_mut(base).context("No such item")?;
            target[attr] = match attr {
                "tint" => json!([255, 255, 255]),
                "uv" => json!([0, 0, 1, 1]),
                "size" if base.starts_with("/cutouts/") => json!([1, 1]),
                "size" => json!([1, 1, 1]),
                _ => anyhow::bail!("Missing attribute"),
            };
            *target[attr].get_mut(index).context("Missing component")? = value;
        } else {
            let target = src.pointer_mut(parent).context("Missing object")?;
            target
                .as_object_mut()
                .context("Missing attribute")?
                .insert(key.into(), value);
        }
    }
    Ok(())
}

impl Editor {
    pub(super) fn rows(&self) -> Vec<Row> {
        let mut rows = Vec::new();
        let src = &self.doc.source;
        let surfaces = list(src, "/surfaces");
        let materials = || names(surfaces.iter().filter_map(|s| s["material"].as_str()));
        let mut material = &src["ground"];
        let grid = self.view.grid as f32;
        let num = |key: &str, n: f32| {
            src.pointer(key)
                .and_then(Value::as_f64)
                .map(|x| x as f32)
                .unwrap_or(n)
        };
        if let Some(id) = self.doc.active() {
            let v = id.value(src);
            let base = format!("{}/{}", id.0.path(), id.1);
            let path = |key: &str| format!("{base}/{key}");
            let color = |key: &str| {
                let channels: [u8; 3] =
                    std::array::from_fn(|i| num(&path(&format!("{key}/{i}")), 255.) as u8);
                ["Red", "Green", "Blue"]
                    .into_iter()
                    .enumerate()
                    .map(move |(i, label)| {
                        let target = path(&format!("{key}/{i}"));
                        let mut row = Row::numeric(label, f32::from(channels[i]), target, 5.);
                        if i == 0 {
                            row.swatch = Some(channels);
                        }
                        row
                    })
                    .collect::<Vec<_>>()
            };
            let pos = id.position(src);
            for (i, label) in ["X", "Y", "Z"].into_iter().enumerate() {
                rows.push(Row::new(label, number(pos[i]), Field::Position(i)));
            }
            if id.0.logic() {
                self.gameplay_rows(&mut rows, id);
                return rows;
            }
            if matches!(id.0, Kind::Solid | Kind::Part) {
                let bounds = id.bounds(src);
                for (i, label) in ["Width", "Depth", "Height"].into_iter().enumerate() {
                    rows.push(Row::new(
                        label,
                        number(bounds.hi[i] - bounds.lo[i]),
                        Field::Size(i),
                    ));
                }
                let key = if id.0 == Kind::Part { "material" } else { "3" };
                material = if id.0 == Kind::Solid { &v[3] } else { &v[key] };
                rows.push(Row::choice("Material", path(key), src, materials()));
                if id.0 == Kind::Part {
                    let part = &self.doc.full.parts[id.1];
                    rows.push(Row::text("Tag", path("tag"), src));
                    rows.push(
                        Row::numeric(
                            "Health",
                            f32::from(part.hit_points(&self.doc.full)),
                            path("health"),
                            5.,
                        )
                        .automatic(part.health == 0),
                    );
                    rows.push(
                        Row::new(
                            "Mass (g)",
                            part.mass(&self.doc.full).to_string(),
                            Field::Mass(path("mass_grams")),
                        )
                        .automatic(part.mass_grams == 0),
                    );
                    rows.push(Row::toggle(
                        "Anchored",
                        v["anchored"].as_bool().unwrap_or_default(),
                        Field::Toggle(path("anchored")),
                    ));
                    let covered = self.artwork_rows(&mut rows, id);
                    if !covered || !part.mesh.is_empty() {
                        let label = if covered { "Fallback" } else { "Mesh" };
                        let mut choices = vec![String::new()];
                        choices.extend(names(&self.meshes));
                        rows.push(Row::choice(label, path("mesh"), src, choices));
                    }
                    self.damage_rows(&mut rows, id);
                } else {
                    rows.push(Row::choice(
                        "Slope",
                        path("2"),
                        src,
                        names(["Flat", "East", "South", "West", "North"]),
                    ));
                    rows.push(Row::toggle("Walkable", id.walkable(src), Field::Walkable));
                }
            } else {
                material = &Value::Null;
                match id.0 {
                    Kind::Mesh | Kind::Cutout => {
                        let mesh = id.0 == Kind::Mesh;
                        if mesh {
                            rows.push(Row::choice("Mesh", path("mesh"), src, names(&self.meshes)));
                        }
                        let labels = if mesh {
                            &["Scale X", "Scale Y", "Scale Z"][..]
                        } else {
                            &["Width", "Height"][..]
                        };
                        for (i, label) in labels.iter().enumerate() {
                            let attr = path(&format!("size/{i}"));
                            rows.push(Row::numeric(label, num(&attr, 1.), attr, 1.));
                        }
                        for (key, label) in [("yaw", "Yaw"), ("tilt", "Tilt")] {
                            if mesh && key == "tilt" {
                                continue;
                            }
                            let angle = num(&path(key), 0.).to_degrees();
                            rows.push(Row::new(label, number(angle), Field::Angle(path(key))));
                        }
                        rows.extend(color("tint"));
                        if mesh {
                            for (key, label) in [
                                ("contact", "Contact"),
                                ("canopy", "Canopy"),
                                ("canopy_z", "Canopy Z"),
                            ] {
                                rows.push(Row::numeric(label, num(&path(key), 0.), path(key), 1.));
                            }
                            let owner = id.owner(src);
                            if matches!(owner, Some(super::Id(Kind::Solid | Kind::Light, _))) {
                                rows.push(Row::toggle(
                                    "Replace",
                                    v["replace"].as_bool().unwrap_or_default(),
                                    Field::Toggle(path("replace")),
                                ));
                            }
                            rows.push(Row::toggle(
                                "Banner",
                                v["banner"].as_bool().unwrap_or_default(),
                                Field::Toggle(path("banner")),
                            ));
                            if owner.is_none() {
                                rows.push(Row::new("Scale", "Actual size", Field::NativeSize));
                            }
                        } else {
                            rows.push(Row::choice(
                                "Effect",
                                path("fx"),
                                src,
                                names(["None", "Wind", "Heat", "Water"]),
                            ));
                            rows.push(Row::toggle(
                                "Canopy",
                                v["canopy"].as_bool().unwrap_or_default(),
                                Field::Toggle(path("canopy")),
                            ));
                            rows.push(Row::toggle(
                                "Roof",
                                v["roof"].as_bool().unwrap_or_default(),
                                Field::Toggle(path("roof")),
                            ));
                            rows.push(Row::toggle(
                                "Shadow",
                                v["cast_shadow"].as_bool().unwrap_or(true),
                                Field::Toggle(path("cast_shadow")),
                            ));
                            for (i, label) in
                                ["U min", "V min", "U max", "V max"].into_iter().enumerate()
                            {
                                let attr = path(&format!("uv/{i}"));
                                rows.push(Row::numeric(
                                    label,
                                    num(&attr, if i < 2 { 0. } else { 1. }),
                                    attr,
                                    0.01,
                                ));
                            }
                        }
                    }
                    Kind::Light => {
                        rows.push(Row::numeric("Radius", num(&path("1"), 1.), path("1"), grid));
                        rows.extend(color("2"));
                        let pulse = list(src, "/interactions/pulses")
                            .iter()
                            .position(|p| p["light"] == id.1);
                        rows.push(Row::toggle("Pulse", pulse.is_some(), Field::Pulse(id.1)));
                        if let Some(i) = pulse {
                            for (key, label) in [
                                ("period", "Period"),
                                ("phase", "Phase"),
                                ("minimum", "Floor %"),
                            ] {
                                let path = format!("/interactions/pulses/{i}/{key}");
                                rows.push(Row::numeric(label, num(&path, 0.), path, 1.));
                            }
                        }
                    }
                    _ => {}
                }
            }
        } else {
            rows.push(Row::text("Name", "/name".into(), src));
            rows.push(Row::text("Title", "/short_name".into(), src));
            let mode = match self.mode {
                Mode::Tdm => "TDM",
                Mode::Ctf => "CTF",
                Mode::Competitive => "5v5",
                Mode::BattleRoyale => "Royale",
                Mode::Lives => "Lives",
            };
            rows.push(Row::new("Mode", mode, Field::Play));
            if !self.lighting.is_empty() {
                rows.push(Row::choice(
                    "Lighting",
                    "/theme".into(),
                    src,
                    names(&self.lighting),
                ));
            }
            rows.push(Row::choice("Ground", "/ground".into(), src, materials()));
            rows.push(Row::numeric(
                "Width",
                self.doc.map.width as f32,
                "/width".into(),
                128.,
            ));
            rows.push(Row::numeric(
                "Depth",
                self.doc.map.height as f32,
                "/height".into(),
                128.,
            ));
            rows.push(Row::text("Floor art", "/ground_texture".into(), src));
            rows.push(Row::text("Atlas", "/atlas".into(), src));
            rows.push(Row::new("Lobby", "Use view", Field::SetView));
            if self.doc.map.preview.is_some() {
                rows.push(Row::new("Camera", "Recall", Field::RecallView));
                rows.push(Row::numeric(
                    "Orbit / s",
                    num("/preview/orbit", 0.),
                    "/preview/orbit".into(),
                    1.,
                ));
            }
        }
        let current = surfaces.iter().position(|s| s["material"] == *material);
        let editable = if self.doc.active().is_none() {
            self.logic
                .surface
                .filter(|i| *i < surfaces.len())
                .or(current)
        } else {
            current
        };
        if let Some(i) = editable {
            rows.push(Row::title("Shared surface"));
            if self.doc.active().is_none() {
                rows.push(Row::new(
                    "Profile",
                    surfaces[i]["material"].as_str().unwrap_or_default(),
                    Field::Surface(i),
                ));
            }
            rows.push(Row::text("Tag", format!("/surfaces/{i}/tag"), src));
            for (key, label, step) in [
                ("density", "Density", 25.),
                ("friction", "Friction", 1.),
                ("restitution", "Bounce", 1.),
                ("penetration", "Penetration", 5.),
                ("absorption", "Absorb", 1.),
                ("toughness", "Strength", 5.),
            ] {
                let path = format!("/surfaces/{i}/{key}");
                rows.push(Row::numeric(label, num(&path, 0.), path, step));
            }
        }
        if self.doc.active().is_none() {
            self.roster_rows(&mut rows);
        }
        rows
    }

    pub(super) fn modify(&mut self, idx: usize, dir: i32, typed: Option<&str>) -> Result<()> {
        let row = self
            .rows()
            .into_iter()
            .nth(idx)
            .context("Select a property")?;
        if typed.is_none() && dir == 0 && row.editable() {
            if row.automatic {
                let title = format!("{}   /   0 = Auto ({})", row.label, row.value);
                self.prompt(Some(idx), &title, "0".into());
            } else {
                self.prompt(Some(idx), row.label, row.value);
            }
            return Ok(());
        }
        if row.automatic && typed.is_some_and(|s| s.trim() == "0") {
            return Ok(());
        }
        let by = if dir == 0 { 1 } else { dir };
        let numeric = |step: f32| -> Result<f32> {
            let next = if let Some(value) = typed {
                value.trim().parse::<f32>()?
            } else {
                row.value.parse::<f32>()? + step * by as f32
            };
            ensure!(
                next.is_finite() && next.abs() <= 65536.,
                "Enter a value between -65536 and 65536"
            );
            Ok(next)
        };
        let grid = self.view.grid as f32;
        let active = || self.doc.active().context("Select an object");
        let (path, value) = match row.field {
            Field::Control(action) => return self.modify_gameplay(action, by),
            Field::Position(axis) => {
                let mut delta = [0.; 3];
                delta[axis] = numeric(if axis == 2 {
                    grid
                } else {
                    self.horizontal_grid() as f32
                })? - active()?.position(&self.doc.source)[axis];
                return self.doc.translate(delta);
            }
            Field::Size(axis) => {
                let id = active()?;
                let value = numeric(if axis == 2 {
                    grid.min(16.)
                } else {
                    self.horizontal_grid() as f32
                })?
                .round();
                return self
                    .doc
                    .edit("Resize", |src, _| resize(src, id, axis, value));
            }
            Field::Toggle(path) => {
                let on = self
                    .doc
                    .source
                    .pointer(&path)
                    .and_then(Value::as_bool)
                    .unwrap_or_else(|| path.ends_with("/cast_shadow"));
                (path, json!(!on))
            }
            Field::Walkable => return self.doc.toggle_floor(active()?),
            Field::Pulse(light) => {
                return self.doc.edit("Pulse", |level, _| {
                    let pulses = &mut level["interactions"]["pulses"];
                    if pulses.is_null() {
                        *pulses = json!([]);
                    }
                    let pulses = pulses.as_array_mut().context("Missing light pulse list")?;
                    if let Some(i) = pulses.iter().position(|p| p["light"] == light) {
                        pulses.remove(i);
                    } else {
                        pulses.push(json!({
                            "light": light, "period": bulanci_core::arena::HZ * 2,
                            "phase": 0, "minimum": 20
                        }));
                    }
                    Ok(())
                });
            }
            Field::SetView => {
                let c = self.view.camera;
                let z = c.center[2];
                let [x, y] = c.unproject(super::view::CENTER, z);
                let orbit = self.doc.map.preview.map_or(0., |p| p.orbit);
                let view = json!({
                    "center": [x,y,z], "pitch": c.pitch.to_degrees(),
                    "yaw": c.yaw.to_degrees(), "zoom": c.zoom.max(0.05), "orbit": orbit
                });
                ("/preview".into(), view)
            }
            Field::RecallView => {
                let v = self.doc.map.preview.context("Save a lobby camera first")?;
                self.view.camera.pitch = v.pitch.to_radians();
                self.view.camera.yaw = v.yaw.to_radians();
                self.view.focus(v.center, v.zoom);
                return Ok(());
            }
            Field::NativeSize => return self.replace_model(active()?, None),
            Field::Choice(path, choices) => {
                let current = self
                    .doc
                    .source
                    .pointer(&path)
                    .and_then(Value::as_str)
                    .unwrap_or_else(|| if path.ends_with("/fx") { "None" } else { "" })
                    .to_owned();
                let choice = step(&choices, &current, by)?;
                if let Some(id @ super::Id(Kind::Mesh, _)) = self.doc.active() {
                    if path.ends_with("/mesh") {
                        return self.replace_model(id, Some(choice));
                    }
                }
                (path, json!(choice))
            }
            Field::Rival(edit) => return self.edit_rival(edit, by),
            Field::Surface(i) => {
                let count = self.doc.full.surfaces.len();
                ensure!(count > 0, "No surface profiles");
                self.logic.surface = Some((i as i32 + by).rem_euclid(count as i32) as usize);
                return Ok(());
            }
            Field::Play => {
                self.mode = step(&Mode::ALL, &self.mode, by)?;
                return Ok(());
            }
            Field::Text(path) => (path, json!(typed.unwrap_or_default().trim())),
            Field::Time(path) => {
                let ms = if let Some(value) = typed {
                    value.trim().parse::<u32>()?
                } else {
                    row.value.parse::<u32>()?.saturating_add_signed(by)
                };
                (path, json!(ms))
            }
            Field::Mass(path) => {
                let grams = if let Some(value) = typed {
                    value.trim().parse::<u32>()?
                } else {
                    row.value.parse::<u32>()?.saturating_add_signed(by * 100)
                };
                (path, json!(grams))
            }
            Field::Number(path, n) => {
                let next = numeric(n)?;
                let value = if next.fract() == 0. {
                    json!(next as i32)
                } else {
                    json!(next)
                };
                (path, value)
            }
            Field::Angle(path) => (path, json!(numeric(15.)?.to_radians())),
            Field::Heading => return Ok(()),
        };
        self.doc.edit(row.label, |src, selected| {
            if let Some(&super::Id(Kind::Cutout, i)) = selected.last() {
                let before = src["cutouts"][i].clone();
                write(src, &path, value)?;
                super::cutout::reshape(&before, &mut src["cutouts"][i])
            } else {
                write(src, &path, value)
            }
        })?;
        if let Some(super::Id(Kind::Actor, i)) = self.doc.active() {
            if !self.doc.sliced {
                self.seek_actor(i);
            }
        }
        Ok(())
    }
}
