use super::*;
use crate::arena::{Mode, Phase, MAX_HEALTH, SOLO};

#[path = "control_tests.rs"]
mod controls;

fn scene(positions: &[Point]) -> Frame {
    let players = positions
        .iter()
        .enumerate()
        .map(|(i, &pos)| {
            assert!(Map::get(0).fits(pos), "invalid start {pos:?}");
            let mut player = Actor {
                id: i as u8,
                connected: true,
                team: SOLO,
                ..Actor::default()
            };
            player.spawn(pos, 0);
            player
        })
        .collect();
    Frame {
        players,
        phase: Phase::Live,
        mode: Mode::Lives,
        ..Frame::default()
    }
}

fn ground(x: i32, y: i32) -> Point {
    Point::new(x, y, 0)
}

fn shoot(weapon: Weapon, aim: Point) -> Command {
    Command {
        fire: true,
        weapon: Some(weapon),
        aim,
        ..Command::default()
    }
}

fn step(combat: &mut Combat, frame: &mut Frame, commands: &[Command]) {
    frame.tick += 1;
    frame.events.clear();
    combat.step(frame, commands);
}

fn wait(combat: &mut Combat, frame: &mut Frame, ticks: u32) {
    for _ in 0..ticks {
        step(combat, frame, &[]);
    }
}

#[test]
fn predicted_movement_tracks_ground_friction_dash_reload_and_walls() {
    let mut combat = Combat::default();
    let mut frame = scene(&[ground(80, 260)]);
    for tick in 1..=dash_cooldown() * 3 {
        let cmd = Command {
            mx: if tick < 100 { 1 } else { -1 },
            my: if tick < 50 { 0 } else { -1 },
            dash: matches!(tick, 1 | 25 | 121),
            fire: true,
            ..Command::default()
        };
        let mut predicted = frame.players[0].clone();
        frame.tick = tick;
        Combat::predict(&frame, &mut predicted, cmd);
        frame.events.clear();
        combat.step(&mut frame, &[cmd]);
        let actual = &frame.players[0];
        assert_eq!(&predicted, actual);
        assert!(frame.map().fits(actual.pos));
        if tick == dash_ticks() {
            assert_eq!(
                actual.pos.x,
                80 + dash_ticks() as i32 * crate::arena::content::tuning().movement.dash_speed
                    / SUBPIXEL
            );
        }
        if tick == 30 {
            assert_eq!(actual.pos.x, 192 - RADIUS);
            assert_eq!(actual.dash_ready, 1 + dash_cooldown());
        }
        if tick == 100 {
            assert_eq!(actual.ammo[0], 0);
            assert!(actual.reload_ready > tick);
        }
        if tick == 121 {
            assert_eq!(actual.dash_until, tick + dash_ticks());
        }
        if tick == 145 {
            assert_eq!(actual.ammo[0], spawn_ammo()[0] - 1);
            assert_eq!(actual.reload_ready, 0);
        }
    }
}

#[test]
fn ramp_bridge_and_underpass_keep_separate_firing_planes() {
    let mut combat = Combat::default();
    let mut frame = scene(&[
        ground(544, 768),
        ground(886, 768),
        Point::new(1090, 768, 96),
    ]);
    let run = Command {
        mx: 1,
        ..Command::default()
    };
    for _ in 0..87 {
        step(&mut combat, &mut frame, &[run]);
        assert!(frame.map().fits(frame.players[0].pos));
    }
    let top = frame.players[0].pos;
    assert_eq!(top.z, 96);
    assert!((top.x - frame.players[1].pos.x).abs() <= RADIUS);
    let snipe = shoot(Weapon::Sniper, aim_at(&frame.players[2]));
    step(&mut combat, &mut frame, &[snipe]);
    assert_eq!(frame.players[1].hp, MAX_HEALTH);
    assert_eq!(frame.players[2].hp, 0);
    let leave = Command {
        my: -1,
        ..Command::default()
    };
    let mut midair = false;
    for _ in 0..57 {
        step(&mut combat, &mut frame, &[leave]);
        let pos = frame.players[0].pos;
        midair |= (1..96).contains(&pos.z);
        assert!(frame.map().fits(pos));
    }
    assert!(midair);
    assert_eq!(frame.players[0].pos.z, 0);
}

