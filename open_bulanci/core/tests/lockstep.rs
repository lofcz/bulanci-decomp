use anyhow::Result;
use bulanci_core::engine::{EngineSimulation, TICK_RATE};
use bulanci_core::levels::{LevelRole, LevelSource};
use bulanci_core::lockstep::{
    Authority, Command, InputFrame, MatchConfig, Phase, Predictor, RosterEntry, Snapshot,
    HISTORY_TICKS, MAX_INPUT_LEAD, MAX_PLAYERS, MAX_PREDICTION, PROTOCOL_VERSION, RECOVERY_TICKS,
    SIMULATION_ID,
};
use bulanci_core::replay::Replay;
use bulanci_core::{FrameInputs, GameEvent, RoundMode, RoundRules, Weapon, WeaponMode};

#[test]
fn binary_inputs_round_trip_every_combination_in_one_byte() -> Result<()> {
    for buttons in 0u8..64 {
        let frame = InputFrame {
            tick: 1,
            player: 3,
            inputs: FrameInputs {
                up: buttons & 1 != 0,
                down: buttons & 2 != 0,
                left: buttons & 4 != 0,
                right: buttons & 8 != 0,
                shoot: buttons & 16 != 0,
                next_weapon: buttons & 32 != 0,
            },
        };
        let encoded = postcard::to_allocvec(&frame)?;
        assert_eq!(encoded, [1, 3, buttons]);
        assert_eq!(postcard::from_bytes::<InputFrame>(&encoded)?, frame);
        let text = serde_json::to_value(&frame)?;
        assert_eq!(text["inputs"]["shoot"], frame.inputs.shoot);
        assert_eq!(serde_json::from_value::<InputFrame>(text)?, frame);
    }
    for invalid in 64u8..=u8::MAX {
        assert!(postcard::from_bytes::<InputFrame>(&[1, 3, invalid]).is_err());
    }
    Ok(())
}

fn roster() -> Vec<RosterEntry> {
    vec![
        RosterEntry {
            id: 1,
            name: "Modrý".into(),
            team: 5,
        },
        RosterEntry {
            id: 0,
            name: "Zelený".into(),
            team: 2,
        },
    ]
}

fn room(config: MatchConfig) -> Result<Authority> {
    let simulation = config.simulation()?;
    Authority::new(config, simulation, roster())
}

fn controls(tick: u64, player: u8) -> InputFrame {
    let segment = (tick / 14 + u64::from(player) * 2) % 4;
    InputFrame {
        tick,
        player,
        inputs: FrameInputs {
            right: segment == 0,
            down: segment == 1,
            left: segment == 2,
            up: segment == 3,
            shoot: tick % 13 < 4,
            next_weapon: tick % 37 == 0,
        },
    }
}

#[test]
fn confirmed_hits_end_score_and_death_limited_rounds_on_the_same_tick_as_replay() -> Result<()> {
    for mode in [RoundMode::ScoreLimit, RoundMode::DeathLimit] {
        let mut host = room(MatchConfig {
            rules: RoundRules {
                mode,
                limit: 1,
                ..RoundRules::default()
            },
            ..MatchConfig::default()
        })?;
        let mut peer = Predictor::new(host.snapshot())?;
        let mut replay = Replay::new(host.snapshot());
        host.schedule(1, Command::Start)?;
        host.submit(InputFrame {
            tick: 2,
            player: 0,
            inputs: FrameInputs {
                shoot: true,
                ..FrameInputs::default()
            },
        })?;
        while host.phase() != Phase::Ended && host.tick() < TICK_RATE {
            peer.advance()?;
            peer.receive(host.advance()?)?;
            replay.record_confirmed(&peer)?;
        }
        assert_eq!(host.phase(), Phase::Ended);
        assert_eq!(host.world().round.winner, Some(0));
        assert_eq!(host.simulation().player(0).unwrap().kills, 1);
        assert_eq!(host.simulation().player(1).unwrap().deaths, 1);
        assert_eq!(host.snapshot(), peer.snapshot());
        assert_eq!(host.snapshot(), replay.verify()?);
        let encoded = host.snapshot().encode()?;
        assert_eq!(host.snapshot(), Snapshot::decode(&encoded)?);
    }
    Ok(())
}

#[test]
fn departing_holder_returns_the_shared_shotgun_on_peers_and_in_replays() -> Result<()> {
    let mut host = room(MatchConfig {
        capacity: 3,
        seed: 2689,
        rules: RoundRules {
            weapon_mode: WeaponMode::BasicWeapons,
            ..RoundRules::default()
        },
        ..MatchConfig::default()
    })?;
    let mut peer = Predictor::new(host.snapshot())?;
    let mut replay = Replay::new(host.snapshot());
    host.schedule(
        1,
        Command::Join(RosterEntry {
            id: 2,
            name: "Třetí".into(),
            team: 3,
        }),
    )?;
    host.schedule(1, Command::Start)?;
    for tick in 1..=4 {
        if tick == 4 {
            let holder = host.simulation().player(0).unwrap();
            assert!(holder.holds_shotgun);
            assert_eq!(holder.weapon, Weapon::Pistol);
            assert!(host.world().pickups.is_empty());
            host.schedule(tick, Command::Leave(0))?;
        } else {
            host.submit(InputFrame {
                tick,
                player: 0,
                inputs: FrameInputs {
                    left: tick == 2,
                    next_weapon: tick == 3,
                    ..FrameInputs::default()
                },
            })?;
        }
        peer.receive(host.advance()?)?;
        replay.record_confirmed(&peer)?;
    }
    assert_eq!(host.phase(), Phase::Playing);
    assert_eq!(host.world().pickups.len(), 1);
    assert_eq!(host.world().pickups[0].weapon, Weapon::Shotgun);
    assert_eq!(host.world().pickups[0].slot, 100);
    assert_eq!(host.snapshot(), peer.snapshot());
    assert_eq!(host.snapshot(), replay.verify()?);
    Ok(())
}

#[test]
fn countdown_ages_the_training_bonus_but_freezes_inputs_and_gameplay() -> Result<()> {
    let config = MatchConfig {
        countdown: true,
        rules: RoundRules {
            training: true,
            ..Default::default()
        },
        ..MatchConfig::for_map(65855)?
    };
    let minute: std::time::Duration = (0..60 * TICK_RATE)
        .map(|tick| config.tick_duration_after(tick))
        .sum();
    assert_eq!(minute, std::time::Duration::from_secs(60));
    let mut host = room(config)?;
    let mut peer = Predictor::new(host.snapshot())?;
    let mut replay = Replay::new(host.snapshot());
    host.schedule(1, Command::Start)?;
    let pause = 32;
    let resume = 40;
    let frozen = resume - pause + 1;
    host.schedule(pause, Command::Pause(true))?;
    host.schedule(resume, Command::Pause(false))?;
    let mut initial_level = None;
    for tick in 1..=5 * TICK_RATE + frozen {
        host.submit(controls(tick, 0))?;
        peer.advance()?;
        let frame = host.advance()?;
        peer.receive(frame.clone())?;
        replay.record(frame)?;
        let paused = tick.saturating_sub(pause - 1).min(frozen);
        let expected = ((tick - paused - 1) / TICK_RATE) as u8;
        assert_eq!(host.countdown(), Some(expected));
        assert_eq!(peer.countdown(), host.countdown());
        assert_eq!(host.world().tick, 0);
        assert_eq!(
            host.world().players[0].previous_input,
            FrameInputs::default()
        );
        assert_eq!(
            host.level().unwrap(),
            initial_level.get_or_insert_with(|| host.level().unwrap().clone())
        );
        if tick == 34 {
            peer.sync(Snapshot::decode(&host.snapshot().encode()?)?)?;
        }
    }
    let start = host.advance()?;
    peer.receive(start.clone())?;
    replay.record(start)?;
    assert_eq!(host.countdown(), None);
    assert_eq!(host.world().tick, 1);
    assert_eq!(host.world().round.next_bonus_ms, 20_000);
    assert_eq!(host.snapshot(), peer.snapshot());
    let mut player = replay.into_player()?;
    player.seek(5 * TICK_RATE + frozen)?;
    assert_eq!(player.snapshot().countdown(), Some(4));
    player.advance()?;
    assert_eq!(*player.snapshot(), host.snapshot());
    Ok(())
}

