use super::view::{Bounds, Vec3};
use anyhow::{ensure, Context, Result};
use bulanci_core::arena::{map::Map, scenery};
use serde_json::{json, Value};
use std::collections::VecDeque;
use std::sync::Arc;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Kind {
    Solid,
    Part,
    Mesh,
    Cutout,
    Light,
    Prop,
    Site,
    Flag,
    Blue,
    Red,
    Loot,
    Drop,
}

impl Kind {
    pub const ALL: [Self; 12] = [
        Self::Solid,
        Self::Part,
        Self::Mesh,
        Self::Cutout,
        Self::Light,
        Self::Prop,
        Self::Site,
        Self::Flag,
        Self::Blue,
        Self::Red,
        Self::Loot,
        Self::Drop,
    ];

    pub fn path(self) -> &'static str {
        match self {
            Self::Solid => "/solids",
            Self::Mesh => "/scenery",
            Self::Cutout => "/cutouts",
            Self::Prop => "/props",
            Self::Light => "/lights",
            Self::Part => "/parts",
            Self::Site => "/sites",
            Self::Flag => "/flags",
            Self::Blue => "/spawns/0",
            Self::Red => "/spawns/1",
            Self::Drop => "/drops",
            Self::Loot => "/loot",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Solid => "Brush",
            Self::Mesh => "Mesh",
            Self::Cutout => "Sprite",
            Self::Prop => "Decoration",
            Self::Light => "Light",
            Self::Part => "Breakable",
            Self::Site => "Bomb site",
            Self::Flag => "Flag",
            Self::Blue => "Blue spawn",
            Self::Red => "Red spawn",
            Self::Drop => "Landing",
            Self::Loot => "Supply",
        }
    }

    pub fn fixed(self) -> bool {
        matches!(
            self,
            Self::Site | Self::Flag | Self::Blue | Self::Red | Self::Drop
        )
    }

    pub fn location(self) -> &'static str {
        match self {
            Self::Mesh | Self::Cutout => "/origin",
            Self::Part => "/min",
            Self::Prop | Self::Light | Self::Solid => "/0",
            _ => "",
        }
    }

    pub fn list(self, level: &Value) -> &[Value] {
        list(level, self.path())
    }

    fn items(self, level: &mut Value) -> Result<&mut Vec<Value>> {
        level
            .pointer_mut(self.path())
            .and_then(Value::as_array_mut)
            .with_context(|| format!("Missing {}", self.path()))
    }

    pub fn bind(self) -> Option<&'static str> {
        match self {
            Self::Solid => Some("solid"),
            Self::Light => Some("light"),
            Self::Part => Some("part"),
            _ => None,
        }
    }
}

pub(super) fn list<'a>(source: &'a Value, path: &str) -> &'a [Value] {
    source
        .pointer(path)
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or_default()
}

pub(super) fn vector(v: &Value) -> Vec3 {
    std::array::from_fn(|i| v[i].as_f64().unwrap_or_default() as f32)
}

fn index(v: &Value) -> Option<usize> {
    v.as_u64().and_then(|n| n.try_into().ok())
}

pub(super) fn solid_height(v: &Value) -> i32 {
    v[1][2].as_i64().unwrap_or_default() as i32
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) struct Id(pub Kind, pub usize);

impl Id {
    pub fn name(self, source: &Value) -> String {
        let v = self.value(source);
        let id = self.1 + 1;
        match self.0 {
            Kind::Site => format!("Site {}", if self.1 == 0 { "A" } else { "B" }),
            Kind::Flag => format!("{} flag", if self.1 == 0 { "Blue" } else { "Red" }),
            Kind::Mesh => format!("{}  {id}", v["mesh"].as_str().unwrap_or("Mesh")),
            Kind::Solid => format!(
                "{} {}  {id}",
                v[3].as_str().unwrap_or(""),
                if v[2] == "Flat" { "block" } else { "ramp" }
            ),
            Kind::Prop => format!("{}  {id}", v[1].as_str().unwrap_or("Prop")),
            Kind::Part => format!("{}  {id}", v["tag"].as_str().unwrap_or("Breakable")),
            kind => format!("{}  {id}", kind.label()),
        }
    }

