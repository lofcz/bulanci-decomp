use super::*;
use crate::arena::{self, Hud, RetailAssets};
use crate::font::{load_bitmap_font_from_bytes, BitmapFontProvider};
use bulanci_core::lockstep::{
    Authority, Command, InputFrame, MatchConfig, Predictor, RosterEntry, Snapshot,
};
use bulanci_core::FrameInputs;
use std::path::Path;

struct Scene {
    assets: RetailAssets,
    fonts: BitmapFontProvider,
    canvas: Canvas,
    renderer: Renderer,
}

impl Scene {
    fn new() -> Result<Self> {
        let client = Path::new(env!("CARGO_MANIFEST_DIR"));
        let font = |name: &str| {
            let base = client
                .join("../assets/fonts/bitmap")
                .join(format!("font_{name}"));
            load_bitmap_font_from_bytes(
                &std::fs::read(base.with_extension("png"))?,
                &std::fs::read(base.with_extension("json"))?,
            )
        };
        Ok(Self {
            assets: RetailAssets::load(&client.join("../.."))?,
            fonts: BitmapFontProvider {
                small: font("small")?,
                medium: font("medium")?,
                large: font("large")?,
            },
            canvas: Canvas::new(),
            renderer: futures_lite::future::block_on(Renderer::new(None))?,
        })
    }

    fn render(&mut self, snapshot: &Snapshot, locals: &[u8], hud: &Hud) -> Result<()> {
        self.canvas.clear();
        arena::draw(
            &mut self.canvas,
            &self.assets,
            None,
            &self.fonts,
            &snapshot.simulation.state,
            snapshot.level.as_ref().context("missing arena")?,
            snapshot.simulation.elapsed_ms() as u32,
            locals,
            hud,
        );
        self.renderer.draw(&self.canvas)
    }

    fn capture(&mut self, snapshot: &Snapshot) -> Result<image::RgbaImage> {
        self.render(snapshot, &[0, 1], &Hud::default())?;
        self.renderer.capture()
    }
}

fn started(config: MatchConfig) -> Result<Authority> {
    let players = (0..config.capacity)
        .map(|id| RosterEntry {
            id,
            team: id,
            name: format!("Pillow {id}"),
        })
        .collect();
    let simulation = config.simulation()?;
    let mut host = Authority::new(config, simulation, players)?;
    host.schedule(1, Command::Start)?;
    host.advance()?;
    Ok(host)
}

#[test]
#[ignore = "requires a wgpu adapter and orig/bulanci.exe"]
fn repeated_four_player_frames_reuse_the_image_until_a_texture_changes() -> Result<()> {
    let mut scene = Scene::new()?;
    let snapshot = started(MatchConfig {
        capacity: 4,
        networked: true,
        ..MatchConfig::for_map(65856)?
    })?
    .snapshot();
    let original = scene.capture(&snapshot)?;
    assert!(scene.renderer.headless_submission.take().is_some());
    let sheets = scene.renderer.sheets.len();
    for _ in 0..=MAX_IDLE_FRAMES {
        scene.render(&snapshot, &[0, 1], &Hud::default())?;
    }
    assert!(scene.renderer.headless_submission.is_none());
    assert_eq!(scene.renderer.sheets.len(), sheets);
    assert!(scene.renderer.capture()? == original);
    let mut recolored = snapshot.clone();
    let player = recolored.simulation.player_mut(0).unwrap();
    player.color = (player.color + 1) % 7;
    let changed = scene.capture(&recolored)?;
    assert!(scene.renderer.headless_submission.is_some());
    assert!(changed != original);
    assert!(scene.capture(&snapshot)? == original);
    Ok(())
}

