use super::*;
use crate::arena::content;
use crate::arena::{Match, Settings};

fn policy(main: &str) -> anyhow::Result<Program> {
    let source = content::files("bots/")
        .into_iter()
        .filter(|name| name.ends_with(".luau"))
        .map(|name| {
            let bytes = if name == "bots/brain.luau" {
                main.as_bytes()
            } else {
                content::read(name).unwrap()
            };
            (name, bytes)
        });
    Program::from_sources(source)
}

fn definition(decide: &str) -> String {
    format!(
        r#"return {{
        character = require("characters"),
        purchase = require("economy"),
        goals = require("goals"),
        decide = function(bot, world, memory)
            {decide}
        end,
    }}"#
    )
}

#[test]
fn modules_are_bounded_and_have_no_host_or_random_access() {
    for chunk in [
        "return require('brain')",
        "return require('../os')",
        "return os.clock()",
        "return math.random()",
        "return loadstring('return {}')()",
        "weapon.Pistol = 8",
        "while true do end",
        "return {",
    ] {
        assert!(policy(chunk).is_err(), "{chunk}");
    }
    for body in [
        "while true do end",
        "return 99, 'hold'",
        "return nil, 'bogus'",
        "return weapon.Shotgun, 'hold', math.random()",
    ] {
        let mut game = Match::with_bots(
            Settings::new(Mode::Tdm),
            false,
            policy(&definition(body)).unwrap(),
        )
        .unwrap();
        let mut rejected = false;
        for _ in 0..15 * HZ {
            let at = game.frame().tick;
            if game.step().is_err() {
                assert_eq!(at, game.frame().tick);
                rejected = true;
                break;
            }
        }
        assert!(rejected, "{body}");
    }
}

#[test]
fn skill_interpolates_and_profile_survives_rounds_and_handoffs() {
    let mut frame = crate::arena::bots::tests::encounter();
    let mut squad = Squad::new(Program::load().unwrap(), 325);
    let mut inputs = [Command::default(); 2];
    let traits = |team: &Squad| team.minds[0].agent.as_ref().unwrap().style;
    squad.command(&frame, &mut inputs);
    let varied = traits(&squad);
    assert_eq!(varied.reaction, 21);
    squad.configure(&frame, 0, "entry", 100).unwrap();
    let novice = traits(&squad);
    squad.configure(&frame, 0, "entry", 500).unwrap();
    let expert = traits(&squad);
    assert!(novice.reaction > varied.reaction && varied.reaction > expert.reaction);
    assert!(novice.skill < varied.skill && varied.skill < expert.skill);
    assert_eq!(novice.aggression, expert.aggression);
    assert!(squad.configure(&frame, 0, "missing", 300).is_err());
    assert!(squad.configure(&frame, 0, "anchor", 501).is_err());
    squad.configure(&frame, 0, "anchor", 500).unwrap();
    let anchor = traits(&squad);
    assert!(anchor.aggression < expert.aggression && anchor.patience > expert.patience);
    frame.round += 1;
    frame.players[0].bot = false;
    squad.command(&frame, &mut inputs);
    assert!(squad.minds[0].agent.is_none());
    frame.players[0].bot = true;
    squad.command(&frame, &mut inputs);
    let restored = traits(&squad);
    assert_eq!(restored.aggression, anchor.aggression);
    assert_eq!(restored.skill, anchor.skill);
    assert_ne!(restored.seed, anchor.seed);
}

#[test]
fn decisions_use_mutable_memory_private_to_each_life() {
    let source = definition(
        r#"
        memory.seen = (memory.seen or 0) + 1
        return nil, if memory.seen == 1 then "hold" else "flank"
    "#,
    );
    let mut frame = crate::arena::bots::tests::encounter();
    let mut squad = Squad::new(policy(&source).unwrap(), 400);
    let mut inputs = [Command::default(); 2];
    let action = |team: &Squad, i: usize| team.minds[i].agent.as_ref().unwrap().order.action;
    frame.players[1].bot = true;
    squad.command(&frame, &mut inputs);
    assert_eq!(action(&squad, 0), Action::Hold);
    assert_eq!(action(&squad, 1), Action::Hold);
    frame.tick += LOOK_INTERVAL;
    squad.command(&frame, &mut inputs);
    assert_eq!(action(&squad, 0), Action::Flank);
    frame.tick += LOOK_INTERVAL;
    frame.players[0].spawned = frame.tick;
    squad.command(&frame, &mut inputs);
    assert_eq!(action(&squad, 0), Action::Hold);
}

#[test]
#[cfg(not(target_arch = "wasm32"))]
fn seeded_profiles_reproduce_the_same_command_tape_across_threads() {
    fn play(skill: u16) -> Vec<u8> {
        let mut game = Match::new(
            Settings {
                bot_skill: skill,
                seats: 8,
                limit: 30,
                seed: 328,
                ..Settings::new(Mode::Tdm)
            },
            true,
        )
        .unwrap();
        game.configure_bot(0, "anchor", skill).unwrap();
        game.configure_bot(1, "entry", skill).unwrap();
        for _ in 0..25 * HZ {
            if game.step().unwrap().phase == Phase::Finished {
                break;
            }
        }
        let tape = game.finish().unwrap().unwrap();
        assert_eq!(&tape.verify().unwrap(), game.frame());
        tape.encode().unwrap()
    }
    let worker = std::thread::spawn(|| play(400));
    let warmup = play(100);
    let repeat = play(400);
    assert_ne!(warmup, repeat);
    assert_eq!(repeat, worker.join().unwrap());
}

