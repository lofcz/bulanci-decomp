//! Extended Bulánci: maps from the OpenBulánci map editor.
//!
//! `extended_maps/velka_mapa_test.eap` is the editor's built-in test of a large
//! map (`velkaMapaTest` in the browser editor): a 2400 × 1545 world with a grid
//! background and a few walls. The retail game sees a reduced 800 × 515 preview.

use anyhow::{Context, Result};
use bulanci_core::eap::{extension, write, Archive};
use bulanci_core::engine::EngineSimulation;
use bulanci_core::levels::{LevelRuntime, LevelSource, ViewKind};
use bulanci_core::{FrameInputs, GameEvent, RoundRules};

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
        assert_eq!(
            (sim.tunables.arena_w, sim.tunables.arena_h),
            (800, 515),
            "{name}"
        );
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

/// The large test map with another extension.
fn with_extension(json: &str) -> Vec<u8> {
    let mut items = write::items(LARGE_MAP).unwrap();
    let item = items
        .iter_mut()
        .find(|item| item.class == extension::EXTENSION_CLASS)
        .unwrap();
    item.data = extension::encode(json);
    write::compose(&items)
}

const PORTALS: &str = r#"{"verze":1,"puvod":"OpenBulánci","npc":[],
    "svet":{"w":2400,"h":1545,"spawny":[[1100,800],[1300,800],[1100,900],[1300,900]]},
    "teleporty":[
        {"id":1,"x":1150,"y":750,"w":75,"h":58,"vstup":true,"cil":{"druh":"teleport","id":2}},
        {"id":2,"x":200,"y":600,"w":75,"h":58,"vstup":true,"cil":{"druh":"teleport","id":1}}
    ]}"#;

/// Walks player 0 right until a teleport, then lets him stand; returns his
/// anchor after the jump, his anchor at the end and the teleports seen.
fn walk_into_teleport(json: &str) -> Result<((i32, i32), (i32, i32), usize)> {
    let source = LevelSource::from_eap(&with_extension(json))?;
    let mut sim = EngineSimulation::new();
    sim.add_player(0, 0, 0, 0);
    sim.add_player(1, 1, 0, 0);
    sim.start_round(RoundRules::default(), 5);
    let (mut runtime, mut level) = LevelRuntime::load_source(source, 5, &mut sim)?;
    let right = FrameInputs {
        right: true,
        ..Default::default()
    };
    let mut jumped = None;
    let mut teleports = 0;
    for _ in 0..4000 {
        let before = sim.player(0).unwrap().pos;
        let input = if jumped.is_none() {
            right
        } else {
            FrameInputs::default()
        };
        runtime.step(&mut level, &mut sim, &[Some(input), None], 1)?;
        teleports += sim
            .state
            .events
            .iter()
            .filter(|e| matches!(e, GameEvent::Teleport { player: 0 }))
            .count();
        let p = sim.player(0).unwrap().pos;
        if jumped.is_none() && (p.x - before.x).abs() > 100 {
            jumped = Some((p.x, p.y));
        }
    }
    let end = sim.player(0).unwrap().pos;
    Ok((jumped.context("no teleport")?, (end.x, end.y), teleports))
}

#[test]
fn editor_teleports_send_a_bulanek_like_the_eight_bit_portals() -> Result<()> {
    let ((x, y), end, teleports) = walk_into_teleport(PORTALS)?;
    // Lands with the top left corner of his body 10 px inside the corner of the
    // other teleport (200 + 10 + 25, 600 + 10 + 37 - 31), shifted by the
    // sideways sway of his walk, as in "V zajetí 8-bitu".
    assert_eq!(x, 235);
    assert!((y - 616).abs() <= 6, "{y}");
    assert_eq!(end, (x, y), "the destination does not send him back");
    assert_eq!(teleports, 1);
    Ok(())
}

#[test]
fn editor_teleports_send_to_a_place_under_the_feet() -> Result<()> {
    let json = PORTALS.replace(
        r#"{"druh":"teleport","id":2}"#,
        r#"{"druh":"misto","x":600,"y":400}"#,
    );
    let ((x, y), _, teleports) = walk_into_teleport(&json)?;
    assert_eq!(x, 600);
    assert!((y + 31 - 400).abs() <= 6, "feet at {}", y + 31);
    assert_eq!(teleports, 1);
    Ok(())
}

