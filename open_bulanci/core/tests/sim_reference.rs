use anyhow::Result;
use bulanci_core::engine::EngineSimulation;
use bulanci_core::levels::{LevelRuntime, LevelState};
use bulanci_core::{FrameInputs, GameEvent, Position, RoundRules, Weapon, DOWN, LEFT, RIGHT, UP};

const FIRE: u8 = 4;
const TRAINING_INPUT: &[u8] = &[
    UP, UP, LEFT, FIRE, UP, FIRE, RIGHT, FIRE, DOWN, FIRE, LEFT, FIRE, FIRE, FIRE, UP,
];

struct Training {
    sim: EngineSimulation,
    runtime: LevelRuntime,
    level: LevelState,
    interval_ms: u32,
}

impl Training {
    fn new() -> Result<Self> {
        Self::load(65856, 7380)
    }

    fn load(map: u32, intro_ms: u32) -> Result<Self> {
        Self::recording(map, 7240, intro_ms, 20)
    }

    fn recording(map: u32, seed: u32, intro_ms: u32, interval_ms: u32) -> Result<Self> {
        let mut sim = EngineSimulation::new();
        sim.add_player(0, 0, 124, 235);
        sim.start_round(RoundRules::training(), seed);
        let (runtime, level) = LevelRuntime::load(map, seed, &mut sim)?;
        sim.advance_level_intro(intro_ms);
        Ok(Self {
            sim,
            runtime,
            level,
            interval_ms,
        })
    }

    fn poll(&mut self, poll: usize, actions: &[u8]) -> Result<()> {
        let action = actions[(poll / 31) % actions.len()];
        let held = poll % 31 < 15;
        let input = FrameInputs {
            left: held && action == LEFT,
            right: held && action == RIGHT,
            up: held && action == UP,
            down: held && action == DOWN,
            shoot: held && action == FIRE,
            ..Default::default()
        };
        self.runtime.step(
            &mut self.level,
            &mut self.sim,
            &[Some(input)],
            self.interval_ms,
        )?;
        Ok(())
    }
}

#[test]
fn eight_bit_death_retests_empty_bounds_against_all_three_portals() -> Result<()> {
    let mut game = Training::load(65859, 5020)?;
    for poll in 0..1056 {
        game.poll(poll, TRAINING_INPUT)?;
    }
    assert!(!game.sim.player(0).unwrap().is_alive);
    for zone in &game.level.zones[..3] {
        assert_eq!(zone.occupants, 1);
    }
    assert!(game.sim.state.teleports.is_empty());
    for poll in 1056..1071 {
        game.poll(poll, TRAINING_INPUT)?;
    }
    assert_eq!(
        game.sim.player(125).unwrap().bounds().origin(),
        Position::new(657, 437)
    );
    Ok(())
}

#[test]
fn eight_bit_drops_the_weapon_before_the_guard_timer_at_thirty_seconds() -> Result<()> {
    let mut game = Training::recording(65859, 6766, 5032, 17)?;
    for poll in 0..1765 {
        game.poll(poll, TRAINING_INPUT)?;
    }
    let pickup = game.sim.state.pickups.last().unwrap();
    assert_eq!(pickup.spawned_ms, 30_005);
    assert_eq!(pickup.weapon, Weapon::Mine);
    assert_eq!(pickup.pos, Position::new(483, 339));
    Ok(())
}

#[test]
fn exitus_revive_finishes_the_interrupted_death_in_the_same_message_queue() -> Result<()> {
    let mut game = Training::recording(65860, 6592, 5056, 16)?;
    for poll in 0..1750 {
        game.poll(poll, TRAINING_INPUT)?;
    }
    assert_eq!(game.sim.state.deaths[0].player_id, 32);
    game.poll(1750, TRAINING_INPUT)?;
    assert!(game.sim.state.deaths.is_empty());
    assert_eq!(
        game.sim.state.events,
        [GameEvent::Respawn { player: 32 }; 2]
    );
    assert_eq!(
        game.sim.player(32).unwrap().bounds().origin(),
        Position::new(387, 242)
    );
    Ok(())
}

