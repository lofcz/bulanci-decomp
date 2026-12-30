use super::super::combat::{SMOKE_TICKS, SNIPER_RANGE};
use super::super::{Arena, Event, Settings, Smoke};
use super::*;

fn encounter() -> Frame {
    let mut frame = Frame {
        phase: Phase::Live,
        ..Frame::default()
    };
    for (id, x) in [80, 370].into_iter().enumerate() {
        let mut player = Actor {
            id: id as u8,
            team: id as u8,
            bot: id == 0,
            connected: true,
            ..Actor::default()
        };
        player.spawn(Point::new(x, 48, 0), 0);
        frame.players.push(player);
    }
    frame
}

#[test]
fn bots_take_time_to_react_and_forget_occluded_targets() {
    let mut frame = encounter();
    let mut mind = Mind::default();
    let actor = &frame.players[0];
    for tick in 0..15 {
        frame.tick = tick;
        assert!(!mind.decide(&frame, actor).fire);
    }
    let mut fired = false;
    for tick in 15..HZ * 3 {
        frame.tick = tick;
        fired |= mind.decide(&frame, actor).fire;
    }
    assert!(fired);
    frame.smokes.push(Smoke {
        pos: Point::new(200, 48, 1),
        expires: frame.tick + SMOKE_TICKS,
    });
    frame.tick += 1;
    assert!(!mind.decide(&frame, actor).fire);
    assert!(mind.target.is_none());
    frame.smokes.clear();
    frame.players[0].flash_until = frame.tick + 2 * HZ;
    for _ in 0..HZ {
        frame.tick += 1;
        assert!(!mind.decide(&frame, &frame.players[0]).fire);
        assert!(mind.target.is_none());
    }
}

#[test]
fn allied_shots_and_hidden_opponents_do_not_cue_a_target() {
    let mut baseline = encounter();
    baseline.players[1].team = 0;
    let mut changed = baseline.clone();
    let mut hidden = baseline.players[1].clone();
    hidden.id = 2;
    hidden.pos.x = 179;
    hidden.team = 1;
    hidden.visible = false;
    changed.players.push(hidden);
    changed.events.push(Event::Shot {
        player: 1,
        weapon: Weapon::Sniper,
        from: aim_at(&baseline.players[1]),
        to: aim_at(&changed.players[2]),
    });
    let (mut a, mut b) = (Mind::default(), Mind::default());
    for tick in 0..3 * HZ {
        baseline.tick = tick;
        changed.tick = tick;
        changed.players[2].pos.y += 1;
        let control = a.decide(&baseline, &baseline.players[0]);
        let observed = b.decide(&changed, &changed.players[0]);
        assert_eq!(control, observed);
        assert!(!observed.fire);
        assert!(b.target.is_none());
    }
}

#[test]
fn precision_requires_a_settled_rifle_and_deliberate_aim() {
    let mut frame = encounter();
    frame.players[0].weapon = Weapon::Sniper;
    frame.players[1].pos = Point::new(1970, 48, 0);
    let enemy = aim_at(&frame.players[1]);
    let map = frame.map();
    assert!(map.clear(aim_at(&frame.players[0]), enemy));
    assert!(
        frame.players[0].pos.distance_squared(frame.players[1].pos)
            < i64::from(SNIPER_RANGE).pow(2)
    );
    let mut mind = Mind::default();
    for tick in 0..5 * HZ {
        frame.tick = tick;
        frame.players[0].velocity.x = SUBPIXEL;
        assert!(!mind.decide(&frame, &frame.players[0]).fire);
    }
    frame.players[0].velocity = Point::default();
    let mut shots = 0;
    let mut varied = false;
    for _ in 0..10 * HZ {
        frame.tick += 1;
        let cmd = mind.decide(&frame, &frame.players[0]);
        if cmd.fire {
            assert!(frame.tick > 5 * HZ + HZ / 2);
            assert_eq!(frame.players[0].weapon, Weapon::Sniper);
            varied |= cmd.aim != enemy;
            shots += 1;
        }
    }
    assert!(shots >= 2 && varied);
}

#[test]
fn bot_and_human_handoffs_reset_target_and_preserve_local_command() {
    let mut frame = encounter();
    let mut team = Squad::default();
    let mut commands = [Command::default(); 2];
    let manual = Command {
        mx: -1,
        fire: true,
        ..Command::default()
    };
    commands[1] = manual;
    for _ in 0..HZ {
        team.command(&frame, &mut commands);
        assert_eq!(commands[1], manual);
        frame.tick += 1;
    }
    assert!(team.minds[0].target.is_some());
    frame.players[0].bot = false;
    commands[0] = manual;
    team.command(&frame, &mut commands);
    assert_eq!(commands[0], manual);
    assert!(team.minds[0].target.is_none());
    frame.players[0].bot = true;
    frame.players[1].team = 0;
    team.command(&frame, &mut commands);
    assert!(!commands[0].fire);
    assert!(team.minds[0].last_known.is_none());
}

fn advance(arena: &mut Arena, bots: &mut Squad, commands: &mut [Command]) {
    bots.command(&arena.frame, commands);
    assert!(commands.iter().all(|c| c.valid()));
    arena.step(commands);
}