#[test]
fn editor_destinations_without_entry_send_nobody() -> Result<()> {
    let json = PORTALS.replace(
        r#""vstup":true,"cil":{"druh":"teleport","id":2}"#,
        r#""vstup":false"#,
    );
    assert!(
        walk_into_teleport(&json).is_err(),
        "walks past the first square"
    );
    Ok(())
}

#[test]
fn editor_characters_join_the_match() -> Result<()> {
    let json = PORTALS.replace(
        r#""npc":[]"#,
        r#""npc":[{"id":1,"barva":[214,130,70],"rychlost":0.6,"zbran":"raketomet","pocet":2},
                  {"id":2,"vzhled":"zombik"}]"#,
    );
    let source = LevelSource::from_eap(&with_extension(&json))?;
    let mut sim = EngineSimulation::new();
    sim.add_player(0, 0, 0, 0);
    sim.add_player(1, 1, 0, 0);
    sim.start_round(RoundRules::default(), 5);
    let (mut runtime, mut level) = LevelRuntime::load_source(source, 5, &mut sim)?;
    let opponents: Vec<_> = sim
        .state
        .players
        .iter()
        .filter(|p| (36..40).contains(&p.id))
        .collect();
    assert_eq!(opponents.len(), 2);
    for p in &opponents {
        assert_eq!(p.color, 1);
        assert_eq!(p.speed_percent, 60);
        assert_eq!(p.weapon, bulanci_core::Weapon::RocketLauncher);
        assert!(p.is_alive);
    }
    assert_eq!(
        sim.state.players.iter().filter(|p| p.is_vampire()).count(),
        4
    );
    // they roam the large world for a while without breaking the level
    let mut opponent_teleports = 0;
    for _ in 0..60_000 {
        runtime.step(&mut level, &mut sim, &[None, None], 1)?;
        opponent_teleports += sim
            .state
            .events
            .iter()
            .filter(|e| matches!(e, GameEvent::Teleport { player } if *player >= 32))
            .count();
    }
    for p in sim
        .state
        .players
        .iter()
        .filter(|p| p.is_roaming() && p.is_alive)
    {
        let hitbox = p.hitbox();
        assert!(hitbox.x1 >= 0 && hitbox.y1 >= 0 && hitbox.x2 <= 2400 && hitbox.y2 <= 1545);
    }
    eprintln!("opponent and vampire teleports in a minute: {opponent_teleports}");
    Ok(())
}

/// Teleports of actors at or above slot 32 in the first steps, with one square
/// over the whole world sending everybody to a place.
fn bot_teleports(characters: &str) -> Result<usize> {
    let json = format!(
        r#"{{"svet":{{"w":2400,"h":1545,"spawny":[[1100,800],[1300,800]]}},"npc":{characters},
            "teleporty":[{{"id":1,"x":0,"y":0,"w":2400,"h":1545,"cil":{{"druh":"misto","x":600,"y":400}}}}]}}"#
    );
    let source = LevelSource::from_eap(&with_extension(&json))?;
    let mut sim = EngineSimulation::new();
    sim.add_player(0, 0, 0, 0);
    sim.add_player(1, 1, 0, 0);
    sim.start_round(RoundRules::default(), 5);
    let (mut runtime, mut level) = LevelRuntime::load_source(source, 5, &mut sim)?;
    let mut teleports = 0;
    for _ in 0..2000 {
        runtime.step(&mut level, &mut sim, &[None, None], 1)?;
        teleports += sim
            .state
            .events
            .iter()
            .filter(|e| matches!(e, GameEvent::Teleport { player } if *player >= 32))
            .count();
    }
    Ok(teleports)
}

#[test]
fn editor_characters_use_teleports_only_when_told() -> Result<()> {
    assert!(bot_teleports(r#"[{"id":1,"pocet":3}]"#)? > 0);
    assert_eq!(
        bot_teleports(r#"[{"id":1,"pocet":3,"teleporty":false}]"#)?,
        0
    );
    Ok(())
}

/// Writes the large test map with characters and teleports for a look in the
/// client: `EXTENDED_MAP_OUT=<file> cargo test -p bulanci_core --test
/// extended_maps -- --ignored`.
#[test]
#[ignore]
fn write_demo_map() -> Result<()> {
    let Some(path) = std::env::var_os("EXTENDED_MAP_OUT") else {
        return Ok(());
    };
    let json = PORTALS.replace(
        r#""npc":[]"#,
        r#""npc":[{"id":1,"barva":[123,123,192],"rychlost":0.8,"zbran":"brokovnice","pocet":2}]"#,
    );
    std::fs::write(path, with_extension(&json))?;
    Ok(())
}
