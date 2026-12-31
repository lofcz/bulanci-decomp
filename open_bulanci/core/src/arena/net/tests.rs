use super::super::{
    combat::{self, Combat},
    rules::{Bomb, ObjectiveEvent},
    Arena, Command, Event, Mode, Phase, Point, Projectile, Settings, Smoke, VoteCommand, Weapon,
    MAX_PLAYERS,
};
use super::*;
use std::time::Instant;

fn match_frame(mode: Mode) -> Frame {
    Arena::new(Settings::new(mode)).unwrap().frame
}

fn mill() -> Frame {
    let mut frame = match_frame(Mode::Competitive);
    frame.tick = 20;
    frame.phase = Phase::Live;
    frame.players[0].spawn(Point::new(1024, 768, 0), 0);
    frame.players[1].spawn(Point::new(1024, 768, 96), 0);
    frame.players[2].spawn(Point::new(1100, 768, 96), 0);
    frame
}

fn exchange(host: &Replicator, peer: &mut Peer, client: &mut Client) -> Result<usize> {
    let packets = host.try_packets(peer)?;
    let mut received = 0;
    let mut size = 0;
    for packet in packets {
        assert!(packet.len() <= DATAGRAM_LIMIT);
        size += packet.len();
        received += usize::from(client.receive(&packet)?);
    }
    assert_eq!(received, 1);
    let at = client.server_tick();
    peer.accept(&client.command(at + 1, Command::default()), at)?;
    Ok(size)
}

#[test]
fn teammates_keep_inventory_while_an_opponent_only_sees_the_held_weapon() -> Result<()> {
    let mut scene = mill();
    scene.economy = true;
    scene.players[1].spawn(Point::new(1024, 600, 0), 0);
    for p in &mut scene.players {
        p.cash = 2_500;
        p.fire_ready = 26;
        p.dash_ready = 33;
    }
    let mut host = Replicator::default();
    let mut peer = Peer::new(Some(0));
    let mut client = Client::new(Some(0));
    for _ in 0..2 {
        host.begin_tick(&scene);
        exchange(&host, &mut peer, &mut client)?;
        let seen = client.latest().unwrap();
        assert_eq!(&perspective(&scene, 0).0, seen);
        assert!(seen.economy);
        let enemy = &seen.players[1];
        assert!(enemy.visible);
        assert_eq!(enemy.weapon, scene.players[1].weapon);
        assert_eq!(enemy.ammo, [0; 10]);
        assert_eq!((enemy.cash, enemy.fire_ready, enemy.dash_ready), (0, 0, 0));
        for id in [0, 2] {
            assert_eq!(seen.players[id].cash, scene.players[id].cash);
            assert_eq!(seen.players[id].ammo, scene.players[id].ammo);
            assert_eq!(seen.players[id].dash_ready, scene.players[id].dash_ready);
        }
        let mut baseline = Replicator::default();
        baseline.begin_tick(&scene);
        let packet = baseline.try_packets(&mut Peer::new(Some(0)))?;
        scene.players[1].cash += 1000;
        scene.players[1].ammo[0] -= 1;
        scene.players[1].fire_ready += 15;
        scene.players[1].dash_ready += 60;
        let mut hidden = Replicator::default();
        hidden.begin_tick(&scene);
        assert_eq!(packet, hidden.try_packets(&mut Peer::new(Some(0)))?);
        scene.tick += 1;
        scene.players[1].weapon = Weapon::Sniper;
        scene.players[1].assists = 3;
        scene.players[1].mvps = 2;
        scene.players[1].damage = 621;
        scene.players[1].round_mvp = true;
        for id in [0, 2] {
            scene.players[id].cash += 100;
            scene.players[id].ammo[0] -= 1;
            scene.players[id].dash_ready += 1;
        }
    }
    Ok(())
}

#[test]
fn distant_breakages_never_announce_a_fight_on_the_other_side_of_the_map() -> Result<()> {
    let mut scene = match_frame(Mode::BattleRoyale);
    let lamp = scene.map().lights[0].pos;
    let far = *scene
        .map()
        .drops
        .iter()
        .max_by_key(|p| p.distance_squared(lamp))
        .unwrap();
    scene.players[0].spawn(far, 0);
    let packets = |f: &Frame| {
        let mut host = Replicator::default();
        host.begin_tick(f);
        host.try_packets(&mut Peer::new(Some(0)))
    };
    let before = packets(&scene)?;
    scene.broken_lights |= 1;
    scene.events.push(Event::Light { index: 0 });
    assert_eq!(perspective(&scene, 0).0.broken_lights & 1, 0);
    assert_eq!(before, packets(&scene)?);
    scene.players[0].spawn(lamp, 1);
    assert_eq!(perspective(&scene, 0).0.broken_lights & 1, 1);
    Ok(())
}

#[test]
fn overhead_fire_is_a_sound_only_and_hidden_motion_does_not_change_the_packet() -> Result<()> {
    let mut frame = mill();
    let shooter = frame.players[1].clone();
    let pos = combat::aim_at(&shooter);
    frame.objectives.bomb = Bomb {
        attackers: 1,
        carrier: Some(1),
        pos: shooter.pos,
        user: Some(1),
        progress: 10,
        duration: 180,
        ..Bomb::default()
    };
    frame.ordnance.push(Projectile {
        pos,
        owner: 1,
        weapon: Weapon::Flash,
        ..Projectile::default()
    });
    frame.events = vec![
        Event::Shot {
            player: 1,
            weapon: Weapon::Sniper,
            from: pos,
            to: pos + Point::new(300, 0, 0),
        },
        Event::Objective(ObjectiveEvent::BombTaken { player: 1 }),
        Event::Objective(ObjectiveEvent::SupplyTaken {
            player: 1,
            weapon: Weapon::Flash,
        }),
    ];
    let mut host = Replicator::default();
    host.begin_tick(&frame);
    let mut client = Client::new(Some(0));
    exchange(&host, &mut Peer::new(Some(0)), &mut client)?;
    let seen = client.latest().unwrap();
    let (listen, cues) = perspective(&frame, 0);
    assert_eq!(&listen, seen);
    assert_eq!(cues, client.sounds());
    assert_eq!(seen.players[0], frame.players[0]);
    assert_eq!(seen.players[2], frame.players[2]);
    assert!(!seen.players[1].visible);
    assert_eq!(seen.players[1].pos, Point::default());
    assert_eq!(seen.players[1].aim, Point::default());
    assert_eq!(seen.players[1].ammo, [0; 10]);
    assert!(seen.ordnance.is_empty());
    assert_eq!(seen.objectives.bomb.carrier, None);
    assert_eq!(seen.objectives.bomb.user, None);
    assert_eq!(seen.objectives.bomb.pos, Point::default());
    assert!(seen.events.is_empty());
    assert_eq!(client.sounds().len(), 1);
    assert_eq!(client.sounds()[0].kind, SoundKind::Shot(Weapon::Sniper));
    assert_eq!(client.sounds()[0].bearing, Sound::CENTER);
    let before = host.try_packets(&mut Peer::new(Some(0)))?;
    frame.players[1].aim = Point::new(123, 456, 789);
    frame.players[1].pos.x += 8;
    frame.players[1].hp -= 18;
    frame.players[1].dash_ready += 64;
    frame.objectives.bomb.pos = frame.players[1].pos;
    let mut another = Replicator::default();
    another.begin_tick(&frame);
    assert_eq!(before, another.try_packets(&mut Peer::new(Some(0)))?);
    Ok(())
}

