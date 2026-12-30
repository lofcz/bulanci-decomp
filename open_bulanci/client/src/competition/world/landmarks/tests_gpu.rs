use super::super::{vector, Camera, Scene};
use crate::{gfx::Canvas, gpu::Renderer};
use bulanci_core::arena::{interactions::Watch, map::Map, Frame, Phase, HZ};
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
                tick: (clip.delay_ms + clip.duration() / 4) * HZ / 1000,
                ..Frame::default()
            };
            if let Some([index, lane]) = clip.trigger {
                let sentry = &map.interactions.sentries[usize::from(index)];
                if let Some(shield) = sentry.shield {
                    let hp = map.parts[usize::from(shield)].hit_points(map);
                    frame.destruction = serde_json::from_value(
                        json!({"parts":[{"index":shield,"amount":hp,"broken":true}]}),
                    )?;
                }
                frame.interactions.watches.push(Watch {
                    index,
                    lane,
                    start: sentry.interval,
                });
                frame.tick = sentry.interval + sentry.windup;
            }
            let cel = clip
                .sample(frame.tick, &frame.interactions, &frame.destruction)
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
            tracks += 1;
        }
    }
    assert!(tracks > 0);
    Ok(())
}