    pub fn value(self, source: &Value) -> &Value {
        &self.0.list(source)[self.1]
    }

    pub fn position(self, source: &Value) -> Vec3 {
        self.value(source)
            .pointer(self.0.location())
            .map(vector)
            .unwrap_or_default()
    }

    pub fn walkable(self, source: &Value) -> bool {
        self.0 == Kind::Solid
            && list(source, "/walkable")
                .iter()
                .any(|id| index(id) == Some(self.1))
    }

    pub fn owner(self, source: &Value) -> Option<Id> {
        if !matches!(self.0, Kind::Mesh | Kind::Cutout) {
            return None;
        }
        let v = self.value(source);
        [Kind::Solid, Kind::Light, Kind::Part]
            .into_iter()
            .find_map(|kind| {
                let at = binding(v, kind.bind()?)?;
                (at < kind.list(source).len()).then_some(Id(kind, at))
            })
    }

    pub fn bounds(self, source: &Value) -> Bounds {
        let v = self.value(source);
        let p = self.position(source);
        let mut b = Bounds::point(p);
        match self.0 {
            Kind::Solid => {
                b.hi = vector(&v[1]);
                b.ramp = match v[2].as_str() {
                    Some("East") => Some((0, true)),
                    Some("West") => Some((0, false)),
                    Some("South") => Some((1, true)),
                    Some("North") => Some((1, false)),
                    _ => None,
                };
            }
            Kind::Part => b.hi = vector(&v["max"]),
            Kind::Mesh => {
                let (lo, hi) = scenery::bounds(v["mesh"].as_str().unwrap_or_default())
                    .unwrap_or(([-0.5, -0.5, 0.], [0.5, 0.5, 1.]));
                let size = v.get("size").map(vector).unwrap_or([1.; 3]);
                b.pivot = p;
                b.yaw = v["yaw"].as_f64().unwrap_or_default() as f32;
                b.lo = std::array::from_fn(|i| p[i] + (lo[i] * size[i]).min(hi[i] * size[i]));
                b.hi = std::array::from_fn(|i| p[i] + (lo[i] * size[i]).max(hi[i] * size[i]));
            }
            Kind::Cutout => {
                let [w, h, _] = vector(&v["size"]);
                b.pivot = p;
                b.yaw = v["yaw"].as_f64().unwrap_or_default() as f32;
                b.tilt = v["tilt"].as_f64().unwrap_or_default() as f32;
                b.lo = [p[0] - w * 0.5, p[1] - 1., p[2]];
                b.hi = [p[0] + w * 0.5, p[1] + 1., p[2] + h];
            }
            Kind::Prop => {
                let side = v[2].as_f64().unwrap_or(32.) as f32;
                b.lo = [p[0] - side * 0.5, p[1] - side * 0.5, p[2]];
                b.hi = [p[0] + side * 0.5, p[1] + side * 0.5, p[2] + side];
            }
            _ => {}
        }
        b
    }

    fn remove(self, level: &mut Value) -> Result<()> {
        ensure!(!self.0.fixed(), "This marker is required. Move it instead.");
        self.0.items(level)?.remove(self.1);
        if let Some(key) = self.0.bind() {
            remap_art(level, key, |v| reindex(v, self.1));
            if self.0 == Kind::Solid {
                if let Some(ids) = level["walkable"].as_array_mut() {
                    ids.retain_mut(|v| reindex(v, self.1));
                }
            }
        }
        Ok(())
    }