#[test]
fn dash_cannot_tunnel_through_a_player_or_solid_cover() {
    let mut combat = Combat::default();
    let mut frame = scene(&[ground(80, 260), ground(145, 260)]);
    let dash = Command {
        mx: 1,
        dash: true,
        ..Command::default()
    };
    step(&mut combat, &mut frame, &[dash]);
    wait(&mut combat, &mut frame, dash_ticks());
    assert!(frame.players[0].pos.x <= frame.players[1].pos.x - 2 * RADIUS);
    frame.players[1].hp = 0;
    wait(&mut combat, &mut frame, dash_cooldown());
    step(&mut combat, &mut frame, &[dash]);
    wait(&mut combat, &mut frame, dash_ticks());
    assert_eq!(frame.players[0].pos, ground(192 - RADIUS, 260));
}

#[test]
fn bomb_use_blocks_actions_without_consuming_ammo_or_dash() {
    let mut combat = Combat::default();
    let mut frame = scene(&[ground(80, 260)]);
    frame.objectives.bomb.user = Some(0);
    let mut cmd = shoot(Weapon::Smoke, Point::new(96, 260, 16));
    cmd.mx = 1;
    cmd.dash = true;
    step(&mut combat, &mut frame, &[cmd]);
    let p = &frame.players[0];
    assert_eq!(p.pos, ground(80, 260));
    assert_eq!(p.ammo, spawn_ammo());
    assert_eq!(p.dash_ready, 0);
    assert_eq!(p.weapon, Weapon::Pistol);
    assert!(frame.ordnance.is_empty());
    assert!(frame.events.is_empty());
}

#[test]
fn sniper_uses_a_bounded_history_without_mutating_current_positions() {
    let mut combat = Combat::default();
    let mut frame = scene(&[ground(80, 48), ground(300, 48)]);
    let aim = aim_at(&frame.players[1]);
    step(&mut combat, &mut frame, &[]);
    let dodge = Command {
        my: 1,
        dash: true,
        ..Command::default()
    };
    step(&mut combat, &mut frame, &[Command::default(), dodge]);
    wait(&mut combat, &mut frame, 3);
    let at = frame.players[1].pos;
    let rifle = shoot(Weapon::Sniper, aim);
    let mut now = frame.clone();
    step(&mut combat.clone(), &mut now, &[rifle]);
    assert!(now.players[1].alive());
    let corrected = Command { rewind: 5, ..rifle };
    let mut on_time = frame.clone();
    step(&mut combat.clone(), &mut on_time, &[corrected]);
    assert!(!on_time.players[1].alive());
    assert_eq!(on_time.players[1].pos, now.players[1].pos);
    assert!(on_time.players[1].pos.y > at.y);
    assert_eq!(
        on_time
            .events
            .iter()
            .filter(|e| matches!(e, Event::Kill { .. }))
            .count(),
        1
    );
    let mut stale = frame.clone();
    wait(&mut combat, &mut stale, u32::from(MAX_REWIND));
    step(
        &mut combat,
        &mut stale,
        &[Command {
            rewind: u8::MAX,
            ..rifle
        }],
    );
    assert!(stale.players[1].alive());
}

#[test]
fn rewind_breaks_at_death_respawn_and_discontinuous_positions() {
    let mut combat = Combat::default();
    let mut frame = scene(&[ground(80, 48), ground(300, 48)]);
    let old = frame.players[1].pos;
    let shot = Command {
        rewind: 3,
        ..shoot(Weapon::Sniper, aim_at(&frame.players[1]))
    };
    step(&mut combat, &mut frame, &[]);
    for discontinuity in 0..3 {
        let mut f = frame.clone();
        let mut world = combat.clone();
        match discontinuity {
            0 => f.players[1].hp = 0,
            1 => f.players[1].spawn(old, f.tick + 1),
            _ => f.players[1].pos.y += 72,
        }
        step(&mut world, &mut f, &[]);
        f.players[1].pos = old;
        f.players[1].hp = MAX_HEALTH;
        step(&mut world, &mut f, &[]);
        step(&mut world, &mut f, &[shot]);
        assert_eq!(f.players[1].hp, MAX_HEALTH, "discontinuity {discontinuity}");
    }
}

