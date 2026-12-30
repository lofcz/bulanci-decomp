//! Extended Bulánci: maps from the OpenBulánci map editor.
//!
//! `extended_maps/velka_mapa_test.eap` is the editor's built-in test of a large
//! map (`velkaMapaTest` in the browser editor): a 2400 × 1545 world with a grid
//! background and a few walls. The retail game sees a reduced 800 × 515 preview.

use anyhow::{Context, Result};
use bulanci_core::eap::{extension, Archive};
use bulanci_core::engine::EngineSimulation;
use bulanci_core::levels::{LevelRuntime, LevelSource, ViewKind};
use bulanci_core::RoundRules;

const LARGE_MAP: &[u8] = include_bytes!("extended_maps/velka_mapa_test.eap");

#[test]
fn large_editor_map_reads_its_world() -> Result<()> {
    let (archive, _) = Archive::parse(LARGE_MAP)?;
    let json = archive.extension().context("missing extension")?;
    let world = extension::world(json).context("missing world")?;
    assert_eq!((world.w, world.h), (2400, 1545));
    assert_eq!(world.spawns.len(), 4);
    Ok(())
}

#[test]
fn large_editor_map_plays_in_the_whole_world() -> Result<()> {
    let source = LevelSource::from_eap(LARGE_MAP)?;
    let mut sim = EngineSimulation::new();
    for id in 0..4 {
        sim.add_player(id, id, 0, 0);
    }
    sim.start_round(RoundRules::default(), 5);
    let (_runtime, level) = LevelRuntime::load_source(source, 5, &mut sim)?;
    assert_eq!((sim.tunables.arena_w, sim.tunables.arena_h), (2400, 1545));
    let background = level
        .views
        .iter()
        .find(|view| view.inserted && view.kind == ViewKind::Image && (view.x, view.y) == (0, 0))
        .context("missing background")?;
    assert_eq!(
        (background.width, background.height),
        (2400, 1545),
        "the full background replaces the 800 × 515 preview"
    );
    let (archive, _) = Archive::parse(LARGE_MAP)?;
    let world = extension::world(archive.extension().unwrap()).unwrap();
    for (player, [x, y]) in sim.state.players.iter().zip(&world.spawns) {
        let hitbox = player.hitbox();
        assert!(player.is_alive);
        assert!(hitbox.x1 >= 0 && hitbox.y1 >= 0 && hitbox.x2 <= 2400 && hitbox.y2 <= 1545);
        assert_eq!(
            (player.pos.x, player.pos.y + 31),
            (*x, *y),
            "player {} stands on the map's spawn point",
            player.id
        );
    }
    assert!(sim.pending_spawn_points.is_empty());
    Ok(())
}

#[test]
fn retail_community_maps_keep_their_arena() -> Result<()> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../orig");
    let mut checked = 0;
    for name in ["Bludiste.eap", "Valka.eap", "autobusy.eap", "fotbal.eap"] {
        let Ok(bytes) = std::fs::read(root.join(name)) else {
            continue;
        };
        let (archive, _) = Archive::parse(&bytes)?;
        assert!(archive.extension().is_none(), "{name}");
        let source = LevelSource::from_eap(&bytes)?;
        let mut sim = EngineSimulation::new();
        sim.add_player(0, 0, 0, 0);
        sim.add_player(1, 1, 0, 0);
        sim.start_round(RoundRules::default(), 5);
        LevelRuntime::load_source(source, 5, &mut sim)?;
        assert_eq!((sim.tunables.arena_w, sim.tunables.arena_h), (800, 515), "{name}");
        checked += 1;
    }
    assert!(checked > 0, "no retail community maps in orig/");
    Ok(())
}

#[test]
fn large_editor_map_travels_with_its_extension() -> Result<()> {
    let source = LevelSource::from_eap(LARGE_MAP)?;
    let wire = postcard::to_allocvec(&source)?;
    let restored: LevelSource = postcard::from_bytes(&wire)?;
    assert_eq!(restored, source);
    assert_eq!(restored.extension_world(), source.extension_world());
    assert_eq!(restored.content_hash()?, source.content_hash()?);
    restored.validate()?;
    Ok(())
}