    fn translate(self, level: &mut Value, delta: Vec3) -> Result<()> {
        let v = &mut self.0.items(level)?[self.1];
        if matches!(self.0, Kind::Mesh | Kind::Cutout) {
            shift(&mut v["origin"], delta, true);
        } else {
            shift(
                v.pointer_mut(self.0.location())
                    .context("Missing coordinates")?,
                delta,
                false,
            );
            match self.0 {
                Kind::Solid => shift(&mut v[1], delta, false),
                Kind::Part => shift(&mut v["max"], delta, false),
                _ => {}
            }
        }
        if let Some(key) = self.0.bind() {
            for path in ["scenery", "cutouts", "brushes"] {
                if let Some(meshes) = level[path].as_array_mut() {
                    for mesh in meshes
                        .iter_mut()
                        .filter(|m| binding(m, key) == Some(self.1))
                    {
                        for_point(mesh, |p| shift(p, delta, true));
                    }
                }
            }
        }
        Ok(())
    }

    fn duplicate(self, level: &mut Value) -> Result<Self> {
        ensure!(!self.0.fixed(), "This marker is required once per slot");
        let v = self.value(level).clone();
        let other = insert(level, self.0, v)?;
        if self.walkable(level) {
            level["walkable"]
                .as_array_mut()
                .unwrap()
                .push(json!(other.1));
        }
        if let Some(key) = self.0.bind() {
            for path in ["scenery", "cutouts", "brushes"] {
                if let Some(meshes) = level[path].as_array_mut() {
                    for i in 0..meshes.len() {
                        if binding(&meshes[i], key) == Some(self.1) {
                            let mut copy = meshes[i].clone();
                            unbind(&mut copy);
                            copy[key] = json!(other.1);
                            meshes.push(copy);
                        }
                    }
                }
            }
        }
        Ok(other)
    }
}

fn binding(v: &Value, key: &str) -> Option<usize> {
    index(&v[key]).or_else(|| {
        if key == "solid" {
            index(&v["solids"][0])
        } else {
            None
        }
    })
}

pub(super) fn unbind(v: &mut Value) {
    if let Some(fields) = v.as_object_mut() {
        for key in ["solid", "light", "part", "solids", "replace"] {
            fields.remove(key);
        }
    }
}

fn remap_art(level: &mut Value, key: &str, remap: impl Fn(&mut Value) -> bool + Copy) {
    for path in ["scenery", "cutouts", "brushes"] {
        if let Some(rows) = level[path].as_array_mut() {
            rows.retain_mut(|m| {
                let linked = binding(m, key).is_some();
                if let Some(entry) = m.get_mut(key) {
                    if !remap(entry) {
                        *entry = Value::Null;
                    }
                }
                if key == "solid" {
                    if let Some(ids) = m.get_mut("solids").and_then(Value::as_array_mut) {
                        ids.retain_mut(remap);
                    }
                }
                !linked || binding(m, key).is_some()
            });
        }
    }
}

fn for_point(art: &mut Value, mut f: impl FnMut(&mut Value)) {
    for k in ["origin", "lo", "hi"] {
        if let Some(p) = art.get_mut(k) {
            f(p);
        }
    }
    if let Some(points) = art.get_mut("points").and_then(Value::as_array_mut) {
        for p in points {
            f(p);
        }
    }
}

pub(super) fn resize(level: &mut Value, id: Id, axis: usize, extent: f32) -> Result<()> {
    ensure!(
        extent > 0. && extent <= 65536.,
        "Enter a positive size up to 65536"
    );
    let b = id.bounds(level);
    let at = b.lo[axis];
    let factor = extent / (b.hi[axis] - at);
    let target = &mut id.0.items(level)?[id.1];
    let end = if id.0 == Kind::Part {
        &mut target["max"]
    } else {
        &mut target[1]
    };
    end[axis] = json!((at + extent).round() as i32);
    let key = id.0.bind().context("No block selected")?;
    for path in ["scenery", "cutouts", "brushes"] {
        if let Some(rows) = level[path].as_array_mut() {
            for row in rows.iter_mut().filter(|m| binding(m, key) == Some(id.1)) {
                for_point(row, |p| {
                    p[axis] = json!(at + (vector(p)[axis] - at) * factor);
                });
                if let Some(size) = row.get_mut("size") {
                    let i = if path == "cutouts" {
                        if axis == 1 {
                            continue;
                        }
                        usize::from(axis == 2)
                    } else {
                        axis
                    };
                    size[i] = json!(vector(size)[i] * factor);
                }
            }
        }
    }
    Ok(())
}