#[test]
fn traveling_rounds_collide_in_server_time_and_stop_at_first_contact() {
    for (weapon, count) in [
        (Weapon::Pistol, 1),
        (Weapon::Shotgun, 5),
        (Weapon::MachineGun, 1),
        (Weapon::Rocket, 1),
    ] {
        let mut frame = scene(&[ground(80, 48), ground(186, 48), ground(396, 48)]);
        let mut combat = Combat::default();
        let fire = Command {
            rewind: MAX_REWIND,
            ..shoot(weapon, aim_at(&frame.players[2]))
        };
        step(&mut combat, &mut frame, &[fire]);
        assert_eq!(frame.ordnance.len(), count);
        assert!(frame.players.iter().all(|p| p.hp == MAX_HEALTH));
        let mut dodge = frame.clone();
        let mut other = combat.clone();
        let dash = Command {
            my: 1,
            dash: true,
            ..Command::default()
        };
        step(&mut other, &mut dodge, &[Command::default(), dash]);
        wait(&mut other, &mut dodge, 36);
        assert_eq!(dodge.players[1].hp, MAX_HEALTH, "{weapon:?}");
        assert!(dodge.players[2].hp < MAX_HEALTH, "{weapon:?}");
        wait(&mut combat, &mut frame, 36);
        assert!(frame.players[1].hp < MAX_HEALTH, "{weapon:?}");
        assert_eq!(frame.players[2].hp, MAX_HEALTH, "{weapon:?}");
        assert!(frame.ordnance.is_empty(), "{weapon:?} {:?}", frame.ordnance);
    }
}

#[test]
fn swept_rounds_and_instant_traces_respect_solid_cover_and_allies() {
    for weapon in [Weapon::Pistol, Weapon::Sniper, Weapon::Rocket] {
        let mut frame = scene(&[ground(160, 260), ground(250, 260)]);
        let mut combat = Combat::default();
        let aimed = shoot(weapon, aim_at(&frame.players[1]));
        step(&mut combat, &mut frame, &[aimed]);
        for round in &mut frame.ordnance {
            round.velocity.x = 300 * SUBPIXEL;
        }
        wait(&mut combat, &mut frame, 5);
        assert_eq!(frame.players[1].hp, MAX_HEALTH, "{weapon:?}");
        assert!(frame.ordnance.is_empty());
        let mut team = scene(&[ground(80, 48), ground(186, 48), ground(396, 48)]);
        team.players[0].team = 1;
        team.players[1].team = 1;
        let aimed = shoot(weapon, aim_at(&team.players[2]));
        step(&mut combat, &mut team, &[aimed]);
        wait(&mut combat, &mut team, 35);
        assert_eq!(team.players[1].hp, MAX_HEALTH);
        assert_eq!(team.players[2].hp, MAX_HEALTH);
    }
}

#[test]
fn armed_mines_have_contact_and_remote_triggers() {
    let mut frame = scene(&[ground(80, 48), ground(80, 256)]);
    let mut combat = Combat::default();
    let lay = Command {
        mx: 1,
        ..shoot(Weapon::Mine, Point::default())
    };
    step(&mut combat, &mut frame, &[lay]);
    let mine = frame.ordnance[0];
    let detonate = Command {
        mx: 1,
        ..shoot(Weapon::Detonator, Point::default())
    };
    for _ in 1..MINE_ARM_TICKS {
        step(&mut combat, &mut frame, &[detonate]);
    }
    assert_eq!(frame.ordnance, vec![mine]);
    assert_eq!(frame.players[0].ammo[Weapon::Detonator as usize], 1);
    let mut contact = frame.clone();
    contact.players[1].pos = mine.pos - Point::new(0, 0, 1);
    step(&mut combat.clone(), &mut contact, &[]);
    assert_eq!(contact.players[1].hp, 0);
    assert!(contact.ordnance.is_empty());
    step(&mut combat, &mut frame, &[detonate]);
    assert!(frame.ordnance.is_empty());
    assert_eq!(frame.players[0].ammo[Weapon::Detonator as usize], 0);
    assert_eq!(frame.players[1].hp, MAX_HEALTH);
}