#[test]
fn visibility_deltas_remove_prior_contacts_through_smoke_then_rebuild_every_field() -> Result<()> {
    let mut frame = mill();
    frame.players[1].spawn(Point::new(1024, 600, 0), 0);
    let mut host = Replicator::default();
    let mut peer = Peer::new(Some(0));
    let mut client = Client::new(Some(0));
    host.begin_tick(&frame);
    let full_size = exchange(&host, &mut peer, &mut client)?;
    assert_eq!(
        client.latest().unwrap().players[1],
        interest::Access::Opponent.project(&frame.players[1])
    );
    frame.tick += 1;
    frame.players[1].pos.y += 6;
    frame.players[1].hp -= 1;
    frame.players[1].weapon = Weapon::Mine;
    frame.players[1].ammo[0] = 3;
    frame.players[1].remainder = Point::new(6, 7, 8);
    frame.players[1].velocity = Point::new(10, -11, 0);
    frame.players[1].aim = frame.players[0].pos;
    frame.players[1].flash_until = 7;
    frame.players[1].dash_ready = 13;
    frame.players[1].score = -20;
    host.begin_tick(&frame);
    let delta_size = exchange(&host, &mut peer, &mut client)?;
    assert_eq!(
        client.latest().unwrap().players[1],
        interest::Access::Opponent.project(&frame.players[1])
    );
    assert!(full_size > delta_size);
    frame.tick += 1;
    frame.smokes.push(Smoke {
        pos: Point::new(1024, 690, 0),
        expires: frame.tick + 5,
    });
    host.begin_tick(&frame);
    exchange(&host, &mut peer, &mut client)?;
    assert!(!client.latest().unwrap().players[1].visible);
    assert!(!client.view(f64::from(frame.tick)).unwrap().players[1].visible);
    frame.tick += 6;
    frame.smokes.clear();
    frame.players[1].ammo[4] = 8;
    host.begin_tick(&frame);
    exchange(&host, &mut peer, &mut client)?;
    assert_eq!(
        client.latest().unwrap().players[1],
        interest::Access::Opponent.project(&frame.players[1])
    );
    Ok(())
}

#[test]
fn delayed_multicast_uses_the_view_at_event_time_once_even_when_a_snapshot_was_lost() -> Result<()>
{
    let mut frame = mill();
    let mut host = Replicator::default();
    let mut peer = Peer::new(Some(0));
    let mut client = Client::new(Some(0));
    host.begin_tick(&frame);
    exchange(&host, &mut peer, &mut client)?;
    frame.tick += 1;
    frame.events.push(Event::Dash { player: 1 });
    host.begin_tick(&frame);
    let stale = host.try_packets(&mut peer)?;
    frame.tick += 1;
    frame.players[1].spawn(Point::new(1024, 600, 0), frame.tick);
    frame.events = vec![Event::Shot {
        player: 1,
        weapon: Weapon::Pistol,
        from: combat::aim_at(&frame.players[1]),
        to: combat::aim_at(&frame.players[0]),
    }];
    host.begin_tick(&frame);
    let first = host.try_packets(&mut peer)?;
    for packet in first {
        client.receive(&packet)?;
    }
    assert_eq!(client.latest().unwrap().events, frame.events);
    assert_eq!(client.sounds().len(), 1);
    assert_eq!(client.sounds()[0].kind, SoundKind::Dash);
    frame.tick += 1;
    frame.events.clear();
    host.begin_tick(&frame);
    exchange(&host, &mut peer, &mut client)?;
    for packet in stale {
        assert!(!client.receive(&packet)?);
    }
    assert!(client.latest().unwrap().events.is_empty());
    assert!(client.sounds().is_empty());
    Ok(())
}

#[test]
fn spectators_receive_hidden_events_with_the_complete_delayed_scene() -> Result<()> {
    let mut frame = mill();
    frame.events.push(Event::Dash { player: 1 });
    let first = frame.clone();
    let mut host = Replicator::default();
    let mut observer = Peer::new(None);
    let mut client = Client::new(None);
    for elapsed in 0..=SPECTATOR_DELAY {
        host.begin_tick(&frame);
        exchange(&host, &mut observer, &mut client)?;
        assert_eq!(client.server_tick(), frame.tick);
        if elapsed < SPECTATOR_DELAY {
            let at = client.latest().unwrap();
            assert!(at.players.iter().all(|actor| !actor.visible));
            assert!(at.events.is_empty());
            assert!(client.sounds().is_empty());
        }
        frame.tick += 1;
        frame.players[1].score += 1;
        frame.events.clear();
    }
    assert_eq!(client.latest().unwrap(), &first);
    host.begin_tick(&frame);
    exchange(&host, &mut observer, &mut client)?;
    assert_eq!(client.latest().unwrap().players[1].score, 1);
    Ok(())
}

#[test]
fn backups_recover_a_single_press_and_server_overrides_rewind() -> Result<()> {
    let mut frame = mill();
    let mut host = Replicator::default();
    let mut peer = Peer::new(Some(0));
    let mut client = Client::new(Some(0));
    host.begin_tick(&frame);
    for packet in host.packets(&mut peer) {
        client.receive(&packet)?;
    }
    let at = frame.tick + 8;
    let cmd = Command {
        mx: 1,
        fire: true,
        dash: true,
        jump: true,
        radio: Some(crate::arena::Radio::Danger),
        drop_bomb: true,
        vote: VoteCommand::Map(2),
        ..Command::default()
    };
    let _lost = client.command(at, cmd);
    let _also_lost = client.command(at + 1, Command::default());
    let last = client.command(at + 2, Command::default());
    peer.accept(&last, at - 2)?;
    peer.accept(&last, at - 1)?;
    let issued = peer.command(at);
    assert!(issued.dash && issued.fire && issued.drop_bomb && issued.jump);
    assert_eq!(issued.radio, cmd.radio);
    let held = peer::hold(issued, None);
    assert!(held.fire && !held.dash && !held.drop_bomb);
    assert!(!held.jump && held.radio.is_none());
    let bridge = peer::hold(issued, Some(&cmd));
    assert!(!bridge.drop_bomb && !bridge.jump && bridge.radio.is_none());
    assert_eq!(issued.vote, VoteCommand::Map(2));
    assert_eq!(issued.rewind, INTERPOLATION + 3);
    assert_eq!(peer.command(at + 1).vote, VoteCommand::None);
    assert!(!peer.command(at + 2).fire);
    frame.tick = at + 2;
    host.begin_tick(&frame);
    exchange(&host, &mut peer, &mut client)?;
    assert_eq!(client.latency_ticks(), 6);
    assert_eq!(client.input_lead(), 6 + u32::from(peer::MIN_LEAD));
    Ok(())
}

#[test]
fn malformed_commands_do_not_get_acknowledged_or_queued() {
    let mut player = Peer::new(Some(2));
    let mut observer = Peer::new(None);
    let packet = |tick, cmd| peer::transmit(peer::Ack::Waiting, None, tick, cmd, &VecDeque::new());
    let fire = Command {
        fire: true,
        ..Command::default()
    };
    assert!(observer.accept(&packet(80, fire), 74).is_err());
    assert!(player.accept(&packet(0, fire), 74).is_err());
    assert!(player.accept(&packet(200, fire), 74).is_err());
    assert!(player
        .accept(&packet(80, Command { mx: 2, ..fire }), 74)
        .is_err());
    assert!(player
        .accept(
            &packet(
                80,
                Command {
                    aim: Point::new(i32::MAX, 0, 0),
                    ..fire
                }
            ),
            74
        )
        .is_err());
    assert!(player
        .accept(
            &packet(
                80,
                Command {
                    vote: VoteCommand::Kick(MAX_PLAYERS as u8),
                    ..fire
                }
            ),
            74
        )
        .is_err());
    let mut trailing = packet(80, fire);
    trailing.push(0);
    assert!(player.accept(&trailing, 74).is_err());
    assert!(!player.command(80).fire);
    assert!(!observer.command(80).fire);
}

