#[cfg(target_arch = "wasm32")]
mod browser;
#[cfg(not(target_arch = "wasm32"))]
mod catalog;
#[cfg(all(not(target_arch = "wasm32"), any(test, target_os = "android")))]
mod import;

use crate::arena::RetailAssets;
use crate::options::Options;
#[cfg(not(target_arch = "wasm32"))]
use anyhow::Context;
use anyhow::{ensure, Result};
use bulanci_core::eap::Archive;
use bulanci_core::levels::{LevelDescriptor, LevelRuntime, LevelSource, STOCK_LEVELS};
use bulanci_core::lockstep::MatchConfig;
use std::collections::BTreeMap;
#[cfg(not(target_arch = "wasm32"))]
use std::path::{Path, PathBuf};
use std::sync::Arc;

const CZECH: i32 = 1;

pub fn describe_map(bytes: &[u8]) -> Result<LevelDescriptor> {
    let (archive, _) = Archive::parse(bytes)?;
    archive.describe_level(CZECH)
}

pub fn describe_shared_map(bytes: &Arc<Vec<u8>>) -> Result<LevelDescriptor> {
    let (archive, _) = Archive::parse_shared(bytes)?;
    archive.describe_level(CZECH)
}

pub(crate) fn current_revision<'a>(
    levels: &'a [LevelDescriptor],
    selected: &'a LevelDescriptor,
) -> &'a LevelDescriptor {
    if selected.guid.is_empty() || STOCK_LEVELS.contains(&selected.key) {
        return selected;
    }
    levels
        .iter()
        .filter(|level| level.guid == selected.guid && level.version > selected.version)
        .max_by_key(|level| level.version)
        .unwrap_or(selected)
}

#[derive(Default)]
#[cfg_attr(target_os = "android", derive(Clone))]
pub struct MapLibrary {
    #[cfg(not(target_arch = "wasm32"))]
    paths: BTreeMap<u32, PathBuf>,
    #[cfg(target_arch = "wasm32")]
    browser: browser::Maps,
    pub custom: Option<u32>,
}

#[cfg(any(test, target_arch = "wasm32"))]
pub(crate) struct MapChange {
    pub old: u32,
    pub retained: bool,
    pub replacement: Option<LevelDescriptor>,
}

#[cfg(any(test, target_arch = "wasm32"))]
fn register_file<F>(
    files: &mut BTreeMap<u32, Vec<F>>,
    catalog: &mut Vec<LevelDescriptor>,
    level: &LevelDescriptor,
    file: F,
    explicit: bool,
) {
    let candidates = files.entry(level.key).or_default();
    if candidates.is_empty() {
        catalog.push(level.clone());
    } else if let Some(existing) = catalog.iter_mut().find(|map| map.key == level.key) {
        if existing != level {
            if !explicit {
                return;
            }
            existing.clone_from(level);
            candidates.clear();
        }
    }
    if explicit {
        candidates.insert(0, file);
    } else {
        candidates.push(file);
    }
}

#[cfg(any(test, target_arch = "wasm32"))]
fn reassign_file<F>(
    files: &mut BTreeMap<u32, Vec<F>>,
    old: u32,
    replacement: Option<LevelDescriptor>,
) -> Option<(MapChange, Option<u32>)> {
    let candidates = files.get_mut(&old)?;
    let file = candidates.remove(0);
    let retained = !candidates.is_empty();
    if !retained {
        files.remove(&old);
    }
    let loaded = replacement.as_ref().and_then(|map| {
        if let std::collections::btree_map::Entry::Vacant(slot) = files.entry(map.key) {
            slot.insert(vec![file]);
            Some(map.key)
        } else {
            None
        }
    });
    Some((
        MapChange {
            old,
            retained,
            replacement,
        },
        loaded,
    ))
}

#[cfg(not(target_arch = "wasm32"))]
fn application_bundle(directory: &Path) -> Option<&Path> {
    let contents = directory.parent()?;
    let bundle = contents.parent()?;
    (directory.ends_with("Contents/MacOS") || directory.ends_with("Contents/Resources"))
        .then_some(bundle)
        .filter(|root| root.extension().is_some_and(|ext| ext == "app"))
}