fn shift(value: &mut Value, delta: Vec3, fractional: bool) {
    let pos = vector(value);
    for i in 0..3 {
        if delta[i] != 0. {
            let at = pos[i] + delta[i];
            value[i] = if fractional {
                json!(at)
            } else {
                json!(at.round() as i32)
            };
        }
    }
}

fn reindex(v: &mut Value, removed: usize) -> bool {
    if let Some(i) = index(v) {
        if i == removed {
            return false;
        }
        if i > removed {
            *v = json!(i - 1);
        }
    }
    true
}

pub(super) fn insert(source: &mut Value, kind: Kind, value: Value) -> Result<Id> {
    let list = kind.items(source)?;
    let id = Id(kind, list.len());
    list.push(value);
    Ok(id)
}

fn roots(level: &Value, selected: &[Id]) -> Vec<Id> {
    selected
        .iter()
        .copied()
        .filter(|id| {
            !id.owner(level)
                .is_some_and(|parent| selected.contains(&parent))
        })
        .collect()
}

fn visible_source(level: &Value, ceiling: i32) -> Value {
    let mut cut = level.clone();
    for kind in [
        Kind::Solid,
        Kind::Light,
        Kind::Part,
        Kind::Prop,
        Kind::Mesh,
        Kind::Cutout,
    ] {
        let mut remap = Vec::new();
        let mut next = 0usize;
        let Ok(items) = kind.items(&mut cut) else {
            continue;
        };
        items.retain(|v| {
            let pos = v.pointer(kind.location()).map(vector).unwrap_or_default();
            let show = pos[2] < ceiling as f32;
            remap.push(show.then_some(next));
            if show {
                next += 1;
            }
            show
        });
        if let Some(key) = kind.bind() {
            let replace = |v: &mut Value| {
                let Some(old) = index(v) else {
                    return true;
                };
                if let Some(Some(n)) = remap.get(old) {
                    *v = json!(n);
                    true
                } else {
                    false
                }
            };
            remap_art(&mut cut, key, replace);
            if kind == Kind::Solid {
                if let Some(ids) = cut["walkable"].as_array_mut() {
                    ids.retain_mut(replace);
                }
            }
        }
    }
    cut
}

const MAX_HISTORY: usize = 32 * 1024 * 1024;

struct Step {
    label: &'static str,
    source: Vec<u8>,
    selected: Vec<Id>,
}

#[derive(Default)]
struct History {
    steps: VecDeque<Step>,
    bytes: usize,
}

impl History {
    fn push(&mut self, step: Step) {
        self.bytes += step.source.len();
        self.steps.push_back(step);
        while self.bytes > MAX_HISTORY && self.steps.len() > 1 {
            self.bytes -= self.steps.pop_front().unwrap().source.len();
        }
    }

    fn pop(&mut self) -> Option<Step> {
        let step = self.steps.pop_back()?;
        self.bytes -= step.source.len();
        Some(step)
    }
}

pub(super) struct Document {
    pub source: Value,
    pub selected: Vec<Id>,
    pub map: Arc<Map>,
    pub marks: Vec<(Id, Bounds)>,
    pub revision: u64,
    pub layers: Vec<i32>,
    pub floor: i32,
    pub sliced: bool,
    pub dirty: bool,
    saved: Vec<u8>,
    past: History,
    future: History,
}