#[test]
fn a_new_client_recovers_even_if_the_host_still_uses_an_old_ack() -> Result<()> {
    let mut frame = mill();
    let mut host = Replicator::default();
    host.begin_tick(&frame);
    let mut peer = Peer::new(Some(0));
    exchange(&host, &mut peer, &mut Client::new(Some(0)))?;
    frame.tick += 1;
    frame.players[0].pos.y += 6;
    host.begin_tick(&frame);
    let mut new = Client::new(Some(0));
    for part in host.try_packets(&mut peer)? {
        assert!(!new.receive(&part)?);
    }
    assert!(new.latest().is_none());
    peer.accept(&new.command(1, Command::default()), frame.tick)?;
    frame.tick += 1;
    host.begin_tick(&frame);
    exchange(&host, &mut peer, &mut new)?;
    assert_eq!(new.latest().unwrap().players[0], frame.players[0]);
    Ok(())
}

#[test]
fn parity_recovers_any_one_missing_slice_with_duplicates_and_reordering() -> Result<()> {
    let mut seed = 42u32;
    let payload: Vec<u8> = (0..DATAGRAM_LIMIT * 8 + 137)
        .map(|_| {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            (seed >> 24) as u8
        })
        .collect();
    let stamp = Peer::new(None).stamp(219).0;
    let blocks = packet::Payload::new(payload.clone(), false)?.packets(stamp);
    assert!(blocks.len() >= 9);
    for lost in 0..blocks.len() {
        let mut rx = packet::Receiver::default();
        for (i, part) in blocks.iter().enumerate().rev() {
            if i == lost {
                continue;
            }
            if let Some((sent, data)) = rx.accept(part, None)? {
                assert_eq!(sent, stamp);
                assert_eq!(data, payload);
                break;
            }
            assert!(rx.accept(part, None)?.is_none());
            assert!(i > usize::from(lost == 0));
        }
    }
    for n in 0..blocks[0].len() {
        assert!(packet::Receiver::default()
            .accept(&blocks[0][..n], None)
            .is_err());
    }
    Ok(())
}

#[test]
fn portal_prediction_waits_for_hidden_exits_and_reuses_confirmed_crossings() -> Result<()> {
    let mut scene = Frame {
        tick: 99,
        seed: 414,
        phase: Phase::Live,
        map: super::super::map_id("retail_eight_bit")?,
        ..Frame::default()
    };
    let map = scene.level();
    let portals = &map.interactions.portals;
    let source = &portals[2];
    let start = Point::new(source.min.x - 1, source.landing.y, 0);
    let mut runner = Actor {
        connected: true,
        ..Actor::default()
    };
    runner.spawn(start, 0);
    runner.velocity.x = 4 * combat::SUBPIXEL;
    scene.players.push(runner);
    let movement = Command {
        mx: 1,
        aim: start + Point::new(240, 0, combat::HEIGHT / 2),
        ..Command::default()
    };
    let mut free = scene.clone();
    free.tick += 1;
    let mut single = free.players[0].clone();
    Combat::predict(&free, &mut single, movement);
    let preferred = single.pos;
    let alternate = source
        .exits
        .iter()
        .map(|&id| portals[usize::from(id)].landing)
        .find(|&p| p != preferred)
        .unwrap();
    let mut hidden = None;
    for teammate in [false, true] {
        for occupied in [false, true] {
            let mut frame = scene.clone();
            let mut other = Actor {
                id: 1,
                connected: true,
                team: u8::from(!teammate),
                ..Actor::default()
            };
            other.spawn(
                if occupied {
                    preferred
                } else {
                    preferred + Point::new(80, 0, 0)
                },
                0,
            );
            frame.players.push(other);
            let mut publisher = Replicator::default();
            let mut peer = Peer::new(Some(0));
            let mut client = Client::new(Some(0));
            let mut combat = Combat::default();
            publisher.begin_tick(&frame);
            let initial = publisher.try_packets(&mut peer)?;
            if !teammate {
                assert_eq!(&initial, hidden.get_or_insert_with(|| initial.clone()));
            }
            for packet in initial {
                client.receive(&packet)?;
            }
            assert_eq!(client.latest().unwrap().players[1].visible, teammate);
            let expected = if occupied { alternate } else { preferred };
            for step in 1..=SNAPSHOT_INTERVAL {
                let tick = frame.tick + 1;
                let input = if step == 1 {
                    movement
                } else {
                    Command::default()
                };
                let bytes = client.command(tick, input);
                assert_eq!(bytes, client.command(tick, input));
                peer.accept(&bytes, frame.tick)?;
                peer.accept(&bytes, frame.tick)?;
                let shown = client.view(f64::from(tick)).unwrap().players[0].pos;
                if teammate {
                    assert_eq!(shown, expected);
                } else {
                    assert!((source.min.x..=source.max.x).contains(&shown.x));
                    assert_eq!(shown.y, start.y);
                }
                frame.tick = tick;
                combat.step(&mut frame, &[peer.command(tick), Command::default()]);
                publisher.begin_tick(&frame);
            }
            assert_eq!(frame.players[0].pos, expected);
            for packet in publisher.try_packets(&mut peer)? {
                client.receive(&packet)?;
                assert!(!client.receive(&packet)?);
            }
            assert_eq!(client.server_tick(), frame.tick);
            let corrected = client.view(f64::from(frame.tick)).unwrap();
            assert_eq!(corrected.players[0], frame.players[0]);
        }
    }
    Ok(())
}

#[test]
fn portal_prediction_accounts_for_visible_runners_approaching_either_end() -> Result<()> {
    let mut scene = Frame {
        tick: 99,
        seed: 414,
        phase: Phase::Live,
        map: super::super::map_id("retail_eight_bit")?,
        ..Frame::default()
    };
    let map = scene.level();
    let portal = &map.interactions.portals[2];
    let speed = combat::run_speed();
    let stride = speed / combat::SUBPIXEL;
    for id in 0..2 {
        let mut runner = Actor {
            connected: true,
            id,
            ..Actor::default()
        };
        let y = if id == 0 {
            portal.landing.y
        } else {
            portal.max.y - combat::HEIGHT
        };
        let steps = SNAPSHOT_INTERVAL - u32::from(id);
        runner.spawn(
            Point::new(portal.min.x + 1 - steps as i32 * stride, y, 0),
            0,
        );
        runner.velocity.x = speed;
        assert!(scene.terrain().fits(runner.pos));
        scene.players.push(runner);
    }
    let input = Command {
        mx: 1,
        ..Command::default()
    };
    let race = scene.players.pop().unwrap();
    let mut block = race.clone();
    block.spawn(
        Point::new(
            portal.min.x + 1 + 2 * combat::RADIUS - stride,
            portal.landing.y + combat::HEIGHT / 2,
            0,
        ),
        0,
    );
    block.velocity.y = -speed;
    let across = Command {
        my: -1,
        ..Command::default()
    };
    for (rival, command) in [(None, input), (Some(race), input), (Some(block), across)] {
        let mut frame = scene.clone();
        frame.players.extend(rival);
        let mut peer = Peer::new(Some(0));
        let mut host = Replicator::default();
        let mut client = Client::new(Some(0));
        let mut combat = Combat::default();
        host.begin_tick(&frame);
        for packet in host.try_packets(&mut peer)? {
            client.receive(&packet)?;
        }
        for _ in 0..SNAPSHOT_INTERVAL {
            let tick = frame.tick + 1;
            let packet = client.command(tick, input);
            peer.accept(&packet, frame.tick)?;
            peer.accept(&packet, frame.tick)?;
            frame.tick = tick;
            combat.step(&mut frame, &[peer.command(tick), command]);
            host.begin_tick(&frame);
        }
        let shown = client.view(f64::from(frame.tick)).unwrap().players[0].pos;
        let actual = frame.players[0].pos;
        let crossed = portal
            .exits
            .iter()
            .any(|&i| map.interactions.portals[usize::from(i)].landing == actual);
        assert_eq!(crossed, command.my == 0);
        if frame.players.len() > 1 {
            assert_ne!(frame.players[1].pos, actual);
            assert!((portal.min.x..=portal.max.x).contains(&shown.x));
        } else {
            assert_eq!(shown, actual);
        }
        for packet in host.try_packets(&mut peer)? {
            client.receive(&packet)?;
        }
        assert_eq!(
            client.view(f64::from(frame.tick)).unwrap().players[0].pos,
            actual
        );
    }
    Ok(())
}

