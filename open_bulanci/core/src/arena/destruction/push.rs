use super::*;
use crate::arena::{
    combat::{blast_radius, BULLET_SPEED, HEIGHT, SUBPIXEL},
    content::tuning,
    Projectile,
};
use serde_json::json;

fn rush() -> Command {
    Command {
        mx: 1,
        dash: true,
        ..Command::default()
    }
}

fn actors(from: Point, to: Point) -> Frame {
    Frame {
        tick: HZ,
        mode: Mode::Lives,
        phase: Phase::Live,
        players: vec![participant(0, from), participant(1, to)],
        ..Frame::default()
    }
}

#[test]
fn a_dash_transfers_momentum_once_without_displacing_a_teammate() {
    let a = Point::new(80, 260, 0);
    let b = a + Point::new(38, 0, 0);
    for driver in 0..=1 {
        for allied in [false, true] {
            let victim = 1 - driver;
            let mut frame = if driver == 0 {
                actors(a, b)
            } else {
                actors(b, a)
            };
            if allied {
                frame.players[0].team = 1;
                frame.players[1].team = 1;
            }
            let mut combat = Combat::default();
            let mut commands = [Command::default(); 2];
            commands[driver] = rush();
            tick(&mut combat, &mut frame, &commands);
            let clipped = b - Point::new(2 * RADIUS, 0, 0);
            assert_eq!(frame.players[driver].pos, clipped);
            assert_eq!(frame.players[victim].pos, b);
            let impulse = frame.players[victim].velocity;
            assert_eq!(impulse.x > 0, !allied);
            assert!(impulse.x <= tuning().movement.max_knockback);
            assert_eq!(impulse.y, 0);
            assert_eq!(impulse.z, 0);
            let mut speed = impulse.x;
            for _ in 0..HZ / 2 {
                tick(&mut combat, &mut frame, &[]);
                let p = &frame.players[victim];
                assert_eq!(frame.players[driver].pos, clipped);
                assert!(frame.terrain().fits(p.pos));
                assert!(p.velocity.x <= speed);
                speed = p.velocity.x;
                assert_eq!(p.hp, MAX_HEALTH);
            }
            assert_eq!(speed, 0);
            assert_eq!(frame.players[victim].pos.x > b.x, !allied);
        }
    }
}

#[test]
fn a_rushing_player_cannot_pin_an_opponent_inside_solid_cover_or_on_another_deck() {
    let mut frame = actors(Point::new(136, 260, 0), Point::new(174, 260, 0));
    let mut combat = Combat::default();
    tick(&mut combat, &mut frame, &[rush()]);
    assert!(frame.players[1].velocity.x > 0);
    for _ in 0..HZ / 2 {
        tick(&mut combat, &mut frame, &[]);
        for p in &frame.players {
            assert!(frame.terrain().fits(p.pos));
        }
    }
    assert_eq!(frame.players[1].pos, Point::new(192 - RADIUS, 260, 0));
    let mut deck = panel_range(json!([
        {"min":[64,40,HEIGHT],"max":[250,200,HEIGHT+6],"material":"Timber","tag":"walkway"}
    ]));
    deck.players[0].spawn(Point::new(90, 80, 0), 0);
    deck.players[1].spawn(Point::new(128, 80, HEIGHT + 6), 0);
    let above = deck.players[1].pos;
    let mut combat = Combat::default();
    for _ in 0..dash_ticks() {
        tick(&mut combat, &mut deck, &[rush()]);
        assert_eq!(deck.players[1].pos, above);
        assert_eq!(deck.players[1].velocity, Point::default());
    }
    assert!(deck.players[0].pos.x > above.x);
}

