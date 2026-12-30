#[cfg(not(target_arch = "wasm32"))]
use anyhow::Result;
#[cfg(not(target_arch = "wasm32"))]
use bulanci_client::options;
use bulanci_client::{options::Options, window};
#[cfg(not(target_arch = "wasm32"))]
use bulanci_core::replay::Replay;

#[cfg(not(target_arch = "wasm32"))]
fn main() -> Result<()> {
    let options = Options::parse(std::env::args().skip(1))?;
    if options.help {
        println!("{}", options::HELP);
        return Ok(());
    }
    if let Some(path) = &options.verify {
        let replay = Replay::load(path)?;
        let snapshot = replay.verify()?;
        let hash = snapshot
            .hash
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<String>();
        println!(
            "Verified {} frames through tick {}   {hash}",
            replay.len(),
            snapshot.tick
        );
        return Ok(());
    }
    if options.headless {
        window::headless(options)
    } else {
        window::run(options)
    }
}

#[cfg(target_arch = "wasm32")]
fn main() {}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn start_game(
    executable: Vec<u8>,
    maps: js_sys::Array,
    replay: Vec<u8>,
    arguments: js_sys::Array,
) -> Result<(), wasm_bindgen::JsValue> {
    let args = arguments.iter().filter_map(|s| s.as_string());
    let mut options = Options::parse(args).map_err(|e| format!("{e:#}"))?;
    options.files.executable = executable;
    options.files.maps = maps
        .iter()
        .map(|bytes| js_sys::Uint8Array::new(&bytes).to_vec().into())
        .collect();
    options.files.replay = replay;
    window::run(options).map_err(|e| format!("{e:#}").into())
}