#[test]
fn exitus_teleports_the_training_bot_before_the_vampire_picks_a_direction() -> Result<()> {
    let mut game = Training::load(65860, 8000)?;
    for poll in 0..300 {
        game.poll(poll, TRAINING_INPUT)?;
    }
    assert!(game
        .sim
        .state
        .events
        .contains(&GameEvent::Teleport { player: 126 }));
    assert_eq!(game.sim.player(126).unwrap().bot.teleport_ms, 14_000);
    assert_eq!(game.sim.player(32).unwrap().bot.wander_ms, 16_000);
    for poll in 300..316 {
        game.poll(poll, TRAINING_INPUT)?;
    }
    assert_eq!(
        game.sim.player(126).unwrap().bounds().origin(),
        Position::new(332, 233)
    );
    assert_eq!(
        game.sim.player(32).unwrap().bounds().origin(),
        Position::new(290, 110)
    );
    Ok(())
}

#[test]
fn exitus_respawn_on_an_armed_mine_starts_the_blast_before_the_next_poll() -> Result<()> {
    let mut game = Training::recording(65860, 6766, 5032, 17)?;
    for poll in 0..2257 {
        game.poll(poll, TRAINING_INPUT)?;
    }
    let blast = &game.sim.state.explosions[0];
    assert_eq!(blast.pos, Position::new(166, 51));
    assert_eq!(blast.started_ms, 2256 * 17);
    for poll in 2257..2265 {
        game.poll(poll, TRAINING_INPUT)?;
    }
    assert!(!game.sim.player(0).unwrap().is_alive);
    assert_eq!(game.sim.state.deaths[0].started_ms, 2265 * 17);
    for poll in 2265..2392 {
        game.poll(poll, TRAINING_INPUT)?;
    }
    assert!(game
        .sim
        .state
        .events
        .contains(&GameEvent::Respawn { player: 0 }));
    assert_eq!(
        game.sim.player(0).unwrap().bounds().origin(),
        Position::new(299, 128)
    );
    Ok(())
}

#[test]
fn bedtime_story_orders_impacts_respawns_and_simultaneous_animation_markers() -> Result<()> {
    let mut game = Training::new()?;
    for tick in 1..=7451 {
        game.poll(tick - 1, TRAINING_INPUT)?;
        let sim = &game.sim;
        let events = &sim.state.events;
        let bird = || {
            let view = game.level.view_at_slot(4).unwrap();
            (view.track, view.frame)
        };
        match tick {
            987 => assert_eq!(sim.player(127).unwrap().bot.teleport_ms, 24720),
            1236 => assert!(events.contains(&GameEvent::Teleport { player: 127 })),
            1244 => {
                let player = sim.player(0).unwrap();
                assert!(!player.is_alive);
                assert_eq!(player.bounds().origin(), Position::new(578, 346));
            }
            1625 => {
                assert!(events.contains(&GameEvent::Respawn { player: 0 }));
                assert!(events.contains(&GameEvent::Fired {
                    player: 126,
                    weapon: Weapon::Pistol,
                }));
            }
            1634 => assert!(events.contains(&GameEvent::Teleport { player: 126 })),
            1645 => assert!(events.contains(&GameEvent::Teleport { player: 125 })),
            2916 => {
                let mouse = game.level.timers[0].as_ref().unwrap();
                assert_eq!(mouse.delay_ms, 7000);
                assert_eq!(bird(), (0, 0));
            }
            4021 => {
                assert_eq!(bird(), (0, 0));
                assert!(events.contains(&GameEvent::Teleport { player: 127 }));
            }
            6340 => {
                assert!(events.contains(&GameEvent::Teleport { player: 126 }));
                assert_eq!(bird(), (3, 0));
            }
            6351 => assert_eq!(sim.player(126).unwrap().pos, Position::new(97, 63)),
            _ => {}
        }
    }
    assert_eq!(game.sim.state.rng_state, 0x44c45453);
    assert_eq!(game.sim.player(0).unwrap().pos, Position::new(51, 287));
    for poll in 7451..7500 {
        game.poll(poll, TRAINING_INPUT)?;
    }
    let player = game.sim.player(0).unwrap();
    assert!(game.sim.state.round.finished);
    assert_eq!((player.kills, player.deaths, player.score), (3, 10, -7));
    Ok(())
}

