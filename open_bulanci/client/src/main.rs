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
pub fn simulation_id() -> Vec<u8> {
    bulanci_core::lockstep::SIMULATION_ID.to_vec()
}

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
    if options.network() && !replay.is_empty() {
        return Err("Choose a replay or an online game, not both.".into());
    }
    let random = js_sys::Math::random() * (u64::MAX as f64);
    fastrand::seed(random as u64);
    options.files.executable = executable;
    use wasm_bindgen::JsCast;
    for file in maps.iter() {
        let file = file.dyn_into::<js_sys::Array>()?;
        let name = file.get(0).as_string().ok_or("Missing map filename")?;
        let bytes = file.get(1).dyn_into::<js_sys::Uint8Array>()?;
        options.files.maps.push((name, bytes.to_vec().into()));
    }
    options.files.replay = replay;
    window::run(options).map_err(|e| format!("{e:#}").into())
}
