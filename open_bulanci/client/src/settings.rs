#![allow(dead_code)]

pub const LEGACY_HKLM_SUBKEY: &str = r"Software\SleepTeam\Bulanci";

pub const OPEN_HKCU_SUBKEY: &str = r"Software\OpenBulanci";

pub const PORTABLE_FILENAME: &str = "config.json";

pub const KEY_WINDOWED: &str = "Windowed";

pub const KEY_CONFIG: &str = "Config";

pub trait SettingsStore: Send + Sync {
    fn get_u32(&self, key: &str) -> Option<u32>;

    fn set_u32(&self, key: &str, value: u32);

    fn get_bytes(&self, key: &str) -> Option<Vec<u8>>;

    fn set_bytes(&self, key: &str, value: &[u8]);
}

const PLAYER_SETTINGS: &str = "GameSettings";

pub fn load(store: &dyn SettingsStore) -> crate::menus::Settings {
    let mut settings: crate::menus::Settings = store
        .get_bytes(PLAYER_SETTINGS)
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default();
    if let Some(v) = store.get_u32(KEY_WINDOWED) {
        settings.fullscreen = v == 0;
    }
    settings
}

pub fn save(store: &dyn SettingsStore, settings: &crate::menus::Settings) {
    if let Ok(bytes) = serde_json::to_vec(settings) {
        store.set_bytes(PLAYER_SETTINGS, &bytes);
        store.set_u32(KEY_WINDOWED, u32::from(!settings.fullscreen));
    }
}