#[test]
fn countdown_ages_running_level_timers_across_pause_recovery_and_replay() -> Result<()> {
    let mut host = room(MatchConfig {
        countdown: true,
        networked: true,
        seed: 1024,
        ..MatchConfig::for_map(65858)?
    })?;
    let mut peer = Predictor::new(host.snapshot())?;
    let mut replay = Replay::new(host.snapshot());
    host.schedule(1, Command::Start)?;
    host.schedule(32, Command::Pause(true))?;
    host.schedule(40, Command::Pause(false))?;
    let go = 1 + 5 * TICK_RATE + 8;
    let first_animation = go + TICK_RATE - 1;
    for tick in 1..=first_animation + 6 {
        let frame = host.advance()?;
        peer.receive(frame.clone())?;
        replay.record(frame)?;
        if tick == 34 || tick == go + 10 {
            peer.sync(Snapshot::decode(&host.snapshot().encode()?)?)?;
        }
        let level = host.level().unwrap();
        let timer = level.timers[0].as_ref().unwrap();
        assert_eq!(timer.delay_ms, 6000);
        assert_eq!(
            timer.next_fire_ms(),
            if tick < first_animation { 1000 } else { 7000 }
        );
        assert_eq!(
            level.view_at_slot(6).unwrap().playing,
            tick >= first_animation
        );
        assert_eq!(peer.snapshot(), host.snapshot());
    }
    assert_eq!(host.level().unwrap().view_at_slot(6).unwrap().frame, 1);
    let mut playback = replay.into_player()?;
    playback.seek(first_animation - 1)?;
    assert!(
        !playback
            .snapshot()
            .level
            .as_ref()
            .unwrap()
            .view_at_slot(6)
            .unwrap()
            .playing
    );
    playback.seek(host.tick())?;
    assert_eq!(*playback.snapshot(), host.snapshot());
    Ok(())
}

