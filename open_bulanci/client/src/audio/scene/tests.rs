use super::*;
use bulanci_core::{engine::EngineSimulation, levels::LevelRuntime};

impl MatchAudio {
    fn synchronize(&mut self, world: &WorldState) {
        self.synchronize_frame(AudioFrame::local(world, None, None));
    }

    fn preview_fire(
        &mut self,
        world: &WorldState,
        locals: &[u8],
        emit: impl FnMut(Cue) -> Option<Voice>,
    ) {
        self.preview_command(world.tick, world, locals, emit);
    }

    fn dispatch(
        &mut self,
        world: &WorldState,
        level: Option<&LevelState>,
        countdown: Option<u8>,
        emit: impl FnMut(Cue) -> Option<Voice>,
    ) {
        self.dispatch_frame(AudioFrame::local(world, level, countdown), emit);
    }

    fn schedule(
        &mut self,
        world: &WorldState,
        level: Option<&LevelState>,
        countdown: Option<u8>,
        play_voice: impl FnMut(usize, i32) -> Option<Voice>,
    ) -> Vec<Cue> {
        self.schedule_frame(AudioFrame::local(world, level, countdown), play_voice)
    }
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
#[ignore = "requires the supplied executable in orig"]
fn closing_animation_follows_the_start_stop_sample_without_an_audio_device() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../orig/bulanci.exe");
    let assets = RetailAssets::load(&path).unwrap();
    let cue = Pcm::bank(&assets, DEFAULT_BANK, Sample::StartStop as usize).unwrap();
    assert_eq!(cue.duration_ms(), bulanci_core::engine::ROUND_END_SOUND_MS);
}

#[test]
fn lights_pause_return_and_score_are_edge_triggered() {
    let mut scene = MatchAudio::default();
    let mut sim = EngineSimulation::new();
    let (_, level) = LevelRuntime::load(65857, 17, &mut sim).unwrap();
    let mut cues =
        |world: &WorldState, lights| scene.schedule(world, Some(&level), lights, |_, _| None);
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
    assert_eq!(cues(world, None), [sample(Sample::StartStop, 0)]);
    assert!(cues(world, None).is_empty());
    world.tick += 1;
    world.events.push(GameEvent::Teleport { player: 125 });
    assert_eq!(
        cues(world, None),
        [sample(Sample::Teleport, actor_pan(world, 125))]
    );
    assert_eq!(scene.track, level.music);
    assert!(scene.close());
    assert!(!scene.close());
    assert_eq!(scene.track, 0);
    assert!(scene
        .schedule(world, Some(&level), None, |_, _| None)
        .is_empty());
    world.round.finished = false;
    world.events.clear();
    world.tick = 0;
    assert_eq!(
        scene.schedule(world, Some(&level), None, |_, _| None),
        [Cue::Music(level.music)]
    );
}

#[test]
fn joining_a_running_level_skips_both_actor_and_script_events_in_the_snapshot() {
    let mut scene = MatchAudio::default();
    let mut sim = EngineSimulation::new();
    let (_, mut level) = LevelRuntime::load(65857, 17, &mut sim).unwrap();
    let world = &mut sim.state;
    world.level_id = level.map_key();
    world.tick = 100;
    world.events = vec![GameEvent::Fired {
        player: 0,
        weapon: Weapon::Pistol,
    }];
    level.effects = vec![LevelEffect::Sound {
        index: 1,
        slot: 10,
        bank: level.sound_bank,
        source_x: Some(152),
    }];
    scene.synchronize(world);
    assert_eq!(
        scene.schedule(world, Some(&level), None, |_, _| None),
        [Cue::Music(level.music)]
    );
    world.tick += 1;
    assert_eq!(
        scene.schedule(world, Some(&level), None, |_, _| None),
        [
            sample(Sample::PistolFire, actor_pan(world, 0)),
            Cue::Sample {
                bank: level.sound_bank,
                index: 1,
                pan: pan(152),
            },
        ]
    );
}

#[test]
fn opening_a_match_during_the_intro_keeps_the_first_live_cues() {
    let mut world = WorldState::default();
    world.events.push(GameEvent::Countdown { seconds: 5 });
    for intro in [true, false] {
        let mut scene = MatchAudio::default();
        world.tick = u64::from(!intro);
        scene.synchronize(&world);
        if intro {
            assert_eq!(
                scene.schedule(&world, None, Some(4), |_, _| None),
                [sample(Sample::StartStop, 0)]
            );
            world.tick += 1;
        }
        assert_eq!(
            scene.schedule(&world, None, None, |_, _| None),
            [sample(Sample::Countdown, 0)]
        );
        scene.synchronize(&world);
        assert!(scene.schedule(&world, None, None, |_, _| None).is_empty());
    }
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
        GameEvent::BonusPickup {
            player: 0,
            kind: BonusKind::Invulnerability,
        },
        GameEvent::BonusPickup {
            player: 1,
            kind: BonusKind::UnlimitedAmmo,
        },
    ]);
    assert_eq!(
        scene.schedule(world, None, None, |_, _| None),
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
    assert!(scene.schedule(world, None, None, |_, _| None).is_empty());
    world.tick = 25;
    assert!(scene.schedule(world, None, None, |_, _| None).is_empty());
}

