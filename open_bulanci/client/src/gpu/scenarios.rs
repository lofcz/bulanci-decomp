use super::*;
use crate::arena::{self, Hud, RetailAssets};
use crate::font::{load_bitmap_font_from_bytes, BitmapFontProvider};
use bulanci_core::lockstep::{
    Authority, Command, InputFrame, MatchConfig, Predictor, RosterEntry, Snapshot,
};
use bulanci_core::FrameInputs;
use std::path::Path;

struct Scene {
    assets: RetailAssets,
    fonts: BitmapFontProvider,
    canvas: Canvas,
    renderer: Renderer,
}

impl Scene {
    fn new() -> Result<Self> {
        let client = Path::new(env!("CARGO_MANIFEST_DIR"));
        let font = |name: &str| {
            let base = client
                .join("../assets/fonts/bitmap")
                .join(format!("font_{name}"));
            load_bitmap_font_from_bytes(
                &std::fs::read(base.with_extension("png"))?,
                &std::fs::read(base.with_extension("json"))?,
            )
        };
        Ok(Self {
            assets: RetailAssets::load(&client.join("../.."))?,
            fonts: BitmapFontProvider {
                small: font("small")?,
                medium: font("medium")?,
                large: font("large")?,
            },
            canvas: Canvas::new(),
            renderer: futures_lite::future::block_on(Renderer::new(None))?,
        })
    }

    fn render(&mut self, snapshot: &Snapshot, locals: &[u8], hud: &Hud) -> Result<()> {
        self.canvas.clear();
        arena::draw(
            &mut self.canvas,
            &self.assets,
            None,
            &self.fonts,
            &snapshot.simulation.state,
            snapshot.level.as_ref().context("missing arena")?,
            snapshot.simulation.elapsed_ms() as u32,
            locals,
            hud,
        );
        self.renderer.draw(&self.canvas)
    }

    fn capture(&mut self, snapshot: &Snapshot) -> Result<image::RgbaImage> {
        self.render(snapshot, &[0, 1], &Hud::default())?;
        self.renderer.capture()
    }
}

fn started(config: MatchConfig) -> Result<Authority> {
    let players = (0..config.capacity)
        .map(|id| RosterEntry {
            id,
            team: id,
            name: format!("Pillow {id}"),
        })
        .collect();
    let simulation = config.simulation()?;
    let mut host = Authority::new(config, simulation, players)?;
    host.schedule(1, Command::Start)?;
    host.advance()?;
    Ok(host)
}

#[test]
#[ignore = "requires a wgpu adapter and orig/bulanci.exe"]
fn predicted_shot_and_rollback_match_both_authoritative_images() -> Result<()> {
    let mut scene = Scene::new()?;
    let mut rejected = started(MatchConfig {
        networked: true,
        input_delay: 17,
        seed: 6592,
        ..MatchConfig::for_map(65856)?
    })?;
    let mut accepted = Authority::from_snapshot(rejected.snapshot())?;
    let mut peer = Predictor::new(rejected.snapshot())?;
    let tick = peer.next_input_tick();
    let shot = InputFrame {
        tick,
        player: 0,
        inputs: FrameInputs {
            shoot: true,
            ..Default::default()
        },
    };
    peer.predict(shot.clone())?;
    peer.advance_to(tick)?;
    let predicted = scene.capture(&peer.snapshot())?;
    accepted.submit(shot)?;
    while rejected.tick() < tick {
        accepted.advance()?;
        peer.receive(rejected.advance()?)?;
    }
    let corrected = scene.capture(&peer.snapshot())?;
    assert!(predicted == scene.capture(&accepted.snapshot())?);
    assert!(corrected == scene.capture(&rejected.snapshot())?);
    let height = peer.simulation().tunables.arena_h as u32;
    assert!(predicted
        .enumerate_pixels()
        .any(|(x, y, p)| y < height && p != corrected.get_pixel(x, y)));
    Ok(())
}
