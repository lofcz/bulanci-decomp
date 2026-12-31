use super::*;
use anyhow::{Context, Result};
use bulanci_core::arena::{
    combat::{fire_interval, throw_preview, Combat},
    content, map_id,
    tape::Tape,
    Command, Event, Match, Mode, Pilot, Point, Settings,
};
use serde_json::{json, Value};
use std::fs;
use std::path::Path;
use std::time::Duration;

#[test]
fn mounted_pack_changes_recoil_prediction_sights_and_replay() -> Result<()> {
    const CASE: &str = "BULANCI_RECOIL_TEST_PACK";
    if let Some(path) = std::env::var_os(CASE) {
        return play(Path::new(&path));
    }
    let dir = std::env::temp_dir().join(format!("open-bulanci-weapon-test-{}", std::process::id()));
    fs::create_dir(&dir)?;
    let result = build_and_test(&dir, CASE);
    fs::remove_dir_all(&dir)?;
    result
}

fn build_and_test(dir: &Path, key: &str) -> Result<()> {
    let source = dir.join("source");
    fs::create_dir(&source)?;
    let mut weapons: Value = serde_json::from_slice(content::read("weapons.json").unwrap())?;
    weapons["machine_gun"]["gun"]["recoil"] = json!([0, -150, 100]);
    weapons["machine_gun"]["ammo"] = json!(7);
    weapons["machine_gun"]["fire_ticks"] = json!(4);
    weapons["aim"]["burst_spread"] = json!(0);
    weapons["grenade"]["speed"] = json!(1280);
    weapons["grenade"]["gravity"] = json!(48);
    weapons["grenade"]["fuse_ticks"] = json!(64);
    fs::write(source.join("weapons.json"), serde_json::to_vec(&weapons)?)?;
    let mut movement: Value = serde_json::from_slice(content::read("movement.json").unwrap())?;
    movement["jump_speed"] = json!(1536);
    movement["running_jump_speed"] = json!(1664);
    fs::write(source.join("movement.json"), serde_json::to_vec(&movement)?)?;
    let pack = dir.join("recoil.pack");
    content::build(&source, &pack)?;
    let run = std::process::Command::new(std::env::current_exe()?)
        .env(key, &pack)
        .env("BULANCI_MUTE", "1")
        .arg("mounted_pack_changes_recoil_prediction_sights_and_replay")
        .output()?;
    assert!(
        run.status.success(),
        "{}{}",
        String::from_utf8_lossy(&run.stdout),
        String::from_utf8_lossy(&run.stderr)
    );
    let bytes = fs::read(pack.with_extension("obr"))?;
    assert!(Tape::decode(&bytes).is_err());
    Ok(())
}

fn play(pack: &Path) -> Result<()> {
    content::mount(pack)?;
    let mut settings = Settings::new(Mode::Tdm);
    settings.seats = 2;
    settings.map = map_id("castle")?;
    let mut game = Match::new(settings, true)?;
    game.assign(Pilot::human(0, "Local"))?;
    game.assign(Pilot::human(1, "Target"))?;
    let weapon = Weapon::MachineGun;
    assert_eq!(fire_interval(weapon), 4);
    assert_eq!(game.frame().players[0].ammo[weapon as usize], 7);
    let mut sight = Controls::new(None);
    let mut headings = Vec::new();
    for tick in 1..=10 {
        let target = aim_at(&game.frame().players[0]) + Point::new(240, 0, 0);
        let cmd = Command {
            weapon: Some(weapon),
            aim: target,
            fire: tick < 10,
            jump: tick == 10,
            ..Command::default()
        };
        let mut frame = game.frame().clone();
        frame.tick += 1;
        let mut predicted = frame.players[0].clone();
        Combat::predict(&frame, &mut predicted, cmd);
        game.set(0, cmd)?;
        let frame = game.step()?;
        let actor = &frame.players[0];
        assert_eq!(actor, &predicted);
        for event in &frame.events {
            if let Event::Shot {
                player: 0,
                from,
                to,
                ..
            } = *event
            {
                headings.push((tick, (to.y - from.y) * SLOPE_UNIT / (to.x - from.x)));
            }
        }
        if tick == 1 || tick == 5 {
            sight.focus(frame, actor, Duration::ZERO);
            sight.command.aim = target;
            sight.reticle = sight.camera.project(target);
            let marker = sight.impact_marker(frame, actor);
            let expected = if tick == 1 { -36 } else { 24 };
            let pixel = sight.camera.project(target + Point::new(0, expected, 0));
            assert!((marker[1] - pixel[1].round() as i32).abs() <= 1);
            let mut canvas = Canvas::new();
            sight.crosshair(&mut canvas, frame, actor);
            assert!(canvas.quads.len() > 10);
        }
    }
    assert_eq!(headings, [(1, 0), (5, -150), (9, 100)]);
    assert_eq!(game.frame().players[0].velocity.z, 1536 - 128);
    game.set(0, Command::default())?;
    for _ in 0..40 {
        game.step()?;
    }
    let weapon = Weapon::Flash;
    let mut actor = game.frame().players[0].clone();
    actor.weapon = weapon;
    let aim = aim_at(&actor) + Point::new(120, 0, 0);
    let guide = throw_preview(game.frame(), &actor, aim).unwrap();
    assert_eq!(guide.ticks, 64);
    game.set(
        0,
        Command {
            weapon: Some(weapon),
            aim,
            fire: true,
            ..Default::default()
        },
    )?;
    let frame = game.step()?;
    let grenade = frame.ordnance.iter().find(|p| p.weapon == weapon).unwrap();
    assert_eq!(grenade.velocity, Point::new(1280, 0, 528));
    assert_eq!(grenade.expires, frame.tick + guide.ticks);
    game.set(0, Command::default())?;
    for _ in 0..guide.ticks {
        game.step()?;
    }
    assert!(game
        .frame()
        .events
        .iter()
        .any(|e| matches!(e,Event::Blast{pos,weapon:w} if *pos==guide.landing && *w==weapon)));
    let bytes = game.finish()?.context("recording missing")?.encode()?;
    let replay = Tape::decode(&bytes)?.verify()?;
    assert_eq!(&replay, game.frame());
    fs::write(pack.with_extension("obr"), bytes)?;
    Ok(())
}
