#[cfg(target_arch = "wasm32")]
mod browser;
#[cfg(not(target_arch = "wasm32"))]
mod catalog;

use crate::arena::RetailAssets;
use crate::options::Options;
#[cfg(not(target_arch = "wasm32"))]
use anyhow::Context;
use anyhow::{ensure, Result};
use bulanci_core::eap::Archive;
use bulanci_core::levels::{LevelDescriptor, LevelRuntime, LevelSource, STOCK_LEVELS};
use bulanci_core::lockstep::MatchConfig;
#[cfg(not(target_arch = "wasm32"))]
use std::collections::BTreeMap;
#[cfg(not(target_arch = "wasm32"))]
use std::path::{Path, PathBuf};

const CZECH: i32 = 1;

pub fn describe_map(bytes: &[u8]) -> Result<LevelDescriptor> {
    let (archive, _) = Archive::parse(bytes)?;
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
pub struct MapLibrary {
    #[cfg(not(target_arch = "wasm32"))]
    paths: BTreeMap<u32, PathBuf>,
    #[cfg(target_arch = "wasm32")]
    browser: browser::Maps,
    pub custom: Option<u32>,
}

#[cfg(not(target_arch = "wasm32"))]
pub fn find_game(options: &Options) -> Option<PathBuf> {
    if let Some(data) = &options.data {
        return Some(RetailAssets::game_file(data));
    }
    let exe = std::env::current_exe().ok();
    let roots = [exe.as_deref().and_then(Path::parent), Some(Path::new("."))];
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
            match maps.browser.files.entry(level.key) {
                std::collections::btree_map::Entry::Vacant(slot) => {
                    slot.insert(file.clone());
                    catalog.push(level.clone());
                }
                std::collections::btree_map::Entry::Occupied(mut slot) if explicit => {
                    slot.insert(file.clone());
                }
                _ => {}
            }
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
    pub(crate) fn take_change(&mut self) -> Option<(u32, Option<LevelDescriptor>)> {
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