#[test]
fn thrown_grenades_arc_bounce_and_detonate_once_at_their_final_position() {
    for weapon in [Weapon::Flash, Weapon::Smoke, Weapon::Explosive] {
        let mut frame = scene(&[ground(80, 48), ground(320, 48)]);
        frame.players[1].aim = aim_at(&frame.players[0]);
        let mut combat = Combat::default();
        let launch = shoot(weapon, aim_at(&frame.players[1]));
        step(&mut combat, &mut frame, &[launch]);
        let mut peak = 0;
        let mut bounced = false;
        while !frame.ordnance.is_empty() && frame.tick <= HZ * 4 {
            let projectile = frame.ordnance[0];
            peak = peak.max(projectile.pos.z);
            bounced |= projectile.velocity.x < 0;
            step(&mut combat, &mut frame, &[]);
        }
        assert!(peak > HEIGHT, "peak {peak}");
        assert!(bounced);
        let [Event::Blast {
            pos,
            weapon: detonated,
        }, ..] = &frame.events[..]
        else {
            panic!("expected detonation {:?}", frame.events);
        };
        assert_eq!(*detonated, weapon);
        let target = &frame.players[1];
        match weapon {
            Weapon::Flash => {
                assert!(target.flash_until > frame.tick);
                assert!(target.alive());
            }
            Weapon::Smoke => {
                assert_eq!(frame.smokes[0].pos, *pos);
                let from = aim_at(&frame.players[0]);
                let to = aim_at(&frame.players[1]);
                assert!(!visible(&frame, from, to));
                wait(&mut combat, &mut frame, SMOKE_TICKS);
                assert!(visible(&frame, from, to));
                assert!(frame.smokes.is_empty());
            }
            Weapon::Explosive => assert!(!target.alive()),
            _ => unreachable!(),
        }
        assert!(frame.players[0].alive());
        step(&mut combat, &mut frame, &[]);
        assert!(frame.events.is_empty());
    }
}

fn detonate(frame: &mut Frame, weapon: Weapon, pos: Point) {
    frame.ordnance.push(Projectile {
        weapon,
        owner: 0,
        pos,
        expires: frame.tick + 1,
        ..Projectile::default()
    });
    step(&mut Combat::default(), frame, &[]);
}

#[test]
fn explosives_and_flash_respect_solid_cover_and_view_direction() {
    let source = Point::new(175, 268, 16);
    let frame = scene(&[ground(140, 268), ground(240, 268), ground(175, 303)]);
    let mut he = frame.clone();
    detonate(&mut he, Weapon::Explosive, source);
    assert_eq!(he.players[0].hp, 0);
    assert_eq!(he.players[1].hp, MAX_HEALTH);
    assert_eq!(he.players[2].hp, 0);
    let mut flared = frame;
    flared.players[0].aim = source;
    flared.players[1].aim = source;
    flared.players[2].aim = Point::new(175, 415, 16);
    detonate(&mut flared, Weapon::Flash, source);
    assert_eq!(flared.players[1].flash_until, 0);
    assert!(flared.players[0].flash_until > flared.players[2].flash_until);
    assert!(flared.players[2].flash_until > flared.tick);
    assert!(flared.players.iter().all(|actor| actor.hp == MAX_HEALTH));
}

