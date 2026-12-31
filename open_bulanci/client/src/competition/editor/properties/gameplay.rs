mod sound;
mod track;
use super::super::document::{index, vector, Id};
use super::*;
use bulanci_core::arena::interactions::Sentry;

pub(super) enum Control {
    Button(Press),
    Index(usize),
    Link(String, Kind, bool),
    Facing(String),
    Pause(usize),
    Variant,
    Sound(sound::Sound),
    Damage,
    Trigger,
}
pub(super) enum Press {
    Preview,
    Add,
    Remove,
    Expose,
    GoTo(Id),
    SelectSupports,
    ToggleBreak,
    InsertLane,
    AddExclusion,
    RemoveExclusion(usize),
    FitArea,
    FitMine,
    Pause(bool),
    Group,
    Ordered,
    NextLoop,
    Stage(bool),
}

const DIRECTIONS: [[i32; 3]; 4] = [[1, 0, 0], [0, 1, 0], [-1, 0, 0], [0, -1, 0]];
const HEADINGS: [&str; 4] = ["East", "South", "West", "North"];

fn direction(v: &Value) -> usize {
    let a = vector(v).map(|n| n as i32);
    DIRECTIONS.iter().position(|&d| d == a).unwrap_or_default()
}

fn row(label: &'static str, text: impl Into<String>, action: Control) -> Row {
    Row::new(label, text, Field::Control(action))
}

fn button(label: &'static str, text: &str, action: Press) -> Row {
    row(label, text, Control::Button(action))
}

impl Editor {
    pub(super) fn artwork_rows(&self, rows: &mut Vec<Row>, id: Id) -> bool {
        let map = &self.doc.full;
        let part = Some(id.1 as u16);
        let mut covered = map.brushes.iter().any(|b| b.part == part && b.replace);
        let mut link = |kind, index, label| {
            let item = Id(kind, index);
            rows.push(button(
                label,
                &item.name(&self.doc.source),
                Press::GoTo(item),
            ));
        };
        for (i, mesh) in map.scenery.iter().enumerate() {
            if mesh.part == part {
                link(Kind::Mesh, i, "Linked mesh");
                covered = true;
            }
        }
        for (i, sprite) in map.cutouts.iter().enumerate() {
            if sprite.part == part {
                link(Kind::Cutout, i, "Linked sprite");
                covered = true;
            }
        }
        for (i, clip) in map.interactions.animations.iter().enumerate() {
            if clip.part == part {
                link(Kind::Actor, i, "Linked clip");
                covered |= !clip.on_break || !clip.stages.is_empty();
            }
        }
        covered
    }

    pub(super) fn damage_rows(&self, rows: &mut Vec<Row>, id: Id) {
        let Some(part) = self.doc.full.parts.get(id.1) else {
            return;
        };
        let hp = part.hit_points(&self.doc.full);
        let count = self
            .doc
            .selected
            .iter()
            .filter(|id| id.0 == Kind::Part)
            .count();
        let text = if !self.logic.preview || self.logic.damage == 0 {
            if count > 1 {
                format!("{count} intact")
            } else {
                "Intact".into()
            }
        } else if self.logic.damage >= hp {
            if count > 1 {
                format!("{count} broken")
            } else {
                "Broken".into()
            }
        } else {
            format!("{} / {hp}", self.logic.damage)
        };
        rows.push(row("Preview", text, Control::Damage));
        if part.supports().len() > 1 {
            rows.push(button(
                "Supports",
                &format!("Select all ({})", part.supports().len()),
                Press::SelectSupports,
            ));
        }
        for (relation, linked) in [("Resting on", part.supports()), ("Carries", part.loads())] {
            for &index in linked {
                let other = Id(Kind::Part, usize::from(index));
                rows.push(button(
                    relation,
                    &other.name(&self.doc.source),
                    Press::GoTo(other),
                ));
            }
        }
        rows.push(button("Guard", "Add lane", Press::InsertLane));
        if let Some(i) = Kind::Sentry
            .list(&self.doc.source)
            .iter()
            .position(|s| index(&s["body"]) == Some(id.1))
        {
            rows.push(button(
                "Trigger",
                "Edit guard",
                Press::GoTo(Id(Kind::Sentry, i)),
            ));
        }
    }