#[test]
fn prediction_rewinds_outstanding_commands_and_only_smooths_the_display() -> Result<()> {
    let mut frame = mill();
    let mut host = Replicator::default();
    let mut peer = Peer::new(Some(0));
    let mut client = Client::new(Some(0));
    host.begin_tick(&frame);
    for part in host.try_packets(&mut peer)? {
        client.receive(&part)?;
    }
    let moving = Command {
        my: -1,
        aim: Point::new(1024, 450, 16),
        ..Command::default()
    };
    for delta in 1..=4 {
        peer.accept(&client.command(frame.tick + delta, moving), frame.tick)?;
    }
    let before = client.view(f64::from(frame.tick)).unwrap().players[0].pos;
    assert!(before.y < frame.players[0].pos.y);
    assert_eq!(client.latest().unwrap().players[0], frame.players[0]);
    frame.tick += 1;
    host.begin_tick(&frame);
    for part in host.try_packets(&mut peer)? {
        client.receive(&part)?;
    }
    let after = client.view(f64::from(frame.tick)).unwrap().players[0].pos;
    assert_eq!(after, before);
    let mut expected = frame.players[0].clone();
    for _ in 0..3 {
        frame.tick += 1;
        Combat::predict(&frame, &mut expected, moving);
    }
    let corrected = client.view(f64::from(frame.tick + 3)).unwrap();
    assert_eq!(corrected.players[0], expected);
    assert!(corrected.players[0].pos.y > before.y);
    assert_eq!(client.latest().unwrap().players[0], frame.players[0]);
    Ok(())
}

#[test]
fn interpolation_respects_life_changes_and_gaps() -> Result<()> {
    let mut frame = mill();
    frame.players[1].spawn(Point::new(1024, 600, 0), 0);
    let mut host = Replicator::default();
    let mut peer = Peer::new(Some(0));
    let mut client = Client::new(Some(0));
    host.begin_tick(&frame);
    exchange(&host, &mut peer, &mut client)?;
    frame.tick += SNAPSHOT_INTERVAL;
    frame.players[1].pos.y += 12;
    host.begin_tick(&frame);
    exchange(&host, &mut peer, &mut client)?;
    let between = f64::from(frame.tick) + f64::from(INTERPOLATION) - 1.5;
    assert_eq!(client.view(between).unwrap().players[1].pos.y, 606);
    frame.tick += SNAPSHOT_INTERVAL;
    frame.players[1].spawn(Point::new(1024, 720, 0), frame.tick);
    host.begin_tick(&frame);
    exchange(&host, &mut peer, &mut client)?;
    assert_eq!(
        client
            .view(between + f64::from(SNAPSHOT_INTERVAL))
            .unwrap()
            .players[1]
            .pos
            .y,
        720
    );
    Ok(())
}

fn run_royale(ticks: u32) -> Result<()> {
    let mut game = Arena::new(Settings::new(Mode::BattleRoyale))?;
    let mut squad = super::super::bots::Squad::default();
    let mut host = Replicator::default();
    let mut seats: Vec<_> = (0..MAX_PLAYERS as u8)
        .map(|id| (Peer::new(Some(id)), Client::new(Some(id))))
        .collect();
    let mut commands = vec![Command::default(); seats.len()];
    let mut generation = Vec::new();
    let mut total_bytes: usize = 0;
    let mut datagrams: usize = 0;
    let mut drops = 0;
    let mut inputs = 0;
    let mut sends = 0;
    let mut seed = 175u32;
    let mut lose = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        seed % 100 < 7
    };
    for tick in 1..=ticks {
        squad.command(&game.frame, &mut commands);
        for ((peer, client), cmd) in seats.iter_mut().zip(&mut commands) {
            let bytes = client.command(tick + 3, *cmd);
            if lose() {
                inputs += 1;
            } else {
                peer.accept(&bytes, tick - 1)?;
            }
            *cmd = peer.command(tick);
        }
        game.step(&commands);
        let start = Instant::now();
        host.begin_tick(&game.frame);
        if tick % SNAPSHOT_INTERVAL != 0 {
            continue;
        }
        let mut batch = Vec::with_capacity(MAX_PLAYERS);
        for (peer, _) in &mut seats {
            batch.push(host.try_packets(peer)?);
        }
        generation.push(start.elapsed().as_micros());
        for ((_, client), packets) in seats.iter_mut().zip(batch) {
            for packet in packets.into_iter().rev() {
                assert!(packet.len() <= DATAGRAM_LIMIT);
                total_bytes += packet.len();
                datagrams += 1;
                if tick < ticks && lose() {
                    drops += 1;
                    continue;
                }
                if client.receive(&packet)? {
                    sends += 1;
                }
            }
        }
    }
    generation.sort_unstable();
    let updates = generation.len() * MAX_PLAYERS;
    let rate = total_bytes * HZ as usize / ticks as usize / MAX_PLAYERS;
    eprintln!(
        "{ticks} ticks · {sends}/{updates} snapshots · {datagrams} datagrams · {drops} lost downstream · {inputs} lost upstream · {rate} B/s/player · send 100 clients p50 {} µs p95 {} µs p99 {} µs",
        generation[generation.len()/2], generation[generation.len()*95/100], generation[generation.len()*99/100]
    );
    assert!(sends > updates * 4 / 5);
    assert!(drops > 0 && inputs > 0);
    for (id, (_, client)) in seats.into_iter().enumerate() {
        let seen = client.latest().unwrap();
        if client.feed() == Feed::Delayed {
            assert_eq!(seen.tick + SPECTATOR_DELAY, ticks);
            let original = &host.at(seen.tick).unwrap().frame;
            assert!(feed::out(&game.frame, id as u8));
            assert!(feed::out(original, id as u8));
            assert_eq!(seen.players, original.players);
            continue;
        }
        assert_eq!(seen.tick, ticks);
        assert_eq!(seen.players[id], game.frame.players[id]);
        assert_eq!(seen.scores, game.frame.scores);
        for actor in &seen.players {
            if actor.visible {
                if usize::from(actor.id) != id {
                    let actual = &game.frame.players[usize::from(actor.id)];
                    assert_eq!(actor, &interest::Access::Opponent.project(actual));
                }
            } else {
                assert_eq!(actor.pos, Point::default());
                assert_eq!(actor.aim, Point::default());
            }
        }
    }
    Ok(())
}

