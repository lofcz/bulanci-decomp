use super::super::{map::Map, scenery::Mesh};
use super::format::Entries;
use anyhow::{ensure, Context, Result};
use serde::Deserialize;
use std::collections::BTreeSet;
use std::sync::{Arc, OnceLock};

#[derive(Deserialize)]
pub struct Badge {
    pub color: [u8; 3],
    pub strokes: Vec<Vec<(i32, i32)>>,
    #[serde(default)]
    pub dots: Vec<(i32, i32, f32)>,
}

impl Badge {
    fn load(name: &str, data: &[u8]) -> Result<Self> {
        let icon: Self = serde_json::from_slice(data).with_context(|| format!("read {name}"))?;
        let fits = |x: i32, y: i32| (-30..=30).contains(&x) && (-11..=11).contains(&y);
        ensure!(
            (1..=64).contains(&icon.strokes.len())
                && icon
                    .strokes
                    .iter()
                    .all(|line| (2..=128).contains(&line.len())
                        && line.iter().all(|&(x, y)| fits(x, y)))
                && icon.dots.len() <= 64
                && icon
                    .dots
                    .iter()
                    .all(|&(x, y, r)| fits(x, y) && (0.25..=8.).contains(&r)),
            "invalid badge in {name}"
        );
        Ok(icon)
    }
}

#[derive(Deserialize)]
pub struct Entry {
    pub id: u8,
    pub slug: String,
    pub name: String,
    #[serde(default)]
    pub short_name: String,
    #[serde(skip)]
    pub badge: Option<Badge>,
    #[serde(skip)]
    map: OnceLock<Arc<Map>>,
}

impl Entry {
    pub fn title(&self) -> &str {
        if self.short_name.trim().is_empty() {
            &self.name
        } else {
            &self.short_name
        }
    }

    pub(super) fn from_source(path: &str, bytes: &[u8]) -> Result<Self> {
        let entry: Self =
            serde_json::from_slice(bytes).with_context(|| format!("read map {path}"))?;
        ensure!(
            !entry.slug.is_empty()
                && entry.slug.len() <= 80
                && entry
                    .slug
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_')),
            "invalid map slug in {path}"
        );
        ensure!(
            path == entry.source(),
            "map filename must match its slug in {path}"
        );
        ensure!(
            !entry.name.trim().is_empty()
                && entry.name.len() <= 128
                && !entry.name.chars().any(char::is_control)
                && entry.short_name.len() <= 128
                && !entry.short_name.chars().any(char::is_control),
            "invalid map name in {path}"
        );
        Ok(entry)
    }
    pub(super) fn source(&self) -> String {
        format!("maps/{}.json", self.slug)
    }
    pub(super) fn routes(&self) -> String {
        format!("navigation/{}.nav", self.slug)
    }
    pub(super) fn level<'a>(&'a self, assets: &Entries) -> Result<&'a Arc<Map>> {
        if let Some(level) = self.map.get() {
            return Ok(level);
        }
        let map = self.load(assets)?;
        Ok(self.map.get_or_init(|| Arc::new(map)))
    }

    fn load(&self, assets: &Entries) -> Result<Map> {
        let nav = assets.get(&self.routes()).context("missing navigation")?;
        let source = assets.get(&self.source()).context("missing map geometry")?;
        Map::load(source, nav, |path| assets.get(path).map(AsRef::as_ref))
            .with_context(|| format!("load {}", self.slug))
    }
}

pub(super) fn is_map(path: &str) -> bool {
    path.starts_with("maps/") && path.ends_with(".json") && path.matches('/').count() == 1
}

