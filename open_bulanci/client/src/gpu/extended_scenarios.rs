//! Extended Bulánci: camera views of a world larger than the screen, rendered
//! with wgpu. Set `EXTENDED_CAPTURE_DIR` to keep the images for a look.

use super::*;
use crate::arena::camera::Cameras;
use crate::arena::{self, Hud, RetailAssets};
use crate::font::{load_bitmap_font_from_bytes, BitmapFontProvider};
use bulanci_core::lockstep::{Authority, Command, MatchConfig, RosterEntry, Snapshot};
use bulanci_core::Position;
use std::path::Path;

fn fonts(client: &Path) -> Result<BitmapFontProvider> {
    let font = |name: &str| {
        let base = client
            .join("../assets/fonts/bitmap")
            .join(format!("font_{name}"));
        load_bitmap_font_from_bytes(
            &std::fs::read(base.with_extension("png"))?,
            &std::fs::read(base.with_extension("json"))?,
        )
    };
    Ok(BitmapFontProvider {
        small: font("small")?,
        medium: font("medium")?,
        large: font("large")?,
    })
}

fn started(capacity: u8) -> Result<Snapshot> {
    let config = MatchConfig {
        capacity,
        seed: 7733,
        ..MatchConfig::for_map(65855)?
    };
    let players = (0..config.capacity)
        .map(|id| RosterEntry {
            id,
            team: id,
            name: format!("Bulánek {}", id + 1),
        })
        .collect();
    let simulation = config.simulation()?;
    let mut host = Authority::new(config, simulation, players)?;
    host.schedule(1, Command::Start)?;
    host.advance()?;
    Ok(host.snapshot())
}

#[test]
#[ignore = "requires a wgpu adapter and orig/bulanci.exe"]
fn large_world_follows_each_local_player() -> Result<()> {
    let client = Path::new(env!("CARGO_MANIFEST_DIR"));
    let assets = RetailAssets::load(&client.join("../.."))?;
    let fonts = fonts(client)?;
    let mut renderer = futures_lite::future::block_on(Renderer::new(None))?;
    let out = std::env::var_os("EXTENDED_CAPTURE_DIR").map(std::path::PathBuf::from);
    for (players, name) in [(1u8, "one"), (2, "two")] {
        let mut snapshot = started(players.max(2))?;
        let sim = &mut snapshot.simulation;
        sim.tunables.arena_w = 1600;
        sim.tunables.arena_h = 1030;
        sim.player_mut(0).unwrap().pos = Position::new(1300, 800);
        sim.player_mut(1).unwrap().pos = Position::new(200, 200);
        let size = (sim.tunables.arena_w, sim.tunables.arena_h);
        let locals: Vec<u8> = (0..players).collect();
        let targets: Vec<_> = locals
            .iter()
            .map(|&id| {
                let p = snapshot.simulation.player(id).unwrap();
                (id, p.pos.x, p.pos.y)
            })
            .collect();
        let views = Cameras::default().views(size, &targets, 0);
        assert_eq!(views.len(), usize::from(players));
        if players == 1 {
            assert_eq!(views[0].origin, (800, 515), "stops at the far corner");
        } else {
            assert_eq!(views[0].origin, (1100, 515));
            assert_eq!(views[1].origin, (0, 0));
        }
        let mut canvas = Canvas::new();
        arena::draw_with_views(
            &mut canvas,
            &assets,
            None,
            &fonts,
            &snapshot.simulation.state,
            snapshot.level.as_ref().context("missing arena")?,
            snapshot.simulation.elapsed_ms() as u32,
            &locals,
            &Hud::default(),
            &Default::default(),
            size,
            &views,
        );
        renderer.draw(&canvas)?;
        let image = renderer.capture()?;
        if let Some(dir) = &out {
            image.save(dir.join(format!("extended_camera_{name}.png")))?;
        }
    }
    Ok(())
}
