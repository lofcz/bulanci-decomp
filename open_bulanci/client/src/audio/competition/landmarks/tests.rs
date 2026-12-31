use super::super::{AudioManager, Clip, Event, Frame, Phase, Point, RetailAssets, HZ};
mod warnings;
use bulanci_core::arena::{
    combat::{Combat, HEIGHT},
    destruction::Impact,
    interactions::{cues, Watch},
    map_id, Actor, Command, MAX_PLAYERS, SOLO,
};

fn samples() -> RetailAssets {
    RetailAssets::load(
        &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../orig/bulanci.exe"),
    )
    .unwrap()
}

fn scene(slug: &str) -> Frame {
    Frame {
        tick: 100,
        phase: Phase::Live,
        map: map_id(slug).unwrap(),
        ..Frame::default()
    }
}

fn mix(assets: &RetailAssets, frame: &Frame, ear: Point, bank: u32, index: usize) {
    let audio = AudioManager::idle_arena();
    audio.set_volumes(0, 100);
    audio.arena_frame(assets, frame, &[], ear, 0.);
    let (count, pcm) = audio.arena_mix();
    assert_eq!(count, 1, "{bank}/{index}");
    let cue = audio.competition.borrow().voices[0].1;
    assert_eq!((cue.clip.bank, cue.clip.index), (bank, index));
    let source = cue.clip.load(assets).unwrap();
    assert_eq!(pcm.len(), 2 * source.frames());
    assert!(pcm.iter().any(|&b| b != 0));
    audio.arena_frame(assets, frame, &[], ear, 0.);
    assert_eq!(audio.arena_mix(), (count, pcm));
}

#[test]
#[ignore = "requires the supplied executable in orig"]
fn studio_lists_playable_stock_effects_for_every_authored_bank() {
    let assets = samples();
    let mut count = 0;
    for (bank, title) in cues::banks() {
        assert!(!title.is_empty());
        for (index, label) in cues::samples(bank) {
            assert!(!label.trim().is_empty());
            let pcm = Clip {
                bank,
                index: usize::from(index),
            }
            .load(&assets)
            .unwrap();
            assert!(pcm.frames() > 0);
            count += 1;
        }
    }
    assert!(count >= 13);
    for id in 0..bulanci_core::arena::map::Map::count() {
        let map = bulanci_core::arena::map::Map::get(id);
        let layout = &map.interactions;
        for cue in layout
            .animations
            .iter()
            .filter_map(|clip| clip.cues.as_ref())
            .chain(layout.pipes.iter().filter_map(|pipe| pipe.cues.as_ref()))
        {
            for id in [cue.hit, cue.broken, cue.shot]
                .into_iter()
                .flatten()
                .chain(cue.markers.iter().map(|m| m[1]))
            {
                assert!(cues::samples(cue.bank).any(|(sample, _)| id == sample));
            }
        }
    }
}

#[test]
#[ignore = "requires the supplied executable in orig"]
fn a_foundry_shot_rings_once_at_the_inlet_and_again_at_the_actual_exit() {
    let assets = samples();
    let source = scene("retail_steel_works");
    let pipes = &source.map().interactions.pipes;
    for pipe in pipes {
        let mut frame = source.clone();
        let muzzle = pipe.exit + Point::new(pipe.facing.x * 64, pipe.facing.y * 64, 0);
        let mut player = Actor {
            connected: true,
            team: SOLO,
            ..Actor::default()
        };
        player.spawn(muzzle - Point::new(0, 0, HEIGHT / 2), 0);
        frame.players.push(player);
        let mut combat = Combat::default();
        for i in 0..30 {
            frame.tick += 1;
            frame.events.clear();
            combat.step(
                &mut frame,
                &[Command {
                    fire: i == 0,
                    aim: pipe.exit,
                    ..Command::default()
                }],
            );
            if !frame.interactions.shots.is_empty() {
                break;
            }
        }
        let due = frame.interactions.shots[0].due;
        mix(&assets, &frame, muzzle, 65538, 1);
        while frame.tick < due {
            frame.tick += 1;
            frame.events.clear();
            combat.step(&mut frame, &[Command::default()]);
        }
        mix(
            &assets,
            &frame,
            pipes[usize::from(pipe.outlet)].exit,
            65538,
            2,
        );
    }
}

