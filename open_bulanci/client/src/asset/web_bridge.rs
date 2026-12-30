use super::handle::RawHandle;
use super::server::AssetServer;
use std::cell::RefCell;
use std::sync::{Arc, OnceLock};
use wasm_bindgen::prelude::*;

static SERVER: OnceLock<Arc<AssetServer>> = OnceLock::new();
thread_local! {
    static PREVIEW:RefCell<Option<String>>=const{RefCell::new(None)};
}

pub fn init(server: Arc<AssetServer>) {
    let _ = SERVER.set(server);
}

fn handle(hex: &str) -> Option<RawHandle> {
    if hex.len() != 16 {
        return None;
    }
    u64::from_str_radix(hex, 16).ok().map(RawHandle)
}

#[wasm_bindgen]
pub fn ob_install_overlay(hex: &str, bytes: Vec<u8>) {
    if let (Some(server), Some(key)) = (SERVER.get(), handle(hex)) {
        server.install_overlay(key, bytes);
    }
}

#[wasm_bindgen]
pub fn ob_remove_overlay(hex: &str) {
    if let (Some(server), Some(key)) = (SERVER.get(), handle(hex)) {
        server.remove_overlay(key);
    }
}

#[wasm_bindgen]
pub fn ob_scene_patch(json: String) {
    if let Some(server) = SERVER.get() {
        server.push_scene_patch(json);
    }
}

#[wasm_bindgen]
pub fn ob_goto_scene(name: String) {
    PREVIEW.with(|preview| preview.replace(Some(name)));
}

pub fn take_preview_goto() -> Option<String> {
    PREVIEW.with(|preview| preview.take())
}

thread_local! {
    static REPLAY:RefCell<Vec<u8>>=const{RefCell::new(Vec::new())};
}

pub fn publish_replay(bytes: Vec<u8>, continues: bool) {
    REPLAY.with(|replay| replay.replace(bytes));
    if let Some(w) = web_sys::window() {
        let name = if continues {
            "ob-replay-part"
        } else {
            "ob-replay"
        };
        if let Ok(event) = web_sys::Event::new(name) {
            let _ = w.dispatch_event(&event);
        }
    }
}

#[wasm_bindgen]
pub fn last_replay() -> Vec<u8> {
    REPLAY.with(|replay| replay.borrow().clone())
}