#[test]
fn shared_roster_preserves_each_seats_view_across_visibility_and_ack_changes() -> Result<()> {
    for mode in [Mode::Tdm, Mode::BattleRoyale] {
        let mut settings = Settings::new(mode);
        settings.seats = MAX_PLAYERS as u8;
        let mut scene = Arena::new(settings)?.frame;
        scene.phase = Phase::Live;
        let center = scene.players[0].pos;
        for player in &mut scene.players[..10] {
            player.spawn(center, 0);
        }
        let mut host = Replicator::default();
        let mut viewers = (0..6)
            .map(|id| (id, Peer::new(Some(id)), Client::new(Some(id))))
            .collect::<Vec<_>>();
        for update in 1..=7 {
            scene.tick = SNAPSHOT_INTERVAL * update;
            scene.players[0].flash_until = if update == 3 { scene.tick + 1 } else { 0 };
            scene.players[9].visible = !(3..=4).contains(&update);
            scene.players[9].pos.x += 1;
            scene.players[9].cash += 25;
            scene.players[9].aim.y += 15;
            scene.players[9].fire_ready += 2;
            scene.players[99].damage += 3;
            scene.players[99].kills += 1;
            scene.players[99].name = format!("Score {update}");
            if let Some(first) = scene.objectives.supplies.first_mut() {
                first.ready_at = scene.tick + HZ;
            }
            host.begin_tick(&scene);
            for (id, peer, client) in &mut viewers {
                if update == 2 && *id % 2 == 0 {
                    host.try_packets(peer)?;
                    continue;
                }
                exchange(&host, peer, client)?;
                let expected = perspective(&scene, *id).0;
                assert_eq!(
                    client.latest().unwrap(),
                    &expected,
                    "{mode:?} {id} {update}"
                );
            }
            if update == 3 {
                assert_eq!(host.changes.lock().unwrap().len(), 2);
            }
        }
    }
    Ok(())
}

#[test]
fn one_hundred_seats_recover_from_bidirectional_packet_loss() -> Result<()> {
    run_royale(HZ * 2)
}

#[test]
#[ignore]
fn profile_one_minute_of_bidirectional_royale_traffic() -> Result<()> {
    run_royale(HZ * 60)
}

#[test]
fn sniper_uses_the_pose_presented_when_a_command_was_queued() -> Result<()> {
    let mut frame = mill();
    frame.players.truncate(2);
    frame.players[0].spawn(Point::new(80, 48, 0), 0);
    frame.players[1].spawn(Point::new(300, 48, 0), 0);
    frame.players[0].weapon = Weapon::Sniper;
    let mut sim = Combat::default();
    let mut publisher = Replicator::default();
    let mut peer = Peer::new(Some(0));
    let mut client = Client::new(Some(0));
    let start = frame.players[1].pos;
    let click = u32::from(INTERPOLATION) + SNAPSHOT_INTERVAL;
    for tick in 1..=click {
        frame.tick = tick;
        frame.events.clear();
        let dodge = Command {
            my: 1,
            dash: tick == SNAPSHOT_INTERVAL + 1,
            ..Command::default()
        };
        sim.step(
            &mut frame,
            &[
                peer.command(tick),
                if tick > SNAPSHOT_INTERVAL {
                    dodge
                } else {
                    Command::default()
                },
            ],
        );
        publisher.begin_tick(&frame);
        if tick.is_multiple_of(SNAPSHOT_INTERVAL) {
            exchange(&publisher, &mut peer, &mut client)?;
        }
    }
    let display = client.view(f64::from(click)).unwrap();
    assert_eq!(display.players[1].pos, start);
    assert_ne!(frame.players[1].pos, start);
    let at = click + client.input_lead();
    let shot = Command {
        aim: combat::aim_at(&display.players[1]),
        fire: true,
        ..Command::default()
    };
    peer.accept(&client.command(at, shot), click)?;
    for tick in click + 1..=at {
        frame.tick = tick;
        frame.events.clear();
        sim.step(&mut frame, &[peer.command(tick), Command::default()]);
    }
    assert!(matches!(
        frame
            .events
            .iter()
            .find(|e| matches!(e, Event::Kill { .. })),
        Some(Event::Kill { victim: 1, .. })
    ));
    assert_ne!(frame.players[1].pos, start);
    Ok(())
}

#[test]
fn unchanged_supply_lists_do_not_inflate_updates_and_lost_pickups_repeat() -> Result<()> {
    use super::super::rules::Supply;
    let mut scene = mill();
    scene.mode = Mode::BattleRoyale;
    let mut baseline = Replicator::default();
    let mut stocked = Replicator::default();
    let mut a = Peer::new(Some(0));
    let mut b = Peer::new(Some(0));
    let mut client = Client::new(Some(0));
    baseline.begin_tick(&scene);
    exchange(&baseline, &mut a, &mut Client::new(Some(0)))?;
    scene.objectives.supplies.push(Supply {
        pos: scene.players[0].pos,
        weapon: Weapon::Sniper,
        ready_at: 0,
    });
    stocked.begin_tick(&scene);
    exchange(&stocked, &mut b, &mut client)?;
    assert_eq!(
        client.latest().unwrap().objectives.supplies,
        scene.objectives.supplies
    );
    scene.tick += SNAPSHOT_INTERVAL;
    scene.players[0].pos.y -= 4;
    stocked.begin_tick(&scene);
    let mut empty = scene.clone();
    empty.objectives.supplies.clear();
    baseline.begin_tick(&empty);
    assert_eq!(stocked.try_packets(&mut b)?, baseline.try_packets(&mut a)?);
    scene.tick += SNAPSHOT_INTERVAL;
    scene.objectives.supplies[0].ready_at = scene.tick + HZ;
    stocked.begin_tick(&scene);
    let lost = stocked.try_packets(&mut b)?;
    scene.tick += SNAPSHOT_INTERVAL;
    stocked.begin_tick(&scene);
    exchange(&stocked, &mut b, &mut client)?;
    assert_eq!(
        client.latest().unwrap().objectives.supplies,
        scene.objectives.supplies
    );
    for old in lost {
        assert!(!client.receive(&old)?);
    }
    Ok(())
}
#[test]
fn smoke_cuts_the_shooters_beam_before_the_hidden_hit() -> Result<()> {
    let mut scene = mill();
    scene.players[0].spawn(Point::new(1024, 600, 0), 0);
    scene.players[1].spawn(Point::new(1024, 900, 0), 0);
    scene.players[0].weapon = Weapon::Sniper;
    let from = combat::aim_at(&scene.players[0]);
    let to = combat::aim_at(&scene.players[1]);
    scene.players[0].aim = to;
    scene.smokes.push(Smoke {
        pos: Point::new(1024, 750, 16),
        expires: scene.tick + HZ,
    });
    scene.events = vec![
        Event::Shot {
            player: 0,
            weapon: Weapon::Sniper,
            from,
            to,
        },
        Event::Hit {
            player: 0,
            victim: 1,
            damage: 90,
        },
    ];
    let (listen, _) = perspective(&scene, 0);
    assert!(!listen.players[1].visible);
    let [Event::Shot { to: end, .. }] = listen.events.as_slice() else {
        panic!("concealed contact in {:?}", listen.events);
    };
    assert!(end.y > from.y && end.y < to.y);
    assert!(combat::visible(&scene, from, *end));
    let mut publisher = Replicator::default();
    publisher.begin_tick(&scene);
    let mut remote = Client::new(Some(0));
    exchange(&publisher, &mut Peer::new(Some(0)), &mut remote)?;
    assert_eq!(remote.latest().unwrap(), &listen);
    Ok(())
}

#[test]
fn a_reappearing_contact_does_not_interpolate_a_pose_from_before_smoke() -> Result<()> {
    let mut scene = mill();
    let mut publisher = Replicator::default();
    let mut peer = Peer::new(Some(0));
    let mut client = Client::new(Some(0));
    scene.players[1].spawn(Point::new(1024, 600, 0), 0);
    publisher.begin_tick(&scene);
    exchange(&publisher, &mut peer, &mut client)?;
    assert!(client.latest().unwrap().players[1].visible);
    scene.tick += SNAPSHOT_INTERVAL;
    scene.smokes.push(Smoke {
        pos: Point::new(1024, 690, 0),
        expires: scene.tick + SNAPSHOT_INTERVAL,
    });
    publisher.begin_tick(&scene);
    exchange(&publisher, &mut peer, &mut client)?;
    assert!(!client.latest().unwrap().players[1].visible);
    scene.tick += SNAPSHOT_INTERVAL;
    scene.smokes.clear();
    scene.players[1].pos.y += 30;
    publisher.begin_tick(&scene);
    exchange(&publisher, &mut peer, &mut client)?;
    assert!(client.latest().unwrap().players[1].visible);
    assert_eq!(
        client.view(f64::from(scene.tick)).unwrap().players[1].pos,
        scene.players[1].pos
    );
    Ok(())
}

