use super::{
    file, Backend, Change, KEY_CONFIG, KEY_WINDOWED, LEGACY_HKLM_SUBKEY, OPEN_HKCU_SUBKEY,
    PLAYER_SETTINGS,
};
use crate::gameplay::LAST_REPLAY;
use anyhow::Result;
use winreg::{enums::*, RegKey, RegValue};

pub(super) struct WindowsStore {
    pub fallback: file::FileStore,
}

impl WindowsStore {
    fn read<T>(key: &str, get: impl Fn(RegKey) -> Option<T>) -> Option<T> {
        let user = RegKey::predef(HKEY_CURRENT_USER);
        if let Some(value) = user.open_subkey(OPEN_HKCU_SUBKEY).ok().and_then(&get) {
            return Some(value);
        }
        if !matches!(key, KEY_CONFIG | KEY_WINDOWED) {
            return None;
        }
        for path in [
            r"Software\Classes\VirtualStore\MACHINE\SOFTWARE\WOW6432Node\SleepTeam\Bulanci",
            r"Software\Classes\VirtualStore\MACHINE\SOFTWARE\SleepTeam\Bulanci",
        ] {
            if let Some(value) = user.open_subkey(path).ok().and_then(&get) {
                return Some(value);
            }
        }
        let machine = RegKey::predef(HKEY_LOCAL_MACHINE);
        [KEY_READ | KEY_WOW64_32KEY, KEY_READ]
            .into_iter()
            .find_map(|flags| {
                machine
                    .open_subkey_with_flags(LEGACY_HKLM_SUBKEY, flags)
                    .ok()
                    .and_then(&get)
            })
    }

    fn write_user(&self, change: Change<'_>, previous: Option<&[u8]>) -> Result<()> {
        let (root, _) = RegKey::predef(HKEY_CURRENT_USER).create_subkey(OPEN_HKCU_SUBKEY)?;
        let binary = |key: &str, bytes: &[u8]| {
            root.set_raw_value(
                key,
                &RegValue {
                    vtype: REG_BINARY,
                    bytes: bytes.into(),
                },
            )
        };
        match change {
            Change::Number(key, value) => root.set_value(key, &value)?,
            Change::Bytes(key, bytes) => binary(key, bytes)?,
            Change::Preferences(edit) => {
                let (bytes, windowed) = edit.merge(previous)?;
                binary(PLAYER_SETTINGS, &bytes)?;
                root.set_value(KEY_WINDOWED, &windowed)?;
            }
        }
        Ok(())
    }
}

impl Backend for WindowsStore {
    fn number(&self, key: &str) -> Option<u32> {
        self.fallback
            .number(key)
            .or_else(|| Self::read(key, |root| root.get_value(key).ok()))
    }

    fn bytes(&self, key: &str) -> Option<Vec<u8>> {
        self.fallback.bytes(key).or_else(|| {
            Self::read(key, |root| {
                let raw = root.get_raw_value(key).ok()?;
                if key == LAST_REPLAY && !(1..=file::MAX_MATCH_BYTES).contains(&raw.bytes.len()) {
                    return None;
                }
                (raw.vtype == REG_BINARY).then(|| raw.bytes.into_owned())
            })
        })
    }

    fn write(&self, change: Change<'_>) -> Result<()> {
        if matches!(
            change,
            Change::Bytes(LAST_REPLAY | crate::competition::SAVED_GAME, _)
        ) {
            return self.fallback.write(change);
        }
        let path = &self.fallback.0;
        let _lock = file::lock(&path.with_file_name("registry.lock")).ok();
        let previous = match change {
            Change::Preferences(_) => self.bytes(PLAYER_SETTINGS),
            _ => None,
        };
        let fallback = || self.fallback.write_with_base(change, previous.as_deref());
        if path.is_file() {
            return fallback();
        }
        self.write_user(change, previous.as_deref())
            .or_else(|error| {
                eprintln!(
                    "[settings] cannot save to HKCU ({error}), using {}",
                    path.display()
                );
                fallback()
            })
    }
}
