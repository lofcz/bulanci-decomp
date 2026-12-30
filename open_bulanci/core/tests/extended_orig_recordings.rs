//! Extended Bulánci: the simulation replays recordings of the original game.
//!
//! The fixtures in `orig_recordings/` come from the retail 1.80 executable, captured
//! with a Frida tracer while two players shared the keyboard on Vybíjená. Each one
//! holds the RNG seed, the key presses with their timestamps and every change of a
//! player's collision box, life and score. `extended/tools/orig_to_fixture.py`
//! converts the raw captures. Times are milliseconds after the weapon timer started.
//!
//! The test drives the simulation in 1 ms steps, applies each key at the millisecond
//! the original received it and compares the sequence of positions, deaths and
//! respawns. The original reports a change when it redraws, so a recorded time may
//! trail the simulated one by up to a frame.

use anyhow::{bail, Result};
use bulanci_core::engine::EngineSimulation;
use bulanci_core::levels::{LevelIntro, LevelRole, LevelRuntime, LevelSource};
use bulanci_core::{FrameInputs, GameEvent, RoundRules, UP};

const VYBIJENA: u32 = 65855;
/// A recorded change may trail the simulated one by one redraw.
const MAX_LAG_MS: i64 = 20;
/// Both clocks are cut to whole milliseconds and a 1 ms step reports a change at
/// its end, so a simulated change may also come up to 2 ms after the recorded one.
const QUANTUM_MS: i64 = 2;