#[test]
fn an_explosive_impulse_survives_interaction_lock_and_respects_the_ceiling() {
    let mut scene = panel_range(json!([
        {"min":[64,110,34],"max":[252,206,48],"material":"Steel","tag":"ceiling"}
    ]));
    scene.players[0].spawn(Point::new(192, 144, 0), 0);
    scene.players[1].spawn(Point::new(96, 64, 0), 0);
    let at = scene.players[0].pos;
    let weapon = Weapon::Explosive;
    scene.ordnance.push(Projectile {
        owner: 1,
        weapon,
        pos: at - Point::new(blast_radius(weapon) * 2 / 3, 0, -2),
        expires: 1,
        ..Default::default()
    });
    let mut combat = Combat::default();
    tick(&mut combat, &mut scene, &[]);
    let impulse = scene.players[0].velocity;
    assert!(impulse.x > SUBPIXEL && impulse.z > 0 && scene.players[0].alive());
    scene.objectives.bomb.user = Some(0);
    for _ in 0..HZ / 2 {
        tick(&mut combat, &mut scene, &[]);
        let victim = &scene.players[0];
        assert!(scene.terrain().fits(victim.pos));
        assert!(victim.pos.z <= 2);
    }
    assert!(scene.players[0].pos.x > at.x);
    assert_eq!(scene.players[0].velocity, Point::default());
}

#[test]
fn bullets_tag_horizontal_motion_in_proportion_to_delivered_damage() {
    for weapon in [Weapon::Pistol, Weapon::MachineGun, Weapon::Shotgun] {
        let run = |loss, allied| {
            let mut frame = panel_range(json!([]));
            frame.players[1].velocity.x = tuning().movement.run_speed;
            if allied {
                frame.players[0].team = 1;
                frame.players[1].team = 1;
            }

            frame.ordnance.push(Projectile {
                owner: 0,
                weapon,
                pos: aim_at(&frame.players[1]) + Point::new(0, RADIUS + 2, 0),
                velocity: Point::new(0, -BULLET_SPEED, 0),
                expires: HZ,
                penetration: loss,
                ..Default::default()
            });
            let running = Command {
                mx: 1,
                ..Default::default()
            };
            tick(
                &mut Combat::default(),
                &mut frame,
                &[Command::default(), running],
            );
            let p = &frame.players[1];
            assert_eq!(p.velocity.y, 0);
            assert_eq!(p.velocity.z, 0);
            (p.velocity.x, p.hp)
        };
        let (direct, health) = run(0, false);
        let (reduced, after) = run(8, false);
        let (unhurt, full) = run(0, true);
        assert!(0 < health && health < after && after < full);
        assert_eq!(full, MAX_HEALTH);
        assert!(
            0 < direct && direct < reduced && reduced < unhurt,
            "{weapon:?} {direct} {reduced} {unhurt}"
        );
    }
}

#[test]
fn the_defender_reconciles_a_lost_shove_and_predicts_the_remaining_slide() -> anyhow::Result<()> {
    use crate::arena::net::{Client, Peer, Replicator, SNAPSHOT_INTERVAL};
    let mut scene = actors(Point::new(80, 260, 0), Point::new(118, 260, 0));
    let before = scene.players[1].pos;
    let mut host = Replicator::default();
    let mut combat = Combat::default();
    let mut driver = Client::new(Some(0));
    let mut victim = Client::new(Some(1));
    let mut peers = [Peer::new(Some(0)), Peer::new(Some(1))];
    host.begin_tick(&scene);
    for (peer, client) in peers.iter_mut().zip([&mut driver, &mut victim]) {
        for packet in host.try_packets(peer)? {
            client.receive(&packet)?;
        }
    }

    for elapsed in 1..=4 * SNAPSHOT_INTERVAL {
        let input = if elapsed == 1 {
            rush()
        } else {
            Command::default()
        };
        driver.command(scene.tick + 1, input);
        victim.command(scene.tick + 1, Command::default());
        tick(&mut combat, &mut scene, &[input]);
        host.begin_tick(&scene);
        if elapsed.is_multiple_of(SNAPSHOT_INTERVAL) {
            for (peer, client) in peers.iter_mut().zip([&mut driver, &mut victim]) {
                let packets = host.try_packets(peer)?;
                if elapsed == 2 * SNAPSHOT_INTERVAL {
                    for packet in packets {
                        client.receive(&packet)?;
                    }
                }
            }
        }
        let at = f64::from(scene.tick);
        let predicted = driver.view(at).unwrap();
        assert_eq!(predicted.players[0].pos, scene.players[0].pos);
        let visible = victim.view(at).unwrap();
        let b = &visible.players[1];
        assert!(visible.terrain().fits(b.pos));
        assert!(b.pos.x >= visible.players[0].pos.x + RADIUS * 2);

        if elapsed < 2 * SNAPSHOT_INTERVAL {
            assert_eq!(b.pos, before);
        } else {
            assert_eq!(b.velocity, scene.players[1].velocity);
            let settled = victim.view(at + f64::from(HZ / 10)).unwrap();
            assert_eq!(settled.players[1].pos, scene.players[1].pos);
        }
    }
    assert!(scene.players[1].pos.x > before.x);
    assert_eq!(
        victim.view(f64::from(scene.tick)).unwrap().players[1].pos,
        scene.players[1].pos
    );
    Ok(())
}

