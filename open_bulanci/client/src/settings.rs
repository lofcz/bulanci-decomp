#[cfg(not(target_arch = "wasm32"))]
mod file;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) use file::replace as write_replay;
mod legacy;
mod merge;
#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests;
#[cfg(target_arch = "wasm32")]
mod web;
#[cfg(target_os = "windows")]
mod windows;

use crate::menus::{ScoreRow, Settings};
use anyhow::Result;
use bulanci_core::levels::{LevelDescriptor, LevelRuntime};
use merge::Edit;
use serde_json::Value;
use std::path::PathBuf;
use std::sync::Mutex;

pub const LEGACY_HKLM_SUBKEY: &str = r"Software\SleepTeam\Bulanci";
pub const OPEN_HKCU_SUBKEY: &str = r"Software\OpenBulanci";
pub const PORTABLE_FILENAME: &str = "config.json";
pub const KEY_WINDOWED: &str = "Windowed";
pub const KEY_CONFIG: &str = "Config";
const PLAYER_SETTINGS: &str = "GameSettings";

pub trait SettingsStore: Send + Sync {
    fn get_u32(&self, key: &str) -> Option<u32>;
    fn set_u32(&self, key: &str, value: u32);
    fn get_bytes(&self, key: &str) -> Option<Vec<u8>>;
    fn set_bytes(&self, key: &str, value: &[u8]);

    fn loaded(&self, _settings: &Settings) {}

    fn save_settings(&self, settings: &Settings) {
        if let Ok(bytes) = serde_json::to_vec(settings) {
            self.set_bytes(PLAYER_SETTINGS, &bytes);
            self.set_u32(KEY_WINDOWED, u32::from(!settings.fullscreen));
        }
    }
}

#[derive(Default)]
pub struct MemoryStore(Mutex<std::collections::BTreeMap<String, Vec<u8>>>);

impl SettingsStore for MemoryStore {
    fn get_bytes(&self, key: &str) -> Option<Vec<u8>> {
        self.0.lock().unwrap().get(key).cloned()
    }

    fn set_bytes(&self, key: &str, value: &[u8]) {
        self.0.lock().unwrap().insert(key.into(), value.to_vec());
    }

    fn get_u32(&self, key: &str) -> Option<u32> {
        Some(u32::from_le_bytes(self.get_bytes(key)?.try_into().ok()?))
    }

    fn set_u32(&self, key: &str, value: u32) {
        self.set_bytes(key, &value.to_le_bytes());
    }
}

pub fn load(store: &dyn SettingsStore) -> Settings {
    load_with_levels(store, &LevelRuntime::catalog(0).unwrap_or_default())
}

pub fn load_with_levels(store: &dyn SettingsStore, levels: &[LevelDescriptor]) -> Settings {
    let saved = store
        .get_bytes(PLAYER_SETTINGS)
        .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok());
    let original = || legacy::read(&crate::config_blob::load(store)?, levels).ok();
    let mut settings: Settings = saved
        .as_ref()
        .and_then(|value| serde_json::from_value(value.clone()).ok())
        .or_else(original)
        .unwrap_or_default();
    if saved
        .as_ref()
        .and_then(|value| value["fullscreen"].as_bool())
        .is_none()
    {
        if let Some(windowed) = store.get_u32(KEY_WINDOWED) {
            settings.fullscreen = windowed == 0;
        }
    }
    store.loaded(&settings);
    if let Some(saved) = saved.as_ref().and_then(Value::as_object) {
        let missing = |key: &str| !saved.contains_key(key);
        let fields = [
            "lobby",
            "profiles",
            "level",
            "mode",
            "weapon_mode",
            "limits",
            "records",
            "history_page",
            "music",
            "effects",
        ];
        if fields.into_iter().any(missing) {
            if let Some(retail) = original() {
                if missing("lobby") {
                    settings.lobby = retail.lobby;
                }
                if missing("profiles") {
                    settings.profiles = retail.profiles;
                }
                if missing("level") && missing("level_guid") {
                    settings.level = retail.level;
                    settings.level_guid = retail.level_guid;
                }
                if missing("mode") {
                    settings.mode = retail.mode;
                }
                if missing("weapon_mode") {
                    settings.weapon_mode = retail.weapon_mode;
                }
                if missing("limits") {
                    settings.limits = retail.limits;
                }
                if missing("records") {
                    settings.records = retail.records;
                }
                if missing("history_page") {
                    settings.history_page = retail.history_page;
                }
                if missing("music") && missing("effects") {
                    settings.music = retail.music;
                    settings.effects = retail.effects;
                }
            }
            match (missing("music"), missing("effects")) {
                (true, false) => settings.music = 100u8.saturating_sub(settings.effects),
                (false, true) => settings.effects = 100u8.saturating_sub(settings.music),
                _ => {}
            }
        }
    }
    settings.normalize_lobby();
    let selected = (settings.level, &settings.level_guid);
    for (key, guid) in std::iter::once(selected).chain(levels.iter().map(|l| (l.key, &l.guid))) {
        if settings.records.is_empty() {
            break;
        }
        if guid.is_empty() {
            continue;
        }
        if let Some(board) = settings.records.remove(&key.to_string()) {
            let rows = settings.records.entry(guid.clone()).or_default();
            ScoreRow::merge_level_records(rows, board);
        }
    }
    settings
}

