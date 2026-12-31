use super::*;
use crate::arena::{
    combat::HEIGHT,
    net::{interpolate, Client, Peer, Replicator, DATAGRAM_LIMIT},
};

#[test]
fn remote_knockback_cannot_cut_across_a_corner_or_a_low_barricade() {
    let mut before = panel_range(serde_json::json!([
        {"min":[100,100,0],"max":[120,120,40],"material":"Glass","tag":"corner"},
        {"min":[100,180,0],"max":[106,220,10],"material":"Timber","tag":"low sill"},
        {"min":[100,260,28],"max":[106,290,64],"material":"Timber","tag":"lintel"}
    ]));
    for (from, to, blocked) in [
        (Point::new(85, 93, 0), Point::new(97, 81, 0), true),
        (Point::new(85, 89, 0), Point::new(97, 77, 0), false),
        (Point::new(85, 189, 0), Point::new(155, 189, 0), true),
        (Point::new(85, 189, 10), Point::new(155, 189, 10), false),
        (Point::new(85, 275, 0), Point::new(155, 275, 0), true),
    ] {
        let half = Point::new((from.x + to.x) / 2, (from.y + to.y) / 2, from.z);
        for pos in [from, to, half] {
            assert!(before.terrain().fits(pos), "{pos:?}");
        }
        before.players[0].pos = from;
        let mut after = before.clone();
        after.players[0].pos = to;
        let mut draw = after.clone();
        interpolate(&mut draw, &before, &after, 0.5, None);
        assert_eq!(draw.players[0].pos, if blocked { from } else { half });
        interpolate(&mut draw, &before, &after, 1.0, None);
        assert_eq!(draw.players[0].pos, to);
    }
}

#[test]
fn players_restack_and_land_after_a_shared_floor_breaks() {
    for upper_id in [1, 2] {
        let lower_id = 3 - upper_id;
        let mut frame = panel_range(serde_json::json!([{
            "min":[96,110,40],"max":[168,146,52],"material":"Glass","tag":"skylight"
        }]));
        frame.players.push(participant(2, Point::new(0, 0, 0)));
        frame.players[0].spawn(Point::new(132, 192, 0), 0);
        frame.players[lower_id].spawn(Point::new(132, 128, 0), 0);
        frame.players[upper_id].spawn(Point::new(132, 128, 52), 0);
        let mut combat = Combat::default();
        let launch = Command {
            fire: true,
            weapon: Some(Weapon::Pistol),
            aim: Point::new(132, 144, 46),
            ..Default::default()
        };
        tick(&mut combat, &mut frame, &[launch]);
        for _ in 0..HZ / 2 {
            tick(&mut combat, &mut frame, &[]);
            for player in &frame.players {
                assert!(player.alive());
                assert!(frame.terrain().fits(player.pos));
            }
            let lower = &frame.players[lower_id];
            let upper = &frame.players[upper_id];
            assert!(upper.pos.z >= lower.pos.z + HEIGHT);
        }
        assert!(frame.destruction.broken(0));
        assert_eq!(frame.players[upper_id].pos.z, HEIGHT);
        assert_eq!(frame.players[upper_id].velocity.z, 0);
        let mut commands = [Command::default(); 3];
        commands[lower_id].mx = 1;
        for _ in 0..HZ / 2 {
            tick(&mut combat, &mut frame, &commands);
            let lower = &frame.players[lower_id];
            let upper = &frame.players[upper_id];
            if (lower.pos.x - upper.pos.x).abs() < 2 * RADIUS {
                assert!(upper.pos.z >= lower.pos.z + HEIGHT);
            }
        }
        let upper = &frame.players[upper_id];
        assert_eq!(upper.pos.z, 0);
        assert_eq!(upper.velocity.z, 0);
        assert!(!upper.motion.airborne());
    }
}

#[test]
fn both_sides_recover_the_same_aperture_after_a_dropped_shatter_snapshot() -> anyhow::Result<()> {
    let (mut frame, index) = window();
    let mut combat = Combat::default();
    let mut host = Replicator::default();
    let mut peers = [Peer::new(Some(0)), Peer::new(Some(1))];
    let mut clients = [Client::new(Some(0)), Client::new(Some(1))];
    let mut fractures = [0; 2];
    let mut dropped = false;
    let from = aim_at(&frame.players[0]);
    let to = aim_at(&frame.players[1]);
    for step in 0..HZ / 2 {
        if step == 1 {
            fire(&mut combat, &mut frame, Weapon::Pistol);
        } else {
            tick(&mut combat, &mut frame, &[]);
        }
        host.begin_tick(&frame);
        let discard = frame
            .events
            .iter()
            .any(|e| matches!(e, Event::Impact(hit) if hit.broken));
        dropped |= discard;
        for seat in 0..2 {
            let client = &mut clients[seat];
            let peer = &mut peers[seat];
            let packets = host.try_packets(peer)?;
            if discard {
                continue;
            }
            let mut snapshots = 0;
            for packet in packets.iter().rev() {
                assert!(packet.len() <= DATAGRAM_LIMIT);
                snapshots += usize::from(client.receive(packet)?);
            }
            assert_eq!(snapshots, 1);
            let visible = client.latest().unwrap();
            assert_eq!(
                visible.destruction.damage(index),
                frame.destruction.damage(index)
            );
            assert_eq!(
                visible.terrain().clear(from, to),
                frame.terrain().clear(from, to)
            );
            fractures[seat] += visible
                .events
                .iter()
                .filter(|e| matches!(e, Event::Impact(hit) if hit.broken))
                .count();
            let stamp = client.server_tick();
            peer.accept(&client.command(stamp + 1, Command::default()), stamp)?;
        }
    }
    assert!(dropped);
    assert_eq!(fractures, [1, 1]);
    assert!(frame.terrain().clear(from, to));
    Ok(())
}