#[test]
fn changing_seed_replaces_the_scene_and_breaks_an_interpolation_chain() -> Result<()> {
    let mut scene = mill();
    let mut publisher = Replicator::default();
    let mut peer = Peer::new(Some(0));
    let mut client = Client::new(Some(0));
    scene.players[1].spawn(Point::new(1024, 600, 0), 0);
    publisher.begin_tick(&scene);
    exchange(&publisher, &mut peer, &mut client)?;
    scene.tick += SNAPSHOT_INTERVAL;
    scene.seed += 1;
    scene.players[1].pos.y += 30;
    publisher.begin_tick(&scene);
    let packets = publisher.try_packets(&mut peer)?;
    let mut fresh = Client::new(Some(0));
    for part in packets {
        fresh.receive(&part)?;
        client.receive(&part)?;
    }
    assert_eq!(fresh.latest(), client.latest());
    assert_eq!(
        client.view(f64::from(scene.tick)).unwrap().players[1].pos,
        scene.players[1].pos
    );
    Ok(())
}
#[test]
fn old_commands_and_recovery_requests_do_not_drop_a_newer_baseline() -> Result<()> {
    let mut scene = mill();
    let mut publisher = Replicator::default();
    let mut peer = Peer::new(Some(0));
    let mut client = Client::new(Some(0));
    let boot = client.command(1, Command::default());
    peer.accept(&boot, scene.tick)?;
    publisher.begin_tick(&scene);
    exchange(&publisher, &mut peer, &mut client)?;
    peer.accept(&boot, scene.tick)?;
    assert_eq!(peer.stamp(scene.tick + 1).0.baseline_age, 1);
    let stale = client.command(scene.tick + 2, Command::default());
    scene.tick += 1;
    publisher.begin_tick(&scene);
    let mut fresh = Client::new(Some(0));
    for part in publisher.try_packets(&mut peer)? {
        assert!(!fresh.receive(&part)?);
    }
    let request = fresh.command(1, Command::default());
    peer.accept(&request, scene.tick)?;
    peer.accept(&stale, scene.tick)?;
    assert_eq!(peer.stamp(scene.tick + 1).0.baseline_age, 0);
    scene.tick += 1;
    publisher.begin_tick(&scene);
    exchange(&publisher, &mut peer, &mut fresh)?;
    peer.accept(&request, scene.tick)?;
    assert_eq!(peer.stamp(scene.tick + 1).0.baseline_age, 1);
    Ok(())
}

#[test]
fn a_new_match_at_the_same_tick_cannot_reuse_the_old_seed_or_queued_input() -> Result<()> {
    let mut scene = mill();
    let mut publisher = Replicator::default();
    let mut peer = Peer::new(Some(0));
    let mut client = Client::new(Some(0));
    publisher.begin_tick(&scene);
    exchange(&publisher, &mut peer, &mut client)?;
    let fire = Command {
        fire: true,
        ..Command::default()
    };
    peer.accept(&client.command(scene.tick + 3, fire), scene.tick)?;
    scene.seed += 1;
    scene.players[0].pos.x += 8;
    let mut next = Replicator::default();
    next.begin_tick(&scene);
    scene.tick += 1;
    next.begin_tick(&scene);
    let mut fresh = Client::new(Some(0));
    exchange(&next, &mut peer, &mut fresh)?;
    assert_eq!(fresh.latest().unwrap().seed, scene.seed);
    assert_eq!(fresh.latest().unwrap().players[0], scene.players[0]);
    assert!(!peer.command(scene.tick + 2).fire);
    Ok(())
}
#[test]
fn remote_facing_does_not_disclose_a_target_range_even_on_delta_or_new_contact() -> Result<()> {
    let mut scene = mill();
    scene.players[1].spawn(Point::new(1024, 600, 0), 0);
    scene.players[0].aim = Point::new(42, 904, 10);
    for id in [1, 2] {
        let actor = &mut scene.players[id];
        actor.aim = actor.pos + Point::new(800, 600, 100);
    }
    let mut publisher = Replicator::default();
    let mut peer = Peer::new(Some(0));
    let mut client = Client::new(Some(0));
    publisher.begin_tick(&scene);
    exchange(&publisher, &mut peer, &mut client)?;
    let first = client.latest().unwrap().clone();
    assert_eq!(first, perspective(&scene, 0).0);
    assert_eq!(first.players[0].aim, scene.players[0].aim);
    for actor in &first.players[1..=2] {
        assert!(actor.visible);
        assert_eq!(actor.aim - combat::aim_at(actor), Point::new(102, 77, 0));
    }
    let mut far = scene.clone();
    for actor in &mut far.players[1..=2] {
        actor.aim = actor.pos + Point::new(1600, 1200, -200);
    }
    let mut distant = Replicator::default();
    distant.begin_tick(&far);
    assert_eq!(
        publisher.try_packets(&mut Peer::new(Some(0)))?,
        distant.try_packets(&mut Peer::new(Some(0)))?
    );
    far.tick += SNAPSHOT_INTERVAL;
    publisher.begin_tick(&far);
    exchange(&publisher, &mut peer, &mut client)?;
    let second = client.latest().unwrap();
    assert_eq!(first.players[1..=2], second.players[1..=2]);
    far.tick += SNAPSHOT_INTERVAL;
    far.players[2].pos.y += 10;
    far.players[2].aim = far.players[2].pos + Point::new(-900, 0, 8);
    publisher.begin_tick(&far);
    exchange(&publisher, &mut peer, &mut client)?;
    let second = client.latest().unwrap();
    assert_eq!(second, &perspective(&far, 0).0);
    assert_eq!(
        second.players[2].aim,
        combat::aim_at(&far.players[2]) + Point::new(-128, 0, 0)
    );
    Ok(())
}

