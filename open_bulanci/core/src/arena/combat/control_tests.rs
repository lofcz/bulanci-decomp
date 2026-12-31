use super::*;

#[test]
fn dropping_into_a_portal_preserves_aim_and_blocks_an_immediate_exit_collision() {
    let mut frame = Frame {
        map: crate::arena::map_id("retail_eight_bit").unwrap(),
        phase: Phase::Live,
        tick: 1,
        ..Frame::default()
    };
    let level = frame.level();
    let portals = &level.interactions.portals;
    let entrance = &portals[0];
    let mut player = Actor {
        connected: true,
        ..Actor::default()
    };
    let mut start = entrance.landing;
    start.z = entrance.max.z + 1;
    player.spawn(start, 0);
    player.velocity.z = -4 * SUBPIXEL;
    let facing = player.aim - aim_at(&player);
    let fire = Command {
        fire: true,
        ..Command::default()
    };
    frame.players.push(player.clone());
    let mut predicted = player.clone();
    Combat::predict(&frame, &mut predicted, fire);
    assert!(entrance
        .exits
        .iter()
        .any(|&i| portals[usize::from(i)].landing == predicted.pos));
    let mut other = player;
    other.id = 1;
    other.spawn(predicted.pos + ground(0, 2 * RADIUS + 1), 0);
    assert!(frame.terrain().fits(other.pos));
    frame.players.push(other);

    let dash = Command {
        my: -1,
        dash: true,
        ..Command::default()
    };
    Combat::default().step(&mut frame, &[fire, dash]);
    let landed = &frame.players[0];
    let mut effects = frame.events.iter().filter_map(|e| match e {
        Event::Portal { pos } => Some(*pos),
        _ => None,
    });
    let entering = effects.next().unwrap();
    assert_eq!(entering.x, start.x);
    assert_eq!(entering.y, start.y);
    assert!(entering.z <= entrance.max.z);
    assert_eq!(effects.next(), Some(landed.pos));
    assert_eq!(effects.next(), None);
    assert_eq!(landed, &predicted);
    assert_eq!(landed.velocity, Point::default());
    assert_eq!(landed.aim - aim_at(landed), facing);
    assert!(!landed.motion.airborne());
    assert!(landed.motion.landing <= frame.tick);
    assert!(frame.players[1].pos.y - landed.pos.y >= 2 * RADIUS);
    assert!(!frame
        .events
        .iter()
        .any(|e| matches!(e, Event::Step { player: 0, .. })));
    assert!(frame
        .events
        .iter()
        .any(|e| matches!(e, Event::Shot { player: 0, from, to, .. }
        if *from == aim_at(landed) && *to - *from == facing)));
}

#[test]
fn a_timed_running_jump_can_land_on_a_teammate_and_launch_from_their_head() {
    let mut frame = scene(&[ground(80, 48), ground(176, 48)]);
    for actor in &mut frame.players {
        actor.team = 0;
    }
    let mut combat = Combat::default();
    let mut reached = false;
    for tick in 1..=34 {
        let runner = &frame.players[0];
        let supporter = &frame.players[1];
        let on_head = runner.pos.z == HEIGHT
            && runner.velocity.z == 0
            && (runner.pos.x - supporter.pos.x).abs() < 2 * RADIUS;
        let command = Command {
            mx: if reached || on_head { 0 } else { 1 },
            jump: tick == 9 || (!reached && on_head),
            ..Command::default()
        };
        reached |= on_head;
        predict_step(&mut combat, &mut frame, command);
        let runner = &frame.players[0];
        let supporter = &frame.players[1];
        assert_eq!(supporter.pos, ground(176, 48));
        if (runner.pos.x - supporter.pos.x).abs() < 2 * RADIUS {
            assert!(runner.pos.z >= HEIGHT);
        }
        if on_head && command.jump {
            assert!(runner.velocity.z > 0);
        }
    }
    assert!(reached);
}

#[test]
fn short_and_vertical_aim_vectors_retain_the_whole_cone_of_fire() {
    let mut frame = scene(&[ground(80, 48)]);
    let mut actor = frame.players[0].clone();
    actor.weapon = Weapon::MachineGun;
    let eye = aim_at(&actor);
    for _ in 0..5 {
        frame.tick += fire_interval(actor.weapon);
        accuracy::fired(frame.tick, &mut actor);
    }
    let cone = accuracy(&frame, &actor);
    assert!(cone.recoil.abs() > cone.spread);
    let extent = i64::from(SLOPE_UNIT);
    let mut sideways = Vec::new();
    for axis in [
        Point::new(1, 0, 0),
        Point::new(0, 1, 0),
        Point::new(0, 0, 1),
        Point::new(0, 0, -1),
    ] {
        let span = scale(axis, extent, 1);
        actor.aim = eye + axis;
        let short = accuracy::destination(&frame, &actor);
        actor.aim = eye + span;
        let full = accuracy::destination(&frame, &actor);
        let error = normalized(short - eye, SLOPE_UNIT) - normalized(full - eye, SLOPE_UNIT);
        assert!(dot(error, error) <= 4);
        let displacement = full - actor.aim;
        assert_eq!(dot(axis, displacement), 0);
        sideways.push(dot(displacement, displacement));
    }
    assert!(sideways[0] > 0);
    assert!(sideways.iter().all(|n| *n == sideways[0]));
}