#[test]
fn with_the_rabbit_present_the_last_bot_timer_precedes_the_bird_marker() -> Result<()> {
    let mut game = Training::recording(65856, 6766, 7038, 17)?;
    for tick in 1..=7606 {
        game.poll(tick - 1, TRAINING_INPUT)?;
        let bot = game.sim.player(127).unwrap();
        match tick {
            75 => {
                assert_eq!(bot.facing_dir, UP);
                assert_eq!(bot.bot.fire_ms, Some(1775));
            }
            7416 => {
                assert!(game
                    .sim
                    .state
                    .events
                    .contains(&GameEvent::Teleport { player: 127 }));
                assert_eq!(bot.bot.teleport_ms, 139072);
                let bird = game.level.view_at_slot(4).unwrap();
                assert_eq!((bird.track, bird.frame), (2, 0));
            }
            7429 => assert_eq!(bot.pos, Position::new(545, 106)),
            _ => {}
        }
    }
    assert_eq!(game.sim.state.rng_state, 0xad5eb673);
    Ok(())
}

#[test]
fn steel_works_revives_simultaneous_blast_victims_in_animation_order() -> Result<()> {
    let mut game = Training::recording(65857, 6766, 5032, 17)?;
    for poll in 0..1472 {
        game.poll(poll, TRAINING_INPUT)?;
    }
    assert!(!game.sim.player(127).unwrap().is_alive);
    assert!(!game.sim.player(0).unwrap().is_alive);
    game.poll(1472, TRAINING_INPUT)?;
    assert_eq!(
        game.sim.state.events,
        [
            GameEvent::Respawn { player: 127 },
            GameEvent::Respawn { player: 0 },
            GameEvent::Fired {
                player: 125,
                weapon: Weapon::Pistol,
            },
        ]
    );
    assert_eq!(
        game.sim.player(127).unwrap().bounds().origin(),
        Position::new(458, 223)
    );
    assert_eq!(
        game.sim.player(0).unwrap().bounds().origin(),
        Position::new(64, 66)
    );
    Ok(())
}

#[test]
fn steel_works_retains_the_teleport_pose_when_a_blast_hits() -> Result<()> {
    let mut game = Training::load(65857, 11300)?;
    let actions = [UP, UP, UP, UP, UP, UP, RIGHT, RIGHT, UP, FIRE, FIRE, FIRE];
    for tick in 1..=7451 {
        game.poll(tick - 1, &actions)?;
        if tick == 5648 {
            let bot = game.sim.player(127).unwrap();
            assert!(!bot.is_alive);
            assert_eq!(bot.facing_dir, UP);
            let blast = game
                .sim
                .state
                .deaths
                .iter()
                .find(|death| death.player_id == bot.id)
                .unwrap();
            assert_eq!(blast.pos, Position::new(367, -35));
        }
    }
    assert_eq!(game.sim.state.rng_state, 0x4612ef88);
    assert_eq!(game.sim.player(0).unwrap().pos, Position::new(553, 6));
    for poll in 7451..7500 {
        game.poll(poll, &actions)?;
    }
    let player = game.sim.player(0).unwrap();
    assert!(game.sim.state.round.finished);
    assert_eq!((player.kills, player.deaths, player.score), (1, 4, -3));
    Ok(())
}