#[test]
fn lamps_break_once_by_fire_or_by_an_unobstructed_blast() {
    for weapon in [Weapon::Sniper, Weapon::Pistol, Weapon::Rocket] {
        let mut frame = scene(&[ground(400, 190)]);
        let mut combat = Combat::default();
        let lamp = frame.map().lights[0].pos;
        let fire = shoot(weapon, lamp);
        let mut glass = 0;
        for _ in 0..2 {
            step(&mut combat, &mut frame, &[fire]);
            for _ in 0..fire_interval(weapon) {
                glass += frame
                    .events
                    .iter()
                    .filter(|e| matches!(e, Event::Light { index: 0 }))
                    .count();
                step(&mut combat, &mut frame, &[]);
            }
        }
        assert_eq!(frame.broken_lights & 1, 1);
        assert_eq!(glass, 1);
    }
    let mut frame = scene(&[ground(80, 48)]);
    detonate(&mut frame, Weapon::Explosive, Point::new(400, 116, 52));
    assert_eq!(frame.broken_lights & 1, 0);
    detonate(&mut frame, Weapon::Explosive, Point::new(400, 180, 52));
    assert_eq!(frame.broken_lights & 1, 1);
}

#[test]
fn smoke_intersects_a_view_in_three_dimensions_but_rounds_still_travel() {
    let mut combat = Combat::default();
    let mut frame = scene(&[ground(80, 48), ground(400, 48)]);
    detonate(&mut frame, Weapon::Smoke, Point::new(200, 48, 1));
    let from = aim_at(&frame.players[0]);
    let to = aim_at(&frame.players[1]);
    let over = Point::new(0, 0, SMOKE_RADIUS);
    assert!(obscured(&frame, from, to));
    assert!(obscured(&frame, to, from));
    assert!(!obscured(&frame, from + over, to + over));
    assert!(!obscured(&frame, from, from));
    step(&mut combat, &mut frame, &[shoot(Weapon::Pistol, to)]);
    wait(&mut combat, &mut frame, 32);
    assert!(frame.players[1].hp < MAX_HEALTH);
}

#[test]
fn smoke_below_a_bridge_cannot_hide_people_running_across_the_deck() {
    let mut frame = scene(&[Point::new(917, 768, 96), Point::new(1131, 768, 96)]);
    let left = aim_at(&frame.players[0]);
    let right = aim_at(&frame.players[1]);
    let eye = Point::new(0, 0, 96);
    detonate(&mut frame, Weapon::Smoke, Point::new(1024, 768, 1));
    frame.tick = HZ / 2;
    assert!(visible(&frame, left, right));
    assert!(visible(&frame, right, left));
    assert!(obscured(&frame, left - eye, right - eye));
    let mut predicted = Positions::default();
    predicted.record(&frame, None);
    predicted.record_view(&frame);
    assert!(predicted.saw(frame.map(), 0, frame.players[1].pos));
}

#[test]
fn smoke_blooms_across_a_sightline_and_combines_thin_edges() {
    let mut frame = scene(&[]);
    let from = Point::new(850, 714, 112);
    let to = Point::new(1180, 714, 112);
    let mut cloud = Smoke {
        pos: Point::new(950, 780, 97),
        expires: SMOKE_TICKS,
    };
    frame.smokes.push(cloud);
    assert!(visible(&frame, from, to));
    frame.tick = HZ / 2;
    assert!(obscured(&frame, from, to));
    cloud.pos.y = 826;
    frame.smokes[0] = cloud;
    assert!(visible(&frame, from, to));
    let inside = Point::new(cloud.pos.x, from.y, from.z);
    assert!(obscured(&frame, from, inside));
    assert!(obscured(&frame, inside, from));
    cloud.pos.x = 1080;
    frame.smokes.push(cloud);
    assert!(obscured(&frame, from, to));
    assert!(obscured(&frame, to, from));
}