fn predict_step(combat: &mut Combat, frame: &mut Frame, command: Command) {
    frame.tick += 1;
    frame.events.clear();
    let mut predicted = frame.players[0].clone();
    Combat::predict(frame, &mut predicted, command);
    combat.step(frame, &[command]);
    assert_eq!(frame.players[0], predicted);
    assert!(frame.terrain().fits(predicted.pos));
}

fn speed_xy(actor: &Actor) -> i32 {
    let v = actor.velocity;
    (i64::from(v.x).pow(2) + i64::from(v.y).pow(2)).isqrt() as i32
}

fn stance(command: Command) -> Frame {
    let mut frame = scene(&[ground(120, 100)]);
    let mut combat = Combat::default();
    for _ in 0..8 {
        predict_step(&mut combat, &mut frame, command);
    }
    frame
}

#[test]
fn analog_headings_preserve_speed_spread_and_running_jumps() {
    let tuning = &crate::arena::content::tuning().movement;
    for (weapon, walk, cap) in [
        (Weapon::Pistol, false, tuning.run_speed),
        (Weapon::Pistol, true, tuning.walk_speed),
        (Weapon::Sniper, false, tuning.sniper_speed),
    ] {
        let cmd = Command {
            mx: 1,
            walk,
            weapon: Some(weapon),
            ..Command::default()
        };
        let standard = stance(cmd);
        let spread = accuracy(&standard, &standard.players[0]).spread;
        for minor in 1..=127 {
            let (mx, my) = Command::direction(127, minor);
            let input = Command { mx, my, ..cmd };
            let mut moving = stance(input);
            let player = &moving.players[0];
            assert_eq!(player.weapon, weapon);
            let speed = speed_xy(player);
            assert!((cap - 2..=cap).contains(&speed), "{input:?} {speed}");
            assert!(dot(player.velocity, player.velocity) <= i64::from(cap).pow(2));
            assert_eq!(accuracy(&moving, player).spread, spread, "{input:?}");
            if cap == tuning.run_speed {
                let jump = Command {
                    jump: true,
                    ..input
                };
                predict_step(&mut Combat::default(), &mut moving, jump);
                assert_eq!(
                    moving.players[0].velocity.z,
                    tuning.running_jump_speed - tuning.gravity
                );
            }
        }
    }
}

#[test]
fn all_eight_directions_reach_equal_speeds_and_stop_quickly_by_counter_strafing() {
    for mx in -1..=1 {
        for my in -1..=1 {
            if (mx, my) == (0, 0) {
                continue;
            }
            let run = Command {
                mx,
                my,
                ..Command::default()
            };
            let mut moving = stance(run);
            let mut braking = moving.clone();
            let walk = stance(Command { walk: true, ..run });
            let speed = speed_xy(&moving.players[0]);
            assert!((speed - crate::arena::content::tuning().movement.run_speed).abs() <= 2);
            assert!((2 * speed_xy(&walk.players[0]) - speed).abs() <= 3);
            for _ in 0..2 {
                predict_step(&mut Combat::default(), &mut moving, Command::default());
                let counter = Command {
                    mx: -mx,
                    my: -my,
                    ..run
                };
                predict_step(&mut Combat::default(), &mut braking, counter);
            }
            assert_eq!(speed_xy(&braking.players[0]), 0);
            assert!(speed_xy(&moving.players[0]) >= SUBPIXEL);
        }
    }
}

#[test]
fn a_running_takeoff_reaches_player_height_and_can_be_steered() {
    let run = Command {
        mx: 1,
        ..Command::default()
    };
    let mut frame = stance(run);
    let at = frame.players[0].pos;
    let mut combat = Combat::default();
    let mut peak = 0;
    for tick in 1..=23 {
        let cmd = if tick == 1 {
            Command { jump: true, ..run }
        } else {
            Command {
                my: 1,
                walk: true,
                ..Command::default()
            }
        };
        predict_step(&mut combat, &mut frame, cmd);
        let player = &frame.players[0];
        peak = peak.max(player.pos.z);
        assert!(player.velocity.x > 3 * SUBPIXEL);
        assert!((0..=5 * SUBPIXEL / 4).contains(&player.velocity.y));
        assert_eq!(player.motion.airborne, tick < 23);
    }
    let player = &frame.players[0];
    assert!(peak > HEIGHT);
    assert!(player.pos.y > at.y + RADIUS);
    assert!(player.pos.x > at.x + 3 * RADIUS);
    assert_eq!(player.pos.z, 0);
}

