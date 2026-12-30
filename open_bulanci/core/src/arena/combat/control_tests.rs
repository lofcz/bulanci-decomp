use super::*;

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
            assert!((speed - motion::RUN_SPEED * SUBPIXEL).abs() <= 2);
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
    assert!((motion::RUN_SPEED * SUBPIXEL..forward.x).contains(&actor.velocity.x));
    for _ in 0..HZ / 2 {
        predict_step(&mut combat, &mut frame, Command::default());
    }
    assert_eq!(frame.players[0].pos.z, 0);
    assert_eq!(frame.players[0].velocity, Point::default());
}
