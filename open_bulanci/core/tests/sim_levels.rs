use anyhow::Result;
use bulanci_core::engine::{EngineSimulation, TICK_RATE};
use bulanci_core::levels::{LevelRuntime, STOCK_LEVELS};
use bulanci_core::{FrameInputs, Position, RoundRules, LEFT, RIGHT, UP};

#[test]
fn training_matches_the_recorded_seeded_spawn_sequence() -> Result<()> {
    let mut sim = EngineSimulation::new();
    sim.add_player(0, 0, 0, 0);
    sim.start_round(RoundRules::training(), 6592);
    let (mut runtime, mut level) = LevelRuntime::load(65856, 6592, &mut sim)?;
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
    let expected = [
        [737, 22, 801, 84],
        [744, 22, 805, 84],
        [747, 22, 807, 84],
        [747, 23, 807, 85],
        [747, 20, 810, 82],
        [747, 22, 811, 84],
    ];
    for (frame, bounds) in expected.iter().enumerate() {
        for _ in 0..if frame == 0 { 1 } else { 3 } {
            let expired = sim.tick(&[Some(FrameInputs {
                right: frame < 5,
                ..Default::default()
            })]);
            runtime.tick(&mut level, &mut sim, &expired)?;
        }
        let r = sim.player(0).unwrap().bounds();
        assert_eq!([r.x1, r.y1, r.x2, r.y2], *bounds, "step {frame}");
    }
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
            let expired = sim.tick(&inputs);
            runtime.tick(&mut level, &mut sim, &expired)?;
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