    pub(super) fn gameplay_rows(&self, rows: &mut Vec<Row>, id: Id) {
        let src = &self.doc.source;
        let v = id.value(src);
        let b = id.bounds(src);
        let path = |key: &str| format!("{}/{}/{key}", id.0.path(), id.1);
        let num = |key: &str, label: &'static str, step: f32| {
            let p = path(key);
            Row::numeric(
                label,
                src.pointer(&p).and_then(Value::as_f64).unwrap_or_default() as f32,
                p,
                step,
            )
        };
        let triple = |key: &str, labels: [&'static str; 3]| {
            labels
                .into_iter()
                .enumerate()
                .map(|(i, label)| num(&format!("{key}/{i}"), label, 1.))
                .collect::<Vec<_>>()
        };
        let link = |key: &str, label: &'static str, kind: Kind, optional: bool| {
            let path = path(key);
            let name = src
                .pointer(&path)
                .and_then(index)
                .map_or_else(|| "None".into(), |i| format!("{} {}", kind.label(), i + 1));
            row(label, name, Control::Link(path, kind, optional))
        };
        let facing = |key: &str| {
            let p = path(key);
            let i = direction(src.pointer(&p).unwrap_or(&Value::Null));
            row("Facing", HEADINGS[i], Control::Facing(p))
        };
        let slot = |key: &str, label: &'static str| {
            let n = list(v, key).len();
            let at = self.logic.key % n.max(1);
            (
                at,
                row(label, format!("{} / {n}", at + 1), Control::Index(n)),
            )
        };
        if matches!(id.0, Kind::Zone | Kind::Portal | Kind::Pipe) {
            for (i, label) in ["Width", "Depth", "Height"].into_iter().enumerate() {
                rows.push(Row::new(label, number(b.hi[i] - b.lo[i]), Field::Size(i)));
            }
        }
        let preview = button(
            "Preview",
            if self.logic.preview { "Stop" } else { "Run" },
            Press::Preview,
        );
        match id.0 {
            Kind::Zone => {
                rows.push(Row::text("Callout", path("name"), src));
                rows.push(button("Bounds", "Fit floor", Press::FitArea));
            }
            Kind::Portal => {
                rows.extend(triple("landing", ["Land X", "Land Y", "Land Z"]));
                if list(v, "/exits").is_empty() {
                    rows.push(Row::title("Arrival only"));
                    rows.push(button("Link", "Add exit", Press::Add));
                    return;
                }
                let (i, key) = slot("/exits", "Exit");
                rows.push(key);
                rows.push(link(&format!("exits/{i}"), "Target", Kind::Portal, false));
                if let Some(i) = index(&v["exits"][i]) {
                    rows.push(button("View", "Go to", Press::GoTo(Id(Kind::Portal, i))));
                }
                rows.push(button("Link", "Add exit", Press::Add));
                rows.push(button("Unlink", "Remove", Press::Remove));
                rows.push(preview);
            }
            Kind::Pipe => {
                rows.extend(triple("exit", ["Exit X", "Exit Y", "Exit Z"]));
                rows.push(facing("facing"));
                rows.push(num("delay", "Ticks", 1.));
                rows.push(link("outlet", "Outlet", Kind::Pipe, false));
                if let Some(i) = index(&v["outlet"]) {
                    rows.push(button("View", "Go to", Press::GoTo(Id(Kind::Pipe, i))));
                }
                rows.push(preview);
                self.sound_rows(rows, id);
            }
            Kind::Flow => {
                rows.push(num("radius", "Radius", 1.));
                let (i, key) = slot("/path", "Point");
                rows.push(key);
                rows.extend(triple(
                    &format!("path/{i}"),
                    ["Point X", "Point Y", "Point Z"],
                ));
                rows.push(button("Split", "Add point", Press::Add));
                rows.push(button("Delete", "Cut point", Press::Remove));
                rows.push(preview);
            }
            Kind::Sentry => {
                let (i, key) = slot("/lanes", "Lane");
                rows.push(key);
                rows.push(preview);
                rows.push(link("body", "Body", Kind::Part, false));
                rows.push(Row::choice(
                    "Weapon",
                    path("weapon"),
                    src,
                    names(["Pistol", "Shotgun"]),
                ));

                for (key, label) in [
                    ("windup", "Windup"),
                    ("duration", "Duration"),
                    ("interval", "Cooldown"),
                ] {
                    rows.push(num(key, label, 1.));
                }
                let exposed = v["exposure"].is_array();
                rows.push(button(
                    "Exposed",
                    if exposed { "Window" } else { "Always" },
                    Press::Expose,
                ));
                if exposed {
                    rows.push(num("exposure/0", "From", 1.));
                    rows.push(num("exposure/1", "Until", 1.));
                    rows.push(link("shield", "Shield", Kind::Part, true));
                    rows.push(Row::toggle(
                        "Retreat",
                        v["retreat_if_empty"] == true,
                        Field::Toggle(path("retreat_if_empty")),
                    ));
                }
                let lane = format!("lanes/{i}");
                rows.push(Row::title("Trigger volume"));
                rows.push(facing(&format!("{lane}/facing")));
                rows.extend(triple(
                    &format!("{lane}/muzzle"),
                    ["Muzzle X", "Muzzle Y", "Muzzle Z"],
                ));
                rows.extend(triple(&format!("{lane}/min"), ["Min X", "Min Y", "Min Z"]));
                rows.extend(triple(&format!("{lane}/max"), ["Max X", "Max Y", "Max Z"]));
                rows.push(button("Expand", "Add lane", Press::InsertLane));
                rows.push(button("Delete", "Cut lane", Press::Remove));
                rows.push(Row::title("Hold fire"));
                rows.push(Row::toggle(
                    "If flanked",
                    v["crossfire_lockout"] == true,
                    Field::Toggle(path("crossfire_lockout")),
                ));
                let zones = list(v, "/exclusions");
                if zones.len() < Sentry::MAX_EXCLUSIONS {
                    rows.push(button("Add zone", "Around body", Press::AddExclusion));
                }
                for n in 0..zones.len() {
                    let zone = format!("exclusions/{n}");
                    rows.push(button(
                        "Remove",
                        &format!("Zone {}", n + 1),
                        Press::RemoveExclusion(n),
                    ));
                    rows.extend(triple(
                        &format!("{zone}/min"),
                        ["From X", "From Y", "From Z"],
                    ));
                    rows.extend(triple(&format!("{zone}/max"), ["To X", "To Y", "To Z"]));
                }
            }
            Kind::Mine => {
                rows.push(preview);
                rows.push(Row::title("Proximity trigger"));
                rows.push(button("Floor", "Fit floor", Press::FitMine));
            }
            Kind::Vampire => {
                rows.push(preview);
                rows.push(row("Pose", HEADINGS[self.logic.key % 4], Control::Index(4)));
                rows.push(Row::title("All vampires"));
                let nest = &src["interactions"]["vampires"];
                for (field, label) in [("speed", "Speed"), ("limit", "Max alive")] {
                    rows.push(Row::numeric(
                        label,
                        nest[field].as_f64().unwrap_or_default() as f32,
                        format!("/interactions/vampires/{field}"),
                        1.,
                    ));
                }
                let sheets = self
                    .images
                    .iter()
                    .copied()
                    .filter(|p| super::super::interactions::vampire_atlas(p));
                rows.push(Row::choice(
                    "Sheet",
                    "/interactions/vampires/texture".into(),
                    src,
                    names(sheets),
                ));
            }
            Kind::Actor => {
                rows.push(preview);
                rows.push(num("scale", "Scale", 50.));
                let (i, key) = slot("/frames", "Frame");
                rows.push(key);
                let cel = format!("frames/{i}");
                let [time, left, top, offset] = if v["frames"][i].is_array() {
                    ["0", "1", "2", "3"]
                } else {
                    ["end_ms", "left", "top", "offset"]
                };
                let time_path = path(&format!("{cel}/{time}"));
                rows.push(Row::new(
                    "End ms",
                    src.pointer(&time_path)
                        .and_then(index)
                        .unwrap_or_default()
                        .to_string(),
                    Field::Time(time_path),
                ));
                for (field, label) in [(left, "Left"), (top, "Top")] {
                    rows.push(num(&format!("{cel}/{field}"), label, 1.));
                }
                rows.extend(triple(
                    &format!("{cel}/{offset}"),
                    ["Offset X", "Offset Y", "Offset Z"],
                ));

                rows.push(button("Insert", "Add frame", Press::Add));
                rows.push(button("Remove", "Cut frame", Press::Remove));
                let clip = &self.doc.full.interactions.animations[id.1];
                rows.push(link("part", "Bound to", Kind::Part, !clip.on_break));
                if v["part"].is_number() && list(v, "/stages").is_empty() {
                    rows.push(button(
                        "On break",
                        if clip.on_break { "Yes" } else { "No" },
                        Press::ToggleBreak,
                    ));
                }
                if clip.on_break {
                    rows.push(Row::toggle(
                        "Hold last",
                        clip.hold_last,
                        Field::Toggle(path("hold_last")),
                    ));
                }
                if list(v, "/stages").is_empty() {
                    let text = match (index(&v["trigger"][0]), index(&v["trigger"][1])) {
                        (Some(a), Some(b)) => format!("{} / {}", a + 1, b + 1),
                        _ => "None".to_owned(),
                    };
                    rows.push(row("Guard", text, Control::Trigger));
                }
                if clip.trigger.is_none() && clip.on_break {
                    rows.push(Row::title("Damage poses"));
                    if i > 0 && i < clip.stages.len() {
                        rows.push(num(&format!("stages/{i}"), "At damage", 1.));
                    }
                    rows.push(button("Stage", "Add pose", Press::Stage(true)));
                    if !clip.stages.is_empty() {
                        rows.push(button("Reduce", "Cut pose", Press::Stage(false)));
                    }
                } else if clip.trigger.is_none() && clip.variants.is_empty() {
                    rows.push(Row::title("Idle delays"));
                    let count = clip.pauses_ms.len();
                    if count > 0 {
                        let i = self.logic.pause % count;
                        rows.push(row(
                            "Delay",
                            format!("{} / {count}", i + 1),
                            Control::Pause(count),
                        ));
                        rows.push(Row::new(
                            "Pause ms",
                            clip.pauses_ms[i].to_string(),
                            Field::Time(path(&format!("pauses_ms/{i}"))),
                        ));
                        rows.push(button("Reduce", "Cut delay", Press::Pause(false)));
                    }
                    rows.push(button("Wait", "Add delay", Press::Pause(true)));
                }
                self.group_rows(rows, id);
                rows.push(Row::title("Source image"));
                let fits = super::super::interactions::actor_atlas(
                    &self.doc.full.interactions.animations[id.1],
                );
                rows.push(Row::choice(
                    "Sheet",
                    path("texture"),
                    src,
                    names(self.images.iter().copied().filter(|path| fits(path))),
                ));
                rows.push(num("width", "Width", 1.));
                rows.push(num("height", "Height", 1.));
                self.sound_rows(rows, id);
            }
            _ => {}
        }
    }

    pub(super) fn modify_gameplay(&mut self, action: Control, by: i32) -> Result<()> {
        let id = self.doc.active().context("Select an item")?;
        let key = self.logic.key;
        let v = id.value(&self.doc.source);
        match action {
            Control::Sound(field) => self.change_sound(id, field, by)?,
            Control::Button(Press::GoTo(target)) => self.reveal(target)?,
            Control::Button(Press::SelectSupports) => {
                if self.doc.sliced {
                    self.doc.change_layer(0, true)?;
                }
                self.doc.selected = self.doc.full.parts[id.1]
                    .supports()
                    .iter()
                    .map(|&i| Id(Kind::Part, usize::from(i)))
                    .collect();
                self.reset();
                self.view.frame_selection(&self.doc);
            }
            Control::Button(Press::InsertLane) => self.logic_tool(Kind::Sentry)?,
            Control::Button(Press::AddExclusion) => {
                let map = &self.doc.full;
                let body = &map.parts[usize::from(map.interactions.sentries[id.1].body)];
                let zone = json!({
                    "min":[(body.min.x-32).max(0),(body.min.y-32).max(0),body.min.z],
                    "max":[(body.max.x+32).min(map.width),(body.max.y+32).min(map.height),body.max.z]
                });
                self.doc.edit("Add hold-fire zone", |src, _| {
                    let entry = &mut id.0.items(src)?[id.1]["exclusions"];
                    if entry.is_null() {
                        *entry = json!([]);
                    }
                    let zones = entry.as_array_mut().context("Missing hold-fire zones")?;
                    ensure!(
                        zones.len() < Sentry::MAX_EXCLUSIONS,
                        "Too many hold-fire zones"
                    );
                    zones.push(zone);
                    Ok(())
                })?;
            }
            Control::Button(Press::Preview) => {
                ensure!(
                    !self.doc.sliced,
                    "Switch to all floors for trigger previews"
                );
                self.logic.preview = !self.logic.preview;
                self.running = self.logic.preview;
                self.timeline = 0.;
                if id.0 == Kind::Actor && self.logic.preview {
                    self.logic.damage = u16::MAX;
                    self.timeline = self.actor_tick(id.1, 0);
                    self.sync_actor();
                }
            }
            Control::Index(count) => {
                ensure!(count > 0, "Nothing to select");
                self.logic.key = (key as i32 + by).rem_euclid(count as i32) as usize;

                if id.0 == Kind::Actor {
                    ensure!(
                        !self.doc.sliced,
                        "Switch to all floors for animation previews"
                    );
                    self.seek_actor(id.1);
                }
            }
            Control::Variant => self.select_variant(id, by)?,
            Control::Button(action @ (Press::Group | Press::Ordered | Press::NextLoop)) => {
                self.change_groups(id, action)?
            }
            Control::Button(action @ (Press::Add | Press::Remove)) if id.0 == Kind::Actor => {
                self.splice_frame(id, matches!(action, Press::Add))?;
            }
            Control::Pause(count) => {
                self.logic.pause = (self.logic.pause as i32 + by).rem_euclid(count as i32) as usize;
                self.seek_actor(id.1);
            }
            Control::Button(Press::Pause(add)) => {
                let mut delays = self.doc.full.interactions.animations[id.1]
                    .pauses_ms
                    .clone();
                let mut pause = self.logic.pause % delays.len().max(1);
                if add {
                    ensure!(delays.len() < 64, "At most 64 delays");
                    pause = delays.len();
                    delays.push(1000);
                } else {
                    ensure!(!delays.is_empty(), "No idle delay");
                    delays.remove(pause);
                    pause = pause.min(delays.len().saturating_sub(1));
                }
                self.doc.edit("Idle delay", |src, _| {
                    id.0.items(src)?[id.1]["pauses_ms"] = json!(delays);
                    Ok(())
                })?;
                self.logic.pause = pause;
                self.seek_actor(id.1);
            }
            Control::Button(Press::Stage(add)) => {
                let clip = &self.doc.full.interactions.animations[id.1];
                let part = clip.part.context("Bind a breakable first")?;
                let hp = self.doc.full.parts[usize::from(part)].hit_points(&self.doc.full);
                let mut stages = clip.stages.clone();
                if add {
                    ensure!(
                        stages.len() + 1 < clip.frames.len(),
                        "Keep one frame for the break"
                    );
                    let next = if let Some(&prev) = stages.last() {
                        ensure!(hp - prev > 1, "Reduce the previous threshold first");
                        prev + (hp - prev) / 2
                    } else {
                        0
                    };
                    stages.push(next);
                } else {
                    stages.pop();
                }
                self.doc.edit("Damage pose", |src, _| {
                    id.0.items(src)?[id.1]["stages"] = json!(stages);
                    Ok(())
                })?;
                self.logic.key = stages.len().saturating_sub(1);
                self.seek_actor(id.1);
            }
            Control::Damage => {
                ensure!(!self.doc.sliced, "Switch to all floors for damage previews");
                let map = &self.doc.full;
                let hp = map
                    .parts
                    .get(id.1)
                    .context("Switch to all floors")?
                    .hit_points(map);
                let mut choices = vec![0, hp];
                for a in map
                    .interactions
                    .animations
                    .iter()
                    .filter(|a| a.part == Some(id.1 as u16))
                {
                    choices.extend_from_slice(&a.stages);
                }
                choices.sort_unstable();
                choices.dedup();
                self.logic.damage = step(&choices, &self.logic.damage, by)?;
                self.logic.preview = self.logic.damage > 0;
                self.timeline = 0.;
                self.running = self.logic.preview;
            }
            Control::Link(path, kind, optional) => {
                let mut options = Vec::new();
                if optional {
                    options.push(Value::Null);
                }
                let map = &self.doc.full;
                let threshold = if id.0 == Kind::Actor {
                    map.interactions.animations[id.1].stages.last()
                } else {
                    None
                };
                for i in 0..kind.list(&self.doc.source).len() {
                    if kind == Kind::Portal && i == id.1
                        || path.ends_with("shield") && v["body"] == i
                        || path.ends_with("body") && v["shield"] == i
                        || threshold.is_some_and(|&amount| map.parts[i].hit_points(map) <= amount)
                    {
                        continue;
                    }
                    options.push(json!(i));
                }
                let current = self.doc.source.pointer(&path).unwrap_or(&Value::Null);
                let target = step(&options, current, by)?;
                self.doc.edit("Link", |src, _| {
                    if id.0 == Kind::Actor && target.is_null() {
                        let clip = &mut id.0.items(src)?[id.1];
                        if let Some(cues) = clip.get_mut("cues").and_then(Value::as_object_mut) {
                            cues.remove("hit");
                            cues.remove("broken");
                        }
                    }
                    write(src, &path, target)
                })?;
                if id.0 == Kind::Actor && !self.doc.sliced {
                    self.seek_actor(id.1);
                }
            }
            Control::Facing(path) => {
                let dir = direction(
                    self.doc
                        .source
                        .pointer(&path)
                        .context("Missing direction")?,
                );
                let value = DIRECTIONS[(dir as i32 + by).rem_euclid(4) as usize];
                self.doc
                    .edit("Facing", |src, _| write(src, &path, json!(value)))?;
            }

            Control::Trigger => {
                let mut options = vec![Value::Null];
                for (i, sentry) in Kind::Sentry.list(&self.doc.source).iter().enumerate() {
                    for lane in 0..list(sentry, "/lanes").len() {
                        options.push(json!([i, lane]));
                    }
                }
                let target = step(&options, &v["trigger"], by)?;
                self.doc.edit("Guard trigger", |src, _| {
                    let actor = &mut id.0.items(src)?[id.1];
                    if !target.is_null() {
                        actor["pauses_ms"] = json!([]);
                        actor["variants"] = json!([]);
                    } else if let Some(cues) = actor.get_mut("cues").and_then(Value::as_object_mut)
                    {
                        cues.remove("shot");
                    }
                    actor["trigger"] = target;
                    Ok(())
                })?;
                if !self.doc.sliced {
                    self.seek_actor(id.1);
                }
            }
            Control::Button(Press::FitMine) => {
                let origin = id.position(&self.doc.source);
                let floor = self.doc.landing(origin, None, false)?;
                self.doc.translate([
                    floor.x as f32 - origin[0],
                    floor.y as f32 - origin[1],
                    floor.z as f32 - origin[2],
                ])?;
            }
            Control::Button(Press::FitArea) => {
                let [x, y, _] = id
                    .bounds(&self.doc.source)
                    .center()
                    .map(|n| n.round() as i32);
                let z = id.position(&self.doc.source)[2] as i32;
                let plane = *self
                    .doc
                    .planes()?
                    .iter()
                    .filter(|p| x >= p.min[0] && x < p.max[0] && y >= p.min[1] && y < p.max[1])
                    .min_by_key(|p| {
                        (p.solid
                            .and_then(|i| self.doc.full.solids.get(i as usize))
                            .map_or(0, |s| s.top(x, y))
                            - z)
                            .abs()
                    })
                    .context("Center this area over a reachable floor")?;
                self.doc.edit("Fit floor", |src, _| {
                    let zone = &mut id.0.items(src)?[id.1];
                    for i in 0..2 {
                        zone["min"][i] = json!(plane.min[i]);
                        zone["max"][i] = json!(plane.max[i]);
                    }
                    Ok(())
                })?;
            }
            Control::Button(press) => {
                let mut selected = key;
                self.doc.edit("Interaction", |src, _| {
                    change(src, id, &mut selected, press)
                })?;
                self.logic.key = selected;
                if id.0 == Kind::Actor && !self.doc.sliced {
                    self.seek_actor(id.1);
                }
            }
        }
        Ok(())
    }
}