#[test]
fn players_can_land_and_recover_after_every_authored_support_breaks() {
    for map in 0..Map::count() {
        let level = Map::get(map);
        for (index, part) in level.parts.iter().enumerate() {
            let center = part.center();
            let top = Point::new(center.x, center.y, part.max.z);
            let above = top + Point::new(0, 0, HEIGHT);
            let mut frame = Frame {
                mode: Mode::Lives,
                phase: Phase::Live,
                map,
                players: vec![participant(0, top), participant(1, above)],
                ..Default::default()
            };
            let terrain = frame.terrain();
            if !terrain.fits(top) || !terrain.fits(above) {
                continue;
            }
            assert_eq!(terrain.support(top), top.z);
            let mut combat = Combat::default();
            tick(&mut combat, &mut frame, &[]);
            assert_eq!(frame.players[0].pos, top);
            assert_eq!(frame.players[1].pos, above);
            if let Some((id, sentry)) = level
                .interactions
                .sentries
                .iter()
                .enumerate()
                .find(|(_, sentry)| usize::from(sentry.body) == index)
            {
                if let Some([start, _]) = sentry.exposure {
                    frame
                        .interactions
                        .watches
                        .push(crate::arena::interactions::Watch {
                            index: id as u16,
                            lane: 0,
                            start: frame.tick,
                        });
                    frame.tick += start;
                }
            }
            record_impact(
                &mut frame,
                Impact {
                    pos: center,
                    normal: Point::new(1, 0, 0),
                    material: part.material,
                    energy: part.hit_points(level),
                    part: Some(index as u16),
                    broken: false,
                },
            );
            assert!(frame.destruction.broken(index));
            let floor = frame.terrain().support(top);
            for _ in 0..HZ {
                tick(&mut combat, &mut frame, &[]);
                let lower = frame.players[0].pos;
                let upper = frame.players[1].pos;
                let terrain = frame.terrain();
                assert!(
                    terrain.fits(lower) && terrain.fits(upper),
                    "{} {}",
                    level.name,
                    part.tag
                );
                assert!(
                    lower.z >= floor && upper.z - lower.z >= HEIGHT,
                    "{} {}",
                    level.name,
                    part.tag
                );
                if lower.z == floor && upper.z == floor + HEIGHT {
                    break;
                }
            }
            assert_eq!(frame.players[0].pos.z, floor, "{} {}", level.name, part.tag);
            assert_eq!(
                frame.players[1].pos.z,
                floor + HEIGHT,
                "{} {}",
                level.name,
                part.tag
            );
        }
    }
}

#[test]
fn predicted_dash_keeps_the_hole_across_commands_without_touching_the_snapshot(
) -> anyhow::Result<()> {
    let (mut frame, index) = window();
    frame.tick = 20;
    let mut host = Replicator::default();
    let mut peer = Peer::new(Some(0));
    let mut client = Client::new(Some(0));
    host.begin_tick(&frame);
    for packet in host.try_packets(&mut peer)? {
        client.receive(&packet)?;
    }
    let mut combat = Combat::default();
    for _ in 0..dash_ticks() + 3 {
        let cmd = Command {
            my: -1,
            dash: true,
            ..Default::default()
        };
        client.command(frame.tick + 1, cmd);
        tick(&mut combat, &mut frame, &[cmd]);
    }
    let rendered = client.view(f64::from(frame.tick)).unwrap();
    assert!(frame.destruction.broken(index));
    assert_eq!(rendered.players[0].pos, frame.players[0].pos);
    assert_eq!(rendered.destruction, frame.destruction);
    assert!(rendered.terrain().fits(rendered.players[0].pos));
    let saved = client.latest().unwrap();
    assert!(!saved.destruction.broken(index));
    assert_eq!(saved.tick, 20);
    Ok(())
}

