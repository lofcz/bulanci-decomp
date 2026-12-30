use super::*;
use bulanci_core::{engine::EngineSimulation, levels::LevelRuntime};

#[test]
fn lights_pause_return_and_score_are_edge_triggered() {
    let mut scene = MatchAudio::default();
    let mut sim = EngineSimulation::new();
    let (_, level) = LevelRuntime::load(65857, 17, &mut sim).unwrap();
    let mut cues =
        |world: &WorldState, lights| scene.schedule(world, Some(&level), lights, |_| 350);
    let world = &mut sim.state;
    assert!(cues(world, Some(0)).is_empty());
    for lights in 1..=4 {
        let sound = if lights == 4 {
            Sample::StartStop
        } else {
            Sample::Countdown
        };
        assert_eq!(cues(world, Some(lights)), [sample(sound, 0)]);
        assert!(cues(world, Some(lights)).is_empty());
    }
    assert_eq!(cues(world, None), [Cue::Music(level.music)]);
    world.round.paused = true;
    assert_eq!(cues(world, None), [Cue::Pause]);
    assert!(cues(world, None).is_empty());
    world.round.paused = false;
    assert_eq!(cues(world, None), [Cue::Resume]);
    world.tick += 1;
    world.events.push(GameEvent::Countdown { seconds: 5 });
    assert_eq!(cues(world, None), [sample(Sample::Countdown, 0)]);
    world.tick += 1;
    world.events.clear();
    world.round.finished = true;
    assert_eq!(
        cues(world, None),
        [Cue::Music(0), sample(Sample::StartStop, 0), Cue::Score(350)]
    );
    assert!(cues(world, None).is_empty());
}

#[test]
fn weapon_markers_pickups_and_bonuses_use_their_own_banks_and_spatial_bounds() {
    let mut scene = MatchAudio::default();
    let mut sim = EngineSimulation::new();
    sim.add_player(0, 0, 110, 110);
    sim.add_player(1, 1, 710, 110);
    let left = actor_pan(&sim.state, 0);
    let right = actor_pan(&sim.state, 1);
    assert!(left < 0 && right > 0);
    assert_eq!((pan(-10), pan(400), pan(900)), (-1500, 0, 1500));
    let world = &mut sim.state;
    world.tick = 25;
    world.events.extend([
        GameEvent::Fired {
            player: 0,
            weapon: Weapon::MachineGun,
        },
        GameEvent::WeaponMarker {
            player: 0,
            weapon: Weapon::MachineGun,
            marker: 0,
        },
        GameEvent::WeaponMarker {
            player: 0,
            weapon: Weapon::MachineGun,
            marker: 3,
        },
        GameEvent::Fired {
            player: 1,
            weapon: Weapon::Shotgun,
        },
        GameEvent::Pickup {
            player: 0,
            weapon: Weapon::Mine,
        },
        GameEvent::Bonus {
            player: 0,
            kind: BonusKind::Invulnerability,
        },
        GameEvent::Bonus {
            player: 1,
            kind: BonusKind::UnlimitedAmmo,
        },
    ]);
    assert_eq!(
        scene.schedule(world, None, None, |_| 0),
        [
            effect(Effect::MachineGunFire, left),
            effect(Effect::MachineGunEnd, left),
            sample(Sample::ShotgunFire, right),
            effect(Effect::MinePickup, left),
            sample(Sample::Invulnerability, left),
            sample(Sample::OpponentBonus, right),
        ]
    );
    world.tick = 22;
    assert!(scene.schedule(world, None, None, |_| 0).is_empty());
    world.tick = 25;
    assert!(scene.schedule(world, None, None, |_| 0).is_empty());
}

#[test]
fn shotgun_death_precedes_victim_then_attacker_and_blast_skips_victim() {
    let mut sim = EngineSimulation::new();
    sim.add_player(0, 0, 150, 110);
    sim.add_player(1, 1, 650, 110);
    sim.add_player(32, 7, 500, 110);
    let mut scene = MatchAudio::default();
    let world = &mut sim.state;
    let left = actor_pan(world, 0);
    let right = actor_pan(world, 1);
    world.events.push(GameEvent::Death {
        victim: 0,
        attacker: 1,
        flags: 0,
        weapon: Some(Weapon::Shotgun),
    });
    assert_eq!(
        scene.schedule(world, None, None, |_| 100),
        [sample(Sample::ShotgunDeath, left)]
    );
    world.events.clear();
    world.tick = 5;
    assert!(scene.schedule(world, None, None, |_| 100).is_empty());
    world.tick = 6;
    assert_eq!(
        scene.schedule(world, None, None, |_| 100),
        [Cue::Sample {
            bank: DEFAULT_BANK,
            index: 3,
            pan: left
        }]
    );
    world.tick = 12;
    assert_eq!(
        scene.schedule(world, None, None, |_| 100),
        [Cue::Sample {
            bank: DEFAULT_BANK,
            index: 5,
            pan: right
        }]
    );
    world.tick = 13;
    world.events.push(GameEvent::Death {
        victim: 0,
        attacker: 32,
        flags: BLAST,
        weapon: None,
    });
    assert_eq!(
        scene.schedule(world, None, None, |_| 100),
        [Cue::Sample {
            bank: DEFAULT_BANK,
            index: 39,
            pan: actor_pan(world, 32)
        }]
    );
}

#[test]
fn delayed_voice_uses_the_same_clock_as_the_level_animation() {
    let mut scene = MatchAudio::default();
    let mut sim = EngineSimulation::new();
    sim.add_player(0, 0, 100, 100);
    let (mut runtime, mut level) = LevelRuntime::load(65856, 6592, &mut sim).unwrap();
    sim.state.events.push(GameEvent::Death {
        victim: 0,
        attacker: u8::MAX,
        flags: 0,
        weapon: None,
    });
    let pan = actor_pan(&sim.state, 0);
    assert_eq!(
        scene.schedule(&sim.state, Some(&level), None, |_| 100),
        [Cue::Music(level.music), sample(Sample::Death, pan)]
    );
    for frame in 1..=7 {
        let expired = sim.tick_with_elapsed(&[], 16);
        runtime.tick(&mut level, &mut sim, &expired).unwrap();
        let cues = scene.schedule(&sim.state, Some(&level), None, |_| 100);
        if frame <= 6 {
            assert!(cues.is_empty(), "at {} ms", level.now_ms);
        } else {
            assert_eq!(
                cues,
                [Cue::Sample {
                    bank: DEFAULT_BANK,
                    index: 3,
                    pan
                }]
            );
        }
    }
}

#[test]
fn steel_works_pipe_uses_the_collision_rectangle_and_level_bank() {
    let mut scene = MatchAudio::default();
    let mut sim = EngineSimulation::new();
    let (runtime, mut stage) = LevelRuntime::load(65857, 17, &mut sim).unwrap();
    runtime.hit(&mut stage, &mut sim, 10, 0, 2).unwrap();
    assert_eq!(
        scene.schedule(&sim.state, Some(&stage), None, |_| 0),
        [
            Cue::Music(65863),
            Cue::Sample {
                bank: 65538,
                index: 1,
                pan: pan(152)
            }
        ]
    );
}
