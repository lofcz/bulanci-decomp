#[cfg(not(target_arch = "wasm32"))]
mod catalog;

use crate::arena::RetailAssets;
use crate::options::Options;
use anyhow::{ensure, Context, Result};
use bulanci_core::levels::{LevelDescriptor, LevelRuntime, LevelSource, STOCK_LEVELS};
use bulanci_core::lockstep::MatchConfig;
use std::collections::BTreeMap;
#[cfg(not(target_arch = "wasm32"))]
use std::path::Path;
use std::path::PathBuf;

const CZECH: i32 = 1;
#[derive(Default)]
pub struct MapLibrary {
    paths: BTreeMap<u32, PathBuf>,
    #[cfg(target_arch = "wasm32")]
    memory: BTreeMap<u32, std::sync::Arc<[u8]>>,
    pub custom: Option<u32>,
}

#[cfg(not(target_arch = "wasm32"))]
fn game_file(data: &Path) -> PathBuf {
    if !data.is_dir() {
        return data.to_owned();
    }
    let file = data.join("bulanci.exe");
    if file.exists() {
        file
    } else {
        data.join("orig/bulanci.exe")
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub fn find_game(options: &Options) -> Option<PathBuf> {
    if let Some(data) = &options.data {
        return Some(game_file(data));
    }
    let mut files = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        files.push(exe.with_file_name("bulanci.exe"));
        files.push(exe.with_file_name("data").join("bulanci.exe"));
    }
    files.extend([
        PathBuf::from("bulanci.exe"),
        PathBuf::from("orig/bulanci.exe"),
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../orig/bulanci.exe"),
    ]);
    files.into_iter().find(|f| f.is_file())
}

impl MapLibrary {
    pub fn load(
        options: &Options,
        game: Option<&std::path::Path>,
    ) -> Result<(Self, Vec<LevelDescriptor>)> {
        let mut catalog = LevelRuntime::catalog(CZECH)?;
        let mut maps = Self::default();
        #[cfg(target_arch = "wasm32")]
        for (name, bytes) in &options.files.maps {
            let source = LevelSource::from_eap(bytes).with_context(|| format!("loading {name}"))?;
            if options
                .level
                .as_deref()
                .is_some_and(|level| level.eq_ignore_ascii_case(name))
            {
                maps.custom = Some(source.map_key());
            }
            if maps
                .memory
                .insert(source.map_key(), bytes.clone())
                .is_none()
            {
                catalog.push(LevelRuntime::describe(&source, CZECH)?);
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
        if let Some(path) = options.map_path() {
            let descriptor = catalog::describe(&path)?;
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

    pub fn open(&self, key: u32) -> Result<(LevelSource, Option<RetailAssets>)> {
        if STOCK_LEVELS.contains(&key) {
            return Ok((LevelSource::stock(key)?, None));
        }
        #[cfg(target_arch = "wasm32")]
        if let Some(bytes) = self.memory.get(&key) {
            let pack = RetailAssets::from_bytes(bytes)?;
            let source = pack.level_source()?;
            return Ok((source, Some(pack)));
        }
        let path = self.paths.get(&key).with_context(|| {
            format!("Community map {key:08x} is missing, install its .eap in Maps")
        })?;
        let pack = RetailAssets::load(path)?;
        let source = pack.level_source()?;
        ensure!(
            source.map_key() == key,
            "{} changed after the map list was opened",
            path.display()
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