#[test]
fn royale_bots_open_by_scavenging_and_repositioning() {
    for seed in [1, 11, 101] {
        let mut game = Arena::new(Settings {
            seed,
            ..Settings::new(Mode::BattleRoyale)
        })
        .unwrap();
        let mut commands = vec![Command::default(); game.frame.players.len()];
        let mut squad = Squad::default();
        for _ in 0..HZ * 8 {
            advance(&mut game, &mut squad, &mut commands);
        }
        let live = game.frame.players.iter().filter(|p| p.alive()).count();
        let equipped = game
            .frame
            .players
            .iter()
            .filter(|p| p.ammo[1..].iter().any(|&a| a > 0))
            .count();
        assert!(
            live > game.frame.players.len() * 2 / 3,
            "seed {seed}: {live} survivors"
        );
        assert!(
            equipped > game.frame.players.len() / 4,
            "seed {seed}: {equipped} equipped"
        );
    }
}

#[test]
fn a_rifle_round_has_a_finite_and_predictable_reach() {
    use super::super::combat::Combat;
    let mut frame = encounter();
    frame.map = Mode::BattleRoyale.default_map();
    let from = frame.players[0].pos;
    let target = from + Point::new(SNIPER_RANGE + RADIUS + 1, 0, 0);
    frame.players[1].pos = target;
    let aim = aim_at(&frame.players[1]);
    assert!(frame.map().clear(aim_at(&frame.players[0]), aim));
    let fire = Command {
        weapon: Some(Weapon::Sniper),
        aim,
        fire: true,
        ..Command::default()
    };
    let mut beyond = frame.clone();
    Combat::default().step(&mut beyond, &[fire]);
    assert!(beyond.players[1].alive());
    frame.players[1].pos.x -= 1;
    Combat::default().step(&mut frame, &[fire]);
    assert!(!frame.players[1].alive());
}

#[test]
#[ignore = "runs complete matches over multiple seeds and maps"]
fn complete_matches_contest_objectives_and_finish() {
    use super::super::rules::ObjectiveEvent;
    for (mode, limit, seconds) in [
        (Mode::Ctf, 1, 600),
        (Mode::Tdm, 12, 360),
        (Mode::Competitive, 3, 750),
        (Mode::Lives, 2, 460),
        (Mode::BattleRoyale, 600, 601),
    ] {
        for (seed, map) in [(1, 0), (2, 2), (5, 0)] {
            let map = if mode == Mode::BattleRoyale {
                mode.default_map()
            } else {
                map
            };
            let mut game = Arena::new(Settings {
                seed,
                map,
                limit,
                ..Settings::new(mode)
            })
            .unwrap();
            let mut players = vec![Command::default(); game.frame.players.len()];
            let mut squad = Squad::default();
            let mut fought = false;
            let mut objective = false;
            for _ in 0..HZ * seconds {
                advance(&mut game, &mut squad, &mut players);
                for e in &game.frame.events {
                    fought |= matches!(e, Event::Hit { .. });
                    objective |= matches!(
                        e,
                        Event::Objective(
                            ObjectiveEvent::Captured { .. }
                                | ObjectiveEvent::SupplyTaken { .. }
                                | ObjectiveEvent::Planted { .. }
                        )
                    );
                }
                if game.frame.phase == Phase::Finished {
                    break;
                }
            }
            assert!(fought, "no contact in {mode:?} on map {map} seed {seed}");
            assert_eq!(
                game.frame.phase,
                Phase::Finished,
                "{mode:?} on map {map} seed {seed}"
            );
            if mode == Mode::BattleRoyale {
                assert!(
                    game.frame.tick > HZ * 120,
                    "squad eliminated in {} ticks",
                    game.frame.tick
                );
            }
            if matches!(mode, Mode::BattleRoyale | Mode::Ctf) {
                assert!(objective);
            }
        }
    }
}

#[test]
fn tight_turns_use_the_clearance_remaining_on_the_short_axis() {
    let mut frame = encounter();
    frame.players.truncate(1);
    frame.map = Mode::BattleRoyale.default_map();
    let mut actor = frame.players[0].clone();
    let corner = Point::new(6327, 3955, 0);
    actor.pos = corner;
    actor.weapon = Weapon::Sniper;
    let exit = Point::new(6320, 4080, 0);
    assert!(frame.map().fits(actor.pos));
    assert!(frame.map().fits(exit));
    let mut navigator = Mind::default();
    for _ in 0..2 * HZ {
        let mut cmd = Command::default();
        navigator.navigate(&frame, &actor, exit, &mut cmd);
        frame.tick += 1;
        super::super::combat::Combat::predict(&frame, &mut actor, cmd);
        if frame.tick == ROUTE_INTERVAL {
            assert!(
                actor.pos.y >= corner.y + 2 * RADIUS,
                "stalled at {:?}",
                actor.pos
            );
        }
        if at(actor.pos, exit, WAYPOINT) {
            return;
        }
    }
    panic!("caught at {:?} before {:?}", actor.pos, exit);
}