fn loose(frame: &mut Frame, weapon: Weapon, owner: u8, pos: Point) -> Projectile {
    let projectile = Projectile {
        id: frame.ordnance.len() as u32 + 1,
        owner,
        weapon,
        pos,
        expires: frame.tick + if weapon == Weapon::Smoke { 3 * HZ } else { HZ },
        ..Default::default()
    };
    frame.ordnance.push(projectile);
    projectile
}

#[test]
fn a_rushing_player_can_redirect_each_type_of_live_grenade_without_resetting_it() {
    for weapon in [Weapon::Flash, Weapon::Smoke, Weapon::Explosive] {
        for owner in [0, 1] {
            let from = Point::new(442, 558, 0);
            let mut frame = actors(from, Point::new(694, 466, 0));
            let original = loose(&mut frame, weapon, owner, from + Point::new(28, 0, 2));
            let mut combat = Combat::default();
            tick(&mut combat, &mut frame, &[rush()]);
            let launched = frame.ordnance[0];
            assert_eq!(launched.id, original.id);
            assert_eq!(launched.expires, original.expires);
            assert_eq!(launched.owner, owner);
            assert_eq!(launched.weapon, weapon);
            assert!(launched.velocity.x > 0 && launched.velocity.z > 0);
            assert!(launched.pos.x > original.pos.x && launched.pos.z > original.pos.z);
            let mut farthest = launched.pos.x;
            while !frame.ordnance.is_empty() {
                assert!(frame.tick < original.expires);
                let shot = frame.ordnance[0];
                assert_eq!(shot.expires, original.expires);
                assert!(shot.pos.x <= 736);
                farthest = farthest.max(shot.pos.x);
                tick(&mut combat, &mut frame, &[]);
            }
            assert!(farthest > from.x + 150);
            assert!(frame
                .events
                .iter()
                .any(|e| matches!(e,Event::Blast{weapon:w,..} if *w == weapon)));
        }
    }
}

#[test]
fn a_kick_needs_a_grounded_grenade_in_front_on_the_same_walkway() {
    let mut scene = panel_range(json!([
        {"min":[64,40,HEIGHT],"max":[250,200,HEIGHT+6],"material":"Timber","tag":"walkway"}
    ]));
    let from = Point::new(90, 80, 0);
    scene.players[0].spawn(from, 0);
    scene.players[1].spawn(Point::new(192, 144, 0), 0);
    for location in [
        Point::new(-8, 0, 2),
        Point::new(26, 0, HEIGHT + 8),
        Point::new(20, RADIUS + 3, 2),
    ] {
        loose(&mut scene, Weapon::Explosive, 1, from + location);
    }
    let resting = scene.ordnance.clone();
    let mut combat = Combat::default();
    for _ in 0..dash_ticks() {
        tick(&mut combat, &mut scene, &[rush()]);
        assert_eq!(scene.ordnance, resting);
    }

    let mut walk = actors(Point::new(442, 558, 0), Point::new(694, 466, 0));
    let p = loose(&mut walk, Weapon::Flash, 1, Point::new(463, 558, 2));
    let mut combat = Combat::default();
    for _ in 0..12 {
        tick(
            &mut combat,
            &mut walk,
            &[Command {
                mx: 1,
                ..Default::default()
            }],
        );
        assert_eq!(walk.ordnance, [p]);
    }
    assert!(walk.players[0].pos.x > p.pos.x);
}

