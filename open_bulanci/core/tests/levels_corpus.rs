use anyhow::{ensure, Context, Result};
use bulanci_core::engine::EngineSimulation;
use bulanci_core::levels::{LevelRuntime, LevelSource, LevelState, ViewKind};
use bulanci_core::RoundRules;
use serde::Deserialize;
use std::{collections::BTreeMap, fs, path::Path};

#[derive(Deserialize)]
struct Description {
    id: String,
    title: String,
    version: i32,
    guid: String,
}

#[derive(Deserialize)]
struct Trace {
    calls: BTreeMap<String, usize>,
}

fn exercise(bytes: &[u8], script: &Description, trace: &Trace) -> Result<()> {
    let source = LevelSource::from_eap(bytes)?;
    let mut sim = EngineSimulation::new();
    sim.add_player(0, 0, 0, 0);
    sim.start_round(RoundRules::training(), 6592);
    let (mut runtime, mut level) = LevelRuntime::load_source(source, 6592, &mut sim)?;
    let description = &level.descriptor;
    ensure!(
        description.title == script.title
            && description.guid == script.guid
            && description.version == script.version,
        "unexpected Describe result {description:?}"
    );
    let calls = |op: &str| trace.calls.get(op).copied().unwrap_or_default();
    let views = |kind| {
        level
            .views
            .iter()
            .filter(|v| v.inserted && v.kind == kind)
            .count()
    };
    let obstacles = &sim.state.script_obstacles;
    for (op, count) in [
        (
            "InsertView",
            level.views.iter().filter(|v| v.inserted).count(),
        ),
        ("CreateImage", views(ViewKind::Image)),
        ("CreateMine", views(ViewKind::Mine)),
        ("CreateObstacle", views(ViewKind::Obstacle)),
        ("CreateObstacle", obstacles.len()),
        (
            "EnableFireThrough",
            obstacles.iter().filter(|o| o.fire_through).count(),
        ),
    ] {
        ensure!(
            calls(op) == count,
            "expected {} {op} calls, observed {count}",
            calls(op)
        );
    }
    ensure!(
        level.zones.len() == calls("DefineSimpleTraceArea") + calls("DefineTraceArea"),
        "trace area count differs"
    );
    ensure!(sim.state.teleports.is_empty(), "teleport during startup");
    sim.validate().map_err(anyhow::Error::msg)?;
    level.validate()?;
    let checkpoint = postcard::to_allocvec(&(&sim, &level))?;
    let (mut replay, mut restored): (EngineSimulation, LevelState) =
        postcard::from_bytes(&checkpoint)?;
    let mut restored_runtime = LevelRuntime::restore(&restored)?;
    for zone in level.zones.clone().into_iter().map(Some).chain([None]) {
        for (engine, state, vm) in [
            (&mut sim, &mut level, &mut runtime),
            (&mut replay, &mut restored, &mut restored_runtime),
        ] {
            if let Some(zone) = &zone {
                engine.teleport(0, zone.bounds.x1, zone.bounds.y1, true);
            }
            for _ in 0..60 {
                let expired = engine.tick(&[]);
                vm.tick(state, engine, &expired)?;
            }
        }
        ensure!(sim == replay && level == restored, "restored game diverged");
    }
    level.validate()?;
    runtime.shutdown(&mut level, &mut sim)?;
    ensure!(
        sim.state.script_obstacles.is_empty(),
        "leftover collision objects"
    );
    Ok(())
}

#[test]
#[ignore = "requires local community EAP archives and the reference scan"]
fn community_scripts_match_reference_and_replay_through_zones() -> Result<()> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../build/maps/herniarchiv");
    let scripts: Vec<Description> =
        serde_json::from_slice(&fs::read(root.join("script-scan.json"))?)?;
    let mut traces: BTreeMap<String, Trace> =
        serde_json::from_slice(&fs::read(root.join("field-usage.json"))?)?;
    ensure!(!scripts.is_empty(), "empty script scan");
    for script in scripts {
        let name = format!("{}.eap", script.id);
        let trace = traces
            .remove(&name)
            .with_context(|| format!("missing trace for {name}"))?;
        let bytes = fs::read(root.join("files").join(&name)).with_context(|| name.clone())?;
        exercise(&bytes, &script, &trace).context(name)?;
    }
    ensure!(
        traces.is_empty(),
        "reference traces missing from script scan"
    );
    Ok(())
}
