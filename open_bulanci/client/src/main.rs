use anyhow::Result;
use bulanci_client::{
    options::{self, Options},
    window,
};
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
fn main() {
    if let Err(e) = window::run(Options::default()) {
        wasm_bindgen::throw_str(&format!("{e:#}"));
    }
}
