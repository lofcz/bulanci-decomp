use super::{Backend, Change, KEY_WINDOWED, OPEN_HKCU_SUBKEY, PLAYER_SETTINGS};
use anyhow::{anyhow, Context, Result};
use base64::{engine::general_purpose::STANDARD, Engine};
use web_sys::Storage;

pub(super) struct LocalStorage;

thread_local! {
    static ARENA: std::cell::RefCell<Option<Vec<u8>>> = const { std::cell::RefCell::new(None) };
}

#[wasm_bindgen::prelude::wasm_bindgen]
pub fn restore_arena(bytes: Vec<u8>) {
    ARENA.with(|saved| saved.replace(Some(bytes)));
}

fn name(key: &str) -> String {
    format!("bulanci/{}/{key}", OPEN_HKCU_SUBKEY.replace('\\', "/"))
}

fn storage() -> Option<Storage> {
    web_sys::window()?.local_storage().ok()?
}

impl Backend for LocalStorage {
    fn number(&self, key: &str) -> Option<u32> {
        storage()?.get_item(&name(key)).ok()??.parse().ok()
    }

    fn bytes(&self, key: &str) -> Option<Vec<u8>> {
        if key == crate::competition::SAVED_GAME {
            return ARENA.with(|saved| saved.borrow().clone());
        }
        let item = storage()?.get_item(&name(key)).ok()??;
        STANDARD.decode(item.strip_prefix("b64:")?).ok()
    }

    fn write(&self, change: Change<'_>) -> Result<()> {
        if let Change::Bytes(crate::competition::SAVED_GAME, bytes) = change {
            restore_arena(bytes.to_vec());
            return Ok(());
        }
        let storage = storage().context("localStorage unavailable")?;
        let set = |key: &str, value: &str| {
            storage
                .set_item(&name(key), value)
                .map_err(|error| anyhow!("cannot save {key} to localStorage: {error:?}"))
        };
        let binary = |key: &str, data: &[u8]| set(key, &format!("b64:{}", STANDARD.encode(data)));
        match change {
            Change::Number(key, value) => set(key, &value.to_string()),
            Change::Bytes(key, data) => binary(key, data),
            Change::Preferences(edit) => {
                let (bytes, windowed) = edit.merge(self.bytes(PLAYER_SETTINGS).as_deref())?;
                binary(PLAYER_SETTINGS, &bytes)?;
                set(KEY_WINDOWED, &windowed.to_string())
            }
        }
    }
}
