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
