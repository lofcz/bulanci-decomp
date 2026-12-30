use super::{reassign_file, MapChange};
use crate::arena::RetailAssets;
use anyhow::{bail, Context, Result};
use bulanci_core::levels::{LevelDescriptor, STOCK_LEVELS};
use js_sys::Uint8Array;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;
use std::sync::Arc;
use wasm_bindgen_futures::{spawn_local, JsFuture};
use web_sys::File;

#[derive(Default)]
enum CurrentMap {
    #[default]
    Empty,
    Reading,
    Loaded(u32, Result<Arc<Vec<u8>>, String>),
    Changed(u32, Option<LevelDescriptor>, Arc<Vec<u8>>),
}

fn update_index(file: &File, level: Option<&LevelDescriptor>) {
    let (Some(window), Ok(event)) = (web_sys::window(), web_sys::Event::new("ob-map-changed"))
    else {
        return;
    };
    let _ = js_sys::Reflect::set(&event, &"file".into(), file);
    if let Some(entry) = level.and_then(|level| serde_json::to_string(level).ok()) {
        let _ = js_sys::Reflect::set(&event, &"entry".into(), &entry.into());
    }
    let _ = window.dispatch_event(&event);
}

#[derive(Default)]
pub(super) struct Maps {
    pub files: BTreeMap<u32, Vec<File>>,
    current: Rc<RefCell<CurrentMap>>,
}

impl Maps {
    pub fn take_change(&mut self) -> Option<MapChange> {
        let mut current = self.current.borrow_mut();
        if !matches!(*current, CurrentMap::Changed(..)) {
            return None;
        }
        let CurrentMap::Changed(old, level, bytes) = std::mem::take(&mut *current) else {
            unreachable!()
        };
        let (change, loaded) = reassign_file(&mut self.files, old, level)?;
        if let Some(key) = loaded {
            *current = CurrentMap::Loaded(key, Ok(bytes));
        }
        Some(change)
    }

    pub fn ready(&self, key: u32) -> Result<bool> {
        if STOCK_LEVELS.contains(&key) {
            return Ok(true);
        }
        let file = self
            .files
            .get(&key)
            .and_then(|files| files.first())
            .with_context(|| format!("Community map {key:08x} is missing or changed"))?;
        let mut current = self.current.borrow_mut();
        match &*current {
            CurrentMap::Reading | CurrentMap::Changed(..) => return Ok(false),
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
                .map(|buffer| Arc::new(Uint8Array::new(&buffer).to_vec()))
                .map_err(|error| format!("Could not read {}: {error:?}", file.name()));
            let loaded = match bytes {
                Ok(bytes) if bulanci_core::eap::map_key(&bytes) != key => {
                    let level = super::describe_shared_map(&bytes).ok();
                    update_index(&file, level.as_ref());
                    CurrentMap::Changed(key, level, bytes)
                }
                data => CurrentMap::Loaded(key, data),
            };
            *result.borrow_mut() = loaded;
        });
        Ok(false)
    }

    pub fn open(&self, key: u32) -> Result<RetailAssets> {
        let file = self
            .files
            .get(&key)
            .and_then(|files| files.first())
            .context("Select the community map with the game files")?;
        match &*self.current.borrow() {
            CurrentMap::Loaded(id, Ok(bytes)) if *id == key => {
                RetailAssets::from_shared(bytes).with_context(|| format!("loading {}", file.name()))
            }
            _ => bail!("{} has not finished loading", file.name()),
        }
    }
}