#[test]
fn grenades_bounce_back_from_a_wall_and_cannot_pass_through_a_floor() {
    let mut frame = scene(&[ground(140, 268)]);
    let mut combat = Combat::default();
    let throw = shoot(Weapon::Explosive, Point::new(520, 268, 16));
    let landing = predict_throw(
        frame.map(),
        Weapon::Explosive,
        aim_at(&frame.players[0]),
        throw.aim,
    );
    step(&mut combat, &mut frame, &[throw]);
    let mut turned = false;
    while let Some(grenade) = frame.ordnance.first() {
        assert!(grenade.pos.x < 192 && grenade.pos.z > 0);
        turned |= grenade.velocity.x < 0;
        step(&mut combat, &mut frame, &[]);
    }
    assert!(turned);
    assert!((1..MAX_HEALTH).contains(&frame.players[0].hp));
    assert!(
        matches!(frame.events.as_slice(), [Event::Blast {pos,..}, Event::Hit { player:0, victim:0, .. }] if pos.x < 140 && *pos == landing)
    );
}

#[test]
fn smoke_at_a_grazing_angle_obscures_both_sides_equally() {
    let mut frame = scene(&[]);
    let center = Point::new(280, 400, 16);
    frame.smokes.push(Smoke {
        pos: center,
        expires: SMOKE_TICKS,
    });
    let from = center + ground(-120, -130);
    let to = center + ground(155, -100);
    assert_eq!(obscured(&frame, from, to), obscured(&frame, to, from));
}

#[test]
fn moving_throws_inherit_momentum_while_dash_throws_stay_bounded() {
    let throw = |mx, dash| {
        let mut frame = scene(&[ground(80, 48)]);
        let mut combat = Combat::default();
        for _ in 0..4 {
            step(
                &mut combat,
                &mut frame,
                &[Command {
                    mx,
                    ..Command::default()
                }],
            );
        }
        let aim = aim_at(&frame.players[0]) + ground(340, 0);
        let toss = Command {
            mx,
            dash,
            ..shoot(Weapon::Smoke, aim)
        };
        step(&mut combat, &mut frame, &[toss]);
        frame.ordnance[0].velocity.x
    };
    let steady = throw(0, false);
    let sprint = throw(1, false);
    assert!(throw(-1, false) < steady);
    assert!(steady < sprint);
    assert!(throw(1, true) <= sprint);
}

#[test]
fn the_royale_partition_preserves_every_slot_in_both_ray_directions() {
    let count = crate::arena::MAX_PLAYERS;
    let map = Map::get(1);
    let mut actors = Vec::new();
    for (i, &pos) in map.drops.iter().take(count).enumerate() {
        let mut actor = Actor {
            id: i as u8,
            connected: true,
            ..Actor::default()
        };
        actor.spawn(pos, 0);
        actors.push(actor);
    }
    assert_eq!(actors.len(), count);
    let mut partition = Partition::default();
    partition.fill(&actors);
    for a in &actors {
        let eye = aim_at(a);
        let mask = 1u128 << a.id;
        for b in &actors {
            let there = aim_at(b) + Point::new(0, 0, i32::from(a.id));
            assert_ne!(partition.along(eye, there) & mask, 0);
            assert_ne!(partition.along(there, eye) & mask, 0);
            let opposite = eye + (eye - there);
            assert_ne!(partition.along(opposite, there) & mask, 0);
        }
        let bit = indices(partition.nearby(eye, RADIUS))
            .filter(|&i| i == usize::from(a.id))
            .count();
        assert_eq!(bit, 1);
    }
}