#[test]
#[ignore = "requires a wgpu adapter and orig/bulanci.exe"]
fn predicted_shot_and_rollback_match_both_authoritative_images() -> Result<()> {
    let mut scene = Scene::new()?;
    let mut rejected = started(MatchConfig {
        networked: true,
        input_delay: 17,
        seed: 6592,
        ..MatchConfig::for_map(65856)?
    })?;
    let mut accepted = Authority::from_snapshot(rejected.snapshot())?;
    let mut peer = Predictor::new(rejected.snapshot())?;
    let tick = peer.next_input_tick();
    let shot = InputFrame {
        tick,
        player: 0,
        inputs: FrameInputs {
            shoot: true,
            ..Default::default()
        },
    };
    peer.predict(shot.clone())?;
    peer.advance_to(tick)?;
    let predicted = scene.capture(&peer.snapshot())?;
    accepted.submit(shot)?;
    while rejected.tick() < tick {
        accepted.advance()?;
        peer.receive(rejected.advance()?)?;
    }
    let corrected = scene.capture(&peer.snapshot())?;
    assert!(predicted == scene.capture(&accepted.snapshot())?);
    assert!(corrected == scene.capture(&rejected.snapshot())?);
    let height = peer.simulation().tunables.arena_h as u32;
    assert!(predicted
        .enumerate_pixels()
        .any(|(x, y, p)| y < height && p != corrected.get_pixel(x, y)));
    Ok(())
}

#[test]
#[ignore = "requires a wgpu adapter and orig/bulanci.exe"]
fn steel_drum_dodge_restores_the_projectile_and_target_on_screen_and_in_replay() -> Result<()> {
    use bulanci_core::{replay::Replay, Position, RIGHT};

    const DODGE: u64 = 20;
    const IMPACT: u64 = 27;
    let mut start = started(MatchConfig {
        capacity: 3,
        networked: true,
        ..MatchConfig::for_map(65857)?
    })?
    .snapshot();
    for (id, x, y) in [(0, 80, 149), (1, 80, 194), (2, 480, 140)] {
        let player = start.simulation.player_mut(id).unwrap();
        player.pos = Position::new(x, y);
        player.facing_dir = RIGHT;
    }
    start.hash = start.state_hash()?;
    let mut host = Authority::from_snapshot(start.clone())?;
    let mut peer = Predictor::new(start.clone())?;
    let mut recording = Replay::new(start);
    for tick in 3..=4 {
        for player in [0, 1] {
            let fire = InputFrame {
                tick,
                player,
                inputs: FrameInputs {
                    shoot: tick == 3,
                    ..Default::default()
                },
            };
            host.submit(fire.clone())?;
            peer.predict(fire)?;
        }
    }
    for tick in DODGE..=IMPACT {
        host.submit(InputFrame {
            tick,
            player: 2,
            inputs: FrameInputs {
                down: true,
                ..Default::default()
            },
        })?;
    }
    peer.advance_to(IMPACT)?;
    assert_eq!(peer.world().deaths[0].player_id, 2);
    let predicted = peer.snapshot();
    while host.tick() < IMPACT {
        let frame = host.advance()?;
        if frame.tick < DODGE {
            peer.receive(frame.clone())?;
        }
        recording.record(frame)?;
    }
    assert_eq!(peer.hash(), predicted.hash);
    peer.receive(host.frame(DODGE).unwrap().clone())?;
    assert_eq!(peer.confirmed_tick(), DODGE);
    assert_eq!(peer.hash(), host.hash());
    assert!(peer.world().deaths.is_empty());
    assert_eq!(peer.world().bullets[0].pos, Position::new(450, 143));
    let mut replay = Replay::decode(&recording.encode()?)?.into_player()?;
    let mut scene = Scene::new()?;
    for depth in [ColorDepth::TrueColor, ColorDepth::Rgb565] {
        if depth == ColorDepth::Rgb565 {
            scene.renderer =
                futures_lite::future::block_on(Renderer::with_color_depth(None, depth))?;
        }
        let casualty = scene.capture(&predicted)?;
        let corrected = scene.capture(&peer.snapshot())?;
        assert!(corrected == scene.capture(&host.snapshot())?);
        assert!(
            (450..520)
                .any(|x| (100..210)
                    .any(|y| { casualty.get_pixel(x, y) != corrected.get_pixel(x, y) }))
        );
        replay.seek(24)?;
        let mut corner = replay.snapshot().clone();
        let bullets = &corner.simulation.state.bullets;
        assert_eq!(bullets.len(), 1);
        assert_eq!(bullets[0].owner_id, 0);
        assert_eq!(bullets[0].pos, Position::new(410, 143));
        let visible = scene.capture(&corner)?;
        corner.simulation.state.bullets.clear();
        let floor = scene.capture(&corner)?;
        assert!((410..419)
            .any(|x| (143..148).any(|y| { visible.get_pixel(x, y) != floor.get_pixel(x, y) })));
        replay.seek(IMPACT)?;
        assert!(corrected == scene.capture(replay.snapshot())?);
    }
    Ok(())
}
