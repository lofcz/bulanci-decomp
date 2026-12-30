use crate::arena::RetailAssets;
use anyhow::{bail, Context, Result};
use js_sys::Uint8Array;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;
use wasm_bindgen_futures::{spawn_local, JsFuture};
use web_sys::File;

#[derive(Default)]
enum CurrentMap {
    #[default]
    Empty,
    Reading,
    Loaded(u32, Result<Vec<u8>, String>),
}

#[derive(Default)]
pub(super) struct Maps {
    pub files: BTreeMap<u32, File>,
    current: Rc<RefCell<CurrentMap>>,
}

impl Maps {
    pub fn ready(&self, key: u32) -> Result<bool> {
        let Some(file) = self.files.get(&key) else {
            return Ok(true);
        };
        let mut current = self.current.borrow_mut();
        match &*current {
            CurrentMap::Reading => return Ok(false),
            CurrentMap::Loaded(id, data) if *id == key => {
                if let Err(message) = data {
                    bail!("{message}");
                }
                return Ok(true);
            }
            _ => {}
        }
        *current = CurrentMap::Reading;
        let result = Rc::clone(&self.current);
        let file = file.clone();
        spawn_local(async move {
            let bytes = JsFuture::from(file.array_buffer())
                .await
                .map(|buffer| Uint8Array::new(&buffer).to_vec())
                .map_err(|error| format!("Could not read {}: {error:?}", file.name()));
            *result.borrow_mut() = CurrentMap::Loaded(key, bytes);
        });
        Ok(false)
    }

    pub fn open(&self, key: u32) -> Result<RetailAssets> {
        let file = self
            .files
            .get(&key)
            .context("Select the community map with the game files")?;
        match &*self.current.borrow() {
            CurrentMap::Loaded(id, Ok(bytes)) if *id == key => {
                RetailAssets::from_bytes(bytes).with_context(|| format!("loading {}", file.name()))
            }
            _ => bail!("{} has not finished loading", file.name()),
        }
    }
}