#[derive(Default)]
struct Recording {
    seed: u32,
    keys: Vec<(i64, usize, &'static str, bool)>,
    positions: Vec<(i64, usize, i32, i32)>,
    alive: Vec<(i64, usize, bool)>,
    scores: Vec<(i64, usize, i32, i32)>,
}

fn parse(text: &'static str) -> Result<Recording> {
    let mut rec = Recording::default();
    for line in text.lines().filter(|l| !l.trim().is_empty()) {
        let f: Vec<&'static str> = line.split_whitespace().collect();
        let n = |i: usize| -> Result<i64> { Ok(f[i].parse::<i64>()?) };
        match f[0] {
            "seed" => rec.seed = n(1)? as u32,
            "t0" => {}
            "key" => rec.keys.push((n(1)?, n(2)? as usize, f[3], n(4)? == 1)),
            "pos" => rec
                .positions
                .push((n(1)?, n(2)? as usize, n(3)? as i32, n(4)? as i32)),
            "alive" => rec.alive.push((n(1)?, n(2)? as usize, n(3)? == 1)),
            "score" => rec
                .scores
                .push((n(1)?, n(2)? as usize, n(3)? as i32, n(4)? as i32)),
            other => bail!("unknown fixture line {other}"),
        }
    }
    Ok(rec)
}

#[derive(Default)]
struct Run {
    positions: Vec<(i64, usize, i32, i32)>,
    scores: Vec<(i64, usize, i32, i32)>,
    log: Vec<String>,
}

fn simulate(rec: &Recording, end_ms: i64) -> Result<Run> {
    let mut sim = EngineSimulation::new();
    sim.add_player(0, 0, 0, 0);
    sim.add_player(1, 1, 0, 0);
    sim.start_round(RoundRules::default(), rec.seed);
    let (mut runtime, mut level) = LevelRuntime::load_with_intro(
        LevelSource::stock(VYBIJENA)?,
        rec.seed,
        &mut sim,
        LevelRole::Offline,
        LevelIntro::default(),
    )?;
    let mut inputs = [FrameInputs::default(); 2];
    let mut next_key = 0;
    let mut run = Run::default();
    let mut last_pos = [None; 2];
    let mut last_score = [(0, 0); 2];
    let mut pickups = Vec::new();
    for now in 0..end_ms {
        while next_key < rec.keys.len() && rec.keys[next_key].0 <= now {
            let (_, player, action, down) = rec.keys[next_key];
            let input = &mut inputs[player];
            match action {
                "up" => input.up = down,
                "down" => input.down = down,
                "left" => input.left = down,
                "right" => input.right = down,
                "fire" => input.shoot = down,
                "switch" => input.next_weapon = down,
                _ => bail!("unknown action {action}"),
            }
            next_key += 1;
        }
        runtime.step(&mut level, &mut sim, &[Some(inputs[0]), Some(inputs[1])], 1)?;
        let t = now + 1;
        for event in &sim.state.events {
            match event {
                GameEvent::Death { .. }
                | GameEvent::Respawn { .. }
                | GameEvent::Pickup { .. }
                | GameEvent::Fired { .. }
                | GameEvent::Explosion { .. } => run.log.push(format!("{t:>6} {event:?}")),
                _ => {}
            }
        }
        let now_pickups: Vec<_> = sim
            .state
            .pickups
            .iter()
            .map(|p| (p.weapon, p.pos.x, p.pos.y))
            .collect();
        if now_pickups != pickups {
            run.log.push(format!("{t:>6} pickups {now_pickups:?}"));
            pickups = now_pickups;
        }
        let w = sim.tunables.player_w;
        let h = sim.tunables.player_h;
        for p in sim.state.players.iter().filter(|p| p.id < 2) {
            let slot = usize::from(p.id);
            // The original moves the collision box with the sideways walking sway.
            let (sx, sy) = if p.facing_dir < UP {
                (0, p.sway)
            } else {
                (p.sway, 0)
            };
            let pos = (p.pos.x - w / 2 + sx, p.pos.y + 31 - h + sy);
            if last_pos[slot] != Some(pos) {
                run.positions.push((t, slot, pos.0, pos.1));
                last_pos[slot] = Some(pos);
            }
            if last_score[slot] != (p.kills, p.deaths) {
                run.scores.push((t, slot, p.kills, p.deaths));
                last_score[slot] = (p.kills, p.deaths);
            }
        }
    }
    Ok(run)
}

/// Compares one player's sequence of positions. The original reports a player
/// only once something about them changes, so its first entry is compared with
/// where the simulated player stands at that time, and the following entries
/// with the simulated changes after it.
fn compare_positions(rec: &Recording, run: &Run, slot: usize, report: &mut Vec<String>) -> usize {
    let orig: Vec<_> = rec.positions.iter().filter(|p| p.1 == slot).collect();
    let all: Vec<_> = run.positions.iter().filter(|p| p.1 == slot).collect();
    let Some(first) = orig.first() else {
        return 0;
    };
    let start = all
        .iter()
        .rposition(|p| p.0 <= first.0 + QUANTUM_MS)
        .unwrap_or(0);
    let ours = &all[start..];
    let mut bad = 0;
    for (i, o) in orig.iter().enumerate() {
        let Some(s) = ours.get(i) else {
            report.push(format!(
                "P{} #{i}: original ({}, {}) at {}, simulation has nothing",
                slot + 1,
                o.2,
                o.3,
                o.0
            ));
            bad += 1;
            continue;
        };
        let lag = o.0 - s.0;
        let place_ok = (o.2, o.3) == (s.2, s.3);
        let time_ok = i == 0 || (-QUANTUM_MS..=MAX_LAG_MS).contains(&lag);
        if !place_ok || !time_ok {
            bad += 1;
            report.push(format!(
                "P{} #{i}: original ({}, {}) at {}, simulation ({}, {}) at {} (lag {lag} ms)",
                slot + 1,
                o.2,
                o.3,
                o.0,
                s.2,
                s.3,
                s.0
            ));
        }
    }
    if ours.len() > orig.len() {
        bad += ours.len() - orig.len();
        for s in &ours[orig.len()..] {
            report.push(format!(
                "P{} extra simulated ({}, {}) at {}",
                slot + 1,
                s.2,
                s.3,
                s.0
            ));
        }
    }
    bad
}

fn check(name: &str, text: &'static str) -> Result<()> {
    let rec = parse(text)?;
    let end = rec.positions.iter().map(|p| p.0).max().unwrap_or(0) + 500;
    let run = simulate(&rec, end)?;
    let mut report = Vec::new();
    let mut bad = 0;
    for slot in 0..2 {
        bad += compare_positions(&rec, &run, slot, &mut report);
    }
    let orig_scores: Vec<_> = rec.scores.iter().filter(|s| (s.2, s.3) != (0, 0)).collect();
    let sim_scores: Vec<_> = run.scores.iter().filter(|s| (s.2, s.3) != (0, 0)).collect();
    for (i, o) in orig_scores.iter().enumerate() {
        match sim_scores.get(i) {
            Some(s)
                if (s.1, s.2, s.3) == (o.1, o.2, o.3)
                    && (-QUANTUM_MS..=MAX_LAG_MS).contains(&(o.0 - s.0)) => {}
            other => {
                bad += 1;
                report.push(format!("score #{i}: original {o:?}, simulation {other:?}"));
            }
        }
    }
    if std::env::var_os("EXTENDED_VERBOSE").is_some() || bad > 0 {
        eprintln!(
            "== {name}: {} recorded positions, {bad} differences",
            rec.positions.len()
        );
        for line in report.iter().take(40) {
            eprintln!("  {line}");
        }
        for line in &run.log {
            eprintln!("  {line}");
        }
    }
    if bad > 0 {
        bail!("{name}: {bad} differences from the original recording");
    }
    Ok(())
}

#[test]
fn replays_original_recording_hit() -> Result<()> {
    check("orig_hit", include_str!("orig_recordings/orig_hit.txt"))
}

#[test]
fn replays_original_recording_hit2() -> Result<()> {
    check("orig_hit2", include_str!("orig_recordings/orig_hit2.txt"))
}
