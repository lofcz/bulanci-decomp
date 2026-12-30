#![cfg(not(target_arch = "wasm32"))]

use anyhow::{bail, ensure, Context, Result};
use bulanci_client::arena::{self, Hud, RetailAssets};
use bulanci_client::font::{load_bitmap_font_from_bytes, BitmapFontProvider};
use bulanci_client::gfx::{Canvas, HEIGHT, WIDTH};
use bulanci_client::gpu::Renderer;
use bulanci_core::engine::EngineSimulation;
use bulanci_core::levels::LevelRuntime;
use bulanci_core::{BonusKind, FrameInputs, RoundRules, Weapon};
use serde::Deserialize;
use std::fs;
use std::path::{Path, PathBuf};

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

struct Reference {
    root: PathBuf,
    assets: RetailAssets,
    fonts: BitmapFontProvider,
    gpu: Renderer,
    canvas: Canvas,
}

impl Reference {
    fn new() -> Result<Self> {
        let client = Path::new(env!("CARGO_MANIFEST_DIR"));
        let root = client.ancestors().nth(2).unwrap();
        let font = |name: &str| {
            let path = client
                .join("../assets/fonts/bitmap")
                .join(format!("font_{name}"));
            load_bitmap_font_from_bytes(
                &fs::read(path.with_extension("png"))?,
                &fs::read(path.with_extension("json"))?,
            )
        };
        Ok(Self {
            root: root.join("build"),
            assets: RetailAssets::load(root)?,
            fonts: BitmapFontProvider {
                small: font("small")?,
                medium: font("medium")?,
                large: font("large")?,
            },
            gpu: futures_lite::future::block_on(Renderer::new(None))?,
            canvas: Canvas::new(),
        })
    }

    fn check(&mut self, dir: &Path, frame: u32, regions: &[[u32; 4]]) -> Result<()> {
        let path = dir.join(format!("training-{frame:02}.raw"));
        let raw = fs::read(&path).with_context(|| format!("reading {}", path.display()))?;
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

#[test]
#[ignore = "requires original game, offscreen GPU and local gameplay captures"]
fn training_weapons_and_blasts() -> Result<()> {
    let mut capture = Reference::new()?;
    for path in [
        "training-test",
        "versions9/weapon_replay-1.80",
        "versions9/blast-1.80/contact",
        "versions9/blast-1.80/remote",
    ] {
        let dir = capture.root.join("verify").join(path).join("reference");
        let options: Options = serde_json::from_slice(&fs::read(dir.join("options.json"))?)?;
        let keys = options
            .scan_codes
            .as_deref()
            .unwrap_or(&[205, 57, 57, 203, 57, 57, 200, 57, 208, 57]);
        let trace = events(&dir)?;
        let seed = trace
            .iter()
            .find(|e| e.event == "world")
            .context("missing world seed")?
            .seed;
        let mut sim = training(seed);
        let (mut runtime, mut level) = LevelRuntime::load(65856, seed, &mut sim)?;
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
                let expired = sim.tick_with_elapsed(&[Some(input)], options.interval);
                runtime.tick(&mut level, &mut sim, &expired)?;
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
            capture.check(&dir, event.frame, &[SCREEN])?;
            frames += 1;
        }
        assert_eq!(frames, options.frames);
    }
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
    let mut frames = 0;
    let mut paused_frames = 0;
    let mut last_stage = String::new();
    let names = [[16, 504, 104, 517], [153, 504, 241, 517]];
    let portraits = [[18, 536, 68, 576], [155, 536, 205, 576]];
    let digits = [[71, 536, 102, 549], [208, 536, 239, 549]];
    let controls = [names, portraits, digits].concat();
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
        capture.check(&dir, event.frame, &controls)?;
        frames += 1;
    }
    assert_eq!((frames, paused_frames), (203, 14));
    Ok(())
}
