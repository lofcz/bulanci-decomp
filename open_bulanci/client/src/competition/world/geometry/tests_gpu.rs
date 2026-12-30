use super::super::Scene;
use super::*;
use crate::{gfx::Canvas, gpu::Renderer};
use bulanci_core::arena::{Frame, Phase};
use serde_json::json;
use std::sync::Arc;

#[test]
#[ignore = "requires a wgpu adapter"]
fn breaking_cover_and_revising_editor_instances_refresh_the_final_frame() -> anyhow::Result<()> {
    let mut renderer = futures_lite::future::block_on(Renderer::new(None))?;
    let mut canvas = Canvas::new();
    let mut draw = |scene: Scene, name: &str| -> anyhow::Result<image::RgbaImage> {
        canvas.clear();
        canvas.world = Some(scene);
        renderer.draw(&canvas)?;
        let frame = renderer.capture()?;
        if let Some(dir) = std::env::var_os("BULANCI_CAPTURE_SCENERY") {
            let path = std::path::Path::new(&dir);
            std::fs::create_dir_all(path)?;
            frame.save(path.join(format!("{name}.png")))?;
        }
        Ok(frame)
    };
    let changed = |a: &image::RgbaImage, b: &image::RgbaImage| {
        (228..372)
            .flat_map(|y| (304..496).map(move |x| (x, y)))
            .filter(|&(x, y)| a.get_pixel(x, y) != b.get_pixel(x, y))
            .count()
    };
    for (slug, name) in [("castle", "sack"), ("grove", "sign")] {
        let map = map_by_slug(slug);
        let (index, part) = map
            .parts
            .iter()
            .enumerate()
            .find(|(_, p)| p.mesh == name)
            .unwrap();
        let camera = Camera {
            center: vector(part.center()),
            zoom: 5.,
            yaw: -0.2,
            pitch: 0.72,
        };
        let mut frame = Frame {
            map: map.id,
            phase: Phase::Live,
            ..Frame::default()
        };
        let intact = draw(Scene::new(camera, &frame), name)?;
        frame.destruction = serde_json::from_value(
            json!({"parts":[{"index":index,"amount":part.hit_points(map),"broken":true}]}),
        )?;
        assert!(frame.destruction.valid(map));

        let broken = draw(Scene::new(camera, &frame), &format!("{name}-broken"))?;
        assert!(
            changed(&intact, &broken) > 1000,
            "retained {name} after breaking"
        );
        frame.destruction = Default::default();
        let restored = draw(Scene::new(camera, &frame), &format!("{name}-reset"))?;
        assert_eq!(changed(&intact, &restored), 0, "stale damage after reset");
    }

    let map = map_by_slug("mill");
    let mut source = Map::source(map.id);
    let anchor = map.spawns[0][0];
    let [x, y, z] = vector(anchor);
    let camera = Camera {
        center: [x, y, z + 22.],
        zoom: 3.,
        ..Camera::default()
    };
    let before = draw(
        Scene::preview(camera, Arc::new(Map::preview(&source)?), 1),
        "preview-before",
    )?;
    source["scenery"].as_array_mut().unwrap().push(json!({
        "mesh":"sign","origin":[x,y,z],"size":[48,10,75],"yaw":-0.18
    }));
    let edited = draw(
        Scene::preview(camera, Arc::new(Map::preview(&source)?), 2),
        "preview-edited",
    )?;
    assert!(
        changed(&before, &edited) > 1000,
        "editor failed to place the new mesh"
    );
    Ok(())
}

#[test]
#[ignore = "requires a wgpu adapter"]
fn packed_arena_gallery() -> anyhow::Result<()> {
    let mut renderer = futures_lite::future::block_on(Renderer::new(None))?;
    let mut canvas = Canvas::new();
    let capture = std::env::var_os("BULANCI_CAPTURE_SCENERY").map(std::path::PathBuf::from);
    if let Some(dir) = &capture {
        std::fs::create_dir_all(dir)?;
    }
    for id in 0..Map::count() {
        let map = Map::get(id);
        let mut camera = Camera::default();
        camera.center = [map.width as f32 * 0.5, map.height as f32 * 0.5, 0.];
        camera.zoom = (WIDTH as f32 / map.width as f32)
            .min(HEIGHT as f32 / (map.height as f32 * camera.pitch.sin()));
        let mut draw = |scene: Scene| -> anyhow::Result<image::RgbaImage> {
            canvas.clear();
            canvas.world = Some(scene);
            renderer.draw(&canvas)?;
            renderer.capture()
        };
        let frame = Frame {
            map: id,
            phase: Phase::Live,
            ..Frame::default()
        };
        let live = draw(Scene::new(camera, &frame))?;
        let source = Map::source(id);
        let preview = draw(Scene::preview(camera, Arc::new(Map::preview(&source)?), 1))?;
        if let Some(dir) = &capture {
            live.save(dir.join(format!("{}.png", map.slug)))?;
        }
        let count = live
            .pixels()
            .zip(preview.pixels())
            .filter(|(a, b)| a != b)
            .count();
        assert_eq!(count, 0, "{} looks different in the editor", map.slug);
    }
    Ok(())
}

#[test]
#[ignore = "requires a wgpu adapter"]
fn custom_light_windows_go_dark_on_the_assigned_break_bit() -> anyhow::Result<()> {
    let mut renderer = futures_lite::future::block_on(Renderer::new(None))?;
    let mut canvas = Canvas::new();
    let mut count = 0;
    for id in 0..Map::count() {
        let map = Map::get(id);
        let Some(link) = map
            .scenery
            .iter()
            .find(|item| item.replace && item.light.is_some())
        else {
            continue;
        };
        let index = link.light.unwrap();
        let pos = map.lights[index as usize].pos;
        let camera = Camera {
            center: vector(pos),
            zoom: 4.5,
            pitch: 1.04,
            yaw: -0.32,
        };
        let mut shoot = |mask: u64, label: &str| -> anyhow::Result<image::RgbaImage> {
            let frame = Frame {
                map: id,
                phase: Phase::Live,
                broken_lights: mask,
                ..Frame::default()
            };
            canvas.clear();
            canvas.world = Some(Scene::new(camera, &frame));
            renderer.draw(&canvas)?;
            let frame = renderer.capture()?;
            if let Some(dir) = std::env::var_os("BULANCI_CAPTURE_SCENERY") {
                let path = std::path::Path::new(&dir);
                std::fs::create_dir_all(path)?;
                frame.save(path.join(format!("{}-{label}.png", map.slug)))?;
            }
            Ok(frame)
        };
        let lit = shoot(0, "on")?;
        let dark = shoot(1u64 << index, "off")?;
        let cells = (249..351).flat_map(|y| (349..451).map(move |x| (x, y)));
        let changed = cells
            .filter(|&(x, y)| {
                let value = |image: &image::RgbaImage| {
                    image.get_pixel(x, y).0[..3]
                        .iter()
                        .map(|&v| i32::from(v))
                        .sum::<i32>()
                };
                value(&lit) - value(&dark) > 150
            })
            .count();
        assert!(changed > 15, "{} {} did not go dark", map.slug, link.mesh);
        count += 1;
    }
    assert!(count > 0);
    Ok(())
}