#[test]
fn repeated_royale_fire_and_movement_reach_the_same_state_with_100_seats() {
    let map = Map::get(1);
    let mut frame = Frame {
        map: 1,
        mode: Mode::BattleRoyale,
        phase: Phase::Live,
        ..Frame::default()
    };
    for (i, &pos) in map.drops.iter().take(crate::arena::MAX_PLAYERS).enumerate() {
        let mut actor = Actor {
            id: i as u8,
            connected: true,
            team: SOLO,
            ..Actor::default()
        };
        actor.spawn(pos, 0);
        frame.players.push(actor);
    }
    let mut copy = frame.clone();
    let mut combat = Combat::default();
    let mut replay = Combat::default();
    let mut shots = 0;
    for tick in 1..=4 * HZ {
        let commands = frame
            .players
            .iter()
            .map(|actor| {
                let i = usize::from(actor.id);
                let target = &frame.players[(i + 1) % frame.players.len()];
                let axis = |phase: u32| ((phase / HZ) % 3) as i8 - 1;
                Command {
                    weapon: Some(Weapon::ALL[(i + (tick / HZ) as usize) % Weapon::ALL.len()]),
                    aim: aim_at(target),
                    fire: true,
                    dash: tick % HZ == 1,
                    mx: axis(tick + u32::from(actor.id)),
                    my: axis(tick + u32::from(actor.id) + HZ / 2),
                    rewind: MAX_REWIND,
                    ..Command::default()
                }
            })
            .collect::<Vec<_>>();
        step(&mut combat, &mut frame, &commands);
        step(&mut replay, &mut copy, &commands);
        assert_eq!(frame, copy);
        for actor in &frame.players {
            assert!(
                map.fits(actor.pos),
                "tick {tick}, id {} at {:?}",
                actor.id,
                actor.pos
            );
        }
        shots += frame
            .events
            .iter()
            .filter(|e| matches!(e, Event::Shot { .. }))
            .count();
    }
    assert!(shots > 300);
}

#[test]
fn rewind_uses_the_shooters_available_view_before_their_command() {
    for case in ["smoke", "flash", "new life", "out of view"] {
        let target_x = if case == "out of view" { 1430 } else { 300 };
        let mut combat = Combat::default();
        let mut frame = scene(&[ground(80, 48), ground(target_x, 48)]);
        let aim = aim_at(&frame.players[1]);
        match case {
            "smoke" => frame.smokes.push(Smoke {
                pos: Point::new(192, 48, 16),
                expires: 2,
            }),
            "flash" => frame.players[0].flash_until = 2,
            _ => {}
        }
        step(&mut combat, &mut frame, &[]);
        if case == "new life" {
            frame.players[0].spawn(ground(80, 48), 2);
        }
        let dodge = Command {
            my: 1,
            dash: true,
            ..Command::default()
        };
        step(&mut combat, &mut frame, &[Command::default(), dodge]);
        wait(&mut combat, &mut frame, 3);
        let shot = Command {
            rewind: 5,
            ..shoot(Weapon::Sniper, aim)
        };
        step(&mut combat, &mut frame, &[shot]);
        assert_eq!(frame.players[1].hp, MAX_HEALTH, "{case}");
    }
}

#[test]
fn a_blind_shot_still_hits_the_current_target() {
    let mut combat = Combat::default();
    let mut frame = scene(&[ground(80, 48), ground(300, 48)]);
    frame.smokes.push(Smoke {
        pos: Point::new(192, 48, 16),
        expires: SMOKE_TICKS,
    });
    wait(&mut combat, &mut frame, 3);
    let aim = aim_at(&frame.players[1]);
    let shot = Command {
        rewind: 3,
        ..shoot(Weapon::Sniper, aim)
    };
    step(&mut combat, &mut frame, &[shot]);
    assert_eq!(frame.players[1].hp, 0);
}

#[test]
fn planted_charge_hits_both_teams_and_lamps_but_does_not_cross_solid_walls() {
    let mut frame = scene(&[
        ground(400, 190),
        ground(400, 310),
        ground(400, 114),
        ground(154, 260),
    ]);
    for actor in &mut frame.players {
        actor.team = actor.id % 2;
    }
    detonate_charge(&mut frame, ground(400, 214));
    assert_eq!(frame.players[0].hp, 0);
    assert_eq!(frame.players[1].hp, 0);
    assert_eq!(frame.players[2].hp, MAX_HEALTH);
    assert_eq!(frame.players[3].hp, MAX_HEALTH);
    assert_eq!(frame.broken_lights & 1, 1);
    assert_eq!(
        frame
            .events
            .iter()
            .filter(|e| matches!(e, Event::Kill { killer: SOLO, .. }))
            .count(),
        2
    );
}