#[test]
fn eliminated_players_receive_only_delayed_action_but_keep_their_live_vote() -> Result<()> {
    use super::super::rules::Vote;
    for mode in [Mode::Lives, Mode::BattleRoyale] {
        let mut scene = match_frame(mode);
        scene.phase = Phase::Live;
        scene.players.truncate(4);
        for actor in &mut scene.players {
            actor.bot = false;
        }
        let mut publisher = Replicator::default();
        let mut peer = Peer::new(Some(0));
        let mut client = Client::new(Some(0));
        let mut local = LocalView::default();
        let start = 100;
        let mut late = Vec::new();
        let mut seen = Vec::new();
        for elapsed in 0..=SPECTATOR_DELAY + 2 {
            scene.tick = start + elapsed;
            scene.events.clear();
            scene.players[0].hp = 0;
            scene.players[0].lives = 0;
            scene.players[0].respawn_at = 0;
            scene.players[0].deaths = 1;
            scene.players[1].pos.x = 1200 + elapsed as i32;
            if elapsed == 1 {
                scene.events.push(Event::Dash { player: 1 });
            }
            if elapsed == SPECTATOR_DELAY {
                scene.objectives.vote =
                    Vote::proposal(&scene, 2, VoteCommand::Map((scene.map + 1) % 3));
                assert!(scene.objectives.vote.is_some());
                scene
                    .events
                    .push(Event::Objective(ObjectiveEvent::VoteStarted {
                        caller: 2,
                        issue: scene.objectives.vote.unwrap().issue,
                    }));
            }
            publisher.begin_tick(&scene);
            let (feed, expected, _) = local.sample(&scene, 0, Some(1));
            if elapsed + 1 == SPECTATOR_DELAY {
                late = publisher.try_packets(&mut peer)?;
                continue;
            }
            client.follow(Some(1));
            exchange(&publisher, &mut peer, &mut client)?;
            let view = client.latest().unwrap();
            assert_eq!(feed, client.feed());
            assert_eq!(client.server_tick(), scene.tick);
            if elapsed < SPECTATOR_DELAY {
                assert_eq!(feed, Feed::Playing(0));
                assert_eq!(view.tick, scene.tick);
                assert!(!view.players[1].visible);
                assert!(view.events.is_empty());
            } else {
                assert_eq!(feed, Feed::Delayed);
                assert_eq!(view.tick + SPECTATOR_DELAY, scene.tick);
                assert_eq!(
                    view.players[1].pos.x,
                    1200 + (elapsed - SPECTATOR_DELAY) as i32
                );
                assert_eq!(
                    view.objectives.vote.unwrap().expires_at + SPECTATOR_DELAY,
                    scene.objectives.vote.unwrap().expires_at
                );
                assert_eq!(view, &expected);
                assert_eq!(client.view(f64::from(scene.tick)).unwrap().tick, view.tick);
                seen.extend_from_slice(&view.events);
                for fragment in late.drain(..) {
                    assert!(!client.receive(&fragment)?);
                }
            }
        }
        assert!(matches!(
            seen.as_slice(),
            [
                Event::Objective(ObjectiveEvent::VoteStarted { caller: 2, .. }),
                Event::Dash { player: 1 }
            ]
        ));
        let target = scene.tick + 3;
        let attempt = Command {
            mx: 1,
            fire: true,
            vote: VoteCommand::Yes,
            ..Command::default()
        };
        peer.accept(&client.command(target, attempt), scene.tick)?;
        assert_eq!(
            peer.command(target),
            Command {
                vote: VoteCommand::Yes,
                ..Command::default()
            }
        );
        scene.tick += 4;
        scene.players[0].lives = 1;
        scene.players[0].spawn(Point::new(1024, 768, 0), scene.tick);
        scene.events.clear();
        publisher.begin_tick(&scene);
        exchange(&publisher, &mut peer, &mut client)?;
        assert_eq!(client.feed(), Feed::Playing(0));
        assert_eq!(client.latest().unwrap().tick, scene.tick);
        assert_eq!(local.sample(&scene, 0, None).0, Feed::Playing(0));
    }
    Ok(())
}

#[test]
fn a_pending_respawn_or_a_different_round_never_unlocks_the_broadcast() {
    let mut scene = match_frame(Mode::Lives);
    scene.tick = 300;
    scene.players[0].hp = 0;
    scene.players[0].lives = 0;
    scene.players[0].respawn_at = 0;
    let mut old = scene.clone();
    old.tick -= SPECTATOR_DELAY;
    assert_eq!(feed(&scene, Some(0), None, Some(&old)), Feed::Delayed);
    scene.players[0].respawn_at = 301;
    assert_eq!(feed(&scene, Some(0), None, Some(&old)), Feed::Playing(0));
    scene.players[0].respawn_at = 0;
    scene.players[0].lives = 1;
    assert_eq!(feed(&scene, Some(0), None, Some(&old)), Feed::Playing(0));
    scene.players[0].lives = 0;
    scene.players[0].spawned += 1;
    assert_eq!(feed(&scene, Some(0), None, Some(&old)), Feed::Playing(0));
    scene.players[0].spawned = old.players[0].spawned;
    scene.round += 1;
    assert_eq!(feed(&scene, Some(0), None, Some(&old)), Feed::Playing(0));
}

#[test]
fn dead_competitors_can_only_select_a_living_ally() -> Result<()> {
    let mut scene = mill();
    scene.players.truncate(5);
    scene.players[4].spawn(Point::new(1024, 716, 0), 0);
    scene.players[0].hp = 0;
    let mut publisher = Replicator::default();
    let mut peer = Peer::new(Some(0));
    let mut client = Client::new(Some(0));
    let mut local = LocalView::default();
    for (index, (request, allowed, seen)) in [
        (None, Feed::Following(2), true),
        (Some(4), Feed::Following(4), false),
        (Some(1), Feed::Following(2), true),
        (Some(4), Feed::Following(2), true),
        (Some(4), Feed::Playing(0), false),
        (Some(2), Feed::Playing(0), false),
    ]
    .into_iter()
    .enumerate()
    {
        if index == 3 {
            scene.players[4].hp = 0;
        }
        if index == 4 {
            scene.players[2].hp = 0;
        }
        if index == 5 {
            scene.players[0].spawn(Point::new(1024, 768, 0), scene.tick);
        }
        client.follow(request);
        let cmd = client.command(scene.tick + 2, Command::default());
        peer.accept(&cmd, scene.tick)?;
        if index == 1 {
            let stale = peer::transmit(
                peer::Ack::Waiting,
                Some(2),
                scene.tick,
                Command::default(),
                &Default::default(),
            );
            peer.accept(&stale, scene.tick)?;
        }
        scene.tick += 3;
        let (feed, expected, _) = local.sample(&scene, 0, request);
        publisher.begin_tick(&scene);
        exchange(&publisher, &mut peer, &mut client)?;
        assert_eq!(feed, allowed);
        assert_eq!(client.feed(), allowed);
        let sample = client.latest().unwrap();
        assert_eq!(sample.players[1].visible, seen);
        assert_eq!(sample, &expected);
        if !seen {
            assert_eq!(sample.players[1].pos, Point::default());
        }
        assert_eq!(
            client.view(f64::from(scene.tick)).unwrap().players[1].visible,
            seen
        );
    }
    let invalid = peer::transmit(
        peer::Ack::Waiting,
        Some(250),
        scene.tick + 1,
        Command::default(),
        &Default::default(),
    );
    assert!(peer.accept(&invalid, scene.tick).is_err());
    Ok(())
}

#[test]
fn shared_broadcast_keeps_vote_channels_individual_timing_and_pre_death_events_separate(
) -> Result<()> {
    use super::super::rules::Vote;
    let mut scene = match_frame(Mode::BattleRoyale);
    scene.phase = Phase::Live;
    scene.players.truncate(5);
    for actor in &mut scene.players {
        actor.bot = false;
    }
    let mut host = Replicator::default();
    let mut seats = [Some(0), Some(1), None].map(|seat| (Peer::new(seat), Client::new(seat)));
    let dash = Event::Dash { player: 3 };
    for tick in 1..=SPECTATOR_DELAY + 6 {
        scene.tick = tick;
        scene.events.clear();
        if tick <= 3 {
            let victim = &mut scene.players[(tick - 1) as usize];
            victim.hp = 0;
            victim.lives = 0;
            victim.respawn_at = 0;
            victim.deaths = 1;
        }
        if tick == 1 || tick == 5 {
            scene.events.push(dash);
        }
        if tick == SPECTATOR_DELAY + 3 {
            scene.objectives.vote =
                Vote::proposal(&scene, 3, VoteCommand::Map((scene.map + 1) % 3));
            assert!(scene.objectives.vote.is_some());
        }
        scene.players[3].pos.x = 1200 + tick as i32;
        host.begin_tick(&scene);
        if tick != SPECTATOR_DELAY + 3 && tick != SPECTATOR_DELAY + 6 {
            continue;
        }
        for (index, (peer, client)) in seats.iter_mut().enumerate() {
            let packets = host.try_packets(peer)?;
            for bytes in packets {
                client.receive(&bytes)?;
            }
            assert_eq!(client.feed(), Feed::Delayed);
            let frame = client.latest().unwrap();
            assert_eq!(frame.tick, tick - SPECTATOR_DELAY);
            assert_eq!(frame.players[3].pos.x, 1200 + frame.tick as i32);
            assert_eq!(frame.objectives.vote.is_some(), index != 2);
            if index == 1 && frame.tick == 3 {
                assert!(frame.events.is_empty());
            } else {
                assert_eq!(frame.events, [dash]);
            }
            if frame.tick == 6 {
                assert_eq!(
                    client.input_lead(),
                    u32::from(peer::MIN_LEAD) + index as u32
                );
            }
            peer.accept(
                &client.command(tick + 3, Command::default()),
                tick + index as u32,
            )?;
        }
        assert_eq!(host.broadcasts.lock().unwrap().len(), 2);
    }
    let mut late = Client::new(Some(2));
    exchange(&host, &mut Peer::new(Some(2)), &mut late)?;
    assert_eq!(late.latest(), seats[0].1.latest());
    assert_eq!(host.broadcasts.lock().unwrap().len(), 3);
    Ok(())
}

