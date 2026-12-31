use super::super::super::{Sample, Weapon};
use super::{samples, scene, Actor, AudioManager, Combat, Command, Point, Watch, HEIGHT};
use bulanci_core::arena::{combat::MINE_ARM_TICKS, content, destruction, map::Map};
use serde_json::json;

#[test]
#[ignore = "requires the supplied executable in orig"]
fn the_nearest_arming_latch_plays_once_even_in_a_dense_minefield() {
    let assets = samples();
    for authored in [false, true] {
        let mut frame = scene("retail_exitus");
        let center = Point::new(768, 672, 0);
        let ear = center + Point::new(-59, 0, HEIGHT / 2);
        let mut combat = Combat::default();
        frame.tick = 1;
        if authored {
            let mut source = Map::source(frame.map);
            let mut mines = vec![center; 1253];
            mines.push(center - Point::new(97, 0, 0));
            source["interactions"] = json!({"mines":mines});
            frame.playtest = Some(content::playtest(&source).unwrap());
            combat.step(&mut frame, &[]);
            frame.tick = MINE_ARM_TICKS;
        } else {
            let mut actor = Actor {
                connected: true,
                ..Actor::default()
            };
            actor.spawn(center, 0);
            frame.players.push(actor);
            combat.step(
                &mut frame,
                &[Command {
                    fire: true,
                    weapon: Some(Weapon::Mine),
                    ..Command::default()
                }],
            );
            assert_eq!(frame.ordnance.len(), 1);
            frame.tick += MINE_ARM_TICKS;
        }
        frame.events.clear();
        let audio = AudioManager::idle_arena();
        audio.set_volumes(0, 100);
        audio.arena_frame(&assets, &frame, &[], ear, 0.);
        let (count, pcm) = audio.arena_mix();
        assert_eq!(count, 1);
        assert!(pcm.iter().any(|&b| b != 0));
        let cue = audio.competition.borrow().voices[0].1;
        assert_eq!(cue.clip.index, Sample::PistolEmpty as usize);
        assert_eq!(cue.pan < 0, authored);
        audio.arena_frame(&assets, &frame, &[], ear, 0.);
        assert_eq!(audio.arena_mix(), (count, pcm));
        let far = AudioManager::idle_arena();
        far.set_volumes(0, 100);
        far.arena_frame(&assets, &frame, &[], ear + Point::new(-350, 0, 0), 0.);
        assert_eq!(far.arena_mix().0, 0);
    }
}

#[test]
#[ignore = "requires the supplied executable in orig"]
fn the_mechanical_warning_is_spatial_and_stops_when_the_guard_goes_down() {
    let assets = samples();
    for slug in ["retail_eight_bit", "retail_bedtime_story"] {
        let mut frame = scene(slug);
        let map = frame.level();
        let sentry = &map.interactions.sentries[0];
        let broken = |dead: bool| {
            destruction::State::preview(
                &map,
                sentry
                    .shield
                    .into_iter()
                    .chain(dead.then_some(sentry.body))
                    .map(|id| (id, u16::MAX)),
            )
        };
        for (i, lane) in sentry.lanes.iter().enumerate() {
            frame.destruction = broken(false);
            let watch = Watch {
                index: 0,
                lane: i as u16,
                start: 100,
            };
            frame.tick = watch.warning(&map, &frame.destruction).unwrap().1.start;
            frame.interactions.watches = vec![watch];
            let listen = |f: &bulanci_core::arena::Frame| {
                let audio = AudioManager::idle_arena();
                audio.set_volumes(0, 100);
                let ear = lane.muzzle + Point::new(lane.facing.x * 64, lane.facing.y * 64, 0);
                audio.arena_frame(&assets, f, &[], ear, 0.);
                audio
            };
            let audio = listen(&frame);
            let (count, pcm) = audio.arena_mix();
            assert_eq!(count, 1);
            assert!(pcm.iter().any(|&b| b != 0));
            let cue = audio.competition.borrow().voices[0].1;
            assert_eq!(cue.clip.index, Sample::Reload as usize);
            assert_eq!(cue.pan.signum(), -lane.facing.x);
            frame.destruction = broken(true);
            assert_eq!(listen(&frame).arena_mix().0, 0);
        }
    }
}