#[cfg(not(target_arch = "wasm32"))]
fn silent_voice() -> (Voice, impl Iterator) {
    let (sink, queue) = rodio::Sink::new_idle();
    sink.append(rodio::buffer::SamplesBuffer::new(
        1,
        8000,
        vec![0.0f32; 8000],
    ));
    (Voice(std::sync::Arc::new(sink)), queue)
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn snapshot_replacement_stops_pending_voices_and_rebases_a_paused_match() {
    let mut scene = MatchAudio::default();
    let mut sim = EngineSimulation::new();
    sim.add_player(0, 0, 100, 100);
    sim.add_player(1, 1, 500, 100);
    let world = &mut sim.state;
    world.tick = 100;
    world.events = vec![
        GameEvent::Death {
            victim: 0,
            attacker: 1,
            flags: 0,
            weapon: Some(Weapon::Pistol),
        },
        GameEvent::Fired {
            player: 1,
            weapon: Weapon::Pistol,
        },
    ];
    let mut voices = Vec::new();
    scene.dispatch(world, None, None, |_| {
        let (voice, queue) = silent_voice();
        voices.push((voice.0.clone(), queue));
        Some(voice)
    });
    assert_eq!(voices.len(), 2);
    for (sink, queue) in &mut voices {
        queue.by_ref().take(1000).for_each(drop);
        assert!(!sink.empty());
    }
    world.round.paused = true;
    assert_eq!(scene.schedule(world, None, None, |_, _| None), [Cue::Pause]);
    world.tick = 65;
    world.round.paused = false;
    scene.synchronize(world);
    assert_eq!(
        scene.schedule(world, None, None, |_, _| panic!()),
        [Cue::Resume]
    );
    for (sink, queue) in voices {
        queue.take(1000).for_each(drop);
        assert!(sink.empty());
    }
    world.tick += 1;
    world.events = vec![GameEvent::Reloaded { player: 1 }];
    assert_eq!(
        scene.schedule(world, None, None, |_, _| panic!()),
        [sample(Sample::Reload, actor_pan(world, 1))]
    );
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn pause_dialog_controls_effects_immediately_and_respects_replay_pause() -> anyhow::Result<()> {
    use crate::{app::ClientApp, input::Input, menus::MenuAction, options::Options};
    use std::time::Duration;
    use winit::keyboard::KeyCode;

    let options =
        Options::reference(["--level", "1", "--players", "2", "--mute"].map(String::from))?;
    let mut client = ClientApp::isolated(&options)?;
    let audio = AudioManager::with_output(crate::audio::output::Output::idle());
    let clip = Pcm::new(&[0, 0], 1, 16, 22050).unwrap();
    let voice = audio.play_voice(clip, 0).unwrap();
    client.audio = Some(audio);
    assert!(!voice.0.is_paused());
    client.open_pause()?;
    assert!(voice.0.is_paused());
    client.perform(MenuAction::Resume)?;
    assert!(!voice.0.is_paused());
    client.perform(MenuAction::Replay)?;
    let voice = client.audio.as_ref().unwrap().play_voice(clip, 0).unwrap();
    let mut toggle = Input::default();
    toggle.key(KeyCode::Space, true);
    client.update_game(&toggle, Duration::ZERO, false)?;
    assert!(voice.0.is_paused());
    client.open_pause()?;
    client.perform(MenuAction::Resume)?;
    assert!(voice.0.is_paused());
    client.update_game(&toggle, Duration::ZERO, false)?;
    assert!(!voice.0.is_paused());
    Ok(())
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn pausing_a_replay_does_not_consume_a_completed_death_callback() {
    let audio = AudioManager::with_output(crate::audio::output::Output::idle());
    let mut scene = MatchAudio::default();
    let mut sim = EngineSimulation::new();
    sim.add_player(0, 0, 100, 100);
    sim.add_player(1, 1, 500, 100);
    assert!(sim.hit(0, 1, 0));
    let mut lines = Vec::new();
    scene.schedule(&sim.state, None, None, |index, _| {
        let (voice, queue) = silent_voice();
        lines.push((index, queue));
        Some(voice)
    });
    assert_eq!(lines[0].0, Sample::Death as usize);
    lines[0].1.by_ref().take(8100).for_each(drop);
    scene.set_replay_transport(&audio, true, false);
    scene.schedule(&sim.state, None, None, |_, _| panic!());
    scene.set_replay_transport(&audio, false, false);
    scene.schedule(&sim.state, None, None, |index, _| {
        let (voice, queue) = silent_voice();
        lines.push((index, queue));
        Some(voice)
    });
    assert_eq!(lines[1].0, quip_base(sim.player(0).unwrap()) + 2);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn replay_steps_cannot_redirect_a_paused_victim_reply_to_a_later_attacker() {
    let audio = AudioManager::with_output(crate::audio::output::Output::idle());
    for flags in [0, BLAST] {
        let mut scene = MatchAudio::default();
        let mut sim = EngineSimulation::new();
        for id in 0..3 {
            sim.add_player(id, id, 100 + 240 * i32::from(id), 100);
        }
        let lines = std::cell::RefCell::new(Vec::new());
        let play = |index, pan| {
            if !audio.effects_active() {
                return None;
            }
            let (voice, queue) = silent_voice();
            lines.borrow_mut().push((index, pan, queue));
            Some(voice)
        };
        assert!(sim.hit(0, 1, 0));
        scene.schedule(&sim.state, None, None, play);
        lines.borrow_mut()[0].2.by_ref().take(8100).for_each(drop);
        scene.schedule(&sim.state, None, None, play);
        assert_eq!(lines.borrow()[1].0, quip_base(sim.player(0).unwrap()) + 2);

        scene.set_replay_transport(&audio, true, false);
        sim.state.events.clear();
        sim.state.tick += 1;
        assert!(sim.respawn(0));
        scene.schedule(&sim.state, None, None, play);
        sim.state.events.clear();
        sim.state.tick += 1;
        assert!(sim.hit(0, 2, flags));
        scene.schedule(&sim.state, None, None, play);
        assert_eq!(lines.borrow().len(), 2);

        scene.set_replay_transport(&audio, false, false);
        lines.borrow_mut()[1].2.by_ref().take(8100).for_each(drop);
        scene.schedule(&sim.state, None, None, play);
        scene.schedule(&sim.state, None, None, play);
        let lines = lines.borrow();
        assert_eq!(lines.len(), 3);
        assert_eq!(lines[2].0, quip_base(sim.player(1).unwrap()) + 1);
        assert_eq!(lines[2].1, actor_pan(&sim.state, 1));
    }
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn explicit_replay_seek_resets_the_sound_clock_and_steps_do_not_queue_effects() {
    let audio = AudioManager::with_output(crate::audio::output::Output::idle());
    let clip = Pcm::new(&[0, 0], 1, 16, 22050).unwrap();
    let mut scene = MatchAudio::default();
    let mut sim = EngineSimulation::new();
    sim.add_player(0, 0, 100, 100);
    let world = &mut sim.state;
    world.events.push(GameEvent::Fired {
        player: 0,
        weapon: Weapon::Pistol,
    });
    let plays = std::cell::Cell::new(0);
    let emit = |_| {
        let voice = audio.play_voice(clip, 0)?;
        plays.set(plays.get() + 1);
        Some(voice)
    };
    world.tick = 100;
    scene.dispatch(world, None, None, emit);
    assert_eq!(plays.get(), 1);
    world.tick = 30;
    scene.dispatch(world, None, None, emit);
    assert_eq!(plays.get(), 1);
    scene.set_replay_transport(&audio, false, true);
    scene.dispatch(world, None, None, emit);
    assert_eq!(plays.get(), 2);
    scene.set_replay_transport(&audio, true, true);
    assert!(scene.effects.is_empty());
    for tick in 10..=12 {
        world.tick = tick;
        scene.dispatch(world, None, None, emit);
    }
    scene.set_replay_transport(&audio, false, false);
    scene.dispatch(world, None, None, emit);
    assert_eq!(plays.get(), 2);
    world.tick += 1;
    scene.dispatch(world, None, None, emit);
    assert_eq!(plays.get(), 3);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn closing_or_replacing_the_arena_stops_unfinished_effects() {
    let mut sim = EngineSimulation::new();
    sim.add_player(0, 0, 100, 100);
    sim.state.events.push(GameEvent::Fired {
        player: 0,
        weapon: Weapon::Pistol,
    });
    for close in [true, false] {
        let mut scene = MatchAudio::default();
        let mut sounds = Vec::new();
        let mut emit = |cue| {
            let (voice, queue) = silent_voice();
            sounds.push((cue, voice.0.clone(), queue));
            Some(voice)
        };
        scene.dispatch(&sim.state, None, Some(4), &mut emit);
        scene.dispatch(&sim.state, None, None, &mut emit);
        scene.dispatch(&sim.state, None, None, &mut emit);
        assert_eq!(sounds.len(), 2);
        assert_eq!(sounds[0].0, sample(Sample::StartStop, 0));
        assert_eq!(
            sounds[1].0,
            sample(Sample::PistolFire, actor_pan(&sim.state, 0))
        );
        for (_, sink, queue) in &mut sounds {
            queue.by_ref().take(1000).for_each(drop);
            assert!(!sink.empty());
        }
        if close {
            assert!(scene.close());
        } else {
            drop(scene);
        }
        for (_, sink, mut queue) in sounds {
            queue.by_ref().take(1000).for_each(drop);
            assert!(sink.empty());
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn later_deaths_replace_the_victims_callback_and_blast_consumes_the_reply() {
    let mut sim = EngineSimulation::new();
    for id in 0..3 {
        sim.add_player(id, id, 100 + 200 * i32::from(id), 100);
    }
    let mut scene = MatchAudio::default();
    let world = &mut sim.state;
    let queues = std::cell::RefCell::new(Vec::new());
    let lines = std::cell::RefCell::new(Vec::new());
    let play = |index, _| {
        let (voice, queue) = silent_voice();
        queues.borrow_mut().push(queue);
        lines.borrow_mut().push(index);
        Some(voice)
    };
    let death = |attacker, flags| GameEvent::Death {
        victim: 0,
        attacker,
        flags,
        weapon: Some(Weapon::Pistol),
    };
    for attacker in [1, 2] {
        world.tick += 1;
        world.events = vec![death(attacker, 0)];
        scene.schedule(world, None, None, play);
    }
    world.events.clear();
    queues.borrow_mut()[0].by_ref().take(8100).for_each(drop);
    scene.schedule(world, None, None, play);
    assert_eq!(*lines.borrow(), [Sample::Death as usize; 2]);
    queues.borrow_mut()[1].by_ref().take(8100).for_each(drop);
    scene.schedule(world, None, None, play);
    assert_eq!(lines.borrow()[2], quip_base(&world.players[0]) + 2);
    world.tick += 1;
    world.events = vec![death(1, BLAST)];
    scene.schedule(world, None, None, play);
    assert_eq!(lines.borrow()[3], quip_base(&world.players[1]) + 1);
    queues.borrow_mut()[2].by_ref().take(8100).for_each(drop);
    scene.schedule(world, None, None, play);
    assert_eq!(lines.borrow().len(), 4);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn departing_victim_cannot_trigger_an_attackers_line_afterwards() {
    let mut sim = EngineSimulation::new();
    sim.add_player(0, 0, 100, 100);
    sim.add_player(1, 1, 600, 100);
    let mut scene = MatchAudio::default();
    let queues = std::cell::RefCell::new(Vec::new());
    let play = |_, _| {
        let (voice, queue) = silent_voice();
        queues.borrow_mut().push(queue);
        Some(voice)
    };
    assert!(sim.hit(0, 1, 0));
    scene.schedule(&sim.state, None, None, play);
    queues.borrow_mut()[0].by_ref().take(8100).for_each(drop);
    scene.schedule(&sim.state, None, None, play);
    sim.remove_player(0);
    queues.borrow_mut()[1].by_ref().take(8100).for_each(drop);
    scene.schedule(&sim.state, None, None, play);
    assert_eq!(queues.borrow().len(), 2);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn death_and_quips_follow_voice_completion_across_pause() {
    let mut sim = EngineSimulation::new();
    sim.add_player(0, 0, 150, 110);
    sim.add_player(1, 1, 650, 110);
    let mut scene = MatchAudio::default();
    let world = &mut sim.state;
    let left = actor_pan(world, 0);
    let right = actor_pan(world, 1);
    let lines = std::cell::RefCell::new(Vec::new());
    let queues = std::cell::RefCell::new(Vec::new());
    let play = |index, pan| {
        let (voice, queue) = silent_voice();
        queues.borrow_mut().push(queue);
        lines.borrow_mut().push((index, pan));
        Some(voice)
    };
    world.events.push(GameEvent::Death {
        victim: 0,
        attacker: 1,
        flags: 0,
        weapon: Some(Weapon::Shotgun),
    });
    scene.schedule(world, None, None, play);
    world.events.clear();
    world.tick += 600;
    scene.schedule(world, None, None, play);
    assert_eq!(*lines.borrow(), [(Sample::ShotgunDeath as usize, left)]);
    queues.borrow_mut()[0].by_ref().take(8100).for_each(drop);
    world.tick -= 1;
    scene.schedule(world, None, None, |_, _| panic!());
    world.tick += 1;
    scene.schedule(world, None, None, play);
    assert_eq!(lines.borrow()[1], (3, left));
    world.round.paused = true;
    queues.borrow_mut()[1].by_ref().take(8100).for_each(drop);
    assert_eq!(scene.schedule(world, None, None, play), [Cue::Pause]);
    assert_eq!(lines.borrow().len(), 2);
    world.round.paused = false;
    assert_eq!(scene.schedule(world, None, None, play), [Cue::Resume]);
    assert_eq!(lines.borrow()[2], (5, right));
    scene.schedule(world, None, None, play);
    assert_eq!(lines.borrow().len(), 3);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn blast_replies_do_not_overlap_and_death_cancels_only_the_attackers_voice() {
    let mut sim = EngineSimulation::new();
    sim.add_player(0, 0, 150, 110);
    sim.add_player(1, 1, 650, 110);
    sim.add_player(32, 7, 500, 110);
    let mut scene = MatchAudio::default();
    let world = &mut sim.state;
    let lines = std::cell::RefCell::new(Vec::new());
    let play = |index, _| {
        let (voice, queue) = silent_voice();
        lines.borrow_mut().push((index, voice.0.clone(), queue));
        Some(voice)
    };
    for (victim, attacker) in [(0, 1), (2, 1), (3, 32)] {
        world.events.push(GameEvent::Death {
            victim,
            attacker,
            flags: BLAST,
            weapon: None,
        });
    }
    scene.schedule(world, None, None, play);
    assert_eq!(lines.borrow().len(), 2);
    assert_eq!(lines.borrow()[0].0, 5);
    assert_eq!(lines.borrow()[1].0, 39);
    world.tick += 1;
    world.events.clear();
    world.events.push(GameEvent::Death {
        victim: 1,
        attacker: 0,
        flags: 0,
        weapon: Some(Weapon::Pistol),
    });
    scene.schedule(world, None, None, play);
    let mut lines = lines.borrow_mut();
    for (_, _, queue) in lines.iter_mut() {
        queue.by_ref().take(1000).for_each(drop);
    }
    assert!(lines[0].1.empty());
    assert!(!lines[1].1.empty());
    assert_eq!(lines[2].0, Sample::Death as usize);
    assert!(!lines[2].1.empty());
}

#[test]
fn bonus_keys_are_silent_and_collecting_an_active_bonus_still_plays_once() {
    use bulanci_core::{FrameInputs, Position, RoundRules};
    let mut sim = EngineSimulation::new();
    sim.add_player(0, 0, 100, 100);
    sim.add_player(1, 1, 650, 400);
    sim.start_round(RoundRules::default(), 7240);
    let mut scene = MatchAudio::default();
    for key in [0, 3, 3, 1] {
        assert!(sim.press_bonus_key(0, key));
    }
    sim.tick_with_elapsed(&[], 400);
    assert!(sim.player(0).unwrap().invisible);
    assert!(scene
        .schedule(&sim.state, None, None, |_, _| None)
        .is_empty());
    sim.place_bonus(BonusKind::Invisibility, Position::new(100, 100));
    let right = [Some(FrameInputs {
        right: true,
        ..Default::default()
    })];
    let mut cues = Vec::new();
    for _ in 0..10 {
        sim.tick(&right);
        cues.extend(scene.schedule(&sim.state, None, None, |_, _| None));
    }
    assert!(sim.state.bonuses.is_empty());
    assert_eq!(cues.len(), 1);
    assert!(matches!(
        cues[0],
        Cue::Sample { bank: DEFAULT_BANK, index, .. } if index == Sample::Invisibility as usize
    ));
}

#[test]
fn steel_works_pipe_uses_the_collision_rectangle_and_level_bank() {
    let mut scene = MatchAudio::default();
    let mut sim = EngineSimulation::new();
    let (runtime, mut stage) = LevelRuntime::load(65857, 17, &mut sim).unwrap();
    runtime.hit(&mut stage, &mut sim, 10, 0, 2).unwrap();
    let pipe = stage.view_at_slot(10).unwrap().id;
    let emitter = stage.views.iter_mut().find(|view| view.id == pipe).unwrap();
    emitter.active = false;
    emitter.x += 50;
    runtime.hit(&mut stage, &mut sim, 10, 0, 2).unwrap();
    stage
        .views
        .iter_mut()
        .find(|view| view.id == pipe)
        .unwrap()
        .visible = false;
    stage.sound_bank = 0;
    runtime.hit(&mut stage, &mut sim, 10, 0, 2).unwrap();
    assert_eq!(
        scene.schedule(&sim.state, Some(&stage), None, |_, _| None),
        [
            Cue::Music(65863),
            Cue::Sample {
                bank: 65538,
                index: 1,
                pan: pan(152)
            },
            Cue::Sample {
                bank: 65538,
                index: 1,
                pan: pan(202)
            },
            Cue::Sample {
                bank: DEFAULT_BANK,
                index: 1,
                pan: pan(0)
            }
        ]
    );
}

#[test]
fn script_shots_keep_their_source_after_the_slot_moves_and_unbound_sounds_stay_centered() {
    let mut scene = MatchAudio::default();
    let mut sim = EngineSimulation::new();
    let (_, mut stage) = LevelRuntime::load(65857, 17, &mut sim).unwrap();
    stage.effects = vec![
        LevelEffect::Shot {
            x: 700,
            y: 120,
            direction: 1,
            slot: 10,
            flags: 0x10,
            frames: Vec::new(),
            source_x: Some(50),
        },
        LevelEffect::Sound {
            index: 2,
            slot: u8::MAX,
            bank: stage.sound_bank,
            source_x: None,
        },
    ];
    stage.music = 0;
    assert_eq!(
        scene.schedule(&sim.state, Some(&stage), None, |_, _| None),
        [
            sample(Sample::PistolFire, pan(50)),
            Cue::Sample {
                bank: stage.sound_bank,
                index: 2,
                pan: 0
            },
        ]
    );
}

#[test]
fn recovered_split_rocket_impact_and_score_sound_once_like_offline_play() -> anyhow::Result<()> {
    use bulanci_core::lockstep::{
        Authority, Command, InputFrame, MatchConfig, Predictor, RosterEntry,
    };
    use bulanci_core::{FrameInputs, Position, RoundMode, RoundRules};

    let config = MatchConfig {
        capacity: 3,
        networked: true,
        rules: RoundRules {
            mode: RoundMode::ScoreLimit,
            limit: 1,
            ..Default::default()
        },
        ..Default::default()
    };
    let roster = (0..config.capacity)
        .map(|id| RosterEntry {
            id,
            name: format!("P{id}"),
            team: id,
        })
        .collect();
    let mut host = Authority::new(config.clone(), config.simulation()?, roster)?;
    host.schedule(1, Command::Start)?;
    host.advance()?;
    let mut start = host.snapshot();
    let sim = &mut start.simulation;
    sim.player_mut(0).unwrap().pos = Position::new(100, 140);
    sim.player_mut(2).unwrap().pos = Position::new(330, 140);
    sim.give_weapon(0, Weapon::RocketLauncher);
    sim.state
        .obstacles
        .push(Position::new(265, 120).rect(17, 60));
    sim.state.events.clear();
    start.hash = start.state_hash()?;
    let mut reference = start.simulation.clone();
    let mut host = Authority::from_snapshot(start.clone())?;
    let mut peer = Predictor::new(start)?;
    const IMPACT: u64 = 20;
    const SCORE: u64 = 29;
    for (player, tick) in [(0, 2), (1, IMPACT), (2, IMPACT)] {
        let shot = InputFrame {
            player,
            tick,
            inputs: FrameInputs {
                shoot: true,
                ..Default::default()
            },
        };
        if player != 2 {
            peer.predict(shot.clone())?;
        }
        host.submit(shot)?;
    }
    let mut live = MatchAudio::default();
    live.synchronize_frame(AudioFrame::confirmed(peer.confirmed_snapshot()));
    let mut heard = Vec::new();
    let mut emit = |cue| {
        heard.push(cue);
        None
    };
    for _ in peer.tick()..SCORE {
        peer.advance()?;
        live.preview_command(peer.tick(), peer.world(), &[0, 1], &mut emit);
    }
    assert_eq!(peer.tick(), SCORE);
    assert_eq!(live.previewed.len(), 2);
    assert!(live.phase == ArenaPhase::Playing);
    let mut offline = MatchAudio::default();
    let mut expected = Vec::new();
    let mut batch = Vec::new();
    while host.tick() < SCORE {
        let frame = host.advance()?;
        let mut controls = [None; 3];
        for input in &frame.inputs {
            controls[input.player as usize] = Some(input.inputs);
        }
        reference.tick(&controls);
        assert_eq!(reference.state.events, host.world().events);
        offline.dispatch(&reference.state, None, None, |cue| {
            expected.push(cue);
            None
        });
        if matches!(frame.tick, IMPACT | SCORE) {
            let through = peer.confirmed_tick();
            assert_eq!(through + 1, frame.tick);
            peer.sync(host.sync_snapshot_since(through))?;
            let recovered = AudioFrame::confirmed(peer.confirmed_snapshot());
            live.dispatch_recovery(through, recovered, &mut emit);
            live.dispatch_recovery(frame.tick, recovered, |_| panic!("duplicate recovery"));
            live.dispatch_frame(recovered, &mut emit);
        } else {
            batch.push(frame);
            if batch.len() == 2 {
                peer.receive_batch_with(batch.drain(..).rev(), |state, _| {
                    live.dispatch_frame(AudioFrame::confirmed(state), &mut emit);
                })?;
            }
        }
    }
    assert_eq!(host.world().round.winner, Some(0));
    assert_eq!(peer.hash(), host.hash());
    assert!(live.previewed.is_empty());
    assert_eq!(expected.len(), 6);
    assert!(expected.contains(&effect(Effect::Explosion, pan(282))));
    assert!(expected.contains(&sample(Sample::StartStop, 0)));
    for cue in expected {
        let index = heard
            .iter()
            .position(|&heard| heard == cue)
            .unwrap_or_else(|| panic!("missing confirmed sound {cue:?}"));
        heard.swap_remove(index);
    }
    assert!(heard.is_empty(), "unexpected repeated sounds {heard:?}");
    Ok(())
}

#[test]
fn live_recovery_skips_corrections_and_gaps_but_plays_the_next_command_after_pause() {
    let mut scene = MatchAudio::default();
    let mut sim = EngineSimulation::new();
    sim.state.tick = 20;
    scene.synchronize(&sim.state);
    let mut heard = Vec::new();
    for (through, command_tick, world_tick) in [(30, 30, 20), (30, 34, 24), (34, 35, 25)] {
        sim.state.tick = world_tick;
        sim.state.events = vec![GameEvent::Explosion {
            pos: bulanci_core::Position::new(200, 300),
        }];
        let frame = AudioFrame {
            command_tick,
            ..AudioFrame::local(&sim.state, None, None)
        };
        scene.dispatch_recovery(through, frame, |cue| {
            heard.push(cue);
            None
        });
        scene.dispatch_frame(frame, |_| panic!("already processed recovery"));
        assert_eq!(heard.len(), usize::from(command_tick == 35));
    }
    assert_eq!(heard, [effect(Effect::Explosion, pan(250))]);
}

#[test]
fn confirmation_plays_a_remote_shot_hidden_by_the_prediction_lead_only_once() -> anyhow::Result<()>
{
    use bulanci_core::lockstep::{
        Authority, Command, InputFrame, MatchConfig, Predictor, RosterEntry,
    };
    let config = MatchConfig::default();
    let roster = (0..config.capacity)
        .map(|id| RosterEntry {
            id,
            name: format!("Player {id}"),
            team: id,
        })
        .collect();
    let mut host = Authority::new(config.clone(), config.simulation()?, roster)?;
    host.schedule(1, Command::Start)?;
    host.advance()?;
    let mut peer = Predictor::new(host.snapshot())?;
    let mut audio = MatchAudio::default();
    audio.synchronize(peer.world());
    audio.schedule(peer.world(), None, None, |_, _| None);
    let shot = |player| InputFrame {
        player,
        tick: 2,
        inputs: bulanci_core::FrameInputs {
            shoot: true,
            ..Default::default()
        },
    };
    peer.predict(shot(0))?;
    peer.advance_to(2)?;
    let mut immediate = Vec::new();
    for _ in 0..2 {
        audio.preview_fire(peer.world(), &[0], |cue| {
            immediate.push(cue);
            None
        });
    }
    assert_eq!(
        immediate,
        [sample(Sample::PistolFire, actor_pan(peer.world(), 0))]
    );
    peer.advance_to(8)?;
    host.submit(shot(0))?;
    host.submit(shot(1))?;
    peer.receive(host.advance()?)?;
    assert!(peer.rollbacks() > 0 && peer.tick() > peer.confirmed_tick());
    let latest = &peer.confirmed_snapshot().simulation.state;
    assert!(!peer
        .world()
        .events
        .iter()
        .any(|e| matches!(e, GameEvent::Fired { player: 1, .. })));
    let remote = sample(Sample::PistolFire, actor_pan(latest, 1));
    assert_eq!(audio.schedule(latest, None, None, |_, _| None), [remote]);
    assert!(audio.schedule(latest, None, None, |_, _| None).is_empty());
    assert!(audio.previewed.is_empty());
    Ok(())
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn confirmed_pause_or_end_cancels_the_rejected_shot_before_the_world_clock_moves(
) -> anyhow::Result<()> {
    use bulanci_core::lockstep::{
        Authority, Command, InputFrame, MatchConfig, Predictor, RosterEntry,
    };
    for command in [Command::PauseSlots(2), Command::End] {
        let config = MatchConfig {
            networked: true,
            ..Default::default()
        };
        let roster = (0..config.capacity)
            .map(|id| RosterEntry {
                id,
                name: format!("P{id}"),
                team: id,
            })
            .collect();
        let mut host = Authority::new(config.clone(), config.simulation()?, roster)?;
        host.schedule(1, Command::Start)?;
        host.advance()?;
        let mut peer = Predictor::new(host.snapshot())?;
        let mut scene = MatchAudio::default();
        scene.schedule(peer.world(), None, None, |_, _| None);
        let shot = |tick| InputFrame {
            player: 0,
            tick,
            inputs: bulanci_core::FrameInputs {
                shoot: true,
                ..Default::default()
            },
        };
        peer.predict(shot(2))?;
        peer.advance_to(2)?;
        let mut predicted = None;
        scene.preview_fire(peer.world(), &[0], |_| {
            let (voice, queue) = silent_voice();
            predicted = Some((voice.0.clone(), queue));
            Some(voice)
        });
        let (sink, mut queue) = predicted.unwrap();
        queue.by_ref().take(1000).for_each(drop);
        assert!(!sink.empty());
        host.schedule(2, command)?;
        peer.receive(host.advance()?)?;
        let world = &peer.confirmed_snapshot().simulation.state;
        assert_eq!(world.tick, 1);
        let cues = scene
            .schedule_frame(AudioFrame::confirmed(peer.confirmed_snapshot()), |_, _| {
                None
            });
        queue.take(1000).for_each(drop);
        assert!(sink.empty());
        assert!(scene.previewed.is_empty());
        if world.round.finished {
            assert_eq!(cues, [sample(Sample::StartStop, 0)]);
        } else {
            assert!(peer.rollbacks() > 0);
            assert_eq!(cues, [Cue::Pause]);
            host.schedule(3, Command::PauseSlots(0))?;
            host.submit(shot(3))?;
            peer.receive(host.advance()?)?;
            let world = &peer.confirmed_snapshot().simulation.state;
            assert_eq!(world.tick, 2);
            assert_eq!(
                scene.schedule_frame(AudioFrame::confirmed(peer.confirmed_snapshot()), |_, _| {
                    None
                }),
                [Cue::Resume, sample(Sample::PistolFire, actor_pan(world, 0))]
            );
        }
    }
    Ok(())
}

#[cfg(not(target_arch = "wasm32"))]
fn split_retrigger_after_lost_turn(turn_tick: u64) -> anyhow::Result<()> {
    use bulanci_core::lockstep::{
        Authority, Command, InputFrame, MatchConfig, Predictor, RosterEntry,
    };
    use bulanci_core::FrameInputs;

    let config = MatchConfig {
        capacity: 3,
        networked: true,
        ..Default::default()
    };
    let roster = (0..config.capacity)
        .map(|id| RosterEntry {
            id,
            team: id,
            name: format!("P{id}"),
        })
        .collect();
    let mut lobby = Authority::new(config.clone(), config.simulation()?, roster)?;
    lobby.schedule(1, Command::Start)?;
    lobby.advance()?;
    for (weapon, sound, delay) in [
        (Weapon::MachineGun, Effect::MachineGunFire, 5),
        (Weapon::RocketLauncher, Effect::RocketFire, 9),
    ] {
        let marker_tick = 3 + delay;
        let interrupted = turn_tick < 3;
        let restart = if interrupted { 5 } else { marker_tick };
        let mut start = lobby.snapshot();
        for id in [0, 1] {
            start.simulation.give_weapon(id, weapon);
        }
        start.hash = start.state_hash()?;
        let mut host = Authority::from_snapshot(start.clone())?;
        let mut peer = Predictor::new(start)?;
        let mut scene = MatchAudio::default();
        scene.synchronize_frame(AudioFrame::confirmed(peer.confirmed_snapshot()));
        let mut voices = Vec::new();
        let mut frames = Vec::new();
        for tick in 2..=restart + delay {
            for player in 0..3 {
                let retry = player == 0 && tick == restart;
                let turn = player == 0 && tick == turn_tick;
                let command = InputFrame {
                    tick,
                    player,
                    inputs: FrameInputs {
                        left: turn || (retry && interrupted),
                        up: retry && !interrupted,
                        shoot: retry || (player < 2 && tick == 3) || (player == 2 && tick == 5),
                        ..Default::default()
                    },
                };
                if player < 2 {
                    peer.predict(command.clone())?;
                }
                if !turn {
                    host.submit(command)?;
                }
            }
            peer.advance()?;
            scene.preview_command(tick, peer.world(), &[0, 1], |cue| {
                let (voice, queue) = silent_voice();
                voices.push((cue, voice.0.clone(), queue));
                Some(voice)
            });
            frames.push(host.advance()?);
        }
        assert_eq!(voices.len(), 2);
        let first = effect(sound, actor_pan(peer.world(), 0));
        let mut heard = Vec::new();
        peer.receive_batch_with(frames.iter().rev().cloned(), |state, _| {
            scene.dispatch_frame(AudioFrame::confirmed(state), |cue| {
                heard.push((state.tick, cue));
                None
            });
        })?;
        peer.receive_batch_with(frames, |_, _| panic!("duplicate confirmation"))?;
        assert!(peer.rollbacks() > 0);
        assert_eq!(peer.hash(), host.hash());
        assert_eq!(
            heard,
            [
                (5, sample(Sample::PistolFire, actor_pan(host.world(), 2))),
                (
                    if interrupted {
                        restart + delay
                    } else {
                        marker_tick
                    },
                    effect(sound, actor_pan(host.world(), 0))
                )
            ]
        );
        assert!(scene.previewed.is_empty());
        for (cue, sink, queue) in voices {
            queue.take(1000).for_each(drop);
            assert_eq!(sink.empty(), interrupted && cue == first);
        }
    }
    Ok(())
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn a_retrigger_cancels_the_replaced_preview_without_muting_the_new_shot() -> anyhow::Result<()> {
    split_retrigger_after_lost_turn(2)
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn a_retrigger_on_the_marker_tick_cannot_claim_the_preceding_shot() -> anyhow::Result<()> {
    split_retrigger_after_lost_turn(5)
}

#[test]
fn a_retrigger_during_a_launch_is_idempotent_when_the_command_is_predicted_twice() {
    let mut scene = MatchAudio::default();
    let mut sim = EngineSimulation::new();
    sim.add_player(0, 0, 200, 300);
    sim.give_weapon(0, Weapon::MachineGun);
    let mut heard = Vec::new();
    for tick in 1..=11 {
        sim.tick(&[Some(bulanci_core::FrameInputs {
            shoot: matches!(tick, 1 | 6),
            up: tick == 6,
            ..Default::default()
        })]);
        for _ in 0..2 {
            scene.preview_command(tick, &sim.state, &[0], |_| {
                heard.push(tick);
                None
            });
        }
    }
    assert_eq!(heard, [6, 11]);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn confirmed_death_stops_only_the_interrupted_split_launch_before_its_marker() -> anyhow::Result<()>
{
    use bulanci_core::lockstep::{
        Authority, Command, InputFrame, MatchConfig, Predictor, RosterEntry,
    };
    use bulanci_core::{FrameInputs, Position};

    let config = MatchConfig {
        capacity: 3,
        networked: true,
        ..Default::default()
    };
    let roster = (0..config.capacity)
        .map(|id| RosterEntry {
            id,
            team: id,
            name: format!("P{id}"),
        })
        .collect();
    let mut host = Authority::new(config.clone(), config.simulation()?, roster)?;
    host.schedule(1, Command::Start)?;
    host.advance()?;
    let mut start = host.snapshot();
    start.simulation.player_mut(2).unwrap().pos = Position::new(100, 171);
    let shot = |tick, player| InputFrame {
        tick,
        player,
        inputs: FrameInputs {
            shoot: true,
            ..Default::default()
        },
    };
    for weapon in [Weapon::RocketLauncher, Weapon::MachineGun] {
        for id in [0, 1] {
            start.simulation.give_weapon(id, weapon);
        }
        start.hash = start.state_hash()?;
        for early_confirmation in [true, false] {
            let mut host = Authority::from_snapshot(start.clone())?;
            let mut peer = Predictor::new(start.clone())?;
            let mut scene = MatchAudio::default();
            scene.synchronize_frame(AudioFrame::confirmed(&start));
            for id in [0, 1] {
                peer.predict(shot(2, id))?;
                host.submit(shot(2, id))?;
            }
            host.submit(shot(3, 2))?;
            let mut voices = Vec::new();
            let mut confirmed = Vec::new();
            let mut confirm =
                |scene: &mut MatchAudio, peer: &mut Predictor| -> anyhow::Result<()> {
                    peer.receive(host.advance()?)?;
                    let frame = AudioFrame::confirmed(peer.confirmed_snapshot());
                    confirmed.extend(scene.schedule_frame(frame, |_, _| None));
                    Ok(())
                };
            while peer.tick() < 12 {
                peer.advance()?;
                scene.preview_command(peer.tick(), peer.world(), &[0, 1], |cue| {
                    let (voice, queue) = silent_voice();
                    voices.push((cue, voice.0.clone(), queue));
                    Some(voice)
                });
                if early_confirmation && peer.tick() == 2 {
                    confirm(&mut scene, &mut peer)?;
                }
            }
            assert_eq!(voices.len(), 2);
            let sound = if weapon == Weapon::RocketLauncher {
                Effect::RocketFire
            } else {
                Effect::MachineGunFire
            };
            let interrupted = effect(sound, actor_pan(peer.world(), 0));
            let surviving = effect(sound, actor_pan(peer.world(), 1));
            assert!(voices.iter().any(|(cue, _, _)| *cue == interrupted));
            assert!(voices.iter().any(|(cue, _, _)| *cue == surviving));
            while peer.confirmed_tick() < 6 {
                confirm(&mut scene, &mut peer)?;
            }
            let world = &peer.confirmed_snapshot().simulation.state;
            assert!(!actor(world, 0).unwrap().is_alive);
            assert!(world.bullets.is_empty());
            let remote = sample(Sample::PistolFire, actor_pan(world, 2));
            for (cue, sink, queue) in &mut voices {
                queue.by_ref().take(1000).for_each(drop);
                assert_eq!(sink.empty(), *cue == interrupted);
            }
            while peer.confirmed_tick() < 12 {
                confirm(&mut scene, &mut peer)?;
            }
            assert!(scene.previewed.is_empty());
            assert_eq!(peer.world().bullets.len(), 1);
            assert_eq!(peer.world().bullets[0].owner_id, 1);
            assert_eq!(confirmed, [remote]);
        }
    }
    Ok(())
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn late_pause_reconciles_split_shots_and_burst_markers_by_trigger() -> anyhow::Result<()> {
    use bulanci_core::lockstep::{
        Authority, Command, InputFrame, MatchConfig, Predictor, RosterEntry,
    };
    let config = MatchConfig {
        capacity: 3,
        networked: true,
        ..Default::default()
    };
    let roster = (0..config.capacity)
        .map(|id| RosterEntry {
            id,
            team: id,
            name: format!("P{id}"),
        })
        .collect();
    let mut host = Authority::new(config.clone(), config.simulation()?, roster)?;
    host.schedule(1, Command::Start)?;
    host.advance()?;
    let mut initial = host.snapshot();
    initial.simulation.give_weapon(1, Weapon::MachineGun);
    initial.hash = initial.state_hash()?;
    let trigger = 12;
    for (pause, resync) in [
        (3, false),
        (trigger, false),
        (trigger + 1, false),
        (trigger + 9, false),
        (3, true),
    ] {
        let resume = pause + 3;
        let mut host = Authority::from_snapshot(initial.clone())?;
        let mut peer = Predictor::new(initial.clone())?;
        let mut scene = MatchAudio::default();
        scene.synchronize_frame(AudioFrame::confirmed(&initial));
        host.schedule(pause, Command::PauseSlots(1))?;
        host.schedule(resume, Command::PauseSlots(0))?;
        let locals: &[u8] = if resync { &[1] } else { &[1, 2] };
        for &player in locals {
            let shot = |tick| InputFrame {
                tick,
                player,
                inputs: bulanci_core::FrameInputs {
                    shoot: true,
                    ..Default::default()
                },
            };
            peer.predict(shot(trigger))?;
            host.submit(shot(trigger))?;
            if pause == trigger {
                host.submit(shot(resume))?;
            }
        }
        let mut previews = Vec::new();
        let mut voices = Vec::new();
        while peer.tick() < trigger + 42 {
            peer.advance()?;
            scene.preview_command(peer.tick(), peer.world(), locals, |cue| {
                previews.push(cue);
                let (voice, queue) = silent_voice();
                voices.push((voice.0.clone(), queue));
                Some(voice)
            });
        }
        assert_eq!(previews.len(), 3 + locals.len());
        let mut heard = Vec::new();
        while host.tick() < trigger + 42 {
            if resync && host.tick() + 1 == trigger {
                host.advance()?;
                host.advance()?;
                peer.sync(host.sync_snapshot())?;
                scene.synchronize_frame(AudioFrame::confirmed(peer.confirmed_snapshot()));
                assert_eq!(scene.previewed.len(), 4);
                continue;
            }
            let command = host.advance()?;
            peer.receive(command.clone())?;
            peer.receive(command)?;
            let frame = AudioFrame::confirmed(peer.confirmed_snapshot());
            heard.extend(scene.schedule_frame(frame, |_, _| None));
            assert!(scene.schedule_frame(frame, |_, _| None).is_empty());
        }
        assert!(peer.rollbacks() > 0);
        assert!(scene.previewed.is_empty() && scene.triggers.is_empty());
        let mut expected = vec![Cue::Pause, Cue::Resume];
        if pause == trigger {
            expected.extend(previews);
        }
        assert_eq!(heard, expected, "pause at command {pause}");
        for (sink, queue) in voices {
            queue.take(1000).for_each(drop);
            assert_eq!(sink.empty(), pause == trigger);
        }
    }
    Ok(())
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn forward_resync_keeps_both_local_shots_playing_without_echoing_on_confirmation(
) -> anyhow::Result<()> {
    use bulanci_core::lockstep::{
        Authority, Command, InputFrame, MatchConfig, Predictor, RosterEntry,
    };
    let config = MatchConfig {
        capacity: 3,
        networked: true,
        ..Default::default()
    };
    let roster = (0..config.capacity)
        .map(|id| RosterEntry {
            id,
            name: format!("P{id}"),
            team: id,
        })
        .collect();
    let mut host = Authority::new(config.clone(), config.simulation()?, roster)?;
    host.schedule(1, Command::Start)?;
    host.advance()?;
    let mut peer = Predictor::new(host.snapshot())?;
    let mut scene = MatchAudio::default();
    scene.synchronize(peer.world());
    scene.schedule(peer.world(), None, None, |_, _| None);
    let tick = 36;
    for player in 0..3 {
        let input = InputFrame {
            player,
            tick,
            inputs: bulanci_core::FrameInputs {
                shoot: true,
                ..Default::default()
            },
        };
        host.submit(input.clone())?;
        if player != 0 {
            peer.predict(input)?;
        }
    }
    peer.advance_to(tick)?;
    let mut voices = Vec::new();
    scene.preview_fire(peer.world(), &[1, 2], |_| {
        let (voice, queue) = silent_voice();
        voices.push((voice.0.clone(), queue));
        Some(voice)
    });
    assert_eq!(voices.len(), 2);
    while host.tick() < tick - 1 {
        host.advance()?;
    }
    peer.sync(host.sync_snapshot())?;
    scene.synchronize(&peer.confirmed_snapshot().simulation.state);
    scene.preview_fire(peer.world(), &[1, 2], |_| panic!("duplicate local shot"));
    peer.receive(host.advance()?)?;
    let world = &peer.confirmed_snapshot().simulation.state;
    assert_eq!(
        scene.schedule(world, None, None, |_, _| None),
        [sample(Sample::PistolFire, actor_pan(world, 0))]
    );
    assert!(scene.previewed.is_empty());
    for (sink, queue) in voices {
        queue.take(1000).for_each(drop);
        assert!(!sink.empty());
    }
    Ok(())
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn forward_snapshots_let_confirmed_split_bursts_finish_without_an_echo() {
    let mut scene = MatchAudio::default();
    let mut sim = EngineSimulation::new();
    for player in 0..3 {
        sim.add_player(player, player, 100 + i32::from(player) * 240, 100);
    }
    let world = &mut sim.state;
    world.tick = 20;
    scene.synchronize(world);
    let mut voices = Vec::new();
    let mut play = |cue| {
        let (voice, queue) = silent_voice();
        voices.push((cue, voice.0.clone(), queue));
        Some(voice)
    };
    let mut confirmations = Vec::new();
    let mut expected = Vec::new();
    let mut remote = Vec::new();
    for marker in 0..4 {
        world.tick += 1;
        world.events.clear();
        let sound = if marker < 3 {
            Effect::MachineGunFire
        } else {
            Effect::MachineGunEnd
        };
        for player in 0..2 {
            world.events.push(GameEvent::WeaponMarker {
                player,
                weapon: Weapon::MachineGun,
                marker,
            });
        }
        remote.push(effect(sound, actor_pan(world, 0)));
        expected.push(effect(sound, actor_pan(world, 1)));
        if marker == 1 {
            world.events.push(GameEvent::WeaponMarker {
                player: 2,
                weapon: Weapon::RocketLauncher,
                marker: 0,
            });
            expected.push(effect(Effect::RocketFire, actor_pan(world, 2)));
        }
        scene.preview_fire(world, &[1, 2], &mut play);
        confirmations.push(world.clone());
    }
    for frame in &confirmations {
        scene.preview_fire(frame, &[1, 2], |_| panic!("duplicate prediction"));
        scene.dispatch(frame, None, None, &mut play);
        scene.dispatch(frame, None, None, |_| panic!("duplicate confirmation"));
    }
    assert!(scene.previewed.is_empty());
    expected.extend(remote);
    assert!(voices.iter().map(|(cue, _, _)| *cue).eq(expected));
    world.events.clear();
    world.tick += 1;
    scene.synchronize(world);
    for (_, sink, queue) in &mut voices {
        queue.by_ref().take(1000).for_each(drop);
        assert!(!sink.empty());
    }
    world.tick = 0;
    scene.synchronize(world);
    for (_, sink, queue) in voices {
        queue.take(1000).for_each(drop);
        assert!(sink.empty());
    }
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn snapshot_at_the_shot_tick_finishes_only_the_confirmed_voice() {
    let mut scene = MatchAudio::default();
    let mut sim = EngineSimulation::new();
    sim.add_player(0, 0, 100, 100);
    sim.add_player(1, 1, 500, 300);
    sim.state.tick = 10;
    scene.synchronize(&sim.state);
    sim.state.tick += 1;
    sim.fire_bullet(0);
    let mut predicted = sim.clone();
    predicted.fire_bullet(1);
    let mut voices = Vec::new();
    scene.preview_fire(&predicted.state, &[0, 1], |_| {
        let (voice, queue) = silent_voice();
        voices.push((voice.0.clone(), queue));
        Some(voice)
    });
    assert_eq!(voices.len(), 2);
    scene.synchronize(&sim.state);
    assert!(scene.previewed.is_empty());
    assert!(scene
        .schedule(&sim.state, None, None, |_, _| None)
        .is_empty());
    for (index, (sink, queue)) in voices.into_iter().enumerate() {
        queue.take(1000).for_each(drop);
        assert_eq!(sink.empty(), index == 1);
    }
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn new_round_and_replay_seek_can_play_the_same_shot_again() {
    let audio = AudioManager::with_output(crate::audio::output::Output::idle());
    let mut sim = EngineSimulation::new();
    sim.add_player(0, 0, 100, 100);
    let start = sim.state.clone();
    sim.state.tick = 20;
    sim.fire_bullet(0);
    for replay in [false, true] {
        let mut scene = MatchAudio::default();
        scene.synchronize(&WorldState {
            tick: 10,
            ..start.clone()
        });
        scene.preview_fire(&sim.state, &[0], |_| None);
        assert_eq!(scene.previewed.len(), 1);
        if replay {
            scene.set_replay_transport(&audio, false, true);
        } else {
            scene.synchronize(&start);
        }
        assert!(scene.previewed.is_empty());
        assert_eq!(
            scene.schedule(&sim.state, None, None, |_, _| None),
            [sample(Sample::PistolFire, actor_pan(&sim.state, 0))]
        );
    }
}

#[test]
fn empty_pistols_click_on_local_prediction_and_remote_confirmation_once() {
    let mut scene = MatchAudio::default();
    let mut sim = EngineSimulation::new();
    sim.state.tick = 100;
    for player in 0..2 {
        sim.add_player(player, player, 110 + 500 * i32::from(player), 110);
        sim.player_mut(player).unwrap().ammo[Weapon::Pistol as usize] = 0;
    }
    scene.synchronize(&sim.state);
    sim.state.tick += 1;
    sim.fire_bullet(0);
    sim.fire_bullet(1);
    let mut heard = Vec::new();
    for _ in 0..2 {
        scene.preview_fire(&sim.state, &[0], |cue| {
            heard.push(cue);
            None
        });
    }
    let click = |player| sample(Sample::PistolEmpty, actor_pan(&sim.state, player));
    assert_eq!(heard, [click(0)]);
    assert_eq!(
        scene.schedule(&sim.state, None, None, |_, _| None),
        [click(1)]
    );
    assert!(scene
        .schedule(&sim.state, None, None, |_, _| None)
        .is_empty());
    let mut replay = MatchAudio::default();
    assert_eq!(
        replay.schedule(&sim.state, None, None, |_, _| None),
        [click(0), click(1)]
    );
}

#[test]
fn split_fire_preview_does_not_close_the_match_or_announce_a_predicted_death() {
    let mut scene = MatchAudio::default();
    let mut sim = EngineSimulation::new();
    for player in 0..3 {
        sim.add_player(player, player, 100 + 240 * player as i32, 100);
    }
    let world = &mut sim.state;
    world.tick = 99;
    scene.synchronize(world);
    world.tick += 1;
    world.round.finished = true;
    world.events = vec![
        GameEvent::WeaponMarker {
            player: 0,
            weapon: Weapon::MachineGun,
            marker: 1,
        },
        GameEvent::WeaponMarker {
            player: 1,
            weapon: Weapon::RocketLauncher,
            marker: 0,
        },
        GameEvent::Fired {
            player: 2,
            weapon: Weapon::Pistol,
        },
        GameEvent::Death {
            victim: 1,
            attacker: 2,
            flags: 0,
            weapon: Some(Weapon::Pistol),
        },
    ];
    let mut heard = Vec::new();
    scene.preview_fire(world, &[0, 1], |cue| {
        heard.push(cue);
        None
    });
    assert_eq!(
        heard,
        [
            effect(Effect::MachineGunFire, actor_pan(world, 0)),
            effect(Effect::RocketFire, actor_pan(world, 1))
        ]
    );
    assert!(scene.phase == ArenaPhase::Playing && scene.speech.is_empty());
    world.round.finished = false;
    world.events.truncate(1);
    assert!(scene.schedule(world, None, None, |_, _| None).is_empty());
    assert!(scene.previewed.is_empty());
    world.tick += 1;
    assert_eq!(scene.schedule(world, None, None, |_, _| None), [heard[0]]);
}