#[test]
#[ignore = "plays paired home and away matches across the arena catalog"]
fn skill_profiles_change_results_across_both_spawn_sides() {
    let mut scores = [0u32; 2];
    let mut kills = [0u32; 2];
    let mut shots = [0u32; 2];
    let mut count = 0;
    for map in 0..crate::arena::map::Map::count() {
        for side in [0u8, 1] {
            let settings = Settings {
                map,
                seats: 10,
                seed: u64::from(map) + 17,
                limit: 16,
                ..Settings::new(Mode::Tdm)
            };
            let mut game = Match::new(settings, true).unwrap();
            let roles = ["entry", "anchor", "support", "scout", "sharpshooter"];
            for seat in 0..settings.seats {
                let role = roles[usize::from(seat / 2)];
                let skill = if seat % 2 == side { 500 } else { 100 };
                game.configure_bot(seat, role, skill).unwrap();
            }
            while game.frame().phase != Phase::Finished {
                let frame = game.step().unwrap();
                for event in &frame.events {
                    if let crate::arena::Event::Shot { player, .. } = *event {
                        if let Some(shooter) = frame.player(player) {
                            let group = usize::from(shooter.team == side);
                            shots[group] += 1;
                        }
                    }
                }
            }
            for team in 0..2 {
                let group = usize::from(team == side);
                scores[group] += u32::from(game.frame().scores[usize::from(team)]);
            }
            for player in &game.frame().players {
                kills[usize::from(player.team == side)] += u32::from(player.kills);
            }
            let tape = game.finish().unwrap().unwrap();
            assert_eq!(&tape.verify().unwrap(), game.frame());
            count += 1;
        }
    }
    eprintln!("{count} mirrored matches. Novice/expert totals: scores {scores:?}, kills {kills:?}, shots {shots:?}");
    assert!(scores[1] > scores[0] && kills[1] > kills[0]);
}

#[test]
fn the_squad_reassigns_duties_on_pickups_deaths_and_human_handoffs() {
    use tactics::Duty;
    let mut frame = crate::arena::Arena::new(Settings {
        seats: 8,
        ..Settings::new(Mode::Ctf)
    })
    .unwrap()
    .frame;
    frame.phase = Phase::Live;
    let mut inputs = [Command::default(); 8];
    let mut squad = Squad::default();
    for (id, name) in [(0, "entry"), (2, "support"), (4, "anchor"), (6, "scout")] {
        squad.configure(&frame, id, name, 500).unwrap();
    }
    let duty = |s: &Squad, i: usize| s.minds[i].agent.as_ref().unwrap().style.duty;
    squad.command(&frame, &mut inputs);
    assert_eq!(duty(&squad, 4), Duty::Anchor);
    assert_eq!(duty(&squad, 6), Duty::Scout);
    frame.objectives.flags[1].carrier = Some(6);
    frame.objectives.flags[1].pos = frame.players[6].pos;
    frame.tick += 1;
    squad.command(&frame, &mut inputs);
    assert_eq!(duty(&squad, 6), Duty::Support);
    assert_eq!(duty(&squad, 0), Duty::Scout);
    frame.players[4].hp = 0;
    frame.tick += 1;
    squad.command(&frame, &mut inputs);
    assert_eq!(duty(&squad, 2), Duty::Anchor);
    frame.players[2].bot = false;
    frame.tick += 1;
    squad.command(&frame, &mut inputs);
    assert!(squad.minds[2].agent.is_none());
    assert_eq!(duty(&squad, 0), Duty::Scout);
}

#[test]
fn rooftop_lookouts_hold_high_ground_and_break_exposure_from_below() {
    let high = Point::new(1696, 944, 64);
    let low = Point::new(1696, 690, 0);
    for (seat, target, role, action) in [
        (high, low, "anchor", Action::Hold),
        (low, high, "anchor", Action::Cover),
        (low, high, "entry", Action::Flank),
    ] {
        let mut frame = crate::arena::bots::tests::encounter();
        frame.map = crate::arena::map_id("rooftops").unwrap();
        frame.mode = Mode::Tdm;
        frame.players[0].spawn(seat, 0);
        frame.players[1].spawn(target, 0);
        frame.players[0].aim = target + EYES;
        frame.players[0].ammo.fill(0);
        frame.players[0].ammo[Weapon::MachineGun as usize] = 60;
        for player in &frame.players {
            assert_eq!(player.pos.z, frame.terrain().support(player.pos));
            assert!(frame.terrain().fits(player.pos));
        }
        let mut squad = Squad::default();
        squad.configure(&frame, 0, role, 500).unwrap();
        let mut inputs = [Command::default(); 2];
        for tick in 0..HZ {
            frame.tick = tick;
            squad.command(&frame, &mut inputs);
            if squad.minds[0].agent.as_ref().unwrap().seen.is_some() {
                break;
            }
        }
        let brain = squad.minds[0].agent.as_ref().unwrap();
        assert_eq!(
            brain.seen,
            Some(perception::Subject {
                id: 1,
                life: frame.players[1].spawned,
                guard: false
            })
        );
        assert_eq!(brain.order.action, action);
        let mut combat = crate::arena::combat::Combat::default();
        let mut fired = false;
        for _ in 0..HZ / 2 {
            fired |= inputs[0].fire;
            frame.tick += 1;
            combat.step(&mut frame, &inputs);
            if !frame.players[1].alive() {
                break;
            }
            squad.command(&frame, &mut inputs);
        }
        let pos = frame.players[0].pos;
        assert!(fired);
        match action {
            Action::Hold => assert_eq!(pos, seat),
            Action::Cover => assert!(
                !at(pos, seat, RADIUS),
                "failed to get out of the open at {pos:?}"
            ),
            Action::Flank => assert!(
                (pos.x - seat.x).abs() > RADIUS,
                "failed to flank at {pos:?}"
            ),
            _ => unreachable!(),
        }
    }
}
