use super::super::{vector, Camera, Scene};
use crate::{gfx::Canvas, gpu::Renderer};
use bulanci_core::arena::{
    combat::Combat,
    interactions::{on_break, Watch},
    map::Map,
    Frame, Phase, HZ,
};
use serde_json::json;

#[test]
#[ignore = "requires a wgpu adapter"]
fn every_landmark_track_reaches_the_final_image() -> anyhow::Result<()> {
    let capture = std::env::var_os("BULANCI_CAPTURE_LANDMARKS").map(std::path::PathBuf::from);
    if let Some(dir) = &capture {
        std::fs::create_dir_all(dir)?;
    }
    let mut renderer = futures_lite::future::block_on(Renderer::new(None))?;
    let mut canvas = Canvas::new();
    let mut draw = |scene: Scene| -> anyhow::Result<image::RgbaImage> {
        canvas.clear();
        canvas.world = Some(scene);
        renderer.draw(&canvas)?;
        renderer.capture()
    };
    let mut tracks = 0;
    for id in 0..Map::count() {
        let map = Map::get(id);
        for clip in &map.interactions.animations {
            let mut frame = Frame {
                map: id,
                phase: Phase::Live,
                tick: (clip.pauses_ms.first().copied().unwrap_or_default() + clip.duration() / 6)
                    * HZ
                    / 1000,
                ..Frame::default()
            };
            let mut broken = Vec::new();
            if let Some(shield) = map
                .interactions
                .sentries
                .iter()
                .find(|s| Some(s.body) == clip.part)
                .and_then(|s| s.shield)
            {
                broken.push(shield);
                on_break(&mut frame, shield);
            }
            if let Some([index, lane]) = clip.trigger {
                let sentry = &map.interactions.sentries[usize::from(index)];
                frame.interactions.watches.push(Watch {
                    index,
                    lane,
                    start: sentry.interval,
                });
                frame.tick = sentry.interval + sentry.windup;
            }
            if clip.on_break {
                let part = clip.part.unwrap();
                broken.push(part);
                on_break(&mut frame, part);
                let start = clip
                    .stages
                    .len()
                    .checked_sub(1)
                    .map_or(0, |i| clip.frames[i].end_ms);
                frame.tick += (clip.duration() - start) * HZ / 4000;
            }
            broken.sort_unstable();
            let parts: Vec<_> = broken
                .into_iter()
                .map(|id| {
                    let hp = map.parts[usize::from(id)].hit_points(map);
                    json!({"index":id,"amount":hp,"broken":true})
                })
                .collect();
            frame.destruction = serde_json::from_value(json!({"parts":parts}))?;
            assert!(frame.destruction.valid(map));
            let cel = clip
                .sample(
                    frame.tick,
                    frame.seed,
                    &frame.interactions,
                    &frame.destruction,
                )
                .unwrap();
            let feet = clip.anchor + cel.offset;
            let [x, y, z] = vector(feet);
            let height = f32::from(clip.height) * f32::from(clip.scale) * 0.001;
            let camera = Camera {
                center: [x, y, z + height * 0.7],
                zoom: (300. / height).min(1.75),
                ..Camera::default()
            };
            let mut background = Scene::new(camera, &frame);
            let old = background.sprites.len();
            background.sprites.retain(|s| s.feet != feet);
            assert_eq!(background.sprites.len() + 1, old, "{}", clip.texture);
            let before = draw(background)?;
            let during = draw(Scene::new(camera, &frame))?;
            if let Some(dir) = &capture {
                let name = std::path::Path::new(&clip.texture).file_name().unwrap();
                during.save(dir.join(name))?;
            }
            let changed = before
                .pixels()
                .zip(during.pixels())
                .filter(|(a, b)| a != b)
                .count();
            assert!(
                changed > 100,
                "{} is occluded ({changed} pixels)",
                clip.texture
            );
            if let Some([index, _]) = clip.trigger.filter(|_| !clip.on_break) {
                let sentry = &map.interactions.sentries[usize::from(index)];
                let mut empty = frame.clone();
                Combat::default().step(&mut empty, &[]);
                if sentry.retreat_if_empty {
                    let retract = sentry.exposure.unwrap()[1];
                    empty.tick += (sentry.duration - retract) / 3;
                    frame.tick = empty.tick;
                    let shot = draw(Scene::new(camera, &frame))?;
                    let empty_lane = draw(Scene::new(camera, &empty))?;
                    empty.interactions.watches.clear();
                    let hidden = draw(Scene::new(camera, &empty))?;
                    if let Some(dir) = &capture {
                        let name = std::path::Path::new(&clip.texture).file_name().unwrap();
                        empty_lane.save(dir.join(format!("retreat-{}", name.to_string_lossy())))?;
                    }
                    for other in [&hidden, &shot] {
                        let changed = other
                            .pixels()
                            .zip(empty_lane.pixels())
                            .filter(|(a, b)| a != b)
                            .count();
                        assert!(changed > 100, "missing retraction for {}", clip.texture);
                    }
                } else {
                    let empty_lane = draw(Scene::new(camera, &empty))?;
                    assert!(during == empty_lane, "interrupted {}", clip.texture);
                }
            }
            tracks += 1;
        }
    }
    assert!(tracks > 0);
    Ok(())
}

