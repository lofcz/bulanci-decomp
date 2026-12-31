use super::*;
#[path = "fall_tests.rs"]
mod falling;
use crate::arena::net::{Client, Peer, Replicator, DATAGRAM_LIMIT};

fn bridge() -> Frame {
    panel_range(serde_json::json!([
        {"min":[116,112,55],"max":[148,144,86],"material":"Canvas","tag":"load"},
        {"min":[94,110,0],"max":[116,146,40],"material":"Timber","tag":"left post"},
        {"min":[96,110,40],"max":[168,146,55],"material":"Timber","tag":"plank"},
        {"min":[148,110,0],"max":[170,146,40],"material":"Timber","tag":"right post"}
    ]))
}

fn break_part(frame: &mut Frame, id: u16) {
    let map = frame.map();
    let part = &map.parts[usize::from(id)];
    let hit = Impact {
        pos: part.center(),
        normal: Point::new(-1, 0, 0),
        material: part.material,
        energy: part.hit_points(map),
        part: Some(id),
        broken: false,
    };
    record_impact(frame, hit);
}

fn broken(frame: &Frame) -> Vec<u16> {
    frame
        .events
        .iter()
        .filter_map(|event| match event {
            Event::Impact(hit) if hit.broken => hit.part,
            _ => None,
        })
        .collect()
}

#[test]
fn overhang_survives_either_post_then_releases_load_and_mine() {
    for [first, last] in [[1, 3], [3, 1]] {
        let mut frame = bridge();
        let top = Point::new(132, 128, 86);
        frame.players[0].spawn(top, 0);
        let mut combat = Combat::default();
        fire(&mut combat, &mut frame, Weapon::Mine);
        assert_eq!(frame.ordnance[0].pos.z, top.z + 1);
        break_part(&mut frame, first);
        assert_eq!(broken(&frame), [first]);
        assert_eq!(frame.terrain().support(top), top.z);
        tick(&mut combat, &mut frame, &[]);
        assert_eq!(frame.players[0].pos, top);
        assert_eq!(frame.ordnance[0].pos.z, top.z + 1);
        break_part(&mut frame, last);
        assert_eq!(broken(&frame), [last]);
        assert_eq!(frame.terrain().support(top), top.z);
        assert_eq!(frame.destruction.falling(frame.map(), frame.tick).len(), 2);
        break_part(&mut frame, 2);
        assert_eq!(broken(&frame), [last]);
        let mut landed = Vec::new();
        for _ in 0..HZ {
            tick(&mut combat, &mut frame, &[]);
            landed.extend(broken(&frame));
            assert_eq!(frame.players[0].hp, MAX_HEALTH);
            assert!(frame.terrain().fits(frame.players[0].pos));
        }
        assert_eq!(landed, [2, 0]);
        assert_eq!(frame.players[0].pos.z, 0);
        assert_eq!(frame.ordnance[0].pos.z, 1);
        assert!(frame.destruction.valid(frame.map()));
    }
}

#[test]
fn anchors_static_footings_and_edge_contact_are_independent() {
    for (anchor, gap, support, falls) in [
        (false, 0, 96, true),
        (true, 0, 96, false),
        (false, 1, 96, false),
        (false, 0, 97, false),
    ] {
        let mut source = empty_source();
        source["solids"] = serde_json::json!([[[64, 110, 0], [support, 160, 40], "Flat", "Steel"]]);
        source["parts"] = serde_json::json!([
            {"min":[110,110,0],"max":[140,150,40],"material":"Glass","tag":"support"},
            {"min":[96,110,40+gap],"max":[148,144,72],"material":"Steel","tag":"beam","anchored":anchor},
            {"min":[140,145,40],"max":[180,160,65],"material":"Tile","tag":"wall fixture"}
        ]);
        let map = Map::preview(&source).unwrap();
        let mut state = State::default();
        assert!(state.harm(&map, 0, u16::MAX));
        assert_eq!(state.broken(1), falls);
        assert!(!state.broken(2));
    }
}