fn check_source(level: &Value) -> Result<()> {
    for k in [Kind::Solid, Kind::Part] {
        for (i, _) in k.list(level).iter().enumerate() {
            let b = Id(k, i).bounds(level);
            ensure!(
                (0..3).all(|a| b.lo[a] < b.hi[a]),
                "{} {} needs a positive size",
                k.label(),
                i + 1
            );
        }
    }
    ensure!(
        Kind::Light.list(level).len() <= 64,
        "A map can have up to 64 lights"
    );
    Ok(())
}

fn heights(source: &Value) -> Vec<i32> {
    let mut floors = vec![0];
    for id in list(source, "/walkable").iter().filter_map(index) {
        if let Some(solid) = Kind::Solid.list(source).get(id) {
            floors.push(solid_height(solid));
        }
    }
    floors.sort_unstable();
    floors.dedup();
    floors
}

fn next_revision() -> u64 {
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
    NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
}

impl Document {
    pub fn open(source: Value) -> Result<Self> {
        check_source(&source)?;
        let map = Arc::new(Map::preview(&source)?);
        let mut doc = Self {
            layers: heights(&source),
            saved: serde_json::to_vec(&source)?,
            source,
            selected: vec![],
            map,
            marks: vec![],
            revision: next_revision(),
            floor: 0,
            sliced: false,
            dirty: false,
            past: History::default(),
            future: History::default(),
        };
        doc.refresh();
        Ok(doc)
    }

    pub fn saved(&mut self) -> Result<()> {
        self.saved = serde_json::to_vec(&self.source)?;
        self.dirty = false;
        Ok(())
    }

    fn cutoff(&self) -> Option<i32> {
        self.sliced
            .then(|| {
                self.layers
                    .iter()
                    .find(|&&z| z > self.floor)
                    .map(|&z| (z - 16).max(self.floor + 1))
            })
            .flatten()
    }

    pub fn active(&self) -> Option<Id> {
        self.selected.last().copied()
    }

    fn refresh(&mut self) {
        self.revision = next_revision();
        self.marks.clear();
        let limit = self.cutoff().unwrap_or(i32::MAX) as f32;
        for kind in Kind::ALL {
            for i in 0..kind.list(&self.source).len() {
                let id = Id(kind, i);
                let b = id.bounds(&self.source);
                if id.position(&self.source)[2] < limit {
                    self.marks.push((id, b));
                }
            }
        }
        self.selected
            .retain(|id| self.marks.iter().any(|(key, _)| id == key));
    }

    pub fn change_layer(&mut self, step: i32, toggle: bool) -> Result<()> {
        let i = self
            .layers
            .iter()
            .position(|&z| z == self.floor)
            .unwrap_or_default();
        let level = (i as i32 + step).clamp(0, self.layers.len() as i32 - 1);
        let old = (self.floor, self.sliced);
        self.floor = self.layers[level as usize];
        self.sliced = if toggle { !self.sliced } else { true };

        if let Err(e) = self
            .set_preview(&self.source, self.cutoff())
            .map(|m| self.map = m)
        {
            (self.floor, self.sliced) = old;
            return Err(e);
        }
        self.refresh();
        Ok(())
    }

    fn set_preview(&self, source: &Value, ceiling: Option<i32>) -> Result<Arc<Map>> {
        let map = match ceiling {
            Some(z) => Map::preview(&visible_source(source, z))?,
            None => Map::preview(source)?,
        };
        Ok(Arc::new(map))
    }