#[test]
fn predicted_kicks_survive_delayed_acks_and_reject_a_missed_dash() -> anyhow::Result<()> {
    use crate::arena::net::{Client, Peer, Replicator, SNAPSHOT_INTERVAL};
    for accepted in [false, true] {
        for owner in [0, 1] {
            let from = Point::new(442, 558, 0);
            let mut scene = actors(from, Point::new(694, 466, 0));
            let original = loose(
                &mut scene,
                Weapon::Explosive,
                owner,
                from + Point::new(28, 0, 2),
            );
            let mut combat = Combat::default();
            let mut host = Replicator::default();
            let mut peer = Peer::new(Some(0));
            let mut client = Client::new(Some(0));
            host.begin_tick(&scene);
            for packet in host.try_packets(&mut peer)? {
                client.receive(&packet)?;
            }
            assert_eq!(client.latest().unwrap().ordnance, [original]);
            let mut prediction = scene.clone();
            let mut local = Combat::default();
            for elapsed in 1..=12 * SNAPSHOT_INTERVAL {
                let cmd = if elapsed == 1 {
                    rush()
                } else {
                    Command::default()
                };
                client.command(scene.tick + 1, cmd);
                tick(&mut local, &mut prediction, &[cmd]);
                tick(
                    &mut combat,
                    &mut scene,
                    if accepted {
                        std::slice::from_ref(&cmd)
                    } else {
                        &[]
                    },
                );
                let delivered = elapsed >= 2 * SNAPSHOT_INTERVAL;
                if delivered && elapsed.is_multiple_of(SNAPSHOT_INTERVAL) {
                    host.begin_tick(&scene);
                    for packet in host.try_packets(&mut peer)? {
                        client.receive(&packet)?;
                    }
                }

                let expected = if delivered { &scene } else { &prediction };
                let draw = client.view(f64::from(scene.tick)).unwrap();
                assert_eq!(
                    draw.ordnance, expected.ordnance,
                    "{elapsed} accepted {accepted} owner {owner}"
                );
                if !delivered {
                    assert_eq!(client.latest().unwrap().ordnance, [original]);
                }
            }
        }
    }
    Ok(())
}

#[test]
fn the_predicted_grenade_can_break_a_window_before_the_dashing_actor_reaches_it(
) -> anyhow::Result<()> {
    use crate::arena::net::{Client, Peer, Replicator};
    let (mut scene, pane) = window();
    scene.tick = HZ;
    let at = scene.players[0].pos + Point::new(0, -28, 2);
    let initial = loose(&mut scene, Weapon::Explosive, 0, at);
    let mut combat = Combat::default();
    let mut host = Replicator::default();
    let mut peer = Peer::new(Some(0));
    let mut client = Client::new(Some(0));
    host.begin_tick(&scene);
    for packet in host.try_packets(&mut peer)? {
        client.receive(&packet)?;
    }
    assert!(!client.latest().unwrap().players[1].visible);
    let mut visible = scene.clone();
    visible.players.pop();
    let mut prediction = Combat::default();
    let mut shattered = false;
    for elapsed in 1..=dash_ticks() {
        let cmd = Command {
            my: -1,
            dash: elapsed == 1,
            ..Default::default()
        };
        client.command(scene.tick + 1, cmd);
        tick(&mut combat, &mut scene, &[cmd]);
        tick(&mut prediction, &mut visible, &[cmd]);
        let draw = client.view(f64::from(scene.tick)).unwrap();
        assert_eq!(draw.destruction, scene.destruction);
        assert_eq!(draw.players[0].pos, visible.players[0].pos);
        assert_eq!(draw.ordnance, visible.ordnance);
        if scene.destruction.broken(pane) && !shattered {
            let wall = &scene.map().parts[pane];
            assert!(scene.players[0].pos.y > wall.max.y + RADIUS);
            shattered = true;
        }
    }
    assert!(shattered);
    let saved = client.latest().unwrap();
    assert!(!saved.destruction.broken(pane));
    assert_eq!(saved.ordnance, [initial]);
    assert_ne!(visible.players[0].pos, scene.players[0].pos);
    host.begin_tick(&scene);
    for packet in host.try_packets(&mut peer)? {
        client.receive(&packet)?;
    }
    let corrected = client.view(f64::from(scene.tick)).unwrap();
    assert!(corrected.players[1].visible);
    assert_eq!(corrected.players[0].pos, scene.players[0].pos);
    assert_eq!(corrected.ordnance, scene.ordnance);
    Ok(())
}

