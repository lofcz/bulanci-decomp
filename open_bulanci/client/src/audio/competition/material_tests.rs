use super::*;
use bulanci_core::arena::{combat::Combat, destruction::Impact, Actor, Command};
use std::f32::consts::PI;

fn supplied() -> RetailAssets {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../orig/bulanci.exe");
    RetailAssets::load(&path).unwrap()
}

fn energy(samples: &[u8]) -> u64 {
    samples
        .chunks_exact(2)
        .map(|p| {
            let v = i16::from_le_bytes([p[0], p[1]]);
            assert!(!matches!(v, i16::MIN | i16::MAX));
            i64::from(v).pow(2) as u64
        })
        .sum()
}

fn render(assets: &RetailAssets, cue: Cue) -> (u32, Vec<u8>) {
    let mut buffer = Vec::new();
    let clip = cue.clip.load(assets).unwrap();
    let texture = cue
        .texture
        .map(|(source, gain)| (source.load(assets).unwrap(), gain));
    let rate = cue.render(clip, texture, &mut buffer).rate;
    assert!(energy(&buffer) > 0);
    assert_eq!(buffer[buffer.len() - 2..], [0, 0]);
    (rate, buffer)
}

#[test]
#[ignore = "requires the supplied executable in orig"]
fn breakage_and_grazes_sound_distinct_on_all_materials_after_spatial_filtering() {
    let assets = supplied();
    let frame = Frame::default();
    let ear = Point::new(80, 48, 16);
    let listener = Listener {
        frame: &frame,
        ear,
        yaw: 0.,
    };
    let mut sounded = Vec::new();
    use Material::*;
    for material in [
        Brick, Timber, Tile, Steel, Canvas, Grass, Stone, Glass, Sand, Carpet,
    ] {
        let hit = Impact {
            pos: ear + Point::new(48, 0, 0),
            normal: Point::new(-1, 0, 0),
            material,
            energy: 32,
            part: None,
            broken: false,
        };
        let tap = listener.event(Event::Impact(hit)).unwrap();
        let crack = listener
            .event(Event::Impact(Impact {
                broken: true,
                ..hit
            }))
            .unwrap();

        let quiet = render(&assets, tap);
        let loud = render(&assets, crack);
        assert!(energy(&loud.1) > energy(&quiet.1), "{material:?}");
        assert!(tap.pan > 0 && crack.pan > 0);
        for waveform in [quiet, loud] {
            assert!(!sounded.contains(&waveform));
            sounded.push(waveform);
        }
        let kind = SoundKind::Break(material);
        let packet = Sound {
            tick: 1,
            kind,
            bearing: 0,
            strength: 255,
        };
        let hidden = listener.hidden(packet).unwrap();
        assert!(crack.same_sound(hidden));
        let opposite = Listener {
            yaw: PI,
            ..listener
        }
        .hidden(Sound {
            strength: 63,
            ..packet
        })
        .unwrap();
        assert!(opposite.pan < 0 && opposite.muffled);
        assert!(energy(&render(&assets, opposite).1) < energy(&render(&assets, hidden).1));
        assert!(listener
            .event(Event::Impact(Impact {
                broken: true,
                pos: ear + Point::new(kind.range(), 0, 0),
                ..hit
            }))
            .is_none());
    }
}

#[test]
#[ignore = "requires the supplied executable in orig"]
fn scoped_window_hit_plays_the_report_and_break_once_in_the_idle_mixer() {
    let assets = supplied();
    let mut frame = Frame {
        phase: Phase::Live,
        tick: 1,
        ..Frame::default()
    };
    let level = frame.level();
    let pane = level
        .parts
        .iter()
        .find(|p| p.material == Material::Glass && p.tag == "display pane")
        .unwrap();
    let center = pane.center();
    let mut player = Actor {
        connected: true,
        ..Actor::default()
    };
    player.spawn(Point::new(center.x, center.y + 56, pane.min.z), 0);
    let ear = aim_at(&player);
    frame.players.push(player);
    let shot = Command {
        scoped: true,
        fire: true,
        aim: ear - Point::new(0, 112, 0),
        weapon: Some(Weapon::Sniper),
        ..Command::default()
    };

    Combat::default().step(&mut frame, &[shot]);
    let audio = AudioManager::idle_arena();
    audio.arena_frame(&assets, &frame, &[], ear, 0.);
    let first = audio.arena_mix();
    assert!(energy(&first.1) > 0);
    for kind in [
        SoundKind::Shot(Weapon::Sniper),
        SoundKind::Break(Material::Glass),
    ] {
        let playing = audio.competition.borrow();
        assert_eq!(
            playing
                .voices
                .iter()
                .filter(|(_, voice)| voice.same_sound(combat_cue(kind)))
                .count(),
            1,
            "{kind:?}"
        );
    }
    audio.arena_frame(&assets, &frame, &[], ear, 0.);
    assert_eq!(audio.arena_mix(), first);
}

#[test]
#[ignore = "requires the supplied executable in orig"]
fn landing_hits_harder_than_a_step_on_the_same_ground() {
    let assets = supplied();
    let mut frame = Frame {
        phase: Phase::Live,
        ..Frame::default()
    };
    let mut player = Actor {
        connected: true,
        ..Actor::default()
    };
    player.spawn(Point::new(80, 48, 0), 0);
    let ear = aim_at(&player);
    frame.players.push(player);
    let mut combat = Combat::default();
    for tick in 1..HZ {
        frame.tick = tick;
        frame.events.clear();
        combat.step(
            &mut frame,
            &[Command {
                jump: tick == 1,
                ..Command::default()
            }],
        );
        for &event in &frame.events {
            if let Event::Step { step, .. } = event {
                let listener = Listener {
                    frame: &frame,
                    ear,
                    yaw: 0.,
                };
                let normal = listener
                    .spatial(
                        footstep(step),
                        Step::origin(&frame.players[0]),
                        step.range(),
                    )
                    .unwrap();
                let landing = listener.event(event).unwrap();
                assert!(energy(&render(&assets, landing).1) > energy(&render(&assets, normal).1));
                return;
            }
        }
    }
    panic!("landing did not produce a footfall");
}