#[test]
fn the_warehouse_drops_its_top_crate_and_cushion_on_both_clients() -> anyhow::Result<()> {
    let map = Map::get(0);
    let (index, upper) = map
        .parts
        .iter()
        .enumerate()
        .find(|(_, part)| part.supports().len() == 2)
        .unwrap();
    let top = usize::from(upper.loads()[0]);
    let center = upper.center();
    let mut frame = Frame {
        phase: Phase::Live,
        mode: Mode::Lives,
        tick: 20,
        players: vec![
            participant(0, Point::new(center.x, center.y - 52, 0)),
            participant(1, Point::new(center.x + 112, center.y - 44, 0)),
        ],
        ..Default::default()
    };
    let mut peers = [Peer::new(Some(0)), Peer::new(Some(1))];
    let mut clients = [Client::new(Some(0)), Client::new(Some(1))];
    let mut host = Replicator::default();
    let mut combat = Combat::default();
    let mut debris = Debris::default();
    for (n, &id) in upper.supports().iter().enumerate() {
        let aim = map.parts[usize::from(id)].center();
        let launch = Command {
            weapon: Some(Weapon::Sniper),
            aim,
            scoped: true,
            fire: true,
            ..Default::default()
        };
        while frame.tick + 1 < frame.players[0].fire_ready {
            tick(&mut combat, &mut frame, &[]);
            debris.observe(&frame);
        }
        tick(&mut combat, &mut frame, &[launch]);
        debris.observe(&frame);
        assert!(frame.destruction.broken(usize::from(id)));
        assert_eq!(frame.destruction.broken(index), n == 1);
        assert_eq!(frame.destruction.broken(top), n == 1);
        host.begin_tick(&frame);

        for (peer, client) in peers.iter_mut().zip(clients.iter_mut()) {
            for packet in host.try_packets(peer)? {
                assert!(packet.len() <= DATAGRAM_LIMIT);
                client.receive(&packet)?;
            }
            let state = client.latest().unwrap();
            assert_eq!(state.destruction.broken(index), n == 1);
            assert_eq!(state.destruction.broken(top), n == 1);
        }
    }
    assert!(frame.destruction.descending(top as u16));
    let release = frame.tick;
    for _ in 0..HZ {
        tick(&mut combat, &mut frame, &[]);
        debris.observe(&frame);
        host.begin_tick(&frame);
        for (peer, client) in peers.iter_mut().zip(clients.iter_mut()) {
            for packet in host.try_packets(peer)? {
                assert!(packet.len() <= DATAGRAM_LIMIT);
                client.receive(&packet)?;
            }
            assert_eq!(frame.destruction, client.latest().unwrap().destruction);
        }
        let shards = debris.fragments().filter(|part| part.part() == top);
        if frame.destruction.descending(top as u16) {
            assert_eq!(shards.count(), 0);
        } else {
            assert!(frame.tick - release > HZ / 4);
            let pieces = shards.collect::<Vec<_>>();
            assert!(pieces.len() > 1);
            let shelf = &map.parts[top];
            assert!(pieces
                .iter()
                .all(|p| p.pos[2] <= (shelf.max.z - shelf.min.z) as f32));
            break;
        }
    }
    assert!(!frame.destruction.has_falls());
    Ok(())
}

#[test]
fn predicted_dash_releases_the_bridge_on_the_last_crate() -> anyhow::Result<()> {
    let map = Map::get(0);
    let (index, upper) = map
        .parts
        .iter()
        .enumerate()
        .find(|(_, part)| part.supports().len() == 2)
        .unwrap();
    let left = upper.supports()[0];
    let right = upper.supports()[1];
    let post = &map.parts[usize::from(left)];
    let center = post.center();
    let mut frame = Frame {
        phase: Phase::Live,
        mode: Mode::Lives,
        tick: 20,
        players: vec![
            participant(0, Point::new(center.x, center.y - 52, 0)),
            participant(1, Point::new(center.x + 112, center.y - 44, 0)),
        ],
        ..Default::default()
    };
    assert!(frame.destruction.harm(map, right, u16::MAX));
    assert!(!frame.destruction.harm(map, left, post.hit_points(map) - 10));
    let mut host = Replicator::default();
    let mut peer = Peer::new(Some(0));
    let mut client = Client::new(Some(0));
    host.begin_tick(&frame);
    for packet in host.try_packets(&mut peer)? {
        client.receive(&packet)?;
    }
    let mut combat = Combat::default();
    for _ in 0..dash_ticks() {
        let cmd = Command {
            my: 1,
            dash: true,
            ..Default::default()
        };
        client.command(frame.tick + 1, cmd);
        tick(&mut combat, &mut frame, &[cmd]);
        let mut view = client.view(f64::from(frame.tick)).unwrap();
        view.destruction.rebase_falls(view.tick, frame.tick);
        assert_eq!(view.destruction, frame.destruction);
        assert_eq!(view.players[0].pos, frame.players[0].pos);
    }
    assert!(frame.destruction.broken(index));
    assert!(frame.destruction.broken(usize::from(upper.loads()[0])));
    assert!(!client.latest().unwrap().destruction.broken(index));
    Ok(())
}

