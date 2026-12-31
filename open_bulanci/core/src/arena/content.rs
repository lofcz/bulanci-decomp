use super::Mode;
use anyhow::{ensure, Context, Result};
use bytes::Bytes;
use format::{Entries, HEADER, MAGIC, MAX_BYTES, MAX_FILES};
use std::sync::OnceLock;

mod art;
pub mod atlas;
pub(super) mod bake;
pub use bake::{LayoutIssue, CELL as NAVIGATION_CELL};
mod catalog;
pub use catalog::{Badge, Entry as MapInfo};
mod compiler;
#[cfg(test)]
mod tests;
pub use compiler::{
    build, compile, compile_maps, describe, export, inspect, mount, mount_bytes, playtest,
    standalone, PackInfo, Playtest,
};
pub use format::MAX_BYTES as MAX_PACK_BYTES;
pub(super) use format::{mesh_id, valid_mesh_id, MESH_DIRS};
mod format;

static BUILTIN: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/arenas.pack"));
static ACTIVE: OnceLock<Library> = OnceLock::new();

pub fn read(path: &str) -> Option<&'static [u8]> {
    active().assets.get(path).map(AsRef::as_ref)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct NavigationPlane {
    pub min: [i32; 2],
    pub max: [i32; 2],
    pub solid: Option<u16>,
}

pub fn navigation_planes(source: &serde_json::Value) -> Result<Vec<NavigationPlane>> {
    let layout: bake::Layout = serde::Deserialize::deserialize(source)?;
    let mut floors = layout.inspect(|issue| match issue {
        LayoutIssue::Overlap(..) | LayoutIssue::OffGrid(_) => anyhow::bail!("{issue}"),
        _ => Ok(()),
    })?;
    let (areas, _) = bake::regions(&mut floors)?;
    const HALF: i32 = NAVIGATION_CELL / 2;
    Ok(areas
        .into_iter()
        .map(|(x, y, u, v, solid, _)| NavigationPlane {
            min: [x - HALF, y - HALF],
            max: [u + HALF, v + HALF],
            solid,
        })
        .collect())
}

pub fn validate_layout(source: &serde_json::Value) -> Result<Vec<LayoutIssue>> {
    let layout: bake::Layout = serde::Deserialize::deserialize(source)?;
    let mut issues = Vec::new();
    layout.inspect(|issue| {
        issues.push(issue);
        Ok(())
    })?;
    Ok(issues)
}

pub fn files(prefix: &str) -> Vec<&'static str> {
    active()
        .assets
        .keys()
        .filter(|p| p.starts_with(prefix))
        .map(String::as_str)
        .collect()
}

fn active() -> &'static Library {
    ACTIVE.get_or_init(|| {
        Library::open(Bytes::from_static(BUILTIN), false).expect("invalid embedded arenas")
    })
}

struct Library {
    path: Option<std::path::PathBuf>,
    atlas: atlas::Atlas,
    tuning: super::combat::Tuning,
    maps: Vec<catalog::Entry>,
    rotation: [u8; Mode::ALL.len()],
    assets: Entries,
    id: [u8; 32],
    simulation: [u8; 32],
    wire: [u8; 32],
}

fn number(bytes: &[u8], cursor: &mut usize) -> Result<usize> {
    let n = bytes
        .get(*cursor..*cursor + 4)
        .context("incomplete pack header")?;
    *cursor += 4;
    Ok(u32::from_le_bytes(n.try_into()?) as usize)
}