pub fn save(store: &dyn SettingsStore, settings: &Settings) {
    store.save_settings(settings);
}

#[derive(Clone, Copy)]
enum Change<'a> {
    Number(&'a str, u32),
    Bytes(&'a str, &'a [u8]),
    Preferences(Edit<'a>),
}

trait Backend: Send + Sync {
    fn number(&self, key: &str) -> Option<u32>;
    fn bytes(&self, key: &str) -> Option<Vec<u8>>;
    fn write(&self, change: Change<'_>) -> Result<()>;
}

struct Preferences<B> {
    backend: B,
    previous: Mutex<Option<Value>>,
}

impl<B: Backend> Preferences<B> {
    fn new(backend: B) -> Self {
        Self {
            backend,
            previous: Mutex::default(),
        }
    }

    fn write(&self, change: Change<'_>) -> bool {
        if let Err(error) = self.backend.write(change) {
            eprintln!("[settings] save failed: {error:#}");
            return false;
        }
        true
    }
}

impl<B: Backend> SettingsStore for Preferences<B> {
    fn get_u32(&self, key: &str) -> Option<u32> {
        self.backend.number(key)
    }

    fn set_u32(&self, key: &str, value: u32) {
        self.write(Change::Number(key, value));
    }

    fn get_bytes(&self, key: &str) -> Option<Vec<u8>> {
        self.backend.bytes(key)
    }

    fn set_bytes(&self, key: &str, value: &[u8]) {
        self.write(Change::Bytes(key, value));
    }

    fn loaded(&self, settings: &Settings) {
        *self.previous.lock().unwrap() = serde_json::to_value(settings).ok();
    }

    fn save_settings(&self, settings: &Settings) {
        let Ok(current) = serde_json::to_value(settings) else {
            return;
        };
        let mut previous = self.previous.lock().unwrap();
        let change = Change::Preferences(Edit {
            previous: previous.as_ref(),
            current: &current,
        });
        if self.write(change) {
            *previous = Some(current);
        }
    }
}

#[cfg(target_os = "android")]
use crate::android::files as user_dir;

#[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
fn user_dir() -> Option<PathBuf> {
    let env = |name| {
        std::env::var_os(name)
            .map(PathBuf::from)
            .filter(|dir| dir.is_absolute())
    };
    #[cfg(target_os = "windows")]
    let dir = env("LOCALAPPDATA")
        .or_else(|| env("APPDATA"))
        .map(|dir| dir.join("OpenBulanci"));
    #[cfg(target_os = "macos")]
    let dir = env("HOME").map(|dir| dir.join("Library/Application Support/OpenBulanci"));
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    let dir = env("XDG_CONFIG_HOME")
        .or_else(|| env("HOME").map(|home| home.join(".config")))
        .map(|dir| dir.join("open_bulanci"));
    dir.or_else(|| Some(std::env::current_exe().ok()?.parent()?.to_owned()))
}

pub fn data_dir() -> Option<PathBuf> {
    #[cfg(target_arch = "wasm32")]
    {
        None
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        file::portable_dir().or_else(user_dir)
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn save_replay_part(part: u64, bytes: &[u8]) -> Result<()> {
    #[cfg(target_os = "android")]
    let dir = crate::android::shared();
    #[cfg(not(target_os = "android"))]
    let dir = data_dir();
    let dir = dir.ok_or_else(|| anyhow::anyhow!("no replay directory"))?;
    file::save_replay_part(&dir, part, bytes)
}

pub fn default_store() -> Box<dyn SettingsStore> {
    #[cfg(target_arch = "wasm32")]
    {
        Box::new(Preferences::new(web::LocalStorage))
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        if let Some(dir) = file::portable_dir() {
            return Box::new(Preferences::new(file::FileStore(
                dir.join(PORTABLE_FILENAME),
            )));
        }
        let dir = user_dir().unwrap_or_else(|| PathBuf::from("."));
        let store = file::FileStore(dir.join(PORTABLE_FILENAME));
        #[cfg(target_os = "windows")]
        let store = windows::WindowsStore { fallback: store };
        Box::new(Preferences::new(store))
    }
}