#[test]
fn arena_tape_restores_the_market_stall_before_and_after_collapse() -> anyhow::Result<()> {
    use crate::arena::{
        tape::{IndexedPlayback, Recorder, Tape},
        Arena, Settings, MAX_PLAYERS,
    };
    let settings = Settings {
        map: crate::arena::map_id("fair")?,
        seats: MAX_PLAYERS as u8,
        ..Settings::new(Mode::Lives)
    };
    let mut game = Arena::new(settings)?;
    let mut commands = vec![Command::default(); game.frame.players.len()];
    let mut recorder = Recorder::new(settings);
    let mut live = Debris::default();
    game.step(&commands);
    recorder.append(&game.frame, &[], &commands)?;
    live.observe(&game.frame);
    let terrain = game.frame.terrain();
    let (base, part) = terrain
        .parts
        .iter()
        .enumerate()
        .find(|(_, part)| !part.loads().is_empty())
        .unwrap();
    let load = usize::from(part.loads()[0]);
    let target = part.center();
    let shooter = game
        .frame
        .players
        .iter()
        .filter(|actor| terrain.breach(aim_at(actor), target) == Some(base))
        .min_by_key(|actor| aim_at(actor).distance_squared(target))
        .unwrap();
    commands[usize::from(shooter.id)] = Command {
        weapon: Some(Weapon::Sniper),
        aim: target,
        scoped: true,
        fire: true,
        ..Default::default()
    };
    let mut descending = 0;
    for _ in 0..HZ {
        game.step(&commands);
        recorder.append(&game.frame, &[], &commands)?;
        live.observe(&game.frame);
        if game.frame.destruction.descending(load as u16) {
            descending += 1;
            assert!(!live.fragments().any(|f| f.part() == load));
        }
        commands.fill(Command::default());
    }
    assert!(descending > HZ / 4);
    assert!(game.frame.destruction.broken(base));
    assert!(game.frame.destruction.broken(load));
    assert!(live.fragments().any(|f| f.part() == load));
    let tape = Tape::decode(&recorder.finish()?.encode()?)?;
    let mut playback = IndexedPlayback::new(tape)?;
    let mut debris = Debris::default();
    for _ in 0..2 {
        playback.restore(1)?;
        while playback.frame().tick < playback.duration() {
            let frame = playback.advance()?;
            assert_eq!(frame.destruction.broken(load), frame.tick > 1);
            debris.observe(frame);
        }
        assert_eq!(*playback.frame(), game.frame);
        assert!(live.fragments().eq(debris.fragments()));
    }
    Ok(())
}

#[test]
fn one_blast_releases_each_shared_load_once() {
    let mut frame = bridge();
    blast(&mut frame, Point::new(132, 128, 20), 160, 320);
    let mut ids = broken(&frame);
    ids.sort_unstable();
    assert_eq!(ids, [1, 2, 3]);
    assert!(frame.destruction.descending(0));
    assert_eq!(
        frame
            .events
            .iter()
            .filter(|e| matches!(e, Event::Impact(_)))
            .count(),
        ids.len()
    );
    assert!(frame.destruction.valid(frame.map()));
    let mut debris = Debris::default();
    debris.observe(&frame);
    let mut combat = Combat::default();
    while frame.tick < HZ && frame.destruction.has_falls() {
        tick(&mut combat, &mut frame, &[]);
        ids.extend(broken(&frame));
        debris.observe(&frame);
    }
    ids.sort_unstable();
    assert_eq!(ids, [0, 1, 2, 3]);
    for id in ids {
        assert!(debris
            .fragments()
            .any(|fragment| fragment.part() == usize::from(id)));
    }
}
