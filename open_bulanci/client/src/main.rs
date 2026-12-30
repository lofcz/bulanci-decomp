#[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
use anyhow::Result;
#[cfg(not(target_os = "android"))]
use bulanci_client::{options::Options, window};

#[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
fn main() -> Result<()> {
    let options = Options::parse(std::env::args().skip(1))?;
    if options.print_report()? {
        return Ok(());
    }
    if options.headless {
        window::headless(options)
    } else {
        window::run(options)
    }
}

#[cfg(any(target_arch = "wasm32", target_os = "android"))]
fn main() {}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn compiled_module() -> wasm_bindgen::JsValue {
    wasm_bindgen::module()
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn max_pack_size() -> usize {
    bulanci_core::arena::content::MAX_PACK_BYTES
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn mount_arena_pack(bytes: Vec<u8>) -> Result<(), wasm_bindgen::JsValue> {
    bulanci_core::arena::content::mount_bytes(bytes).map_err(|e| format!("{e:#}").into())
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn simulation_id() -> Vec<u8> {
    bulanci_core::lockstep::SIMULATION_ID.to_vec()
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn verify_replay(bytes: &[u8]) -> Result<Vec<u8>, wasm_bindgen::JsValue> {
    use bulanci_core::arena::tape;
    if bytes.starts_with(tape::MAGIC) {
        return tape::Tape::decode(bytes)
            .and_then(|tape| tape.verify())
            .map(|frame| tape::digest(&frame).to_vec())
            .map_err(|error| format!("{error:#}").into());
    }
    let snapshot = bulanci_core::replay::Replay::decode(bytes)
        .and_then(|replay| replay.verify())
        .map_err(|error| format!("{error:#}"))?;
    Ok(snapshot.hash.to_vec())
}

#[cfg(target_arch = "wasm32")]
#[derive(Default)]
#[wasm_bindgen::prelude::wasm_bindgen]
pub struct MapCatalog(Vec<(web_sys::File, bulanci_core::levels::LevelDescriptor)>);

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen]
impl MapCatalog {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        Self::default()
    }

    pub fn max_file_size(&self) -> usize {
        bulanci_core::eap::MAX_ARCHIVE
    }

    pub fn restore(&mut self, file: web_sys::File, entry: &str) -> bool {
        use bulanci_core::levels::LevelDescriptor;
        let Ok(level) = serde_json::from_str::<LevelDescriptor>(entry) else {
            return false;
        };
        if level.key & bulanci_core::eap::COMMUNITY_MAP_FLAG == 0 {
            return false;
        }
        self.0.push((file, level));
        true
    }

    pub fn add(
        &mut self,
        file: web_sys::File,
        bytes: Vec<u8>,
    ) -> Result<String, wasm_bindgen::JsValue> {
        let level = bulanci_client::library::describe_shared_map(&std::sync::Arc::new(bytes))
            .map_err(|error| format!("{}: {error:#}", file.name()))?;
        let entry = serde_json::to_string(&level).map_err(|error| error.to_string())?;
        self.0.push((file, level));
        Ok(entry)
    }
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn start_game(
    executable: Vec<u8>,
    maps: MapCatalog,
    replay: Vec<u8>,
    arguments: js_sys::Array,
    previous_match: Option<Vec<u8>>,
) -> Result<(), wasm_bindgen::JsValue> {
    let args = arguments.iter().filter_map(|s| s.as_string());
    let mut options = Options::parse(args).map_err(|e| format!("{e:#}"))?;
    if options.network() && !replay.is_empty() {
        return Err("Choose a replay or an online game, not both.".into());
    }
    let random = js_sys::Math::random() * (u64::MAX as f64);
    fastrand::seed(random as u64);
    options.files.executable = std::sync::Arc::new(executable);
    if replay.starts_with(bulanci_core::arena::tape::MAGIC) {
        options.use_arena_replay();
    }
    options.files.maps = maps.0;
    options.files.replay = replay;
    options.files.previous_match = previous_match;
    window::run(options).map_err(|e| format!("{e:#}").into())
}
