#![cfg(not(target_arch = "wasm32"))]

use anyhow::{ensure, Context, Result};
use bulanci_core::arena::{
    combat::{self, Combat, MINE_ARM_TICKS},
    content,
    map::Map,
    net::{perspective, Peer, Replicator, SNAPSHOT_INTERVAL},
    Arena, Frame, Mode, Phase, Settings, MAX_PLAYERS,
};
use std::time::{Duration, Instant};

fn measure(label: &str, frame: &Frame) -> Result<()> {
    let mut views = Vec::new();
    let mut packets = Vec::new();
    let mut wire = 0;
    for _ in 0..15 {
        let start = Instant::now();
        for player in &frame.players {
            std::hint::black_box(perspective(frame, player.id));
        }
        views.push(start.elapsed());
        let mut host = Replicator::default();
        let start = Instant::now();
        host.begin_tick(frame);
        wire = 0;
        for player in &frame.players {
            let payload = host.try_packets(&mut Peer::new(Some(player.id)))?;
            wire += payload.iter().map(Vec::len).sum::<usize>();
        }
        packets.push(start.elapsed());
    }
    views.sort();
    packets.sort();
    println!("{label} for {} players, median local filtering {:?}, initial snapshots {:?} at {wire} bytes", frame.players.len(), views[views.len()/2], packets[packets.len()/2]);
    Ok(())
}

#[test]
#[ignore]
fn profile_minefield() -> Result<()> {
    let pack =
        std::env::var_os("BULANCI_MINE_PACK").context("provide a pack with authored mines")?;
    content::mount(std::path::Path::new(&pack))?;
    let map = (0..Map::count())
        .map(Map::get)
        .max_by_key(|map| map.interactions.mines.len())
        .context("no map")?;
    ensure!(!map.interactions.mines.is_empty());
    let mut settings = Settings::new(Mode::Lives);
    settings.map = map.id;
    settings.seats = MAX_PLAYERS as u8;
    let mut frame = Arena::new(settings)?.frame;
    frame.phase = Phase::Live;
    frame.tick = SNAPSHOT_INTERVAL;
    for (actor, &p) in frame.players.iter_mut().zip(&map.drops) {
        actor.spawn(p, 0);
    }
    let mut combat = Combat::default();
    combat.step(&mut frame, &[]);
    frame.events.clear();
    println!(
        "{} with {} mines, {} solids and {} parts",
        map.name,
        frame.mines().count(),
        map.solids.len(),
        map.parts.len()
    );
    for actor in &frame.players {
        let eye = combat::aim_at(actor);
        let expected = frame
            .mines_near(eye, combat::view_range(actor.weapon))
            .filter(|m| combat::visible(&frame, eye, m.pos))
            .count();
        assert_eq!(perspective(&frame, actor.id).0.mines().count(), expected);
    }
    let mut baseline = frame.clone();
    let mut source = Map::source(map.id);
    source["interactions"]["mines"] = serde_json::json!([]);
    baseline.playtest = Some(content::playtest(&source)?);
    baseline.interactions = Default::default();
    ensure!(baseline.mines().count() == 0);
    measure("Control", &baseline)?;
    measure("Active", &frame)?;
    frame.tick += MINE_ARM_TICKS;
    let mut peak = Duration::ZERO;
    let start = Instant::now();
    for _ in 0..64 {
        frame.tick += 1;
        frame.events.clear();
        let now = Instant::now();
        combat.step(&mut frame, &[]);
        peak = peak.max(now.elapsed());
    }
    println!(
        "64 live ticks took {:?} with {:?} worst tick, {} mines left",
        start.elapsed(),
        peak,
        frame.mines().count()
    );
    Ok(())
}