#[test]
fn a_short_throw_and_dash_redirect_the_same_grenade_across_tape_seeks() -> anyhow::Result<()> {
    use crate::arena::{
        tape::{IndexedPlayback, Recorder, Tape},
        Arena, Settings,
    };
    let settings = Settings {
        map: crate::arena::map_id("mill")?,
        seats: 4,
        ..Settings::new(Mode::Lives)
    };
    let mut game = Arena::new(settings)?;
    let mut recording = Recorder::new(settings);
    let mut commands = vec![Command::default(); game.frame.players.len()];
    let mut frames = Vec::new();
    let mut step = |game: &mut Arena, commands: &mut [Command]| -> anyhow::Result<()> {
        game.step(commands);
        recording.append(&game.frame, &[], commands)?;
        commands.fill(Command::default());
        frames.push(game.frame.clone());
        Ok(())
    };
    step(&mut game, &mut commands)?;
    let mut direction = None;
    for (i, p) in game.frame.players.iter().enumerate() {
        for (x, y) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            if game
                .frame
                .terrain()
                .clear_pose(p.pos, p.pos + Point::new(168 * x, 168 * y, 0))
            {
                direction = Some((i, x, y));
                break;
            }
        }
        if direction.is_some() {
            break;
        }
    }
    let (i, x, y) = direction.unwrap();
    let from = game.frame.players[i].pos;
    commands[i] = Command {
        weapon: Some(Weapon::Explosive),
        aim: from + Point::new(24 * x, 24 * y, 2),
        fire: true,
        ..Default::default()
    };
    step(&mut game, &mut commands)?;
    let original = game.frame.ordnance[0];
    while game.frame.ordnance[0].velocity != Point::default() {
        step(&mut game, &mut commands)?;
    }
    let resting = game.frame.ordnance[0];

    let dash_at = game.frame.tick + 1;
    commands[i] = Command {
        mx: x as i8,
        my: y as i8,
        dash: true,
        ..Default::default()
    };
    let mut flight = 0;
    while game.frame.tick < original.expires {
        step(&mut game, &mut commands)?;
        if let Some(p) = game.frame.ordnance.first() {
            assert_eq!(p.id, original.id);
            assert_eq!(p.expires, original.expires);
            flight = flight.max(p.pos.distance_squared(resting.pos));
        }
    }
    assert!(flight > 100_i64.pow(2), "{from:?} {resting:?} {flight}");
    assert!(game.frame.events.iter().any(|e| matches!(
        e,
        Event::Blast {
            weapon: Weapon::Explosive,
            ..
        }
    )));
    let tape = Tape::decode(&recording.finish()?.encode()?)?;
    let mut replay = IndexedPlayback::new(tape)?;
    for tick in [dash_at + 3, dash_at - 1, 1] {
        replay.restore(tick)?;
        while replay.frame().tick < replay.duration() {
            let frame = replay.advance()?;
            assert_eq!(*frame, frames[frame.tick as usize - 1]);
        }
    }
    Ok(())
}

#[test]
fn the_thrower_releases_exactly_one_grenade_until_the_next_ready_tick() {
    for weapon in [Weapon::Flash, Weapon::Smoke, Weapon::Explosive] {
        let from = Point::new(442, 558, 0);
        let mut frame = actors(from, Point::new(694, 466, 0));
        let mut combat = Combat::default();
        frame.players[0].weapon = weapon;
        assert!(!frame.players[0].recovering_throw(&frame));
        let launch = Command {
            weapon: Some(weapon),
            aim: from + Point::new(128, 0, 2),
            fire: true,
            ..Default::default()
        };
        tick(&mut combat, &mut frame, &[launch]);
        let ready = frame.players[0].fire_ready;
        while frame.tick <= ready {
            let actor = &frame.players[0];
            let mut enemy = actor.clone();
            enemy.motion = Default::default();
            enemy.ammo.fill(0);
            enemy.fire_ready = 0;
            assert_eq!(actor.recovering_throw(&frame), frame.tick < ready);
            assert_eq!(enemy.recovering_throw(&frame), frame.tick < ready);
            enemy.spawn(from, frame.tick + 1);
            enemy.weapon = weapon;
            assert!(!enemy.recovering_throw(&frame));
            tick(&mut combat, &mut frame, &[]);
        }
    }
}