#[test]
fn burst_rocket_and_mine_markers_match_recorded_facing_origins_and_depletion() -> Result<()> {
    let mut game = Training::new()?;
    let mut markers = Vec::new();
    let mut depleted = Vec::new();
    for poll in 0..450 {
        let sim = &mut game.sim;
        match poll {
            93 => sim.give_weapon(0, Weapon::MachineGun),
            341 => sim.give_weapon(0, Weapon::RocketLauncher),
            403 => sim.give_weapon(0, Weapon::Mine),
            _ => {}
        }
        let weapon = sim.player(0).unwrap().weapon;
        let first = sim.state.next_bullet_id;
        game.poll(poll, TRAINING_INPUT)?;
        let sim = &game.sim;
        let actor = sim.player(0).unwrap();
        if poll == 399 {
            assert!(sim.state.teleports.is_empty());
        }
        if poll == 449 {
            let portal = sim.state.teleports.first().unwrap();
            assert_eq!(portal.player_id, 127);
            assert_eq!(portal.source, Position::new(109, 212));
            assert_eq!(portal.destination, Position::new(351, 342));
        }
        if actor.weapon != weapon {
            depleted.push((poll, weapon, actor.weapon));
        }
        for event in &sim.state.events {
            if let GameEvent::WeaponMarker {
                player: 0,
                weapon,
                marker,
            } = *event
            {
                let origin = if weapon == Weapon::Mine {
                    sim.state.mines.first().map(|m| m.pos)
                } else {
                    sim.state
                        .bullets
                        .iter()
                        .find(|b| b.owner_id == 0 && b.id > first)
                        .map(|b| b.pos)
                };
                markers.push((poll, weapon, marker, actor.facing_dir, origin));
            }
        }
    }
    let mut expected = Vec::new();
    for (start, dir, origin) in [
        (97, LEFT, Some(Position::new(622, 398))),
        (159, UP, None),
        (221, RIGHT, Some(Position::new(783, 351))),
        (283, DOWN, Some(Position::new(734, 449))),
    ] {
        for marker in 0..4 {
            expected.push((
                start + marker as usize * 7,
                Weapon::MachineGun,
                marker,
                dir,
                origin,
            ));
        }
    }
    for poll in [349, 383] {
        expected.push((
            poll,
            Weapon::RocketLauncher,
            0,
            LEFT,
            Some(Position::new(616, 401)),
        ));
    }
    expected.push((411, Weapon::Mine, 0, LEFT, Some(Position::new(659, 405))));
    assert_eq!(markers, expected);
    assert_eq!(
        depleted,
        [
            (309, Weapon::MachineGun, Weapon::Pistol),
            (391, Weapon::RocketLauncher, Weapon::Pistol),
            (419, Weapon::Mine, Weapon::Pistol)
        ]
    );
    Ok(())
}

#[test]
fn contact_and_remote_blast_match_hit_order_death_and_respawn() -> Result<()> {
    for remote in [false, true] {
        let mut game = Training::new()?;
        let actions = [
            UP,
            LEFT,
            FIRE,
            FIRE,
            FIRE,
            if remote { UP } else { FIRE },
            FIRE,
            FIRE,
        ];
        let mut damage = Vec::new();
        let mut deaths = Vec::new();
        let mut respawns = Vec::new();
        let detonation = if remote { 186 } else { 170 };
        for poll in 0..320 {
            if poll == 62 {
                game.sim.give_weapon(0, Weapon::Mine);
            }
            if remote && poll == 186 {
                game.sim.give_weapon(0, Weapon::Detonator);
            }
            game.poll(poll, &actions)?;
            let sim = &game.sim;
            if poll == 70 {
                let mine = sim.state.mines.first().unwrap();
                assert_eq!(mine.pos, Position::new(658, 438));
                assert_eq!(mine.placed_ms, 1420);
            }
            if poll == 170 && remote {
                assert!(sim.state.mines[0].armed);
            }
            if poll == detonation {
                assert!(sim.state.mines.is_empty());
                assert_eq!(sim.state.explosions[0].pos, Position::new(623, 405));
            }
            if poll == detonation + 36 {
                assert_eq!(sim.state.explosions[0].frame, 10);
            }
            if poll == detonation + 37 {
                assert!(sim.state.explosions.is_empty());
            }
            if !remote && matches!(poll, 315 | 317 | 319) {
                assert_eq!(
                    sim.player(0).unwrap().weapon_frame,
                    ((poll - 313) / 2) as u8
                );
            }
            for event in &sim.state.events {
                match *event {
                    GameEvent::Hit {
                        victim: 0,
                        attacker: 0,
                        flags,
                    } => damage.push(flags),
                    GameEvent::Death {
                        victim: 0,
                        attacker: 0,
                        flags,
                        ..
                    } => deaths.push((poll, flags)),
                    GameEvent::Respawn { player: 0 } => {
                        respawns.push((poll, sim.player(0).unwrap().bounds().origin()))
                    }
                    _ => {}
                }
            }
        }
        let expected = if remote {
            vec![130; 8]
        } else {
            [128, 131, 130, 129, 128, 131, 130, 129, 128]
                .into_iter()
                .flat_map(|flag| [flag; 4])
                .collect()
        };
        assert_eq!(damage, expected, "remote {remote}");
        assert_eq!(deaths, [(detonation + 8, expected[0])]);
        assert_eq!(respawns, [(detonation + 116, Position::new(-3, -4))]);
    }
    Ok(())
}
