use anyhow::Result;
use bulanci_core::engine::{EngineSimulation, TICK_RATE};
use bulanci_core::levels::{LevelRuntime, STOCK_LEVELS};
use bulanci_core::{FrameInputs, Position, RoundRules, LEFT, RIGHT, UP};

#[test]
fn training_reproduces_recorded_placements_and_every_change_in_player_bounds() -> Result<()> {
    let mut sim = EngineSimulation::new();
    sim.add_player(0, 0, 0, 0);
    sim.start_round(RoundRules::training(), 6592);
    let (mut runtime, mut level) = LevelRuntime::load(65856, 6592, &mut sim)?;
    assert_eq!(sim.state.rng_state, 0xe0c70452);
    let placements = sim
        .state
        .players
        .iter()
        .map(|p| (p.id, p.color, p.pos, p.facing_dir))
        .collect::<Vec<_>>();
    assert_eq!(
        placements,
        [
            (0, 0, Position::new(764, 53), LEFT),
            (125, 3, Position::new(590, 350), UP),
            (126, 0, Position::new(249, 208), RIGHT),
            (127, 3, Position::new(114, 461), RIGHT),
        ]
    );
    let mut changes = Vec::new();
    for frame in 0..=248 {
        let held = frame % 31 < 15;
        let action = frame / 31;
        let inputs = [Some(FrameInputs {
            right: held && action == 0,
            left: held && action == 3,
            up: held && action == 6,
            down: held && action == 8,
            shoot: held && matches!(action, 1 | 2 | 4 | 5 | 7),
            ..Default::default()
        })];
        let dt = sim.next_tick_ms();
        runtime.step(&mut level, &mut sim, &inputs, dt)?;
        let r = sim.player(0).unwrap().bounds();
        let bounds = [r.x1, r.y1, r.x2, r.y2];
        if changes.last().map(|(_, b)| *b) != Some(bounds) {
            changes.push((frame, bounds));
        }
    }
    assert_eq!(
        changes,
        [
            (0, [737, 22, 801, 84]),
            (3, [744, 22, 805, 84]),
            (6, [747, 22, 807, 84]),
            (9, [747, 23, 807, 85]),
            (12, [747, 20, 810, 82]),
            (15, [747, 22, 811, 84]),
            (93, [739, 22, 802, 84]),
            (96, [735, 22, 796, 84]),
            (99, [726, 22, 786, 84]),
            (102, [720, 23, 779, 85]),
            (105, [709, 20, 771, 82]),
            (108, [703, 22, 766, 84]),
            (186, [711, 22, 766, 84]),
            (189, [712, 18, 767, 80]),
            (192, [714, 8, 769, 70]),
            (195, [713, 0, 768, 62]),
            (198, [711, -4, 766, 58]),
            (201, [711, -8, 766, 54]),
            (248, [711, -8, 766, 76]),
        ]
    );
    Ok(())
}

#[test]
fn stock_levels_play_through_the_first_three_minutes() -> Result<()> {
    for key in STOCK_LEVELS {
        let mut sim = EngineSimulation::new();
        sim.add_player(0, 0, 100, 100);
        sim.add_player(1, 3, 500, 300);
        let seed = 123456;
        sim.start_round(RoundRules::default(), seed);
        let (mut runtime, mut level) = LevelRuntime::load(key, seed, &mut sim)?;
        let duration = sim.state.round.rules.limit as u64 * TICK_RATE;
        for tick in 0..duration {
            let inputs = [0, 1].map(|id| {
                let movement = (tick / 67 + id * 2) % 4;
                Some(FrameInputs {
                    left: movement == 0,
                    right: movement == 2,
                    up: movement == 1,
                    down: movement == 3,
                    shoot: tick % (31 + id) == 0,
                    next_weapon: tick % 541 == 0,
                })
            });
            let dt = sim.next_tick_ms();
            runtime.step(&mut level, &mut sim, &inputs, dt)?;
            if tick % TICK_RATE == 0 {
                sim.validate()
                    .unwrap_or_else(|e| panic!("level {key} at {tick}: {e}"));
            }
        }
        assert!(sim.state.round.finished, "{key}");
        assert_eq!(sim.state.tick, duration);
        assert!(sim.state.next_bullet_id > 0);
        sim.validate().unwrap();
        level.validate()?;
    }
    Ok(())
}