#[test]
#[ignore = "requires the supplied executable in orig"]
fn the_chirp_and_crane_follow_the_rendered_marker_across_slow_snapshots() {
    let assets = samples();
    for (slug, duration, bank) in [
        ("retail_bedtime_story", 710u32, 65537),
        ("retail_steel_works", 30000, 65538),
    ] {
        let mut frame = scene(slug);
        let map = frame.level();
        let clip = map
            .interactions
            .animations
            .iter()
            .find(|a| a.cues.as_ref().is_some_and(|c| !c.markers.is_empty()))
            .unwrap();
        let start = (duration * HZ).div_ceil(1000);
        let ear = clip.anchor;
        let audio = AudioManager::idle_arena();
        audio.set_volumes(0, 100);
        frame.tick = start - 1;
        audio.arena_frame(&assets, &frame, &[], ear, 0.);
        assert_eq!(audio.arena_mix().0, 0);
        frame.tick = start + 1;
        audio.arena_frame(&assets, &frame, &[], ear, 0.);
        let first = audio.arena_mix();
        assert_eq!(first.0, 1, "{slug}");
        frame.tick += 1;
        audio.arena_frame(&assets, &frame, &[], ear, 0.);
        assert_eq!(audio.arena_mix(), first);
        mix(&assets, &frame, ear, bank, 0);
        if let Some(part) = clip.part {
            frame.destruction =
                bulanci_core::arena::destruction::State::preview(&map, [(part, u16::MAX)]);
            let silent = AudioManager::idle_arena();
            silent.arena_frame(&assets, &frame, &[], ear, 0.);
            assert_eq!(silent.arena_mix().0, 0);
        }
    }
}

#[test]
#[ignore = "requires the supplied executable in orig"]
fn portal_positions_and_masked_bearings_play_the_same_effect() {
    use bulanci_core::arena::net::{perspective, SoundKind};
    let assets = samples();
    let mut frame = scene("retail_eight_bit");
    let pos = frame.map().interactions.portals[0].landing;
    let mut actor = Actor {
        connected: true,
        ..Actor::default()
    };
    actor.spawn(pos, 0);
    frame.players.push(actor);
    frame.events.push(Event::Portal { pos });
    let ear = pos + Point::new(0, 0, HEIGHT / 2);
    let (screen, sounds) = perspective(&frame, 0);
    assert!(sounds.is_empty());
    mix(&assets, &screen, ear, 65540, 36);
    frame.players[0].flash_until = frame.tick + 1;
    let (hidden, sounds) = perspective(&frame, 0);
    assert!(hidden.events.is_empty());
    assert_eq!(sounds.len(), 1);
    assert_eq!(sounds[0].kind, SoundKind::Portal);
    let audio = AudioManager::idle_arena();
    audio.arena_frame(&assets, &hidden, &sounds, ear, 0.);
    let clip = audio.competition.borrow().voices[0].1.clip;
    assert_eq!((clip.bank, clip.index), (65540, 36));
    assert!(audio.arena_mix().1.iter().any(|&b| b != 0));
}

#[test]
#[ignore = "requires the supplied executable in orig"]
fn sentry_muzzles_and_each_damage_stage_reach_the_device_mix() {
    let assets = samples();
    for (slug, bank, shot) in [
        ("retail_bedtime_story", 65537, 4),
        ("retail_eight_bit", 65536, 0),
    ] {
        let mut frame = scene(slug);
        let map = frame.level();
        let sentry = &map.interactions.sentries[0];
        for lane in &sentry.lanes {
            frame.events = vec![Event::Shot {
                player: MAX_PLAYERS as u8,
                weapon: sentry.weapon,
                from: lane.muzzle,
                to: lane.muzzle + lane.facing,
            }];
            mix(&assets, &frame, lane.muzzle, bank, shot);
        }
        frame.interactions.watches.push(Watch {
            index: 0,
            lane: 0,
            start: frame.tick - sentry.windup,
        });
        for (i, part) in map.parts.iter().enumerate() {
            let (hit, destroy) = match part.tag.as_str() {
                "guard post" => (Some(1), 2),
                "guard screen" | "guard wall" | "upper crate" | "lower crate" => (Some(3), 4),
                "rabbit" => (None, 1),
                "nestling" => (None, 2),
                "mouse burrow" => (None, 3),
                _ => continue,
            };
            for (broken, index) in [(false, hit), (true, Some(destroy))] {
                let Some(index) = index else { continue };
                let pos = Point {
                    y: part.max.y,
                    ..part.center()
                };
                let normal = Point::new(0, 1, 0);
                frame.events = vec![Event::Impact(Impact {
                    pos,
                    normal,
                    material: part.material,
                    energy: 34,
                    part: Some(i as u16),
                    broken,
                })];
                mix(&assets, &frame, pos + normal, bank, index);
            }
        }
    }
}