impl Library {
    fn open(bytes: Bytes, verify: bool) -> Result<Self> {
        ensure!(
            bytes.len() <= MAX_BYTES && bytes.starts_with(MAGIC),
            "expected a BLKP v2 file"
        );
        let mut cur = MAGIC.len();
        let size = number(&bytes, &mut cur)?;
        ensure!(size <= 8 << 20, "asset directory is too large");
        let header: serde_json::Value = serde_json::from_slice(
            bytes
                .get(cur..cur + size)
                .context("incomplete pack manifest")?,
        )?;
        cur += size;
        ensure!(
            header["id"] == HEADER && header["schema"] == 1,
            "unsupported arena pack"
        );
        let id: [u8; 32] = serde_json::from_value(header["digest"].clone())?;
        let names = header["files"].as_array().context("missing file list")?;
        let n = number(&bytes, &mut cur)?;
        ensure!(
            (1..=MAX_FILES).contains(&n) && n == names.len(),
            "bad asset count"
        );
        let mut assets = Entries::new();
        for entry in names {
            let name = entry.as_str().context("asset path is not a string")?;
            ensure!(format::valid_name(name), "invalid asset path");
            let hash = bytes.get(cur..cur + 8).context("missing asset key")?;
            cur += 8;
            ensure!(
                hash == format::key(name).to_le_bytes(),
                "wrong asset key for {name}"
            );
            let length = number(&bytes, &mut cur)?;
            ensure!(length <= bytes.len() - cur, "incomplete asset {name}");
            let data = bytes.slice(cur..cur + length);
            cur += length;
            ensure!(
                assets.insert(name.to_owned(), data).is_none(),
                "duplicate asset {name}"
            );
        }
        ensure!(cur == bytes.len(), "unexpected trailing data");
        ensure!(
            !verify || format::identity(&assets) == id,
            "arena pack checksum mismatch"
        );
        let maps = catalog::catalog(&assets)?;
        let rotation = rotation(&assets, &maps)?;
        let tuning = super::combat::Tuning::load(&assets)?;
        let atlas = atlas::Atlas::load(&assets)?;
        if verify {
            art::validate(&assets)?;
            catalog::validate_assets(&assets, &maps, &tuning)?;
        }
        let bind = |stamp: &[u8; 32]| {
            use blake2::{Blake2s256, Digest};
            let mut key = Blake2s256::new();
            key.update(stamp);
            key.update(id);
            key.finalize().into()
        };
        Ok(Self {
            path: None,
            atlas,
            wire: bind(include_bytes!(concat!(env!("OUT_DIR"), "/wire.id"))),
            simulation: bind(include_bytes!(concat!(env!("OUT_DIR"), "/arena.id"))),
            assets,
            id,
            maps,
            rotation,
            tuning,
        })
    }
}

fn rotation(assets: &Entries, maps: &[catalog::Entry]) -> Result<[u8; Mode::ALL.len()]> {
    let mut defaults = [None; Mode::ALL.len()];
    if let Some(data) = assets.get("rotation.json") {
        let names: std::collections::BTreeMap<String, String> =
            serde_json::from_slice(data).context("invalid rotation.json")?;
        for (key, slug) in names {
            let mode = key.parse::<Mode>()?;
            let map = maps
                .iter()
                .find(|m| m.slug == slug)
                .with_context(|| format!("rotation for {key} needs map {slug}"))?;
            ensure!(
                defaults[mode as usize].replace(map.id).is_none(),
                "multiple defaults for {key}"
            );
        }
    }
    Ok(defaults.map(|slot| slot.unwrap_or_default()))
}

pub fn atlas() -> &'static atlas::Atlas {
    &active().atlas
}

pub(super) fn tuning() -> &'static super::combat::Tuning {
    &active().tuning
}

pub(super) fn default_map(mode: Mode) -> u8 {
    active().rotation[mode as usize]
}

pub fn info(id: u8) -> &'static MapInfo {
    &active().maps[usize::from(id)]
}

pub(super) fn map_count() -> u8 {
    active().maps.len() as u8
}

pub(super) fn map(id: u8) -> &'static std::sync::Arc<super::map::Map> {
    let library = active();
    library.maps[usize::from(id)]
        .level(&library.assets)
        .expect("failed to load compiled map")
}

pub(super) fn source(id: u8) -> serde_json::Value {
    let library = active();
    let source = library.maps[usize::from(id)].source();
    serde_json::from_slice(&library.assets[&source]).expect("invalid map source")
}

pub(super) fn find(label: &str) -> Option<u8> {
    let entries = &active().maps;
    if let Ok(id) = label.parse::<u8>() {
        return entries.get(usize::from(id)).map(|entry| entry.id);
    }
    entries
        .iter()
        .find(|m| m.slug.eq_ignore_ascii_case(label))
        .or_else(|| {
            entries
                .iter()
                .find(|m| m.name.to_lowercase() == label.to_lowercase())
        })
        .map(|m| m.id)
}

pub fn id() -> [u8; 32] {
    active().id
}

pub fn mounted_path() -> Option<&'static std::path::Path> {
    active().path.as_deref()
}

pub(super) fn wire_id() -> [u8; 32] {
    active().wire
}

pub(super) fn simulation_id() -> [u8; 32] {
    active().simulation
}