pub(super) fn catalog(assets: &Entries) -> Result<Vec<Entry>> {
    let mut maps = Vec::new();
    let mut names = BTreeSet::new();
    for (path, data) in assets.iter().filter(|(p, _)| is_map(p)) {
        let mut entry = Entry::from_source(path, data)?;
        let badge = format!("maps/{}/badge.json", entry.slug);
        entry.badge = assets
            .get(&badge)
            .map(|data| Badge::load(&badge, data))
            .transpose()?;
        ensure!(
            names.insert(entry.slug.to_ascii_lowercase()),
            "duplicate map slug in {path}"
        );
        ensure!(
            assets.contains_key(&entry.routes()),
            "missing navigation for {path}"
        );
        maps.push(entry);
    }
    maps.sort_by_key(|e| e.id);
    ensure!(
        (1..=usize::from(u8::MAX)).contains(&maps.len()),
        "expected 1 to 255 maps"
    );
    for (i, map) in maps.iter().enumerate() {
        ensure!(
            usize::from(map.id) == i,
            "map ids must start at zero without gaps, expected {i} for {}",
            map.slug
        );
    }
    Ok(maps)
}

pub(super) fn validate_assets(
    assets: &Entries,
    maps: &[Entry],
    tuning: &super::super::combat::Tuning,
) -> Result<()> {
    let mut meshes = BTreeSet::new();
    for (path, bytes) in assets {
        if let Some(mesh) = path
            .strip_prefix("meshes/")
            .or_else(|| path.strip_prefix("studio/props/"))
            .and_then(|p| p.strip_suffix(".obms"))
        {
            Mesh::decode(bytes).with_context(|| format!("bad mesh {mesh}"))?;
            meshes.insert(mesh);
        }
    }
    for entry in maps {
        let map = entry.load(assets)?;
        validate_scene(assets, &map, |name| meshes.contains(name))?;
    }
    super::super::bots::Program::with_magazine(
        assets
            .iter()
            .filter(|(name, _)| name.starts_with("bots/") && name.ends_with(".luau"))
            .map(|(name, bytes)| (name.as_str(), bytes.as_ref())),
        tuning.ammo,
    )?;
    Ok(())
}

pub(super) fn validate_scene(
    assets: &Entries,
    map: &Map,
    has_mesh: impl Fn(&str) -> bool,
) -> Result<()> {
    for name in map
        .scenery
        .iter()
        .map(|m| &m.mesh)
        .chain(map.parts.iter().map(|p| &p.mesh).filter(|m| !m.is_empty()))
    {
        ensure!(has_mesh(name), "map {} needs mesh {name}", map.slug);
    }
    for file in [&map.atlas, &map.ground_texture]
        .into_iter()
        .filter(|f| !f.is_empty())
        .chain(map.interactions.animations.iter().map(|a| &a.texture))
        .chain(map.interactions.vampires.iter().map(|v| &v.texture))
    {
        let data = assets
            .get(file)
            .with_context(|| format!("map {} needs {file}", map.slug))?;
        ensure!(
            data.starts_with(b"\x89PNG\r\n\x1a\n") && data.len() >= 24,
            "invalid PNG {file}"
        );
        for dim in data[16..24].chunks_exact(4) {
            ensure!(
                (1..=8192).contains(&u32::from_be_bytes(dim.try_into()?)),
                "invalid dimensions for {file}"
            );
        }
    }
    if let Some(nest) = &map.interactions.vampires {
        let data = &assets[&nest.texture];
        let width = u32::from_be_bytes(data[16..20].try_into()?);
        let height = u32::from_be_bytes(data[20..24].try_into()?);
        ensure!(
            [width, height] == crate::arena::interactions::vampire::SIZE,
            "{} has an invalid vampire atlas {}",
            map.slug,
            nest.texture
        );
    }
    for clip in &map.interactions.animations {
        let data = &assets[&clip.texture];
        let width = u32::from_be_bytes(data[16..20].try_into()?);
        let height = u32::from_be_bytes(data[20..24].try_into()?);
        ensure!(
            width * height <= 16_777_216
                && clip
                    .frames
                    .iter()
                    .all(|f| u32::from(f.left) + u32::from(clip.width) <= width
                        && u32::from(f.top) + u32::from(clip.height) <= height),
            "{} has an invalid animation atlas {}",
            map.slug,
            clip.texture
        );
    }
    ensure!(
        map.cutouts.is_empty() || !map.atlas.is_empty(),
        "{} has sprites but no atlas",
        map.slug
    );
    Ok(())
}