#[test]
fn the_rendered_victim_cannot_lag_behind_the_rushing_players_shoulder() {
    let a = actors(Point::new(80, 260, 0), Point::new(120, 260, 0));
    let mut b = a.clone();
    b.tick += 6;
    b.players[0].pos.x = 106;
    b.players[1].pos.x = 142;
    for z in [0, HEIGHT] {
        let mut a = a.clone();
        let mut b = b.clone();
        a.players[1].pos.z = z;
        b.players[1].pos.z = z;
        let mut draw = b.clone();
        crate::arena::net::interpolate(&mut draw, &a, &b, 0.25, Some(0));
        let p = &draw.players[1];
        assert_eq!(draw.players[0].pos, b.players[0].pos);
        if z == 0 {
            assert!(p.pos.x >= draw.players[0].pos.x + RADIUS * 2);
        } else {
            assert!(p.pos.x > a.players[1].pos.x && p.pos.x < b.players[1].pos.x);
        }
    }
}

#[test]
fn local_corrections_never_take_a_shortcut_through_another_player() -> anyhow::Result<()> {
    use crate::arena::net::{Client, Peer, Replicator};
    let mut scene = actors(Point::new(80, 260, 0), Point::new(111, 260, 0));
    let mut host = Replicator::default();
    let mut peer = Peer::new(Some(0));
    let mut client = Client::new(Some(0));
    host.begin_tick(&scene);
    for packet in host.try_packets(&mut peer)? {
        client.receive(&packet)?;
    }
    scene.tick += 1;
    client.command(scene.tick, Command::default());
    scene.players[0].pos.x = 142;
    host.begin_tick(&scene);
    for packet in host.try_packets(&mut peer)? {
        client.receive(&packet)?;
    }

    for i in 0..=HZ / 10 {
        let view = client.view(f64::from(scene.tick + i)).unwrap();
        assert_eq!(view.players[0].pos, scene.players[0].pos);
    }
    Ok(())
}

#[test]
#[ignore = "profiles simultaneous dashes at loose grenades in a full lobby"]
fn full_lobby_kick_budget() {
    use crate::arena::MAX_PLAYERS;
    use std::time::Instant;
    let mut scene = panel_range(json!([]));
    scene.mode = Mode::BattleRoyale;
    scene.players.clear();
    let cols = MAX_PLAYERS.isqrt();
    let stride_x = scene.map().width / cols as i32;
    let stride_y = scene.map().height / MAX_PLAYERS.div_ceil(cols) as i32;
    for i in 0..MAX_PLAYERS {
        let start = Point::new(
            (i % cols) as i32 * stride_x + stride_x / 2,
            (i / cols) as i32 * stride_y + stride_y / 2,
            0,
        );
        let id = i as u8;
        scene.players.push(participant(id, start));
        loose(
            &mut scene,
            Weapon::Explosive,
            id,
            start + Point::new(28, 0, 2),
        );
    }
    let commands = [rush(); MAX_PLAYERS];
    let mut timings = Vec::new();
    for _ in 0..HZ {
        let mut frame = scene.clone();
        let mut combat = Combat::default();
        let start = Instant::now();
        tick(&mut combat, &mut frame, &commands);
        timings.push(start.elapsed());
        assert_eq!(frame.ordnance.len(), MAX_PLAYERS);
        assert!(frame
            .ordnance
            .iter()
            .all(|p| p.velocity.x > 0 && p.velocity.z > 0));
    }
    timings.sort_unstable();
    println!(
        "{MAX_PLAYERS} simultaneous grenade kicks, median {:?}, p95 {:?}, max {:?}",
        timings[timings.len() / 2],
        timings[timings.len() * 95 / 100],
        timings.last().unwrap()
    );
}