#[test]
#[ignore = "requires a wgpu adapter"]
fn vampire_visible_in_play_and_preview_from_patrol_to_ghost() -> anyhow::Result<()> {
    use bulanci_core::arena::{interactions::vampire::Action, map_id, Actor, Command, Point, SOLO};
    use std::sync::Arc;
    let capture = std::env::var_os("BULANCI_CAPTURE_LANDMARKS").map(std::path::PathBuf::from);
    if let Some(dir) = &capture {
        std::fs::create_dir_all(dir)?;
    }
    let mut renderer = futures_lite::future::block_on(Renderer::new(None))?;
    let mut canvas = Canvas::new();
    let mut draw = |scene: Scene| -> anyhow::Result<image::RgbaImage> {
        canvas.clear();
        canvas.world = Some(scene);
        renderer.draw(&canvas)?;
        renderer.capture()
    };
    let id = map_id("retail_exitus").unwrap();
    let mut frame = Frame {
        map: id,
        phase: Phase::Live,
        tick: 1,
        ..Default::default()
    };
    let preview = Arc::new(Map::preview(&Map::source(id))?);
    let mut combat = Combat::default();
    combat.step(&mut frame, &[]);
    let v = &mut frame.interactions.vampires[0];
    v.pos = Point::new(768, 672, 0);
    v.facing = bulanci_core::RIGHT;
    let mut target = Actor {
        connected: true,
        team: SOLO,
        ..Actor::default()
    };
    target.spawn(Point::new(948, 672, 0), 0);
    frame.players.push(target);
    let mut capture_state = |tag: &str, frame: &Frame, yaw: f32| -> anyhow::Result<()> {
        let v = frame.interactions.vampires[0];
        let [x, y, z] = vector(v.pos);
        let camera = Camera {
            center: [x, y, z + 30.],
            zoom: 5.,
            yaw,
            ..Camera::default()
        };
        let live = draw(Scene::new(camera, frame))?;
        let edited = draw(Scene::preview_state(
            camera,
            preview.clone(),
            1,
            frame.tick,
            &frame.interactions,
            &frame.destruction,
        ))?;
        let mut hidden = frame.clone();
        hidden.interactions.vampires.clear();
        let base = draw(Scene::new(camera, &hidden))?;
        if let Some(dir) = &capture {
            live.save(dir.join(format!("vampire-{tag}.png")))?;
        }
        assert!(live == edited, "{tag} differs in preview");
        let pixels = base
            .pixels()
            .zip(live.pixels())
            .filter(|(a, b)| a != b)
            .count();
        if v.opacity(frame.tick) == 0 {
            assert_eq!(pixels, 0, "{tag}");
        } else {
            assert!(pixels > 250, "{tag} missing ({pixels} pixels)");
        }
        Ok(())
    };
    for (angle, tag) in [(0., "right"), (90., "up"), (180., "left"), (270., "down")] {
        capture_state(tag, &frame, f32::to_radians(angle))?;
    }
    frame.tick += 2 * HZ;
    combat.step(&mut frame, &[Command::default()]);
    assert_eq!(frame.interactions.vampires[0].action, Action::Aim);
    capture_state("aim", &frame, 0.)?;
    for _ in 0..HZ / 2 + 5 {
        frame.tick += 1;
        combat.step(&mut frame, &[Command::default()]);
    }
    assert_eq!(frame.interactions.vampires[0].action, Action::Burst);
    capture_state("burst", &frame, 0.)?;
    let aim = frame.interactions.vampires[0].center();
    for t in 0..HZ / 2 {
        frame.tick += 1;
        combat.step(
            &mut frame,
            &[Command {
                aim,
                fire: t == 0,
                ..Default::default()
            }],
        );
        if !frame.interactions.vampires[0].alive() {
            break;
        }
    }
    assert_eq!(frame.interactions.vampires[0].action, Action::Fall);
    for age in 1..=158 {
        frame.tick += 1;
        combat.step(&mut frame, &[Command::default()]);
        match age {
            15 => capture_state("fall", &frame, 0.)?,
            84 => capture_state("ghost", &frame, 0.)?,
            128 => capture_state("hidden", &frame, 0.)?,
            158 => capture_state("fade", &frame, 0.)?,
            _ => {}
        }
    }
    Ok(())
}