fn change(src: &mut Value, id: Id, key: &mut usize, action: Press) -> Result<()> {
    let count = id.0.list(src).len();
    let v = &mut id.0.items(src)?[id.1];

    match action {
        Press::RemoveExclusion(n) => {
            let zones = v["exclusions"]
                .as_array_mut()
                .context("Missing hold-fire zones")?;
            ensure!(n < zones.len(), "Missing hold-fire zone");
            zones.remove(n);
        }
        Press::ToggleBreak => {
            let broken = v["on_break"] != true;
            v["on_break"] = json!(broken);
            if broken {
                v["pauses_ms"] = json!([]);
                v["variants"] = json!([]);
            } else {
                v["hold_last"] = json!(false);
            }
        }
        Press::Expose => {
            if v["exposure"].is_array() {
                v["retreat_if_empty"] = json!(false);
                v["shield"] = Value::Null;
                v["exposure"] = Value::Null;
            } else {
                v["exposure"] = json!([v["windup"], v["duration"]]);
            }
        }
        Press::Add | Press::Remove => {
            let field = match id.0 {
                Kind::Flow => "path",
                Kind::Portal => "exits",
                Kind::Sentry => "lanes",
                _ => anyhow::bail!("Select an interaction"),
            };
            let seq = v[field].as_array_mut().context("Missing keys")?;
            let n = seq.len();
            let at = *key % n.max(1);
            if matches!(action, Press::Remove) {
                let min = match id.0 {
                    Kind::Flow => 2,
                    Kind::Portal => 0,
                    _ => 1,
                };
                ensure!(n > min, "Keep at least {min} entries");
                seq.remove(at);
                *key = at.min(seq.len().saturating_sub(1));
                if id.0 == Kind::Sentry {
                    Kind::Actor.items(src)?.retain_mut(|clip| {
                        if index(&clip["trigger"][0]) != Some(id.1) {
                            return true;
                        }
                        let Some(i) = index(&clip["trigger"][1]) else {
                            return true;
                        };
                        if i > at {
                            clip["trigger"][1] = json!(i - 1);
                        }
                        i != at
                    });
                }
            } else {
                match id.0 {
                    Kind::Portal => {
                        let next = (0..count)
                            .find(|&n| n != id.1 && !seq.iter().any(|v| index(v) == Some(n)))
                            .context("All other portals already linked")?;
                        seq.push(json!(next));
                        *key = n;
                    }

                    Kind::Flow => {
                        let a = at.min(n - 2);
                        let (p, q) = (vector(&seq[a]), vector(&seq[a + 1]));
                        let mid: [i32; 3] =
                            std::array::from_fn(|i| ((p[i] + q[i]) * 0.5).round() as i32);
                        seq.insert(a + 1, json!(mid));
                        *key = a + 1;
                    }
                    _ => anyhow::bail!("Choose a path or actor"),
                }
            }
        }
        _ => anyhow::bail!("Unsupported field"),
    }
    Ok(())
}