#[test]
fn smoothing_a_rejected_dash_never_moves_the_camera_inside_the_pane() -> anyhow::Result<()> {
    let (mut frame, index) = window();
    frame.tick = 20;
    let mut host = Replicator::default();
    let mut peer = Peer::new(Some(0));
    let mut client = Client::new(Some(0));
    host.begin_tick(&frame);
    for packet in host.try_packets(&mut peer)? {
        client.receive(&packet)?;
    }
    let cmd = Command {
        my: -1,
        dash: true,
        ..Default::default()
    };
    for _ in 0..5 {
        frame.tick += 1;
        client.command(frame.tick, cmd);
    }
    host.begin_tick(&frame);
    for packet in host.try_packets(&mut peer)? {
        client.receive(&packet)?;
    }
    let rendered = client.view(f64::from(frame.tick)).unwrap();
    assert!(!rendered.destruction.broken(index));
    assert!(rendered.terrain().fits(rendered.players[0].pos));
    assert_eq!(rendered.players[0].pos, frame.players[0].pos);
    Ok(())
}

#[test]
fn spectator_interpolation_does_not_open_a_hole_before_impact() {
    let (mut before, index) = window();
    before.players[1].pos.y = 148;
    let mut after = before.clone();
    after.tick += 4;
    after.players[1].pos.y = 204;
    after.destruction.harm(before.map(), index as u16, u16::MAX);
    let mut draw = after.clone();
    crate::arena::net::interpolate(&mut draw, &before, &after, 0.5, None);
    assert!(!draw.destruction.broken(index));
    assert!(draw.terrain().fits(draw.players[1].pos));
    assert!(draw.players[1].pos.y < 173);
    crate::arena::net::interpolate(&mut draw, &before, &after, 1., None);
    assert!(draw.destruction.broken(index));
    assert_eq!(draw.players[1].pos, after.players[1].pos);
    let mut local = after.clone();
    crate::arena::net::interpolate(&mut local, &before, &after, 0.5, Some(0));
    assert!(local.destruction.broken(index));
    assert!(before.terrain().fits(local.players[1].pos));
}

#[test]
fn recorded_break_replays_the_same_cover_and_angular_motion_across_a_seek() -> anyhow::Result<()> {
    use crate::arena::{
        tape::{IndexedPlayback, Recorder, Tape},
        Arena, Settings,
    };
    let settings = Settings {
        map: 0,
        seats: 8,
        ..Settings::new(Mode::Lives)
    };
    let mut game = Arena::new(settings)?;
    let mut recorder = Recorder::new(settings);
    let mut live = Debris::default();
    let mut commands = vec![Command::default(); settings.seats as usize];
    let shot_tick = 2 * HZ + 1;
    let mut broken = None;
    for tick in 1..=shot_tick + 10 {
        commands.fill(Command::default());
        if tick == shot_tick {
            let terrain = game.frame.terrain();
            for (actor, cmd) in game.frame.players.iter().zip(&mut commands) {
                let from = aim_at(actor);
                if let Some((_, panel)) = terrain
                    .parts
                    .iter()
                    .enumerate()
                    .filter(|(index, part)| terrain.breach(from, part.center()) == Some(*index))
                    .min_by_key(|(_, p)| p.center().distance_squared(from))
                {
                    cmd.aim = panel.center();
                    cmd.fire = true;
                    cmd.scoped = true;
                    cmd.weapon = Some(Weapon::Sniper);
                }
            }
        }
        game.step(&commands);
        recorder.append(&game.frame, &[], &commands)?;
        live.observe(&game.frame);
        if tick == shot_tick {
            broken = game.frame.events.iter().find_map(|e| match e {
                Event::Impact(hit) if hit.broken => hit.part.map(usize::from),
                _ => None,
            });
        }
    }
    let index = broken.expect("no recorded fracture");
    assert!(live.fragments().next().is_some());
    let tape = Tape::decode(&recorder.finish()?.encode()?)?;
    let mut playback = IndexedPlayback::new(tape)?;
    let mut debris = Debris::default();
    for _ in 0..2 {
        playback.restore(shot_tick - 1)?;
        while playback.frame().tick < playback.duration() {
            let frame = playback.advance()?;
            assert_eq!(frame.destruction.broken(index), frame.tick >= shot_tick);
            debris.observe(frame);
        }
        assert_eq!(*playback.frame(), game.frame);
        assert!(live.fragments().eq(debris.fragments()));
    }
    Ok(())
}

#[test]
fn spectator_sentry_exposure_tracks_the_interpolated_tick() {
    use crate::arena::{interactions::can_damage, net::interpolate};
    let mut before = sentry_range();
    before.tick = 21;
    let mut after = before.clone();
    after.tick += 4;
    let mut view = after.clone();
    for (alpha, exposed) in [(0.5, false), (0.75, true), (1., true)] {
        interpolate(&mut view, &before, &after, alpha, None);
        assert_eq!(view.tick, after.tick);
        assert_eq!(can_damage(&view, 0), exposed);
    }
    interpolate(&mut view, &before, &after, 0.5, Some(0));
    assert!(can_damage(&view, 0));
    fire(&mut Combat::default(), &mut after, Weapon::Sniper);
    let mut draw = after.clone();
    interpolate(&mut draw, &before, &after, 0.8, None);
    assert!(!draw.destruction.broken(0));
    assert!(can_damage(&draw, 0));
    interpolate(&mut draw, &before, &after, 1., None);
    assert!(draw.destruction.broken(0));
    assert_eq!(draw.interactions, after.interactions);
}