pub fn default_store() -> Box<dyn SettingsStore> {
    #[cfg(target_arch = "wasm32")]
    {
        Box::new(wasm_backend::LocalStorageStore::new())
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        select_native_store()
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn select_native_store() -> Box<dyn SettingsStore> {
    use std::path::PathBuf;

    let portable_path: Option<PathBuf> = exe_relative_path(PORTABLE_FILENAME);
    if let Some(p) = &portable_path {
        if p.is_file() {
            match check_portable_validity(p) {
                Ok(()) => {
                    eprintln!("[settings] portable mode: {}", p.display());
                    return Box::new(file_backend::FileStore::new_at(p.clone()));
                }
                Err(reason) => {
                    eprintln!(
                        "[settings] {} exists but is rejected for portable mode ({reason}); \
                         falling through to platform default",
                        p.display()
                    );
                }
            }
        }
    }

    #[cfg(target_os = "windows")]
    {
        return Box::new(windows_backend::WindowsStore::new(portable_path));
    }

    #[cfg(not(target_os = "windows"))]
    {
        match portable_path {
            Some(p) => Box::new(file_backend::FileStore::new_at(p)),
            None => {
                eprintln!("[settings] cannot resolve executable path; settings will not persist");
                Box::new(NullStore)
            }
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn exe_relative_path(filename: &str) -> Option<std::path::PathBuf> {
    let exe = std::env::current_exe().ok()?;
    Some(exe.parent()?.join(filename))
}

#[cfg(not(target_arch = "wasm32"))]
fn check_portable_validity(path: &std::path::Path) -> Result<(), String> {
    let bytes = std::fs::read(path).map_err(|e| format!("read failed: {e}"))?;
    if bytes.iter().all(|b| b.is_ascii_whitespace()) {
        return Ok(());
    }
    serde_json::from_slice::<file_backend::Document>(&bytes)
        .map(|_| ())
        .map_err(|e| format!("invalid JSON: {e}"))
}

#[cfg(not(target_arch = "wasm32"))]
struct NullStore;

#[cfg(not(target_arch = "wasm32"))]
impl SettingsStore for NullStore {
    fn get_u32(&self, _key: &str) -> Option<u32> {
        None
    }
    fn set_u32(&self, _key: &str, _value: u32) {}
    fn get_bytes(&self, _key: &str) -> Option<Vec<u8>> {
        None
    }
    fn set_bytes(&self, _key: &str, _value: &[u8]) {}
}

#[cfg(not(target_arch = "wasm32"))]
mod file_backend {
    use super::SettingsStore;
    use base64::Engine;
    use std::collections::BTreeMap;
    use std::path::PathBuf;
    use std::sync::Mutex;

    #[derive(Default, serde::Serialize, serde::Deserialize)]
    pub(super) struct Document {
        #[serde(default)]
        dwords: BTreeMap<String, u32>,
        #[serde(default)]
        binary_b64: BTreeMap<String, String>,
    }

    pub struct FileStore {
        path: PathBuf,
        inner: Mutex<Document>,
    }

    impl FileStore {
        pub fn new_at(path: PathBuf) -> Self {
            let doc = load_or_default(&path);
            FileStore {
                path,
                inner: Mutex::new(doc),
            }
        }

        fn write_back(&self, doc: &Document) {
            if let Some(parent) = self.path.parent() {
                if !parent.as_os_str().is_empty() {
                    if let Err(e) = std::fs::create_dir_all(parent) {
                        eprintln!("[settings] cannot create dir {}: {e}", parent.display());
                        return;
                    }
                }
            }
            let tmp = self.path.with_extension("json.tmp");
            let bytes = match serde_json::to_vec_pretty(doc) {
                Ok(b) => b,
                Err(e) => {
                    eprintln!("[settings] serialize failed: {e}");
                    return;
                }
            };
            if let Err(e) = std::fs::write(&tmp, &bytes) {
                eprintln!("[settings] cannot write {}: {e}", tmp.display());
                return;
            }
            if let Err(e) = std::fs::rename(&tmp, &self.path) {
                eprintln!(
                    "[settings] rename {} -> {} failed: {e}",
                    tmp.display(),
                    self.path.display()
                );
            }
        }
    }

    impl SettingsStore for FileStore {
        fn get_u32(&self, key: &str) -> Option<u32> {
            self.inner.lock().ok()?.dwords.get(key).copied()
        }

        fn set_u32(&self, key: &str, value: u32) {
            let snapshot = {
                let Ok(mut g) = self.inner.lock() else { return };
                g.dwords.insert(key.to_string(), value);
                clone_doc(&g)
            };
            self.write_back(&snapshot);
        }

        fn get_bytes(&self, key: &str) -> Option<Vec<u8>> {
            let s = self.inner.lock().ok()?.binary_b64.get(key)?.clone();
            base64::engine::general_purpose::STANDARD.decode(s).ok()
        }

        fn set_bytes(&self, key: &str, value: &[u8]) {
            let encoded = base64::engine::general_purpose::STANDARD.encode(value);
            let snapshot = {
                let Ok(mut g) = self.inner.lock() else { return };
                g.binary_b64.insert(key.to_string(), encoded);
                clone_doc(&g)
            };
            self.write_back(&snapshot);
        }
    }

    fn clone_doc(d: &Document) -> Document {
        Document {
            dwords: d.dwords.clone(),
            binary_b64: d.binary_b64.clone(),
        }
    }

    fn load_or_default(path: &PathBuf) -> Document {
        match std::fs::read(path) {
            Ok(bytes) if bytes.iter().all(|b| b.is_ascii_whitespace()) => Document::default(),
            Ok(bytes) => serde_json::from_slice(&bytes).unwrap_or_else(|e| {
                eprintln!(
                    "[settings] {} is corrupt ({e}); starting fresh",
                    path.display()
                );
                Document::default()
            }),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Document::default(),
            Err(e) => {
                eprintln!("[settings] cannot read {}: {e}", path.display());
                Document::default()
            }
        }
    }
}

#[cfg(all(not(target_arch = "wasm32"), target_os = "windows"))]
mod windows_backend {
    use super::{file_backend::FileStore, SettingsStore, LEGACY_HKLM_SUBKEY, OPEN_HKCU_SUBKEY};
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicBool, Ordering};
    use winreg::enums::*;
    use winreg::RegKey;

    pub struct WindowsStore {
        fallback: Option<FileStore>,
        fallback_path: Option<PathBuf>,
        fallback_logged: AtomicBool,
    }

    impl WindowsStore {
        pub fn new(fallback_path: Option<PathBuf>) -> Self {
            let fallback = fallback_path.clone().map(FileStore::new_at);
            WindowsStore {
                fallback,
                fallback_path,
                fallback_logged: AtomicBool::new(false),
            }
        }

        fn use_fallback(&self) -> Option<&FileStore> {
            let fs = self.fallback.as_ref()?;
            if !self.fallback_logged.swap(true, Ordering::Relaxed) {
                if let Some(p) = &self.fallback_path {
                    eprintln!("[settings] registry unavailable; using {}", p.display());
                }
            }
            Some(fs)
        }

        fn fallback_file_exists(&self) -> bool {
            self.fallback_path.as_ref().map_or(false, |p| p.is_file())
        }

        fn open_ours_for_read() -> Option<RegKey> {
            RegKey::predef(HKEY_CURRENT_USER)
                .open_subkey(OPEN_HKCU_SUBKEY)
                .ok()
        }

        fn open_legacy_for_read() -> Option<RegKey> {
            RegKey::predef(HKEY_LOCAL_MACHINE)
                .open_subkey_with_flags(LEGACY_HKLM_SUBKEY, KEY_READ)
                .ok()
        }

        fn open_ours_for_write() -> Option<RegKey> {
            RegKey::predef(HKEY_CURRENT_USER)
                .create_subkey(OPEN_HKCU_SUBKEY)
                .map(|(k, _)| k)
                .ok()
        }
    }

    impl SettingsStore for WindowsStore {
        fn get_u32(&self, key: &str) -> Option<u32> {
            if let Some(k) = Self::open_ours_for_read() {
                if let Ok(v) = k.get_value::<u32, _>(key) {
                    return Some(v);
                }
            }
            if let Some(k) = Self::open_legacy_for_read() {
                if let Ok(v) = k.get_value::<u32, _>(key) {
                    return Some(v);
                }
            }
            if self.fallback_file_exists() {
                if let Some(fs) = self.fallback.as_ref() {
                    return fs.get_u32(key);
                }
            }
            None
        }

        fn set_u32(&self, key: &str, value: u32) {
            if let Some(k) = Self::open_ours_for_write() {
                if k.set_value(key, &value).is_ok() {
                    return;
                }
            }
            if let Some(fs) = self.use_fallback() {
                fs.set_u32(key, value);
            } else {
                eprintln!("[settings] no writable backend for u32 key '{key}'");
            }
        }

        fn get_bytes(&self, key: &str) -> Option<Vec<u8>> {
            if let Some(k) = Self::open_ours_for_read() {
                if let Ok(v) = k.get_raw_value(key) {
                    if v.vtype == REG_BINARY {
                        return Some(v.bytes.into_owned());
                    }
                }
            }
            if let Some(k) = Self::open_legacy_for_read() {
                if let Ok(v) = k.get_raw_value(key) {
                    if v.vtype == REG_BINARY {
                        return Some(v.bytes.into_owned());
                    }
                }
            }
            if self.fallback_file_exists() {
                if let Some(fs) = self.fallback.as_ref() {
                    return fs.get_bytes(key);
                }
            }
            None
        }

        fn set_bytes(&self, key: &str, value: &[u8]) {
            if let Some(k) = Self::open_ours_for_write() {
                let raw = winreg::RegValue {
                    vtype: REG_BINARY,
                    bytes: value.to_vec().into(),
                };
                if k.set_raw_value(key, &raw).is_ok() {
                    return;
                }
            }
            if let Some(fs) = self.use_fallback() {
                fs.set_bytes(key, value);
            } else {
                eprintln!("[settings] no writable backend for bytes key '{key}'");
            }
        }
    }
}

#[cfg(target_arch = "wasm32")]
mod wasm_backend {
    use super::{SettingsStore, OPEN_HKCU_SUBKEY};
    use base64::Engine;

    pub struct LocalStorageStore;

    impl LocalStorageStore {
        pub fn new() -> Self {
            LocalStorageStore
        }

        fn make_key(name: &str) -> String {
            format!("bulanci/{}/{}", OPEN_HKCU_SUBKEY.replace('\\', "/"), name)
        }

        fn storage() -> Option<web_sys::Storage> {
            web_sys::window()?.local_storage().ok()?
        }
        fn get_item(key: &str) -> Option<String> {
            Self::storage()?.get_item(&Self::make_key(key)).ok()?
        }
        fn set_item(key: &str, value: &str) {
            if let Some(store) = Self::storage() {
                let _ = store.set_item(&Self::make_key(key), value);
            }
        }
    }

    impl SettingsStore for LocalStorageStore {
        fn get_u32(&self, key: &str) -> Option<u32> {
            Self::get_item(key)?.parse::<u32>().ok()
        }

        fn set_u32(&self, key: &str, value: u32) {
            Self::set_item(key, &value.to_string());
        }

        fn get_bytes(&self, key: &str) -> Option<Vec<u8>> {
            let s = Self::get_item(key)?;
            let b64 = s.strip_prefix("b64:")?;
            base64::engine::general_purpose::STANDARD.decode(b64).ok()
        }

        fn set_bytes(&self, key: &str, value: &[u8]) {
            let encoded = format!(
                "b64:{}",
                base64::engine::general_purpose::STANDARD.encode(value)
            );
            Self::set_item(key, &encoded);
        }
    }
}