#[test]
fn late_jump_input_is_buffered_once_and_stamina_recovers_on_the_ground() {
    let mut frame = scene(&[ground(120, 100)]);
    let mut combat = Combat::default();
    let mut peak = [0; 3];
    for tick in 1..=80 {
        let jump = tick == 1 || (19..=57).contains(&tick) || tick == 60;
        predict_step(
            &mut combat,
            &mut frame,
            Command {
                jump,
                ..Command::default()
            },
        );
        let player = &frame.players[0];
        let index = usize::from(tick > 20) + usize::from(tick >= 60);
        peak[index] = peak[index].max(player.pos.z);
        if (37..60).contains(&tick) {
            assert_eq!(player.pos.z, 0);
        }
    }
    assert_eq!(peak, [25, 16, 25]);
}

#[test]
fn spread_tracks_speed_jump_apex_landing_and_recovery() {
    let cone = |f: &Frame| accuracy(f, &f.players[0]).spread;
    for weapon in [
        Weapon::Pistol,
        Weapon::Shotgun,
        Weapon::MachineGun,
        Weapon::Sniper,
    ] {
        let still = Command {
            weapon: Some(weapon),
            ..Command::default()
        };
        let mut frame = stance(still);
        let standing = cone(&frame);
        let walking = cone(&stance(Command {
            mx: 1,
            walk: true,
            ..still
        }));
        let running = cone(&stance(Command { mx: 1, ..still }));
        assert!(standing < walking && walking < running);
        let mut combat = Combat::default();
        predict_step(
            &mut combat,
            &mut frame,
            Command {
                jump: true,
                ..still
            },
        );
        let takeoff = cone(&frame);
        for _ in 1..10 {
            predict_step(&mut combat, &mut frame, still);
        }
        let apex = cone(&frame);
        assert!(standing < apex && apex < takeoff);
        for _ in 10..20 {
            predict_step(&mut combat, &mut frame, still);
        }
        let landing = cone(&frame);
        assert!(standing < landing && landing < takeoff);
        for _ in 0..HZ / 4 {
            predict_step(&mut combat, &mut frame, still);
        }
        assert_eq!(cone(&frame), standing);
        predict_step(
            &mut combat,
            &mut frame,
            Command {
                dash: true,
                mx: 1,
                ..still
            },
        );
        assert!(cone(&frame) > running);
    }
    let sniper = Command {
        weapon: Some(Weapon::Sniper),
        ..Command::default()
    };
    assert_eq!(
        cone(&stance(Command {
            scoped: true,
            ..sniper
        })),
        0
    );
    assert!(cone(&stance(sniper)) > 0);
}

#[test]
fn learned_recoil_compensation_tightens_live_bursts_without_changing_random_spread() {
    fn spray(correct: bool) -> (Vec<Point>, Frame) {
        let mut frame = scene(&[ground(80, 48)]);
        frame.players[0].weapon = Weapon::MachineGun;
        let mut combat = Combat::default();
        let target = aim_at(&frame.players[0]) + ground(800, 0);
        let mut shots = Vec::new();
        for _ in 0..12 * fire_interval(Weapon::MachineGun) {
            let aim = if correct {
                compensate(&frame, &frame.players[0], target)
            } else {
                target
            };
            predict_step(&mut combat, &mut frame, shoot(Weapon::MachineGun, aim));
            for e in &frame.events {
                if let Event::Shot { to, .. } = *e {
                    shots.push(to - target);
                }
            }
        }
        (shots, frame)
    }

    let (raw, mut frame) = spray(false);
    let (corrected, _) = spray(true);
    assert_eq!(spray(false).0, raw);
    assert_eq!(raw.len(), 12);
    assert_eq!(raw[0], Point::default());
    let width = |shots: &[Point]| shots.iter().map(|p| p.y.abs()).sum::<i32>();
    assert!(2 * width(&corrected) < width(&raw));
    assert_ne!(accuracy(&frame, &frame.players[0]).recoil, 0);
    frame.tick += HZ;
    assert_eq!(accuracy(&frame, &frame.players[0]), Accuracy::default());
    frame.players[0].spawn(ground(80, 48), frame.tick);
    assert_eq!(frame.players[0].motion, Motion::default());
}

#[test]
fn blast_lift_survives_the_ground_test_and_momentum_decays() {
    let mut frame = scene(&[ground(80, 48)]);
    let mut combat = Combat::default();
    let forward = Point::new(8 * SUBPIXEL, 0, 3 * SUBPIXEL);
    motion::knockback(&mut frame.players[0], forward);
    predict_step(&mut combat, &mut frame, Command::default());
    let actor = &frame.players[0];
    assert!(actor.pos.z > 0 && actor.velocity.z > 0);
    assert!(
        (crate::arena::content::tuning().movement.run_speed..forward.x).contains(&actor.velocity.x)
    );
    for _ in 0..HZ / 2 {
        predict_step(&mut combat, &mut frame, Command::default());
    }
    assert_eq!(frame.players[0].pos.z, 0);
    assert_eq!(frame.players[0].velocity, Point::default());
}