#[cfg(not(target_arch = "wasm32"))]
pub fn find_game(options: &Options) -> Option<PathBuf> {
    if let Some(data) = &options.data {
        return Some(RetailAssets::game_file(data));
    }
    let exe = std::env::current_exe().ok();
    let bin = exe.as_deref().and_then(Path::parent);
    let resources = bin
        .and_then(application_bundle)
        .map(|app| app.join("Contents/Resources"));
    let roots = [resources.as_deref(), bin, Some(Path::new("."))];
    let local = roots
        .into_iter()
        .flatten()
        .map(RetailAssets::game_file)
        .find(|path| path.is_file());
    if local.is_some() {
        return local;
    }
    let checkout = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../orig/bulanci.exe");
    (cfg!(debug_assertions) && checkout.is_file()).then_some(checkout)
}

impl MapLibrary {
    pub fn load(
        options: &Options,
        game: Option<&std::path::Path>,
    ) -> Result<(Self, Vec<LevelDescriptor>)> {
        let mut catalog = LevelRuntime::catalog(CZECH)?;
        let mut maps = Self::default();
        #[cfg(target_arch = "wasm32")]
        let requested = options.level.as_deref().map(str::to_lowercase);
        #[cfg(target_arch = "wasm32")]
        for (file, level) in &options.files.maps {
            let explicit = requested
                .as_deref()
                .is_some_and(|name| name == file.name().to_lowercase());
            if explicit {
                maps.custom = Some(level.key);
            }
            register_file(
                &mut maps.browser.files,
                &mut catalog,
                level,
                file.clone(),
                explicit,
            );
        }
        #[cfg(not(target_arch = "wasm32"))]
        maps.scan(options, game, &mut catalog)?;
        #[cfg(target_arch = "wasm32")]
        let _ = game;
        catalog[STOCK_LEVELS.len()..].sort_by_cached_key(|d| d.title.to_lowercase());
        Ok((maps, catalog))
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn scan(
        &mut self,
        options: &Options,
        game: Option<&Path>,
        catalog: &mut Vec<LevelDescriptor>,
    ) -> Result<()> {
        let mut selected = None;
        if let Some(path) = options.map_path() {
            let descriptor = catalog::describe(&path)?;
            selected = path.canonicalize().ok();
            self.custom = Some(descriptor.key);
            self.paths.insert(descriptor.key, path);
            catalog.push(descriptor);
        }
        let stock = options
            .level
            .as_deref()
            .and_then(|v| v.parse::<u32>().ok())
            .is_some_and(|id| {
                (1..=STOCK_LEVELS.len() as u32).contains(&id) || STOCK_LEVELS.contains(&id)
            });
        if options.headless
            && options.maps.is_none()
            && (self.custom.is_some()
                || (stock && options.join.is_none() && options.replay.is_none()))
        {
            return Ok(());
        }
        let mut dirs = Vec::new();
        if let Some(path) = options.maps.clone() {
            ensure!(path.is_dir(), "cannot open map folder {}", path.display());
            dirs.push(path);
        }
        if let Some(dir) = game.and_then(Path::parent) {
            if let Some(app) = application_bundle(dir) {
                if let Some(folder) = app.parent() {
                    dirs.push(folder.join("Maps"));
                }
                if let Some(user) = crate::settings::data_dir() {
                    dirs.push(user.join("Maps"));
                }
            }
            dirs.push(dir.join("Maps"));
            dirs.push(dir.join("maps"));
            dirs.push(dir.to_owned());
        }
        let mut files = Vec::new();
        let dirs: std::collections::BTreeSet<_> = dirs
            .into_iter()
            .filter_map(|dir| dir.canonicalize().ok())
            .collect();
        for dir in dirs {
            if let Ok(entries) = std::fs::read_dir(dir) {
                for entry in entries.flatten() {
                    let path = entry.path();
                    if path
                        .extension()
                        .is_some_and(|e| e.eq_ignore_ascii_case("eap"))
                        && selected.as_ref() != Some(&path)
                        && path.is_file()
                    {
                        files.push(path);
                    }
                }
            }
        }
        files.sort();
        files.dedup();
        for (path, descriptor) in catalog::installed(files) {
            if let std::collections::btree_map::Entry::Vacant(slot) =
                self.paths.entry(descriptor.key)
            {
                slot.insert(path);
                catalog.push(descriptor);
            }
        }
        Ok(())
    }

    #[cfg(target_arch = "wasm32")]
    pub fn ready(&self, key: u32) -> Result<bool> {
        self.browser.ready(key)
    }

    #[cfg(target_arch = "wasm32")]
    pub(crate) fn take_change(&mut self) -> Option<MapChange> {
        self.browser.take_change()
    }

    pub fn open(&self, key: u32) -> Result<(LevelSource, Option<RetailAssets>)> {
        if STOCK_LEVELS.contains(&key) {
            return Ok((LevelSource::stock(key)?, None));
        }
        #[cfg(target_arch = "wasm32")]
        let pack = self.browser.open(key)?;
        #[cfg(not(target_arch = "wasm32"))]
        let path = self.paths.get(&key).with_context(|| {
            format!("Community map {key:08x} is missing, install its .eap in Maps")
        })?;
        #[cfg(not(target_arch = "wasm32"))]
        let pack = RetailAssets::load(path)?;
        let source = pack.level_source()?;
        ensure!(
            source.map_key() == key,
            "Community map {key:08x} changed after the map list was opened"
        );
        Ok((source, Some(pack)))
    }

    pub fn for_match(&self, config: &MatchConfig) -> Result<Option<RetailAssets>> {
        config.validate()?;
        if !config.community {
            return Ok(None);
        }
        let (source, pack) = self.open(config.map_key)?;
        ensure!(
            source.content_hash()? == config.content_hash,
            "installed map version differs"
        );
        Ok(pack)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn bundle_data_and_sibling_maps_follow_a_renamed_application() {
        let app = Path::new("Games/Na dobrou noc.app");
        for dir in ["Contents/MacOS", "Contents/Resources"] {
            assert_eq!(application_bundle(&app.join(dir)), Some(app));
        }
        assert_eq!(application_bundle(Path::new("Games/Contents/MacOS")), None);
        assert_eq!(application_bundle(&app.join("MacOS")), None);
        assert_eq!(application_bundle(&app.join("Contents/Frameworks")), None);
    }

    fn map(key: u32, title: &str) -> LevelDescriptor {
        LevelDescriptor {
            key,
            guid: title.into(),
            version: 1,
            title: title.into(),
        }
    }

    #[test]
    fn changed_duplicate_preserves_the_original_and_never_reuses_another_files_bytes() {
        let mut files = BTreeMap::new();
        let mut catalog = Vec::new();
        let original = map(1, "Original");
        let occupied = map(2, "Occupied");
        register_file(&mut files, &mut catalog, &original, "changed", false);
        register_file(&mut files, &mut catalog, &original, "backup", false);
        register_file(&mut files, &mut catalog, &occupied, "existing", false);
        assert_eq!(catalog.len(), 2);
        let (change, loaded) = reassign_file(&mut files, 1, Some(occupied)).unwrap();
        assert!(change.retained);
        assert_eq!(loaded, None);
        assert_eq!(files[&1], ["backup"]);
        assert_eq!(files[&2], ["existing"]);
        let (change, loaded) = reassign_file(&mut files, 1, Some(map(3, "New"))).unwrap();
        assert!(!change.retained);
        assert_eq!(loaded, Some(3));
        assert!(!files.contains_key(&1));
        assert_eq!(files[&3], ["backup"]);
    }

    #[test]
    fn explicit_map_owns_both_the_file_and_descriptor_after_a_key_collision() {
        let mut files = BTreeMap::new();
        let mut catalog = Vec::new();
        let first = map(1, "First");
        let selected = map(1, "Selected");
        register_file(&mut files, &mut catalog, &first, "first", false);
        register_file(&mut files, &mut catalog, &selected, "selected", true);
        register_file(&mut files, &mut catalog, &first, "third", false);
        assert_eq!(catalog, [selected]);
        assert_eq!(files[&1], ["selected"]);
        let (change, loaded) = reassign_file(&mut files, 1, None).unwrap();
        assert!(!change.retained);
        assert_eq!(loaded, None);
        assert!(files.is_empty());
    }
}