    fn install(&mut self, source: Value, selected: Vec<Id>) -> Result<()> {
        check_source(&source)?;
        let map = Arc::new(Map::preview(&source)?);
        let levels = heights(&source);
        let floor = levels
            .iter()
            .copied()
            .rev()
            .find(|&z| z <= self.floor)
            .unwrap_or_default();
        let ceiling = if self.sliced {
            levels
                .iter()
                .find(|&&z| z > floor)
                .map(|&z| (z - 16).max(floor + 1))
        } else {
            None
        };
        let shown = if ceiling.is_some() {
            self.set_preview(&source, ceiling)?
        } else {
            map
        };
        self.dirty = serde_json::to_vec(&source)? != self.saved;
        self.source = source;
        self.selected = selected;
        self.floor = floor;
        self.layers = levels;
        self.map = shown;
        self.refresh();
        Ok(())
    }

    fn step(&self, label: &'static str) -> Result<Step> {
        Ok(Step {
            label,
            source: serde_json::to_vec(&self.source)?,
            selected: self.selected.clone(),
        })
    }

    pub fn edit(
        &mut self,
        label: &'static str,
        apply: impl FnOnce(&mut Value, &mut Vec<Id>) -> Result<()>,
    ) -> Result<()> {
        let mut next = self.source.clone();
        let mut selected = self.selected.clone();
        apply(&mut next, &mut selected)?;
        if next != self.source {
            let before = self.step(label)?;
            self.install(next, selected)?;
            self.past.push(before);
            self.future = History::default();
        }
        Ok(())
    }

    pub fn can_step(&self, redo: bool) -> bool {
        !if redo { &self.future } else { &self.past }
            .steps
            .is_empty()
    }

    pub fn undo(&mut self, redo: bool) -> Result<&'static str> {
        let history = if redo {
            &mut self.future
        } else {
            &mut self.past
        };
        let stale = history.pop().context("History is empty")?;
        let current = self.step(stale.label)?;
        let source = serde_json::from_slice(&stale.source)?;
        self.install(source, stale.selected)?;
        if redo {
            &mut self.past
        } else {
            &mut self.future
        }
        .push(current);
        Ok(stale.label)
    }

    pub fn delete(&mut self) -> Result<()> {
        self.edit("Remove", |level, selected| {
            let mut ids = roots(level, selected);
            ids.sort_by_key(|id| {
                (
                    !matches!(id.0, Kind::Mesh | Kind::Cutout),
                    std::cmp::Reverse(id.1),
                )
            });
            for id in ids {
                id.remove(level)?
            }
            selected.clear();
            Ok(())
        })
    }

    pub fn duplicate(&mut self, offset: i32) -> Result<()> {
        self.edit("Duplicate", |level, selected| {
            let original = roots(level, selected);
            selected.clear();
            for id in original {
                let copy = id.duplicate(level)?;
                if matches!(copy.0, Kind::Mesh | Kind::Cutout) {
                    unbind(&mut copy.0.items(level)?[copy.1]);
                }
                copy.translate(level, [offset as f32, offset as f32, 0.])?;
                selected.push(copy);
            }
            Ok(())
        })
    }

    pub fn translate(&mut self, delta: Vec3) -> Result<()> {
        if delta == [0.; 3] {
            return Ok(());
        }
        self.edit("Move", |level, sel| {
            for id in roots(level, sel) {
                id.translate(level, delta)?;
            }
            Ok(())
        })
    }

    pub fn put(&mut self, kind: Kind, value: Value, walkable: bool) -> Result<()> {
        self.edit("Place", |level, selected| {
            let id = insert(level, kind, value)?;

            if walkable {
                level["walkable"]
                    .as_array_mut()
                    .context("Missing floor list")?
                    .push(json!(id.1));
            }
            *selected = vec![id];
            Ok(())
        })
    }

    pub fn toggle_floor(&mut self, id: Id) -> Result<()> {
        self.edit("Walkable", |src, _| {
            let enabled = id.walkable(src);
            let ids = src["walkable"]
                .as_array_mut()
                .context("Missing floor list")?;
            if enabled {
                ids.retain(|v| index(v) != Some(id.1));
            } else {
                ids.push(json!(id.1));
            }
            Ok(())
        })
    }
}
