use super::audit;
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
    Site,
    Flag,
    Blue,
    Red,
    Loot,
    Drop,
    Zone,
    Portal,
    Pipe,
    Flow,
    Sentry,
    Actor,
    Vampire,
    Mine,
}

impl Kind {
    pub const ALL: [Self; 19] = [
        Self::Solid,
        Self::Part,
        Self::Mesh,
        Self::Cutout,
        Self::Light,
        Self::Site,
        Self::Flag,
        Self::Blue,
        Self::Red,
        Self::Loot,
        Self::Drop,
        Self::Zone,
        Self::Portal,
        Self::Pipe,
        Self::Flow,
        Self::Sentry,
        Self::Actor,
        Self::Vampire,
        Self::Mine,
    ];

    pub fn logic(self) -> bool {
        matches!(
            self,
            Self::Zone
                | Self::Portal
                | Self::Pipe
                | Self::Flow
                | Self::Sentry
                | Self::Actor
                | Self::Vampire
                | Self::Mine
        )
    }

    pub fn marker(self) -> bool {
        matches!(
            self,
            Self::Flag | Self::Site | Self::Blue | Self::Red | Self::Loot | Self::Drop
        )
    }

    pub fn path(self) -> &'static str {
        match self {
            Self::Solid => "/solids",
            Self::Mesh => "/scenery",
            Self::Cutout => "/cutouts",
            Self::Light => "/lights",
            Self::Part => "/parts",
            Self::Site => "/sites",
            Self::Flag => "/flags",
            Self::Blue => "/spawns/0",
            Self::Red => "/spawns/1",
            Self::Drop => "/drops",
            Self::Zone => "/zones",
            Self::Portal => "/interactions/portals",
            Self::Pipe => "/interactions/pipes",
            Self::Flow => "/interactions/currents",
            Self::Sentry => "/interactions/sentries",
            Self::Actor => "/interactions/animations",
            Self::Vampire => "/interactions/vampires/spawns",
            Self::Mine => "/interactions/mines",
            Self::Loot => "/loot",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Solid => "Brush",
            Self::Mesh => "Mesh",
            Self::Cutout => "Sprite",
            Self::Light => "Light",
            Self::Part => "Breakable",
            Self::Site => "Bomb site",
            Self::Flag => "Flag",
            Self::Blue => "Blue spawn",
            Self::Red => "Red spawn",
            Self::Drop => "Landing",
            Self::Zone => "Area",
            Self::Portal => "Portal",
            Self::Pipe => "Pipe",
            Self::Flow => "Stream",
            Self::Sentry => "Guard",
            Self::Actor => "Actor",
            Self::Vampire => "Vampire",
            Self::Mine => "Mine",
            Self::Loot => "Supply",
        }
    }

    pub fn fixed(self) -> bool {
        matches!(self, Self::Site | Self::Flag | Self::Drop)
    }

    pub fn location(self) -> &'static str {
        match self {
            Self::Mesh | Self::Cutout => "/origin",
            Self::Part | Self::Zone | Self::Portal | Self::Pipe => "/min",
            Self::Flow => "/path/0",
            Self::Actor => "/anchor",
            Self::Sentry => "/lanes/0/min",
            Self::Light | Self::Solid => "/0",
            _ => "",
        }
    }

    pub fn list(self, level: &Value) -> &[Value] {
        list(level, self.path())
    }

    pub fn items(self, level: &mut Value) -> Result<&mut Vec<Value>> {
        if self == Self::Vampire {
            return level
                .pointer_mut(self.path())
                .and_then(Value::as_array_mut)
                .context("Create a vampire nest first");
        }
        if let Some(key) = self.path().strip_prefix("/interactions/") {
            if level["interactions"][key].is_null() {
                level["interactions"][key] = json!([]);
            }
        } else if matches!(self, Self::Mesh | Self::Part | Self::Cutout | Self::Zone)
            && level.pointer(self.path()).is_none()
        {
            level[&self.path()[1..]] = json!([]);
        }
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

pub(super) fn index(v: &Value) -> Option<usize> {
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
            Kind::Part => format!("{}  {id}", v["tag"].as_str().unwrap_or("Breakable")),
            Kind::Zone => v["name"].as_str().unwrap_or("Area").to_owned(),
            Kind::Actor => format!(
                "{}  {id}",
                v["texture"]
                    .as_str()
                    .and_then(|path| path.rsplit('/').next())
                    .unwrap_or("Actor")
                    .trim_end_matches(".png")
            ),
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

    pub fn follows_grid(self, source: &Value) -> bool {
        self.0 == Kind::Solid && (self.value(source)[2] != "Flat" || self.walkable(source))
    }

    pub fn owner(self, source: &Value) -> Option<Id> {
        if matches!(self.0, Kind::Actor | Kind::Sentry) {
            let key = if self.0 == Kind::Actor {
                "part"
            } else {
                "body"
            };
            return index(&self.value(source)[key]).map(|i| Id(Kind::Part, i));
        }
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

    pub fn group(self, source: &Value) -> Vec<Id> {
        if self.0.logic() {
            return vec![self];
        }
        let mut ids = Vec::new();
        if let Some(owner) = self.owner(source) {
            ids.push(owner);
        }
        if self.0 == Kind::Cutout {
            for entry in list(self.value(source), "/solids").iter().filter_map(index) {
                let id = Id(Kind::Solid, entry);
                if !ids.contains(&id) {
                    ids.push(id);
                }
            }
        }
        ids.push(self);
        ids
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
            Kind::Part | Kind::Zone | Kind::Portal | Kind::Pipe => b.hi = vector(&v["max"]),
            Kind::Sentry => b.hi = vector(&v["lanes"][0]["max"]),
            Kind::Mesh => {
                let (lo, hi) = scenery::bounds(v["mesh"].as_str().unwrap_or_default())
                    .unwrap_or(([-0.5, -0.5, 0.], [0.5, 0.5, 1.]));
                let size = v.get("size").map(vector).unwrap_or([1.; 3]);
                b.pivot = p;
                b.yaw = v["yaw"].as_f64().unwrap_or_default() as f32;
                b.lo = std::array::from_fn(|i| p[i] + (lo[i] * size[i]).min(hi[i] * size[i]));
                b.hi = std::array::from_fn(|i| p[i] + (lo[i] * size[i]).max(hi[i] * size[i]));
            }
            Kind::Cutout => b = super::cutout::bounds(v),
            _ => {}
        }
        b
    }

    fn remove(self, level: &mut Value) -> Result<()> {
        ensure!(!self.0.fixed(), "This marker is required. Move it instead.");
        if matches!(self.0, Kind::Blue | Kind::Red) {
            ensure!(self.0.list(level).len() > 1, "Each team needs a start");
        }
        self.0.items(level)?.remove(self.1);
        super::interactions::remove(level, self)?;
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
        if self.0.logic() {
            super::interactions::move_item(self.0, v, delta)?;
        } else if matches!(self.0, Kind::Mesh | Kind::Cutout) {
            for_point(v, |p| shift(p, delta, true));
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
        if self.0 == Kind::Part {
            super::interactions::shift_part(level, self.1, delta);
        }
        if let Some(key) = self.0.bind() {
            for path in ["scenery", "cutouts", "brushes"] {
                if let Some(meshes) = level.get_mut(path).and_then(Value::as_array_mut) {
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

    fn duplicate(
        self,
        level: &mut Value,
        copy_id: impl Fn(usize) -> Option<usize>,
    ) -> Result<Self> {
        ensure!(!self.0.fixed(), "This marker is required once per slot");
        ensure!(
            self.0 != Kind::Sentry,
            "Duplicate the guard's body to copy its lanes"
        );
        let v = self.value(level).clone();
        let other = insert(level, self.0, v)?;
        if self.0 == Kind::Part {
            super::interactions::duplicate_part(level, self.1, other.1, &copy_id);
        }
        if self.walkable(level) {
            level["walkable"]
                .as_array_mut()
                .unwrap()
                .push(json!(other.1));
        }
        if let Some(key) = self.0.bind() {
            for path in ["/scenery", "/cutouts", "/brushes", "/interactions/pulses"] {
                if let Some(meshes) = level.pointer_mut(path).and_then(Value::as_array_mut) {
                    for i in 0..meshes.len() {
                        if binding(&meshes[i], key) == Some(self.1) {
                            let mut copy = meshes[i].clone();
                            if key == "solid" {
                                if let Some(ids) =
                                    copy.get_mut("solids").and_then(Value::as_array_mut)
                                {
                                    ids.retain_mut(|old| {
                                        if let Some(new) = index(old).and_then(&copy_id) {
                                            *old = json!(new);
                                            true
                                        } else {
                                            false
                                        }
                                    });
                                }
                            }
                            if index(&copy[key]).is_some() {
                                copy[key] = json!(other.1);
                            }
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
    if key == "part" {
        super::interactions::remap_parts(level, remap);
    }
    for path in ["/scenery", "/cutouts", "/brushes", "/interactions/pulses"] {
        if let Some(rows) = level.pointer_mut(path).and_then(Value::as_array_mut) {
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
    for key in ["points", "vertices"] {
        if let Some(points) = art.get_mut(key).and_then(Value::as_array_mut) {
            for p in points {
                f(p);
            }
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
    let end = if matches!(id.0, Kind::Part | Kind::Zone | Kind::Portal | Kind::Pipe) {
        &mut target["max"]
    } else {
        &mut target[1]
    };
    end[axis] = json!((at + extent).round() as i32);
    if id.0.logic() {
        if id.0 == Kind::Portal {
            let landing = vector(&target["landing"])[axis];
            target["landing"][axis] = json!(landing.min(at + extent).round() as i32);
        }
        return Ok(());
    }
    let key = id.0.bind().context("No block selected")?;
    for path in ["scenery", "cutouts", "brushes"] {
        if let Some(rows) = level.get_mut(path).and_then(Value::as_array_mut) {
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

pub(super) fn shift(value: &mut Value, delta: Vec3, fractional: bool) {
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
        Kind::Mesh,
        Kind::Cutout,
        Kind::Mine,
        Kind::Actor,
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
    pub full: Arc<Map>,
    pub marks: Vec<(Id, Bounds)>,
    pub issues: Vec<audit::Issue>,
    pub planes: std::cell::OnceCell<Vec<bulanci_core::arena::content::NavigationPlane>>,
    pub revision: u64,
    pub layers: Vec<i32>,
    pub floor: i32,
    pub sliced: bool,
    pub dirty: bool,
    saved: Option<Vec<u8>>,
    past: History,
    future: History,
}

fn check_source(level: &Value) -> Result<()> {
    for k in [Kind::Mesh, Kind::Part] {
        for item in k.list(level) {
            if let Some(name) = item["mesh"].as_str().filter(|name| !name.is_empty()) {
                ensure!(
                    scenery::mesh(name).is_some(),
                    "Pack has no mesh named {name}"
                );
            }
        }
    }
    for k in ["atlas", "ground_texture"] {
        if let Some(name) = level[k].as_str().filter(|name| !name.is_empty()) {
            let bytes = bulanci_core::arena::content::read(name)
                .with_context(|| format!("Pack has no image at {name}"))?;
            ensure!(
                bytes.starts_with(b"\x89PNG\r\n\x1a\n"),
                "Expected a PNG at {name}"
            );
        }
    }
    ensure!(
        Kind::Cutout.list(level).is_empty()
            || level["atlas"].as_str().is_some_and(|s| !s.is_empty()),
        "Sprites require an atlas"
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
    pub fn open(mut source: Value) -> Result<Self> {
        check_source(&source)?;
        let map = Arc::new(Map::preview(&source)?);
        source["surfaces"] = serde_json::to_value(&map.surfaces)?;
        super::interactions::validate(&map)?;
        let mut doc = Self {
            planes: std::cell::OnceCell::new(),
            issues: audit::inspect(&map, &source)?,
            layers: heights(&source),
            saved: Some(serde_json::to_vec(&source)?),
            source,
            selected: vec![],
            full: map.clone(),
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

    pub fn unsaved(source: Value) -> Result<Self> {
        let mut doc = Self::open(source)?;
        doc.saved = None;
        doc.dirty = true;
        Ok(doc)
    }

    pub fn saved(&mut self) -> Result<()> {
        self.saved = Some(serde_json::to_vec(&self.source)?);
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
            None => return Ok(self.full.clone()),
        };
        Ok(Arc::new(map))
    }

    fn install(&mut self, source: Value, selected: Vec<Id>) -> Result<()> {
        check_source(&source)?;
        let map = Arc::new(Map::preview(&source)?);
        super::interactions::validate(&map)?;
        let issues = if audit::changed(&self.source, &source) {
            self.planes.take();
            audit::inspect(&map, &source)?
        } else {
            self.issues.clone()
        };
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
            map.clone()
        };
        self.full = map;
        self.dirty = match &self.saved {
            Some(saved) => *saved != serde_json::to_vec(&source)?,
            None => true,
        };
        self.source = source;
        self.selected = selected;
        self.floor = floor;
        self.layers = levels;
        self.map = shown;
        self.issues = issues;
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
                    match id.0 {
                        Kind::Actor => 0,
                        Kind::Sentry | Kind::Mesh | Kind::Cutout => 1,
                        _ => 2,
                    },
                    std::cmp::Reverse(id.1),
                )
            });
            for id in ids {
                if id.1 < id.0.list(level).len() {
                    id.remove(level)?
                }
            }
            selected.clear();
            Ok(())
        })
    }

    pub fn duplicate(&mut self, offset: i32) -> Result<()> {
        self.edit("Duplicate", |level, selected| {
            let original = roots(level, selected);
            let delta = audit::clone_offset(level, &original, offset)?;
            let bases = [Kind::Solid, Kind::Part].map(|kind| (kind, kind.list(level).len()));
            selected.clear();
            for &id in &original {
                let copy = id.duplicate(level, |i| {
                    let (_, base) = bases.iter().find(|(kind, _)| *kind == id.0)?;
                    original
                        .iter()
                        .filter(|old| old.0 == id.0)
                        .position(|old| old.1 == i)
                        .map(|n| base + n)
                })?;
                if matches!(copy.0, Kind::Mesh | Kind::Cutout) {
                    unbind(&mut copy.0.items(level)?[copy.1]);
                }
                copy.translate(level, delta)?;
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