#[test]
fn the_closing_zone_and_lost_restock_send_only_changed_fields() -> Result<()> {
    let mut scene = match_frame(Mode::BattleRoyale);
    let mut host = Replicator::default();
    let mut peer = Peer::new(None);
    let mut guest = Client::new(None);
    let mut truth = Vec::new();
    for tick in 1..=6 {
        scene.tick = tick;
        match tick {
            2 => scene.objectives.zone.radius -= 4,
            3 => scene.objectives.supplies[3].ready_at = 120,
            4 => {
                scene.objectives.zone.radius -= 1;
                scene.objectives.supplies[2].ready_at = 140;
            }
            5 => scene.objectives.supplies[3].pos.x += 1,
            6 => scene.objectives.supplies.truncate(1),
            _ => {}
        }
        truth.push(scene.objectives.clone());
        host.begin_tick(&scene);
    }
    for (index, objectives) in truth.iter().enumerate() {
        scene.tick = SPECTATOR_DELAY + index as u32 + 1;
        host.begin_tick(&scene);
        if index == 2 {
            let _lost = host.try_packets(&mut peer)?;
            continue;
        }
        let bytes = exchange(&host, &mut peer, &mut guest)?;
        if index == 1 || index == 3 {
            assert!(bytes < 128, "zone and restock delta used {bytes} bytes");
        }
        assert_eq!(&guest.latest().unwrap().objectives, objectives);
    }
    Ok(())
}

#[test]
fn the_previous_shooter_cannot_track_downstairs_impacts_or_new_smoke_after_death() -> Result<()> {
    let mut scene = mill();
    scene.players.truncate(3);
    scene.players[0].hp = 0;
    scene.players[1].spawn(Point::new(1056, 768, 0), 0);
    scene.players[2].spawn(Point::new(1024, 768, 96), 0);
    let from = combat::aim_at(&scene.players[0]);
    let to = combat::aim_at(&scene.players[1]);
    scene.ordnance.push(Projectile {
        owner: 0,
        pos: to,
        ..Default::default()
    });
    scene.events.push(Event::Shot {
        player: 0,
        weapon: Weapon::Pistol,
        from,
        to,
    });
    let mut local = LocalView::default();
    let mut host = Replicator::default();
    let mut peer = Peer::new(Some(0));
    let mut guest = Client::new(Some(0));
    for feed in [Feed::Following(2), Feed::Playing(0)] {
        if feed == Feed::Playing(0) {
            scene.tick += 3;
            scene.players[2].hp = 0;
            scene.smokes.push(Smoke {
                pos: to,
                expires: 100,
            });
            scene.events.clear();
        }
        let (source, frame, _) = local.sample(&scene, 0, None);
        assert_eq!(source, feed);
        host.begin_tick(&scene);
        exchange(&host, &mut peer, &mut guest)?;
        assert_eq!(guest.feed(), feed);
        assert_eq!(guest.latest(), Some(&frame));
        assert!(!frame.players[1].visible);
        assert!(frame.ordnance.is_empty());
        assert!(frame.smokes.is_empty());
        if feed == Feed::Following(2) {
            assert!(matches!(frame.events[..],[Event::Shot{to,..}] if to==from));
        }
    }
    Ok(())
}

#[test]
fn a_lost_vote_survives_a_camera_switch_without_repeating_the_shot() -> Result<()> {
    let mut scene = mill();
    let mut publisher = Replicator::default();
    let mut peer = Peer::new(Some(0));
    let mut guest = Client::new(Some(0));
    publisher.begin_tick(&scene);
    exchange(&publisher, &mut peer, &mut guest)?;
    let target = scene.tick + 5;
    let _lost = guest.command(
        target,
        Command {
            vote: VoteCommand::Yes,
            fire: true,
            drop_bomb: true,
            ..Command::default()
        },
    );
    scene.tick += 3;
    scene.players[0].hp = 0;
    publisher.begin_tick(&scene);
    for msg in publisher.try_packets(&mut peer)? {
        guest.receive(&msg)?;
    }
    assert_eq!(guest.feed(), Feed::Following(2));
    peer.accept(&guest.command(target + 1, Command::default()), scene.tick)?;
    let expected = Command {
        vote: VoteCommand::Yes,
        ..Command::default()
    };
    assert_eq!(peer.command(target), expected);
    assert_eq!(peer.command(target + 1), Command::default());
    Ok(())
}

#[test]
fn a_flash_removes_exact_contacts_for_the_player_and_any_followers_until_expiry() -> Result<()> {
    for seat in [0, 2] {
        let mut scene = mill();
        scene.players.truncate(3);
        scene.players[0].hp = 0;
        let mut host = Replicator::default();
        let mut peer = Peer::new(Some(seat));
        let mut guest = Client::new(Some(seat));
        let mut local = LocalView::default();
        let started = scene.tick;
        for elapsed in [0u32, 3, 6, 9] {
            scene.tick = started + elapsed;
            scene.events.clear();
            scene.smokes.clear();
            scene.ordnance.clear();
            scene.players[1].pos.x = 1024 + elapsed as i32;
            let blinded = (3..9).contains(&elapsed);
            if elapsed == 3 {
                scene.players[2].flash_until = started + 9;
            }
            if blinded {
                let from = combat::aim_at(&scene.players[1]);
                scene.smokes.push(Smoke {
                    pos: from,
                    expires: started + 9,
                });
                scene.ordnance.push(Projectile {
                    owner: 2,
                    pos: from,
                    ..Default::default()
                });
                scene.events.push(Event::Shot {
                    player: 1,
                    weapon: Weapon::Pistol,
                    from,
                    to: combat::aim_at(&scene.players[2]),
                });
            }
            let (feed, state, cues) = local.sample(&scene, seat, None);
            host.begin_tick(&scene);
            exchange(&host, &mut peer, &mut guest)?;
            assert_eq!(guest.feed(), feed);
            assert_eq!(guest.latest(), Some(&state));
            assert_eq!(guest.sounds(), cues);
            assert_eq!(feed.target(), Some(2));
            let displayed = guest.view(f64::from(scene.tick)).unwrap();
            assert_eq!(displayed.players[1].visible, !blinded);
            if blinded {
                assert!(displayed.events.is_empty());
                assert!(displayed.ordnance.is_empty());
                assert!(displayed.smokes.is_empty());
                assert_eq!(displayed.players[1].pos, Point::default());
            } else {
                assert_eq!(displayed.players[1].pos, scene.players[1].pos);
            }
        }
    }
    Ok(())
}
