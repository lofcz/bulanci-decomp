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
