#![cfg(not(target_arch = "wasm32"))]

mod support;

use anyhow::{bail, ensure, Context, Result};
use bulanci_client::arena::{self, Hud, RetailAssets};
use bulanci_client::asset::AssetServer;
use bulanci_client::generated::assets::menu::cursor::CURSOR_RETICLE;
use bulanci_client::gfx::{Texture, HEIGHT, WIDTH};
use bulanci_core::assets::AssetFileSystem;
use bulanci_core::engine::EngineSimulation;
use bulanci_core::levels::LevelRuntime;
use bulanci_core::{BonusKind, FrameInputs, RoundRules, Weapon};
use serde::Deserialize;
use std::fs;
use std::path::Path;
use std::sync::Arc;
use support::Reference;

const SCREEN: [u32; 4] = [0, 0, WIDTH, HEIGHT];

#[derive(Deserialize)]
struct Options {
    frames: u32,
    interval: u32,
    #[serde(rename = "scanCodes")]
    scan_codes: Option<Vec<u8>>,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct Event {
    event: String,
    frame: u32,
    tick: u32,
    seed: u32,
    code: u8,
    cursor: Option<[i32; 2]>,
    #[serde(rename = "menuActive")]
    menu_active: Option<bool>,
    gameplay: Option<Gameplay>,
    weapons: Weapons,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct Gameplay {
    polls: u32,
    file: String,
    scene: String,
    stage: String,
    bounds: Vec<i32>,
}

#[derive(Default, Deserialize)]
struct Weapons {
    actions: Vec<Action>,
}

#[derive(Deserialize)]
struct Action {
    op: String,
    kind: Option<usize>,
}

impl Reference {
    fn check(&mut self, dir: &Path, frame: u32, regions: &[[u32; 4]]) -> Result<()> {
        self.check_file(&dir.join(format!("training-{frame:02}.raw")), regions)
    }

    fn check_file(&mut self, path: &Path, regions: &[[u32; 4]]) -> Result<()> {
        let raw = fs::read(path).with_context(|| format!("reading {}", path.display()))?;
        ensure!(
            raw.len() == (WIDTH * HEIGHT * 2) as usize,
            "invalid reference frame"
        );
        self.gpu.draw(&self.canvas)?;
        let image = self.gpu.capture()?;
        self.canvas.clear();
        for &[left, top, right, bottom] in regions {
            for y in top..bottom {
                for x in left..right {
                    let at = ((y * WIDTH + x) * 2) as usize;
                    let expected = u16::from_le_bytes([raw[at], raw[at + 1]]);
                    let [r, g, b, _] = image.get_pixel(x, y).0.map(u16::from);
                    let actual = ((r >> 3) << 11) | ((g >> 2) << 5) | (b >> 3);
                    if actual != expected {
                        bail!(
                            "{} at ({x}, {y}) expected {expected:#06x}, drew {actual:#06x}",
                            path.display()
                        );
                    }
                }
            }
        }
        Ok(())
    }
}

fn training(seed: u32) -> EngineSimulation {
    let mut sim = EngineSimulation::new();
    sim.add_player(0, 0, 124, 235);
    sim.player_mut(0).unwrap().name = "Bulík".to_owned();
    sim.start_round(RoundRules::training(), seed);
    sim
}

fn events(dir: &Path) -> Result<Vec<Event>> {
    let file = dir.join("trace.json");
    let raw = fs::read(&file).with_context(|| format!("reading {}", file.display()))?;
    Ok(serde_json::from_slice(&raw)?)
}

fn compare_menu(sequence: &str, regions: impl Fn(u32) -> &'static [[u32; 4]]) -> Result<usize> {
    use bulanci_client::app::ClientApp;
    use bulanci_client::input::Input;
    use bulanci_client::options::Options;
    use std::time::Duration;

    const WM_LBUTTONDOWN: u32 = 0x0201;
    const NOON_MS: u32 = 12 * 60 * 60 * 1000;

    #[derive(Deserialize)]
    struct MenuCapture {
        clicks: Vec<(u32, u32)>,
        interval: u32,
    }

    let mut capture = Reference::new()?;
    let dir = capture
        .root
        .join("verify/versions9")
        .join(sequence)
        .join("reference");
    let controls: MenuCapture = serde_json::from_slice(&fs::read(dir.join("options.json"))?)?;
    let trace = events(&dir)?;
    let mut args = vec!["--mute".into(), "--seed".into(), NOON_MS.to_string()];
    if trace.iter().find_map(|e| e.menu_active).unwrap_or(true) {
        args.push("--skip-intro".into());
    }
    let mut options = Options::parse(args)?;
    options.data = Some(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../orig/bulanci.exe"));
    let mut app = ClientApp::isolated(&options)?;
    let step = u64::from(controls.interval);
    ensure!(step > 0, "missing capture interval");
    let mut input = Input::default();
    let mut start = None;
    let mut samples = 0;
    for event in trace {
        let Some([x, y]) = event.cursor else { continue };
        let now = event.tick - *start.get_or_insert(event.tick - controls.interval);
        while app.clock.elapsed_ms + step < u64::from(now) {
            app.update(&input, Duration::from_millis(app.clock.elapsed_ms + step))?;
            input.reset();
        }
        input.mouse = (x as f32, y as f32);
        for &(frame, message) in &controls.clicks {
            if frame + 1 == event.frame {
                input.button(message == WM_LBUTTONDOWN);
            }
        }
        app.update(&input, Duration::from_millis(now.into()))?;
        input.reset();
        let bounds = regions(event.frame);
        if bounds.is_empty() {
            continue;
        }
        app.draw(&mut capture.canvas);
        let path = dir.join(format!("menu-{:02}.raw", event.frame));
        capture.check_file(&path, bounds)?;
        samples += 1;
    }
    Ok(samples)
}

#[test]
#[ignore = "requires original game, offscreen GPU and local menu captures"]
fn main_menu_cursor_trail_and_player_portrait() -> Result<()> {
    const PLAYERS: [u32; 4] = [0, 0, WIDTH, 292];
    let samples = compare_menu("player_colors-cs-1.80", |frame| match frame {
        1..=162 => &[SCREEN],
        _ => &[PLAYERS],
    })?;
    assert_eq!(samples, 279);
    Ok(())
}

#[test]
#[ignore = "requires original game, offscreen GPU and Czech poem captures"]
fn menu_poem_scroll_and_fades() -> Result<()> {
    let samples = compare_menu("poems-cs-1.80", |_| &[SCREEN])?;
    assert_eq!(samples, 190);
    Ok(())
}

#[test]
#[ignore = "requires original game, offscreen GPU and Czech history captures"]
fn menu_history_pages_and_posters() -> Result<()> {
    let samples = compare_menu("history_pages-cs-1.80", |_| &[SCREEN])?;
    assert_eq!(samples, 210);
    Ok(())
}

#[test]
#[ignore = "requires original game, offscreen GPU and Czech intro captures"]
fn splash_into_main_menu() -> Result<()> {
    assert_eq!(compare_menu("intro-cs-1.80", |_| &[SCREEN])?, 28);
    Ok(())
}

#[test]
#[ignore = "requires original game, offscreen GPU and Czech quit captures"]
fn menu_credits_and_exit() -> Result<()> {
    assert_eq!(compare_menu("exit-cs-1.80", |_| &[SCREEN])?, 416);
    Ok(())
}

#[test]
#[ignore = "requires original game, offscreen GPU and local gameplay captures"]
fn training_weapons_and_blasts() -> Result<()> {
    for path in [
        "training-test",
        "versions9/weapon_replay-1.80",
        "versions9/blast-1.80/contact",
        "versions9/blast-1.80/remote",
    ] {
        compare_round(path, 65856)?;
    }
    Ok(())
}

#[test]
#[ignore = "requires original game, offscreen GPU and local long round captures"]
fn long_training_round() -> Result<()> {
    compare_round("rounds/long", 65856)
}

#[test]
#[ignore = "requires original game, offscreen GPU and local Steel Works captures"]
fn steel_works_round() -> Result<()> {
    compare_round("rounds/steel", 65857)
}

#[test]
#[ignore = "requires original game, offscreen GPU and local long Steel Works captures"]
fn steel_works_long_round() -> Result<()> {
    compare_round("rounds/steel-long", 65857)
}

fn compare_round(path: &str, level_id: u32) -> Result<()> {
    let mut capture = Reference::new()?;
    let dir = capture.root.join("verify").join(path).join("reference");
    let options: Options = serde_json::from_slice(&fs::read(dir.join("options.json"))?)?;
    let keys = options
        .scan_codes
        .as_deref()
        .unwrap_or(&[205, 57, 57, 203, 57, 57, 200, 57, 208, 57]);
    let trace = events(&dir)?;
    let world = trace
        .iter()
        .find(|e| e.event == "world")
        .context("missing world seed")?;
    let playing = trace
        .iter()
        .find(|e| e.event == "playing")
        .context("missing gameplay")?;
    let mut sim = training(world.seed);
    let (mut runtime, mut level) = LevelRuntime::load(level_id, world.seed, &mut sim)?;
    sim.advance_level_intro(playing.tick - world.tick - options.interval);
    let hud = Hud::default();
    let mut polls = 0;
    let mut frames = 0;
    for event in &trace {
        let Some(game) = event.gameplay.as_ref() else {
            continue;
        };
        while polls < game.polls {
            let key = keys[(polls / 31) as usize % keys.len()];
            let held = polls % 31 < 15;
            let input = FrameInputs {
                up: held && key == 200,
                left: held && key == 203,
                right: held && key == 205,
                down: held && key == 208,
                shoot: held && key == 57,
                ..Default::default()
            };
            polls += 1;
            if polls == game.polls {
                for action in event.weapons.actions.iter().filter(|a| a.op == "pickup") {
                    let kind = action.kind.context("pickup without weapon")?;
                    sim.give_weapon(0, *Weapon::ALL.get(kind).context("unknown weapon")?);
                }
            }
            runtime.step(&mut level, &mut sim, &[Some(input)], options.interval)?;
            if polls < game.polls {
                arena::draw(
                    &mut capture.canvas,
                    &capture.assets,
                    None,
                    &capture.fonts,
                    &sim.state,
                    &level,
                    sim.elapsed_ms() as u32,
                    &[0],
                    &hud,
                );
                capture.canvas.clear();
            }
        }
        arena::draw(
            &mut capture.canvas,
            &capture.assets,
            None,
            &capture.fonts,
            &sim.state,
            &level,
            sim.elapsed_ms() as u32,
            &[0],
            &hud,
        );
        capture
            .check(&dir, event.frame, &[SCREEN])
            .with_context(|| format!("poll {polls}"))?;
        frames += 1;
    }
    assert_eq!(frames, options.frames);
    Ok(())
}

#[test]
#[ignore = "requires original game, offscreen GPU and local community map preview batches"]
fn community_loading_and_first_playable_frame() -> Result<()> {
    let mut capture = Reference::new()?;
    let base = capture.root.join("maps/herniarchiv");
    let mut checked = 0;
    for batch in 1..=4 {
        let dir = base.join(format!("previews/batch{batch}/reference"));
        let mut seed = None;
        for event in events(&dir)? {
            if event.event == "world" {
                seed = Some(event.seed);
            }
            let Some(game) = event.gameplay.filter(|g| g.scene == "loading") else {
                continue;
            };
            let seed = seed.context("missing map seed")?;
            let pack = RetailAssets::load(&base.join("files").join(&game.file))?;
            let mut sim = training(seed);
            let (_, level) = LevelRuntime::load_source(pack.level_source()?, seed, &mut sim)?;
            arena::draw_loading(
                &mut capture.canvas,
                &capture.assets,
                Some(&pack),
                level.preface,
                0,
            );
            capture
                .check(&dir, event.frame, &[SCREEN])
                .with_context(|| game.file.clone())?;
            arena::draw(
                &mut capture.canvas,
                &capture.assets,
                Some(&pack),
                &capture.fonts,
                &sim.state,
                &level,
                0,
                &[0],
                &Hud::default(),
            );
            capture
                .check(&dir, event.frame + 1, &[SCREEN])
                .with_context(|| game.file.clone())?;
            checked += 1;
        }
    }
    assert_eq!(checked, 760);
    Ok(())
}

#[test]
#[ignore = "requires original game, offscreen GPU and local two-player network captures"]
fn player_panels_during_peer_pause_bonus_and_score_change() -> Result<()> {
    let mut capture = Reference::new()?;
    let dir = capture
        .root
        .join("verify/versions17/network_replay-1.80/reference");
    let options: Options = serde_json::from_slice(&fs::read(dir.join("options.json"))?)?;
    let trace = events(&dir)?;
    let seed = trace
        .iter()
        .find(|e| e.event == "lobby")
        .context("missing lobby timestamp")?
        .tick;
    let mut sim = EngineSimulation::new();
    for (id, color, name) in [(0, 0, "Bulík"), (1, 3, "Peer")] {
        sim.add_player(id, color, 0, 0);
        sim.player_mut(id).unwrap().name = name.into();
    }
    sim.start_round(
        RoundRules {
            limit: 120,
            ..RoundRules::default()
        },
        seed,
    );
    let (_, level) = LevelRuntime::load(65856, seed, &mut sim)?;
    let hud = Hud::default();
    let server = AssetServer::new(Arc::new(AssetFileSystem::load()?));
    let tracks = arena::Cursor::load_tracks(&server)?;
    let reticle = Texture::decode(&server.bytes(CURSOR_RETICLE))?;
    let cursor = arena::Cursor::new(&tracks, 1);
    let mut frames = 0;
    let mut paused_frames = 0;
    let mut last_stage = String::new();
    let names = [[16, 504, 104, 517], [153, 504, 241, 517]];
    let portraits = [[18, 536, 68, 576], [155, 536, 205, 576]];
    let digits = [[71, 536, 102, 549], [208, 536, 239, 549]];
    let controls = [names, portraits, digits].concat();
    let mut paused_controls = controls.clone();
    paused_controls.extend([
        [267, 492, 342, 567],
        [0, 529, 267, 530],
        [304, 567, 305, 600],
    ]);
    for event in trace.into_iter().skip_while(|e| e.event != "world") {
        if event.event == "packet" {
            match event.code {
                22 => sim.give_bonus(1, BonusKind::Invisibility),
                23 => sim.player_mut(1).unwrap().invisible = false,
                _ => {}
            }
        }
        let Some(game) = event.gameplay.filter(|g| !g.bounds.is_empty()) else {
            continue;
        };
        let paused = game.stage == "paused";
        sim.set_paused_slots(if paused { 1 << 1 } else { 0 });
        if paused {
            paused_frames += 1;
        }
        if game.stage == "hit" && game.stage != last_stage {
            assert!(sim.hit(1, 0, 1));
            let before_poll = event.tick - options.interval;
            arena::draw(
                &mut capture.canvas,
                &capture.assets,
                None,
                &capture.fonts,
                &sim.state,
                &level,
                before_poll,
                &[0],
                &hud,
            );
            capture.canvas.clear();
        }
        last_stage = game.stage;
        arena::draw(
            &mut capture.canvas,
            &capture.assets,
            None,
            &capture.fonts,
            &sim.state,
            &level,
            event.tick,
            &[0],
            &hud,
        );
        let [x, y] = event.cursor.context("missing cursor position")?;
        cursor.update(paused, event.tick.into(), (x as f32, y as f32));
        cursor.draw(&mut capture.canvas, &tracks, &reticle);
        let regions = if paused { &paused_controls } else { &controls };
        capture.check(&dir, event.frame, regions)?;
        frames += 1;
    }
    assert_eq!((frames, paused_frames), (203, 14));
    Ok(())
}
