use crate::arena::RetailAssets;
use crate::options::Options;
use anyhow::{ensure, Context, Result};
use bulanci_core::levels::{LevelDescriptor, LevelRuntime, LevelSource, STOCK_LEVELS};
use bulanci_core::lockstep::MatchConfig;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

const CZECH: i32 = 1;
#[derive(Default)]
pub struct MapLibrary {
    paths: BTreeMap<u32, PathBuf>,
    #[cfg(target_arch = "wasm32")]
    memory: BTreeMap<u32, std::sync::Arc<[u8]>>,
    pub custom: Option<u32>,
}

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
    pub fn load(options: &Options, game: Option<&Path>) -> Result<(Self, Vec<LevelDescriptor>)> {
        let mut catalog = LevelRuntime::catalog(CZECH)?;
        let mut maps = Self::default();
        #[cfg(target_arch = "wasm32")]
        for bytes in &options.files.maps {
            let source = LevelSource::from_eap(bytes)?;
            if maps
                .memory
                .insert(source.map_key(), bytes.clone())
                .is_none()
            {
                catalog.push(LevelRuntime::describe(&source, CZECH)?);
            }
        }
        if let Some(path) = options.map_path() {
            maps.custom = Some(maps.register(path, &mut catalog)?);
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
        for path in files {
            if let Err(e) = maps.register(path, &mut catalog) {
                eprintln!("Skipped map {e:#}");
            }
        }
        catalog[STOCK_LEVELS.len()..].sort_by_cached_key(|d| d.title.to_lowercase());
        Ok((maps, catalog))
    }

    fn register(&mut self, path: PathBuf, catalog: &mut Vec<LevelDescriptor>) -> Result<u32> {
        let bytes = std::fs::read(&path).with_context(|| format!("reading {}", path.display()))?;
        let source =
            LevelSource::from_eap(&bytes).with_context(|| format!("loading {}", path.display()))?;
        let key = source.map_key();
        if let std::collections::btree_map::Entry::Vacant(slot) = self.paths.entry(key) {
            let descriptor = LevelRuntime::describe(&source, CZECH)
                .with_context(|| format!("describing {}", path.display()))?;
            slot.insert(path);
            catalog.push(descriptor);
        }
        Ok(key)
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