#[test]
fn delayed_local_fire_is_visible_immediately_and_retracted_if_the_packet_is_lost() -> Result<()> {
    let mut host = room(MatchConfig {
        input_delay: 17,
        networked: true,
        ..MatchConfig::default()
    })?;
    let mut peer = Predictor::new(host.snapshot())?;
    let mut recording = Replay::new(host.snapshot());
    host.schedule(1, Command::Start)?;
    peer.receive(host.advance()?)?;
    let tick = peer.next_input_tick();
    assert_eq!(tick, 18);
    for player in 0..2 {
        let frame = InputFrame {
            tick,
            player,
            inputs: FrameInputs {
                shoot: true,
                ..FrameInputs::default()
            },
        };
        if player == 0 {
            host.submit(frame.clone())?;
        }
        peer.predict(frame)?;
    }
    peer.advance_to(tick)?;
    assert_eq!(peer.tick(), tick);
    assert_eq!(peer.next_input_tick(), tick + 1);
    let shooters = |events: &[GameEvent]| {
        events
            .iter()
            .filter_map(|event| match event {
                GameEvent::Fired { player, .. } => Some(*player),
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(shooters(&peer.world().events), vec![0, 1]);
    recording.record_confirmed(&peer)?;
    assert_eq!(recording.last_tick(), 1);
    while host.tick() < tick {
        peer.receive(host.advance()?)?;
    }
    assert_eq!(peer.snapshot(), host.snapshot());
    assert_eq!(shooters(&peer.world().events), vec![0]);
    recording.record_confirmed(&peer)?;
    assert_eq!(recording.verify()?, host.snapshot());
    peer.advance_to(u64::MAX)?;
    assert!(peer.tick() - peer.confirmed_tick() < MAX_PREDICTION);
    for _ in 0..MAX_PREDICTION {
        peer.advance_to(u64::MAX)?;
    }
    assert_eq!(peer.tick() - peer.confirmed_tick(), MAX_PREDICTION);
    Ok(())
}

#[test]
fn held_input_bridges_survive_an_earlier_correction_without_replaying_each_tick() -> Result<()> {
    let mut host = room(MatchConfig::default())?;
    host.schedule(1, Command::Start)?;
    host.advance()?;
    let mut peer = Predictor::new(host.snapshot())?;
    let mut replay = Replay::new(host.snapshot());
    let walk = |tick, right| InputFrame {
        tick,
        player: 0,
        inputs: FrameInputs {
            right,
            ..Default::default()
        },
    };
    peer.predict(walk(2, true))?;
    peer.predict(walk(17, false))?;
    peer.advance_to(24)?;
    let projected = peer.snapshot();
    for tick in (3..17).rev() {
        peer.predict(walk(tick, true))?;
        host.submit(walk(tick, true))?;
    }
    assert_eq!(peer.snapshot(), projected);
    assert_eq!(peer.rollbacks(), 0);

    let turn = InputFrame {
        tick: 10,
        player: 1,
        inputs: FrameInputs {
            down: true,
            ..Default::default()
        },
    };
    peer.predict(turn.clone())?;
    peer.predict(turn.clone())?;
    assert_eq!(peer.rollbacks(), 1);
    for tick in 10..=24 {
        host.submit(InputFrame {
            tick,
            ..turn.clone()
        })?;
    }

    peer.receive(host.advance()?)?;
    assert_eq!(peer.rollbacks(), 2);
    let corrected = peer.snapshot();
    while host.tick() < corrected.tick {
        peer.receive(host.advance()?)?;
    }
    assert_eq!(peer.rollbacks(), 2);
    assert_eq!(host.snapshot(), corrected);
    assert_eq!(peer.snapshot(), corrected);
    replay.record_confirmed(&peer)?;
    assert_eq!(replay.verify()?, corrected);
    Ok(())
}

#[test]
fn matching_snapshots_retire_only_acknowledged_predicted_scores() -> Result<()> {
    let mut host = room(MatchConfig::default())?;
    host.schedule(1, Command::Start)?;
    host.advance()?;
    let mut peer = Predictor::new(host.snapshot())?;
    let mut replay = Replay::new(host.snapshot());
    let shot = InputFrame {
        tick: 2,
        player: 0,
        inputs: FrameInputs {
            shoot: true,
            ..Default::default()
        },
    };
    peer.predict(shot.clone())?;
    peer.predict(InputFrame {
        tick: 3,
        player: 0,
        inputs: FrameInputs::default(),
    })?;
    peer.advance_to(72)?;
    let projected = peer.snapshot();
    assert_eq!(peer.predicted_scores().count(), 1);
    host.submit(shot)?;
    host.advance()?;
    peer.sync(host.snapshot())?;
    peer.sync(host.sync_snapshot())?;
    assert_eq!(peer.rollbacks(), 0);
    assert_eq!(peer.predicted_scores().count(), 1);
    assert_eq!(peer.snapshot(), projected);
    assert_eq!(replay.record_confirmed(&peer)?, 1);
    while host.tick() < TICK_RATE {
        host.advance()?;
    }
    peer.sync(host.sync_snapshot_since(2))?;
    assert_eq!(peer.predicted_scores().count(), 0);
    assert_eq!(peer.snapshot(), projected);
    while host.tick() < projected.tick {
        peer.receive(host.advance()?)?;
    }
    assert_eq!(peer.rollbacks(), 0);
    assert_eq!(host.snapshot(), projected);
    replay.record_confirmed(&peer)?;
    assert_eq!(replay.verify()?, projected);
    Ok(())
}

#[test]
fn network_control_gaps_preserve_shared_buttons_only_within_the_backup_window() -> Result<()> {
    use bulanci_core::transport::INPUT_BACKUP_TICKS;
    for (networked, gap, continuous) in [
        (true, 1, true),
        (true, INPUT_BACKUP_TICKS, true),
        (true, INPUT_BACKUP_TICKS + 1, false),
        (false, 1, false),
    ] {
        let mut host = room(MatchConfig {
            networked,
            ..Default::default()
        })?;
        host.schedule(1, Command::Start)?;
        host.advance()?;
        let resume = 3 + gap;
        for player in 0..2 {
            for tick in [resume, 2] {
                host.submit(InputFrame {
                    player,
                    tick,
                    inputs: FrameInputs {
                        down: true,
                        left: tick == 2,
                        shoot: tick == resume,
                        ..Default::default()
                    },
                })?;
            }
        }
        host.submit(InputFrame {
            player: 1,
            tick: 3,
            inputs: FrameInputs::default(),
        })?;
        host.advance()?;
        for _ in 0..gap {
            let frame = host.advance()?;
            assert_eq!(
                frame.inputs[0].inputs,
                FrameInputs {
                    down: continuous,
                    ..Default::default()
                }
            );
            assert_eq!(frame.inputs[1].inputs, FrameInputs::default());
        }
        let frame = host.advance()?;
        assert_eq!(frame.tick, resume);
        assert!(frame.inputs.iter().all(|input| input.inputs.shoot));
    }
    Ok(())
}

#[test]
fn contiguous_remote_changes_replay_the_prediction_only_after_the_batch() -> Result<()> {
    let mut host = room(MatchConfig {
        networked: true,
        ..Default::default()
    })?;
    host.schedule(1, Command::Start)?;
    host.advance()?;
    let mut individual = Predictor::new(host.snapshot())?;
    let mut batch = Predictor::new(host.snapshot())?;
    let mut recording = Replay::new(host.snapshot());
    for action in [
        controls(24, 0),
        InputFrame {
            tick: 25,
            player: 0,
            inputs: FrameInputs::default(),
        },
    ] {
        host.submit(action.clone())?;
        individual.predict(action.clone())?;
        batch.predict(action)?;
    }
    let target = host.tick() + 36;
    individual.advance_to(target)?;
    batch.advance_to(target)?;
    let mut frames = Vec::new();
    let mut expected = Vec::new();
    for tick in 2..=9 {
        host.submit(InputFrame {
            player: 1,
            tick,
            inputs: FrameInputs {
                right: tick % 2 == 0,
                ..Default::default()
            },
        })?;
        let frame = host.advance()?;
        individual.receive(frame.clone())?;
        expected.push((frame.tick, frame.hash));
        frames.push(frame);
    }
    let mut seen = Vec::new();
    batch.receive_batch_with(frames, |state, frame| {
        assert_eq!(frame.tick, state.tick);
        seen.push((state.tick, state.hash));
    })?;
    assert_eq!(seen, expected);
    assert_eq!(individual.rollbacks(), 8);
    assert_eq!(batch.rollbacks(), 1);
    assert_eq!(batch.tick(), target);
    assert_eq!(batch.snapshot(), individual.snapshot());
    assert_eq!(batch.confirmed_snapshot(), &host.snapshot());
    let projected = batch.snapshot();
    while host.tick() < target {
        batch.receive(host.advance()?)?;
    }
    assert_eq!(batch.rollbacks(), 1);
    assert_eq!(projected, host.snapshot());
    recording.record_confirmed(&batch)?;
    assert_eq!(recording.verify()?, projected);
    Ok(())
}

#[test]
fn rewinding_checks_each_confirmation_and_hashes_early_predicted_wins() -> Result<()> {
    let mut host = room(MatchConfig {
        networked: true,
        rules: RoundRules {
            mode: RoundMode::ScoreLimit,
            limit: 1,
            ..Default::default()
        },
        ..Default::default()
    })?;
    host.schedule(1, Command::Start)?;
    host.advance()?;
    let mut peer = Predictor::new(host.snapshot())?;
    peer.advance_to(TICK_RATE)?;
    let held = |tick| InputFrame {
        tick,
        player: 0,
        inputs: FrameInputs {
            shoot: true,
            ..Default::default()
        },
    };
    host.submit(held(2))?;
    peer.receive(host.advance()?)?;
    let mut reference = Predictor::new(host.snapshot())?;
    reference.advance_to(TICK_RATE)?;
    assert_eq!(peer.rollbacks(), 1);
    assert_eq!(peer.phase(), Phase::Ended);
    assert!(peer.tick() < TICK_RATE);
    assert_eq!(peer.snapshot(), reference.snapshot());
    assert_eq!(peer.hash(), peer.snapshot().state_hash()?);

    host.submit(held(3))?;
    let frame = host.advance()?;
    let mut corrupt = frame.clone();
    corrupt.hash[0] ^= 1;
    assert!(peer.receive(corrupt).is_err());
    assert_eq!(peer.confirmed_tick(), 2);
    assert_eq!(peer.snapshot(), reference.snapshot());
    peer.receive(frame)?;
    host.schedule(4, Command::PauseSlots(1))?;
    host.schedule(5, Command::PauseSlots(0))?;
    while host.phase() != Phase::Ended && host.tick() < TICK_RATE {
        host.submit(held(host.tick() + 1))?;
        peer.receive(host.advance()?)?;
        assert_eq!(peer.confirmed_snapshot(), &host.snapshot());
        assert_eq!(peer.hash(), peer.snapshot().state_hash()?);
        if host.tick() == 4 {
            assert_eq!(peer.phase(), Phase::Paused);
        }
    }
    assert_eq!(host.phase(), Phase::Ended);
    assert_eq!(peer.snapshot(), host.snapshot());
    Ok(())
}

#[test]
fn invalid_batch_tails_preserve_the_verified_prefix_and_pending_input() -> Result<()> {
    let mut host = room(MatchConfig::default())?;
    host.schedule(1, Command::Start)?;
    host.advance()?;
    let initial = host.snapshot();
    host.schedule(2, Command::Pause(true))?;
    host.schedule(3, Command::Pause(false))?;
    let frames = (2..=5)
        .map(|_| host.advance())
        .collect::<Result<Vec<_>>>()?;
    for corrupt_hash in [false, true] {
        let mut peer = Predictor::new(initial.clone())?;
        let mut expected = Predictor::new(initial.clone())?;
        for predictor in [&mut peer, &mut expected] {
            predictor.predict(controls(8, 0))?;
            predictor.advance_to(12)?;
        }
        expected.receive(frames[0].clone())?;
        expected.receive(frames[1].clone())?;
        let mut broken = frames[2].clone();
        if corrupt_hash {
            broken.hash[0] ^= 1;
        } else {
            broken.inputs[0].player = MAX_PLAYERS;
        }
        let mut incoming = [
            frames[1].clone(),
            frames[0].clone(),
            frames[1].clone(),
            broken,
            frames[3].clone(),
        ]
        .into_iter();
        let mut seen = Vec::new();
        assert!(peer
            .receive_batch_with(&mut incoming, |state, _| seen.push(state.tick))
            .is_err());
        assert_eq!(seen, [2, 3]);
        assert_eq!(incoming.next().as_ref(), Some(&frames[3]));
        assert_eq!(peer.rollbacks(), 1);
        assert_eq!(peer.snapshot(), expected.snapshot());
        assert_eq!(peer.confirmed_snapshot(), expected.confirmed_snapshot());
        peer.receive_batch_with(frames[2..].iter().cloned(), |s, _| seen.push(s.tick))?;
        assert_eq!(seen, [2, 3, 4, 5]);
        assert_eq!(peer.confirmed_snapshot(), &host.snapshot());
        assert_eq!(peer.rollbacks(), 1);
    }
    Ok(())
}

#[test]
fn confirmation_observes_every_verified_tick_once_and_skips_corrupt_frames() -> Result<()> {
    let mut host = room(MatchConfig::default())?;
    host.schedule(1, Command::Start)?;
    host.advance()?;
    let mut peer = Predictor::new(host.snapshot())?;
    let mut frames = Vec::new();
    let mut expected = Vec::new();
    for tick in 2..=10 {
        host.submit(controls(tick, 0))?;
        frames.push(host.advance()?);
        expected.push((
            host.tick(),
            host.snapshot().hash,
            host.world().players.clone(),
        ));
        peer.advance()?;
    }
    let mut observed = Vec::new();
    let mut receive = |index: usize, corrupt: bool| {
        let mut frame = frames[index].clone();
        if corrupt {
            frame.hash[0] ^= 1;
        }
        peer.receive_with(frame, |state, confirmed| {
            assert_eq!(state.tick, confirmed.tick);
            assert_eq!(state.hash, confirmed.hash);
            observed.push((
                state.tick,
                state.hash,
                state.simulation.state.players.clone(),
            ));
        })
    };
    for index in (1..frames.len()).rev() {
        receive(index, index == 4)?;
    }
    receive(1, false)?;
    assert!(receive(0, false).is_err());
    receive(4, false)?;
    receive(4, false)?;
    assert_eq!(observed, expected);
    assert_eq!(peer.snapshot(), host.snapshot());
    Ok(())
}

#[test]
fn resync_drains_buffered_frames_before_rebuilding_the_prediction_once() -> Result<()> {
    for corrupt in [false, true] {
        let mut host = room(MatchConfig {
            networked: true,
            ..MatchConfig::for_map(65858)?
        })?;
        host.schedule(1, Command::Start)?;
        host.schedule(2, Command::Pause(true))?;
        host.schedule(3, Command::Pause(false))?;
        host.advance()?;
        let mut peer = Predictor::new(host.snapshot())?;
        let mut replay = Replay::new(host.snapshot());
        let movement = controls(8, 0);
        host.submit(movement.clone())?;
        peer.predict(movement)?;
        peer.predict(InputFrame {
            tick: 9,
            player: 0,
            inputs: FrameInputs::default(),
        })?;
        peer.advance_to(12)?;
        host.advance()?;
        let checkpoint = host.sync_snapshot();
        while host.tick() < 6 {
            let mut frame = host.advance()?;
            if corrupt && frame.tick == 5 {
                frame.hash[0] ^= 1;
            }
            peer.receive(frame)?;
        }
        assert_eq!(peer.confirmed_tick(), 1);
        let result = peer.sync(checkpoint);
        if corrupt {
            assert!(result.is_err());
            assert_eq!(peer.confirmed_tick(), 4);
            assert_eq!(peer.confirmed_hash(), host.frame(4).unwrap().hash);
            assert_eq!(replay.record_confirmed(&peer)?, 3);
            peer.receive(host.frame(5).unwrap().clone())?;
        } else {
            result?;
        }
        assert_eq!(peer.confirmed_snapshot(), &host.snapshot());
        assert_eq!(peer.rollbacks(), 1);
        assert_eq!(peer.tick(), 12);
        let corrected = peer.snapshot();
        while host.tick() < corrected.tick {
            peer.receive(host.advance()?)?;
        }
        assert_eq!(host.snapshot(), corrected);
        assert_eq!(peer.rollbacks(), 1);
        replay.record_confirmed(&peer)?;
        assert_eq!(replay.verify()?, corrected);
    }
    Ok(())
}

#[test]
fn network_holds_do_not_cross_pauses_departures_or_countdowns() -> Result<()> {
    let replacement = RosterEntry {
        id: 0,
        name: "Nový".into(),
        team: 6,
    };
    for (countdown, commands) in [
        (true, vec![]),
        (
            false,
            vec![(4, Command::PauseSlots(1)), (5, Command::PauseSlots(0))],
        ),
        (
            false,
            vec![
                (4, Command::Leave(replacement.id)),
                (5, Command::Join(replacement.clone())),
            ],
        ),
    ] {
        let mut host = room(MatchConfig {
            networked: true,
            countdown,
            ..Default::default()
        })?;
        host.schedule(1, Command::Start)?;
        let rejoining = commands
            .iter()
            .any(|(_, cmd)| matches!(cmd, Command::Join(_)));
        for (tick, command) in commands {
            host.schedule(tick, command)?;
        }
        for tick in [2, 5] {
            host.submit(InputFrame {
                player: 0,
                tick,
                inputs: FrameInputs {
                    right: true,
                    ..Default::default()
                },
            })?;
        }
        host.advance()?;
        host.advance()?;
        assert_eq!(host.advance()?.inputs[0].inputs, FrameInputs::default());
        let intervening = host.advance()?;
        if rejoining {
            assert_eq!(intervening.inputs.len(), 1);
            assert_eq!(intervening.inputs[0].player, 1);
            assert!(host.simulation().player(replacement.id).is_none());
        }
        let resumed = host.advance()?;
        assert_eq!(resumed.inputs[0].player, 0);
        assert!(resumed.inputs[0].inputs.right);
        if rejoining {
            assert_eq!(host.roster()[0], replacement);
            assert_eq!(
                host.simulation().player(replacement.id).unwrap().color,
                replacement.team
            );
        }
    }
    Ok(())
}

#[test]
fn delayed_inputs_reordered_delivery_and_resends_converge() -> Result<()> {
    let mut host = room(MatchConfig::default())?;
    let initial = host.snapshot();
    let mut local = Predictor::new(initial.clone())?;
    let mut remote = Predictor::new(Snapshot::decode(&initial.encode()?)?)?;
    local.set_local_player(0)?;
    remote.set_local_player(1)?;
    host.schedule(1, Command::Start)?;
    host.schedule(32, Command::Pause(true))?;
    host.schedule(39, Command::Pause(false))?;
    host.schedule(120, Command::End)?;
    let mut recording = Replay::new(initial.clone());
    let mut peer_recording = Replay::new(initial);
    for tick in 1..=120 {
        for peer in [&mut local, &mut remote] {
            let player = peer.local_player().unwrap();
            let input = controls(peer.next_input_tick(), player);
            peer.predict(input.clone())?;
            if input.tick <= 120 && (player == 0 || tick % 7 != 0) {
                assert!(host.submit(input.clone())?);
                assert!(!host.submit(input)?);
            }
            peer.advance()?;
        }
        let frame = host.advance()?;
        assert!(!host.submit(controls(tick, 1))?);
        local.receive(frame.clone())?;
        assert_eq!(local.confirmed_hash(), host.hash());
        if tick % 5 != 0 {
            remote.receive(frame.clone())?;
            remote.receive(frame)?;
        }
        if tick % 10 == 0 {
            let through = remote.confirmed_tick();
            for missed in host
                .frames_since(through)
                .cloned()
                .collect::<Vec<_>>()
                .into_iter()
                .rev()
            {
                remote.receive(missed)?;
            }
            assert_eq!(remote.confirmed_snapshot(), &host.snapshot());
        }
        if (32..39).contains(&tick) {
            assert_eq!(host.phase(), Phase::Paused);
            assert_eq!(host.world().tick, 31);
        }
        recording.record_authoritative(&host)?;
        peer_recording.record_confirmed(&remote)?;
    }
    assert_eq!(local.snapshot(), host.snapshot());
    assert_eq!(remote.snapshot(), host.snapshot());
    assert!(remote.rollbacks() > 0);
    assert_eq!(host.phase(), Phase::Ended);
    assert!(matches!(
        host.world().events.last(),
        Some(GameEvent::RoundComplete { .. })
    ));
    assert_eq!(recording, peer_recording);
    assert_eq!(recording.verify()?, host.snapshot());
    assert!(host.advance().is_err());
    Ok(())
}

#[test]
fn slots_belong_to_current_players_and_departure_cancels_pending_input() -> Result<()> {
    let mut host = room(MatchConfig::default())?;
    let mut peer = Predictor::new(host.snapshot())?;
    peer.set_local_player(1)?;
    assert_eq!(host.roster()[0].id, 0);
    assert_eq!(host.simulation().player(1).unwrap().color, 5);
    assert!(host.schedule(1, Command::Pause(true)).is_err());
    assert!(host.schedule(1, Command::Leave(3)).is_err());
    host.schedule(1, Command::Start)?;
    assert!(host.schedule(2, Command::Start).is_err());
    assert!(host
        .schedule(2, Command::Join(roster()[0].clone()))
        .is_err());
    assert!(host.submit(controls(4, 1))?);
    host.schedule(2, Command::Leave(1))?;
    assert!(host.submit(controls(3, 1)).is_err());
    host.schedule(
        4,
        Command::Join(RosterEntry {
            id: 1,
            name: "Host".into(),
            team: 7,
        }),
    )?;
    for _ in 1..=4 {
        peer.receive(host.advance()?)?;
    }
    assert_eq!(host.frame(2).unwrap().inputs.len(), 1);
    assert_eq!(
        host.frame(4).unwrap().inputs[1].inputs,
        FrameInputs::default()
    );
    assert_eq!(host.simulation().player(1).unwrap().color, 7);
    assert_eq!(peer.local_player(), None);
    assert_eq!(peer.snapshot(), host.snapshot());
    Ok(())
}

#[test]
fn resync_and_frame_delivery_retire_inputs_owned_by_a_previous_occupant() -> Result<()> {
    for history_from in [Some(0), Some(3), None] {
        let mut host = room(MatchConfig::default())?;
        host.schedule(1, Command::Start)?;
        host.advance()?;
        let mut live = Predictor::new(host.snapshot())?;
        let mut recovered = Predictor::new(host.snapshot())?;
        for peer in [&mut live, &mut recovered] {
            peer.set_local_player(1)?;
            peer.predict(controls(7, 0))?;
            peer.predict(controls(7, 1))?;
            peer.predict(controls(8, 1))?;
            peer.advance_to(6)?;
        }
        host.submit(controls(7, 0))?;
        host.submit(controls(7, 1))?;
        let mut replacement = host.roster()[1].clone();
        if history_from.is_none() {
            replacement.name = "Replacement".into();
        }
        host.schedule(2, Command::Leave(1))?;
        host.schedule(3, Command::Join(replacement))?;
        live.receive(host.advance()?)?;
        live.receive(host.advance()?)?;
        recovered.sync(match history_from {
            Some(tick) => host.sync_snapshot_since(tick),
            None => host.snapshot(),
        })?;
        for peer in [&mut live, &mut recovered] {
            assert_eq!(peer.local_player(), None);
            assert_eq!(peer.next_input_tick(), 8);
            peer.advance_to(7)?;
        }
        while host.tick() < 7 {
            host.advance()?;
        }
        assert_eq!(host.frame(7).unwrap().inputs[0], controls(7, 0));
        assert_eq!(live.snapshot(), host.snapshot());
        assert_eq!(recovered.snapshot(), host.snapshot());
    }
    Ok(())
}

#[test]
fn mismatched_engines_are_identified_before_parsing_game_state() -> Result<()> {
    let initial = room(MatchConfig::default())?.snapshot();
    assert_eq!(initial.config.simulation_id, SIMULATION_ID);
    let mismatch = |error: anyhow::Error| {
        assert!(
            error
                .to_string()
                .contains("incompatible simulation/engine version"),
            "{error}"
        );
    };
    let mut changed = initial.clone();
    changed.config.simulation_id[0] ^= 1;
    changed.hash = changed.state_hash()?;
    assert_ne!(initial.hash, changed.hash);
    assert!(!initial.config.compatible(&changed.config));
    mismatch(changed.config.validate().unwrap_err());
    mismatch(
        Predictor::new(initial.clone())?
            .sync(changed.clone())
            .unwrap_err(),
    );
    mismatch(Replay::new(changed).verify().unwrap_err());
    let mut snapshot = initial.encode()?;
    let mut recording = Replay::new(initial).encode()?;
    for bytes in [&mut snapshot, &mut recording] {
        assert_eq!(&bytes[4..6], &PROTOCOL_VERSION.to_le_bytes());
        assert_eq!(&bytes[6..6 + SIMULATION_ID.len()], &SIMULATION_ID);
        bytes[6] ^= 1;
        bytes[6 + SIMULATION_ID.len()..].fill(0);
    }
    mismatch(Snapshot::decode(&snapshot).unwrap_err());
    mismatch(Replay::decode(&recording).unwrap_err());
    recording[4..6].copy_from_slice(&1u16.to_le_bytes());
    recording.drain(6..6 + SIMULATION_ID.len());
    mismatch(Replay::decode(&recording).unwrap_err());
    Ok(())
}

#[test]
fn invalid_frames_and_mismatched_versions_are_rejected_without_state_loss() -> Result<()> {
    let mut host = room(MatchConfig::default())?;
    let initial = host.snapshot();
    let mut peer = Predictor::new(initial.clone())?;
    let mut foreign = initial.clone();
    foreign.config.protocol += 1;
    foreign.hash = foreign.state_hash()?;
    assert!(!initial.config.compatible(&foreign.config));
    assert!(peer.sync(foreign).is_err());
    let mut altered = initial.clone();
    altered.simulation.state.rng_state ^= 1;
    assert!(peer.sync(altered).is_err());
    let mut invalid = initial.encode()?;
    invalid[4] ^= 1;
    assert!(Snapshot::decode(&invalid).is_err());
    invalid[4] ^= 1;
    let length = 6 + SIMULATION_ID.len();
    invalid[length..length + 4].copy_from_slice(&u32::MAX.to_le_bytes());
    assert!(Snapshot::decode(&invalid).is_err());
    assert!(host.submit(controls(MAX_INPUT_LEAD + 1, 0)).is_err());
    assert!(host.schedule(MAX_INPUT_LEAD + 1, Command::Start).is_err());
    host.schedule(1, Command::Start)?;
    let frame = host.advance()?;
    let mut damaged = frame.clone();
    damaged.hash[0] ^= 1;
    assert!(peer.receive(damaged).is_err());
    let mut incomplete = frame.clone();
    incomplete.inputs.pop();
    assert!(peer.receive(incomplete).is_err());
    let mut reversed = frame.clone();
    reversed.inputs.reverse();
    assert!(peer.receive(reversed).is_err());
    assert_eq!(peer.snapshot(), initial);
    peer.receive(frame.clone())?;
    let mut conflicting = frame;
    conflicting.hash[1] ^= 1;
    assert!(peer.receive(conflicting).is_err());
    assert_eq!(peer.snapshot(), host.snapshot());
    assert!(peer.sync(initial).is_err());
    Ok(())
}

#[test]
fn resync_repairs_incorrect_recordings_even_at_the_same_tick() -> Result<()> {
    let mut branch = room(MatchConfig::default())?;
    let mut host = room(MatchConfig::default())?;
    let mut peer = Predictor::new(branch.snapshot())?;
    let mut recording = Replay::new(branch.snapshot());
    let mut expected = Replay::new(host.snapshot());
    branch.schedule(1, Command::Start)?;
    host.schedule(1, Command::Start)?;
    for tick in 1..=24 {
        if tick > 5 {
            host.submit(controls(tick, 0))?;
        }
        expected.record(host.advance()?)?;
        peer.receive(branch.advance()?)?;
        recording.record_confirmed(&peer)?;
    }
    assert_ne!(peer.confirmed_hash(), host.hash());
    let mut same_tick = recording.clone();
    same_tick.record_authoritative(&host)?;
    assert_eq!(same_tick, expected);
    host.schedule(32, Command::End)?;
    for _ in 25..=32 {
        expected.record(host.advance()?)?;
    }
    let before = recording.clone();
    peer.sync(host.snapshot())?;
    assert!(recording.record_confirmed(&peer).is_err());
    assert_eq!(recording, before);
    peer.sync(host.sync_snapshot())?;
    recording.record_confirmed(&peer)?;
    assert_eq!(recording, expected);
    assert_eq!(recording.record_confirmed(&peer)?, 0);
    assert_eq!(recording.verify()?, host.snapshot());
    Ok(())
}

#[test]
fn bonus_sequences_are_ordered_per_owner_and_replay_through_a_pause() -> Result<()> {
    let mut host = room(MatchConfig {
        networked: true,
        ..MatchConfig::default()
    })?;
    let mut peer = Predictor::new(host.snapshot())?;
    let mut replay = Replay::new(host.snapshot());
    host.schedule(1, Command::Start)?;
    for (source, sequence) in [(0, [1, 1, 2, 1]), (1, [0, 3, 3, 1])] {
        for (i, key) in sequence.into_iter().enumerate() {
            host.schedule(2 + i as u64, Command::BonusKey { source, key })?;
        }
    }
    host.schedule(9, Command::PauseSlots(1))?;
    host.schedule(10, Command::BonusKey { source: 0, key: 3 })?;
    host.schedule(15, Command::PauseSlots(0))?;
    for tick in 1..=34 {
        peer.advance_to(tick + 3)?;
        let frame = host.advance()?;
        if tick == 3 || tick == 12 {
            peer.sync(Snapshot::decode(&host.sync_snapshot().encode()?)?)?;
        } else {
            peer.receive(frame)?;
        }
        replay.record_confirmed(&peer)?;
        assert_eq!(peer.confirmed_snapshot(), &host.snapshot());
        assert_eq!(host.simulation().player(0).unwrap().invisible, tick == 34);
        assert_eq!(
            host.simulation().player(1).unwrap().invulnerable,
            tick == 34
        );
    }
    assert_eq!(
        Replay::decode(&replay.encode()?)?.verify()?,
        host.snapshot()
    );
    Ok(())
}

#[test]
fn only_a_bonus_started_inside_local_pause_expires_before_resume() -> Result<()> {
    let mut host = room(MatchConfig::default())?;
    let mut replay = Replay::new(host.snapshot());
    host.schedule(1, Command::Start)?;
    for (tick, code) in [(2, [0, 1, 2, 1]), (30, [1, 3, 3, 1])] {
        for key in code {
            host.schedule(tick, Command::BonusKey { source: 0, key })?;
        }
    }
    host.schedule(31, Command::PauseSlots(3))?;
    let activation = 30 + TICK_RATE * 400 / 1000 - 1;
    let expiry = activation + TICK_RATE * 20;
    for tick in 1..=expiry {
        replay.record(host.advance()?)?;
        if tick == activation + 1 {
            let snapshot = Snapshot::decode(&host.snapshot().encode()?)?;
            host = Authority::from_snapshot(snapshot)?;
        }
        if tick >= 31 {
            assert_eq!(host.phase(), Phase::Paused);
            assert_eq!(host.world().tick, 30);
            assert_eq!(host.simulation().elapsed_ms(), 500);
            assert!(host.simulation().player(0).unwrap().invulnerable);
            assert_eq!(
                host.simulation().player(1).unwrap().invisible,
                (activation..expiry).contains(&tick)
            );
        }
    }
    assert!(!host.simulation().pause_timers_pending());
    assert!(host.world().events.contains(&GameEvent::BonusEnded {
        player: 1,
        kind: bulanci_core::BonusKind::Invisibility,
    }));
    assert_eq!(replay.verify()?, host.snapshot());
    Ok(())
}

#[test]
fn bonus_keys_respect_seat_lifetime_countdown_and_regular_command_capacity() -> Result<()> {
    let mut host = room(MatchConfig {
        countdown: true,
        ..MatchConfig::default()
    })?;
    host.schedule(1, Command::Start)?;
    assert!(host
        .schedule(2, Command::BonusKey { source: 2, key: 0 })
        .is_err());
    assert!(host
        .schedule(2, Command::BonusKey { source: 0, key: 4 })
        .is_err());
    for source in 0..2 {
        let command = Command::BonusKey { source, key: 0 };
        for _ in 0..EngineSimulation::BONUS_KEY_CAPACITY {
            host.schedule(2, command.clone())?;
        }
        assert!(host.schedule(2, command).is_err());
    }
    host.schedule(2, Command::Pause(false))?;
    host.schedule(4, Command::BonusKey { source: 1, key: 2 })?;
    host.schedule(3, Command::Leave(1))?;
    assert!(host
        .schedule(5, Command::BonusKey { source: 1, key: 2 })
        .is_err());
    for key in [0, 3, 3, 1] {
        host.schedule(5, Command::BonusKey { source: 0, key })?;
    }
    let mut replay = Replay::new(host.snapshot());
    for tick in 1..=5 * TICK_RATE + 30 {
        let frame = host.advance()?;
        if tick == 4 {
            assert!(frame.commands.is_empty());
        }
        replay.record(frame)?;
    }
    assert!(!host.simulation().player(0).unwrap().invisible);
    assert_eq!(replay.verify()?, host.snapshot());
    Ok(())
}

#[test]
fn offline_resume_preserves_held_controls_while_network_resume_applies_the_frame() -> Result<()> {
    for networked in [false, true] {
        let mut host = room(MatchConfig {
            networked,
            ..Default::default()
        })?;
        let mut replay = Replay::new(host.snapshot());
        let held = FrameInputs {
            right: true,
            ..Default::default()
        };
        let redirected = FrameInputs {
            up: true,
            ..Default::default()
        };
        host.schedule(1, Command::Start)?;
        host.submit(InputFrame {
            tick: 2,
            player: 0,
            inputs: held,
        })?;
        host.schedule(3, Command::PauseSlots(3))?;
        for _ in 1..=3 {
            replay.record(host.advance()?)?;
        }
        let before = host.world().tick;
        let started = host.simulation().player(0).unwrap().walk_started_ms;
        let paused = Snapshot::decode(&host.snapshot().encode()?)?;
        let mut peer = Predictor::new(paused)?;
        host.schedule(4, Command::PauseSlots(0))?;
        if networked {
            host.submit(InputFrame {
                tick: 4,
                player: 0,
                inputs: redirected,
            })?;
        }
        let expected = if networked { redirected } else { held };
        host.submit(InputFrame {
            tick: 5,
            player: 0,
            inputs: expected,
        })?;
        for offset in 0..=1 {
            let frame = host.advance()?;
            peer.receive(frame.clone())?;
            replay.record(frame)?;
            assert_eq!(host.phase(), Phase::Playing);
            assert_eq!(host.pause_mask(), 0);
            assert_eq!(host.world().tick, before + u64::from(networked) + offset);
            let player = host.simulation().player(0).unwrap();
            assert_eq!(player.previous_input, expected);
            assert_eq!(player.walk_started_ms != started, networked);
            assert_eq!(peer.snapshot(), host.snapshot());
        }
        assert_eq!(
            Replay::decode(&replay.encode()?)?.verify()?,
            host.snapshot()
        );
    }
    Ok(())
}

#[test]
fn each_pause_owner_survives_resync_until_resuming_or_leaving() -> Result<()> {
    let mut host = room(MatchConfig {
        networked: true,
        ..Default::default()
    })?;
    let mut peer = Predictor::new(host.snapshot())?;
    let mut replay = Replay::new(host.snapshot());
    assert!(host.schedule(1, Command::PauseSlots(1)).is_err());
    host.schedule(1, Command::Start)?;
    assert!(host.schedule(2, Command::PauseSlots(4)).is_err());
    host.schedule(2, Command::PauseSlots(1))?;
    host.schedule(3, Command::PauseSlots(3))?;
    host.schedule(4, Command::PauseSlots(2))?;
    host.schedule(5, Command::PauseSlots(0))?;
    host.schedule(6, Command::PauseSlots(3))?;
    host.schedule(7, Command::Leave(0))?;
    assert!(host.schedule(7, Command::PauseSlots(1)).is_err());
    host.schedule(8, Command::Leave(1))?;
    for (owners, elapsed) in [
        (0, 1),
        (1, 1),
        (3, 1),
        (2, 1),
        (0, 2),
        (3, 2),
        (2, 2),
        (0, 3),
    ] {
        let frame = host.advance()?;
        if host.tick() == 3 {
            peer.sync(Snapshot::decode(&host.sync_snapshot().encode()?)?)?;
        } else {
            peer.receive(frame)?;
        }
        assert_eq!(host.pause_mask(), owners);
        assert_eq!(peer.pause_mask(), owners);
        assert_eq!(peer.world().tick, elapsed);
        assert_eq!(peer.phase() == Phase::Paused, owners != 0);
        assert_eq!(peer.snapshot(), host.snapshot());
        replay.record_confirmed(&peer)?;
    }
    let mut player = replay.into_player()?;
    player.seek(4)?;
    assert_eq!(player.snapshot().pause_mask(), 2);
    player.seek(8)?;
    assert_eq!(player.snapshot(), &host.snapshot());
    Ok(())
}

#[test]
fn settled_result_discards_predictions_and_unreachable_future_frames() -> Result<()> {
    let mut host = room(MatchConfig::default())?;
    let mut peer = Predictor::new(host.snapshot())?;
    let mut recording = Replay::new(host.snapshot());
    host.schedule(1, Command::Start)?;
    host.schedule(3, Command::End)?;
    peer.receive(host.advance()?)?;
    peer.receive(host.advance()?)?;
    for tick in 3..=9 {
        peer.predict(controls(tick, 0))?;
        peer.advance()?;
    }
    assert_eq!(recording.record_confirmed(&peer)?, 2);
    let end = host.advance()?;
    let mut beyond = end.clone();
    beyond.tick += 1;
    for input in &mut beyond.inputs {
        input.tick = beyond.tick;
    }
    peer.receive(beyond.clone())?;
    peer.receive(end.clone())?;
    peer.receive(end)?;
    peer.receive(beyond)?;
    assert_eq!(peer.snapshot(), host.snapshot());
    assert_eq!(recording.record_confirmed(&peer)?, 1);
    assert_eq!(recording.verify()?, host.snapshot());
    Ok(())
}

#[test]
fn late_replay_transfer_fills_long_gaps_without_recording_future_ticks() -> Result<()> {
    let mut host = room(MatchConfig::default())?;
    let mut complete = Replay::new(host.snapshot());
    host.schedule(1, Command::Start)?;
    for tick in 1..=RECOVERY_TICKS as u64 + 10 {
        host.submit(controls(tick, 1))?;
        complete.record(host.advance()?)?;
    }
    let mut peer = Predictor::new(host.sync_snapshot())?;
    let mut local = Replay::new(peer.confirmed_snapshot().clone());
    for _ in 0..10 {
        let frame = host.advance()?;
        peer.receive(frame.clone())?;
        complete.record(frame)?;
    }
    local.record_confirmed(&peer)?;
    let history_in_transit = complete.encode()?;
    let mut earlier_client = local.clone();
    for _ in 0..30 {
        let frame = host.advance()?;
        peer.receive(frame.clone())?;
        complete.record(frame)?;
    }
    local.record_confirmed(&peer)?;
    let mut wrong = complete.clone();
    wrong.frames[local.initial.tick as usize - 1].hash[0] ^= 1;
    let before = local.clone();
    assert!(local.merge_history(wrong).is_err());
    let mut incomplete = complete.clone();
    incomplete.frames.truncate(local.initial.tick as usize - 1);
    assert!(local.merge_history(incomplete).is_err());
    assert_eq!(local, before);
    local.merge_history(Replay::decode(&history_in_transit)?)?;
    assert_eq!(local, complete);
    earlier_client.merge_history(complete.clone())?;
    assert_eq!(earlier_client, Replay::decode(&history_in_transit)?);
    assert_eq!(earlier_client.record_confirmed(&peer)?, 30);
    assert_eq!(earlier_client, complete);
    assert_eq!(local.verify()?, host.snapshot());
    Ok(())
}

#[test]
fn replay_history_checks_every_overlapping_command_and_hash_before_merging() -> Result<()> {
    let mut host = room(MatchConfig::default())?;
    let mut history = Replay::new(host.snapshot());
    host.schedule(1, Command::Start)?;
    history.record(host.advance()?)?;
    let mut local = Replay::new(host.snapshot());
    for _ in 0..3 {
        let frame = host.advance()?;
        history.record(frame.clone())?;
        local.record(frame)?;
    }
    let before = local.clone();
    let mut bad_hash = history.clone();
    bad_hash.frames[1].hash[0] ^= 1;
    let mut bad_command = history.clone();
    bad_command.frames[1].commands = Box::new([Command::Pause(true)]);
    for damaged in [bad_hash, bad_command] {
        let incoming = Replay::decode(&damaged.encode()?)?;
        assert!(incoming.verify().is_err());
        assert!(local.merge_history(incoming).is_err());
        assert_eq!(local, before);
    }
    local.merge_history(history)?;
    assert_eq!(local.verify()?, host.snapshot());
    Ok(())
}

#[test]
fn replay_rotation_rejects_changed_checkpoint_data_without_losing_the_current_part() -> Result<()> {
    let mut host = room(MatchConfig::default())?;
    let mut recording = Replay::new(host.snapshot());
    host.schedule(1, Command::Start)?;
    recording.record(host.advance()?)?;
    let checkpoint = host.snapshot();
    let mut damaged = checkpoint.clone();
    damaged.simulation.state.rng_state ^= 1;
    assert!(recording.continue_from(damaged).is_err());
    let head = recording.continue_from(checkpoint.clone())?;
    assert_eq!(head.verify()?, checkpoint);
    recording.record(host.advance()?)?;
    assert_eq!(recording.verify()?, host.snapshot());
    Ok(())
}

#[test]
fn stalled_peer_has_bounded_history_and_recovers_from_a_checkpoint() -> Result<()> {
    let mut host = room(MatchConfig::default())?;
    let mut replay = Replay::new(host.snapshot());
    let mut peer = Predictor::new(host.snapshot())?;
    host.schedule(1, Command::Start)?;
    for _ in 0..=RECOVERY_TICKS {
        host.advance()?;
        peer.advance()?;
    }
    assert_eq!(peer.tick(), MAX_PREDICTION);
    assert_eq!(host.frames_since(0).count(), RECOVERY_TICKS);
    assert!(host.frame(1).is_none());
    assert!(peer
        .receive(host.frame(host.tick()).unwrap().clone())
        .is_err());
    assert!(replay.record_authoritative(&host).is_err());
    let checkpoint = Snapshot::decode(&host.snapshot().encode()?)?;
    peer.sync(checkpoint.clone())?;
    let mut late = Replay::new(checkpoint);
    for _ in 0..16 {
        peer.receive(host.advance()?)?;
    }
    assert_eq!(late.record_confirmed(&peer)?, 16);
    assert_eq!(late.record_confirmed(&peer)?, 0);
    assert_eq!(late.verify()?, host.snapshot());
    assert_eq!(peer.snapshot(), host.snapshot());
    Ok(())
}

#[test]
fn the_last_confirmed_checkpoint_joins_a_full_recovery_window() -> Result<()> {
    let mut host = room(MatchConfig::for_map(65857)?)?;
    let mut peer = Predictor::new(host.snapshot())?;
    let mut recording = Replay::new(host.snapshot());
    host.schedule(1, Command::Start)?;
    for tick in 1..TICK_RATE {
        host.submit(controls(tick, 0))?;
        let frame = host.advance()?;
        recording.record(frame.clone())?;
        peer.receive(frame)?;
    }
    let mut wrong = Authority::from_snapshot(host.snapshot())?;
    wrong.schedule(TICK_RATE, Command::Pause(true))?;
    wrong.advance()?;
    let different = wrong.snapshot();
    let frame = host.advance()?;
    recording.record(frame.clone())?;
    peer.receive(frame)?;
    let before = host.snapshot();
    assert_eq!(before.tick, different.tick);
    assert_ne!(before.hash, different.hash);
    let mut expected = recording.clone();
    for _ in 0..RECOVERY_TICKS {
        for player in 0..2 {
            host.submit(controls(host.tick() + 1, player))?;
        }
        expected.record(host.advance()?)?;
        wrong.advance()?;
    }
    let checkpoint = peer.replace_snapshot(host.sync_snapshot_since(before.tick))?;
    assert_eq!(checkpoint, before);
    assert_eq!(
        peer.confirmed_frames_since(0).next().unwrap().tick,
        before.tick + 1
    );
    let other = Predictor::new(wrong.sync_snapshot())?;
    let original = recording.clone();
    assert!(recording
        .record_confirmed_from(&other, Some(&different))
        .is_err());
    assert_eq!(recording, original);
    assert_eq!(
        recording.record_confirmed_from(&peer, Some(&checkpoint))?,
        RECOVERY_TICKS
    );
    assert_eq!(recording, expected);
    assert_eq!(recording.verify()?, host.snapshot());
    Ok(())
}

#[test]
fn resync_beyond_retransmit_window_restores_all_missed_replay_frames() -> Result<()> {
    let mut host = room(MatchConfig::for_map(65857)?)?;
    let mut peer = Predictor::new(host.snapshot())?;
    let mut replay = Replay::new(host.snapshot());
    host.schedule(1, Command::Start)?;
    let gap = 10 * TICK_RATE;
    for tick in 1..=25 * TICK_RATE {
        host.submit(controls(tick, 0))?;
        host.submit(controls(tick, 1))?;
        let frame = host.advance()?;
        if tick % gap == 0 {
            let through = peer.confirmed_tick();
            assert!(tick - through > HISTORY_TICKS as u64);
            assert!(host.frame(through + 1).is_none());
            let snapshot = host.sync_snapshot_since(through);
            peer.sync(Snapshot::decode(&snapshot.encode()?)?)?;
            assert_eq!(replay.record_confirmed(&peer)?, gap as usize);
        } else if tick > 2 * gap {
            peer.receive(frame)?;
            replay.record_confirmed(&peer)?;
        }
    }
    assert_eq!(replay.last_tick(), host.tick());
    assert_eq!(
        Replay::decode(&replay.encode()?)?.verify()?,
        host.snapshot()
    );
    Ok(())
}

#[test]
fn repeated_seeks_restore_arena_timers_and_pause_from_a_midmatch_recording() -> Result<()> {
    let mut host = room(MatchConfig::for_map(65859)?)?;
    host.schedule(1, Command::Start)?;
    for _ in 0..23 {
        host.advance()?;
    }
    let mut recording = Replay::new(host.snapshot());
    let initial = host.tick();
    let interval = 5 * TICK_RATE;
    let end = initial + 3 * interval + 17;
    for tick in initial + 1..=end {
        if tick == initial + interval - 10 {
            host.schedule(tick, Command::Pause(true))?;
        }
        if tick == initial + interval + 10 {
            host.schedule(tick, Command::Pause(false))?;
        }
        host.submit(controls(tick, 0))?;
        recording.record(host.advance()?)?;
    }
    let mut player = recording.player()?;
    for offset in [
        3 * interval + 17,
        interval,
        0,
        2 * interval + 2,
        interval - 1,
        interval + 11,
        3 * interval + 17,
    ] {
        player.seek(initial + offset)?;
        let expected = if offset == 0 {
            recording.initial.hash
        } else {
            recording.frames[offset as usize - 1].hash
        };
        assert_eq!(player.snapshot().state_hash()?, expected);
    }
    assert_eq!(player.snapshot(), &host.snapshot());
    player.seek(initial)?;
    let mut simulated = Vec::new();
    player.seek_with(end, |snapshot| simulated.push(snapshot.tick))?;
    assert_eq!(
        simulated,
        (initial + 3 * interval + 1..=end).collect::<Vec<_>>()
    );
    assert_eq!(player.snapshot(), &host.snapshot());
    recording.frames[interval as usize].hash[0] ^= 1;
    let mut damaged = recording.into_player()?;
    assert!(damaged.seek(end).is_err());
    assert_eq!(damaged.snapshot().tick, initial + interval);
    damaged.seek(initial)?;
    assert!(damaged.seek(end).is_err());
    assert_eq!(damaged.snapshot().tick, initial + interval);
    Ok(())
}

#[test]
fn training_game_replay_roundtrips_seeks_and_detects_tampering() -> Result<()> {
    let config = MatchConfig {
        capacity: 1,
        rules: RoundRules {
            limit: 1,
            ..RoundRules::training()
        },
        ..MatchConfig::default()
    };
    let mut host = Authority::new(
        config.clone(),
        config.simulation()?,
        vec![roster().pop().unwrap()],
    )?;
    let mut replay = Replay::new(host.snapshot());
    host.schedule(1, Command::Start)?;
    for tick in 1..=TICK_RATE {
        host.submit(controls(tick, 0))?;
        replay.record(host.advance()?)?;
    }
    assert_eq!(host.phase(), Phase::Ended);
    assert_eq!(
        host.world().players.iter().filter(|p| p.id >= 125).count(),
        3
    );
    let path = std::env::temp_dir().join(format!("open-bulanci-{}.obreplay", std::process::id()));
    replay.save(&path)?;
    let loaded = Replay::load(&path);
    std::fs::remove_file(path)?;
    let loaded = loaded?;
    assert_eq!(loaded, replay);
    assert_eq!(loaded.verify()?, host.snapshot());
    let mut player = loaded.into_player()?;
    player.seek(32)?;
    assert_eq!(player.snapshot().hash, host.frame(32).unwrap().hash);
    player.seek(2)?;
    assert_eq!(player.snapshot().hash, host.frame(2).unwrap().hash);
    while player.advance()? {}
    assert_eq!(player.snapshot(), &host.snapshot());
    assert!(player.finished());
    assert!(player.seek(TICK_RATE + 1).is_err());
    let mut damaged = replay.encode()?;
    damaged[10 + SIMULATION_ID.len()] ^= 1;
    assert!(Replay::decode(&damaged)
        .unwrap_err()
        .to_string()
        .contains("corrupt payload"));
    replay.frames[10].hash[0] ^= 1;
    assert!(replay.verify().is_err());
    let mut player = replay.player()?;
    assert!(player.seek(11).is_err());
    assert_eq!(player.snapshot().tick, 10);
    Ok(())
}

#[test]
fn split_players_share_a_tick_and_replay_survives_resync() -> Result<()> {
    let config = MatchConfig {
        capacity: 4,
        ..MatchConfig::default()
    };
    let mut players = roster();
    for id in 2..4 {
        players.push(RosterEntry {
            id,
            name: format!("Player {id}"),
            team: id,
        });
    }
    let mut host = Authority::new(config.clone(), config.simulation()?, players)?;
    let mut peer = Predictor::new(host.snapshot())?;
    let mut recording = Replay::new(host.snapshot());
    host.schedule(1, Command::Start)?;
    peer.receive(host.advance()?)?;
    for tick in 2..=90 {
        for id in 0..3 {
            let input = controls(tick, id);
            peer.predict(input.clone())?;
            host.submit(input)?;
        }
        peer.advance()?;
        let frame = host.advance()?;
        if tick < 30 || tick > 47 {
            assert_eq!(peer.snapshot(), host.snapshot());
            peer.receive(frame)?;
            recording.record_confirmed(&peer)?;
        } else if tick == 47 {
            let sync = Snapshot::decode(&host.sync_snapshot().encode()?)?;
            let restored = Predictor::new(sync.clone())?;
            assert_eq!(restored.confirmed_frames_since(29).count(), 18);
            peer.sync(sync)?;
            assert_eq!(recording.record_confirmed(&peer)?, 18);
        }
    }
    assert_eq!(recording.len(), 90);
    assert_eq!(recording.verify()?, host.snapshot());
    Ok(())
}

#[test]
fn state_hash_preserves_the_replay_layout_for_small_and_large_arenas() -> Result<()> {
    use blake2::{Blake2s256, Digest};
    use bulanci_core::levels::{GlobalVarValue, STOCK_LEVELS};
    fn compare(snapshot: &Snapshot) -> Result<()> {
        assert_eq!(snapshot.countdown(), None);
        let mut bytes = postcard::to_allocvec(&(
            &snapshot.config,
            snapshot.tick,
            &snapshot.roster,
            snapshot.phase,
            0u16,
            &snapshot.simulation,
            snapshot.level.is_some(),
        ))?;
        if let Some(level) = &snapshot.level {
            bytes.extend(postcard::to_allocvec(&level.descriptor)?);
            bytes.extend(postcard::to_allocvec(&**level)?);
        }
        assert_eq!(snapshot.state_hash()?[..], Blake2s256::digest(&bytes)[..]);
        Ok(())
    }
    for key in STOCK_LEVELS {
        let mut game = room(MatchConfig::for_map(key)?)?;
        compare(&game.snapshot())?;
        game.schedule(1, Command::Start)?;
        game.advance()?;
        let mut active = game.snapshot();
        compare(&active)?;
        let level = active.level.as_mut().unwrap();
        for index in 32..96 {
            level
                .globals
                .insert(index, GlobalVarValue::String("Game in progress".repeat(12)));
        }
        compare(&active)?;
    }
    Ok(())
}

#[test]
fn scripted_arenas_restore_dynamic_state_during_rollback_and_replay() -> Result<()> {
    for key in 65855..=65860 {
        let source = LevelSource::stock(key)?;
        let config = MatchConfig::for_map(key)?;
        assert_eq!(config, MatchConfig::for_source(&source)?);
        let mut bad = config.clone();
        bad.content_hash[0] ^= 1;
        assert!(!bad.compatible(&config));
        assert!(bad.validate().is_err());
        let mut host = room(MatchConfig {
            networked: true,
            ..config
        })?;
        let mut peer = Predictor::new(host.snapshot())?;
        let mut replay = Replay::new(host.snapshot());
        host.schedule(1, Command::Start)?;
        peer.receive(host.advance()?)?;
        assert_eq!(peer.level().unwrap().map_key(), key);
        assert_eq!(peer.level().unwrap().role, LevelRole::Host);
        for tick in 2..=7 {
            let input = controls(tick, 0);
            host.submit(input.clone())?;
            peer.predict(input)?;
            peer.advance()?;
        }
        host.submit(controls(2, 1))?;
        peer.receive(host.advance()?)?;
        assert_eq!(peer.tick(), 7);
        assert_eq!(peer.confirmed_tick(), 2);
        assert!(peer.rollbacks() > 0);
        let checkpoint = Snapshot::decode(&host.snapshot().encode()?)?;
        let mut restarted = Authority::from_snapshot(checkpoint)?;
        for tick in 3..=72 {
            if tick <= 7 {
                restarted.submit(controls(tick, 0))?;
            } else {
                peer.predict(controls(tick, 1))?;
                peer.advance()?;
            }
            let frame = host.advance()?;
            assert_eq!(
                restarted.advance()?,
                frame,
                "restored arena {key} tick {tick}"
            );
            peer.receive(frame)?;
            assert_eq!(peer.confirmed_snapshot(), &host.snapshot());
            if tick > 7 {
                assert_eq!(peer.snapshot(), host.snapshot());
            }
        }
        assert!(peer.rollbacks() > 1);
        replay.record_authoritative(&host)?;
        assert_eq!(replay.verify()?, host.snapshot());
    }
    Ok(())
}

fn community_arena_script() -> Vec<u8> {
    let mut program = vec![0];
    for (slot, text) in [(0, "Arena"), (2, "c95f6e96-2739-485b-9825-b61cb9d23ca0")] {
        program.extend([11, slot, 27]);
        for unit in text.encode_utf16().chain([0]) {
            program.extend(unit.to_le_bytes());
        }
    }
    program.extend([11, 1, 0, 1, 0, 0, 0]);
    program.extend([17, 0, 0, 0, 0, 0]);
    let noop = program.len() as u32;
    program.extend([0, 17, 0, 0, 0, 0, 0]);
    let mut bytecode = Vec::new();
    for field in [program.len() as u32, 11, 3] {
        bytecode.extend(field.to_le_bytes());
    }
    bytecode.extend(program);
    bytecode.extend(0u32.to_le_bytes());
    for _ in 1..11 {
        bytecode.extend(noop.to_le_bytes());
    }
    bytecode
}

#[test]
fn community_bytecode_identity_is_part_of_session_compatibility() -> Result<()> {
    let mut bytecode = community_arena_script();
    let source = LevelSource::community(70123, &bytecode, Default::default())?;
    let config = MatchConfig::for_source(&source)?;
    bytecode[16] = b'B';
    let other = LevelSource::community(70123, &bytecode, Default::default())?;
    assert!(!config.compatible(&MatchConfig::for_source(&other)?));
    assert!(Authority::with_source(config.clone(), config.simulation()?, roster(), other).is_err());
    let mut host = Authority::with_source(config.clone(), config.simulation()?, roster(), source)?;
    let mut replay = Replay::new(Snapshot::decode(&host.snapshot().encode()?)?);
    host.schedule(1, Command::Start)?;
    for _ in 0..8 {
        replay.record(host.advance()?)?;
    }
    let resumed = Snapshot::decode(&host.snapshot().encode()?)?;
    assert_eq!(resumed.level.as_ref().unwrap().descriptor.title, "Arena");
    assert_eq!(Replay::decode(&replay.encode()?)?.verify()?, resumed);
    Ok(())
}

#[test]
fn replay_seeks_across_community_map_start_and_recovers_the_last_verified_tick() -> Result<()> {
    let source = LevelSource::community(70123, &community_arena_script(), Default::default())?;
    let config = MatchConfig::for_source(&source)?;
    let mut host = Authority::with_source(config.clone(), config.simulation()?, roster(), source)?;
    let mut replay = Replay::new(host.snapshot());
    let interval = 5 * TICK_RATE;
    for _ in 0..interval {
        replay.record(host.advance()?)?;
    }
    let lobby = host.snapshot();
    host.schedule(host.tick() + 1, Command::Start)?;
    for _ in 0..interval {
        replay.record(host.advance()?)?;
    }
    let arena = host.snapshot();
    let mut late = Replay::new(arena.clone());
    for _ in 0..interval + 29 {
        let frame = host.advance()?;
        late.record(frame.clone())?;
        replay.record(frame)?;
    }
    let valid = host.snapshot();
    let mut invalid = host.advance()?;
    invalid.hash[0] ^= 1;
    for mut recording in [replay, late] {
        let starts_in_lobby = recording.initial.phase == Phase::Lobby;
        recording.record(invalid.clone())?;
        let mut player = recording.into_player()?;
        for _ in 0..2 {
            assert!(player.seek(invalid.tick).is_err());
            assert_eq!(player.snapshot(), &valid);
            assert!(player.advance().is_err());
            assert_eq!(player.snapshot(), &valid);
            if starts_in_lobby {
                player.seek(lobby.tick)?;
                assert_eq!(player.snapshot(), &lobby);
            }
            player.seek(arena.tick)?;
            assert_eq!(player.snapshot(), &arena);
            player.seek(arena.tick + interval)?;
            assert_eq!(player.snapshot().state_hash()?, player.snapshot().hash);
        }
    }
    Ok(())
}
