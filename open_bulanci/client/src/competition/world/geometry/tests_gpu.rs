use super::super::Scene;
use super::*;
use crate::{gfx::Canvas, gpu::Renderer};
use bulanci_core::arena::{Frame, Phase};
use serde_json::json;
use std::sync::Arc;

mod rooftops;

fn capture() -> anyhow::Result<impl FnMut(Scene, &str) -> anyhow::Result<image::RgbaImage>> {
    let mut renderer = futures_lite::future::block_on(Renderer::new(None))?;
    let mut canvas = Canvas::new();
    let dir = std::env::var_os("BULANCI_CAPTURE_SCENERY").map(std::path::PathBuf::from);
    if let Some(path) = &dir {
        std::fs::create_dir_all(path)?;
    }
    Ok(move |scene: Scene, name: &str| {
        canvas.clear();
        canvas.world = Some(scene);
        renderer.draw(&canvas)?;
        let frame = renderer.capture()?;
        if let Some(path) = &dir {
            frame.save(path.join(format!("{name}.png")))?;
        }
        Ok(frame)
    })
}

#[test]
#[ignore = "requires a wgpu adapter"]
fn breaking_cover_and_revising_editor_instances_refresh_the_final_frame() -> anyhow::Result<()> {
    let mut draw = capture()?;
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
    if let Some(pack) = std::env::var_os("BULANCI_CAPTURE_PACK") {
        bulanci_core::arena::content::mount(std::path::Path::new(&pack))?;
    }
    let mut draw = capture()?;
    for id in 0..Map::count() {
        let map = Map::get(id);
        let mut camera = Camera::default();
        camera.center = [map.width as f32 * 0.5, map.height as f32 * 0.5, 0.];
        camera.zoom = (WIDTH as f32 / map.width as f32)
            .min(HEIGHT as f32 / (map.height as f32 * camera.pitch.sin()));
        let frame = Frame {
            map: id,
            phase: Phase::Live,
            ..Frame::default()
        };
        let live = draw(Scene::new(camera, &frame), &map.slug)?;
        let source = Map::source(id);
        let preview = draw(
            Scene::preview(camera, Arc::new(Map::preview(&source)?), 1),
            &format!("{}-editor", map.slug),
        )?;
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
fn speaker_cabinet_backs_stay_behind_the_stage_until_the_camera_turns() -> anyhow::Result<()> {
    let map = map_by_slug("retail_dj_slaughter");
    let mut source = Map::source(map.id);
    let complete = Arc::new(Map::preview(&source)?);
    source["scenery"]
        .as_array_mut()
        .unwrap()
        .retain(|placement| placement["mesh"] != "sound/rack");
    let bare = Arc::new(Map::preview(&source)?);
    let frame = Frame {
        map: map.id,
        phase: Phase::Live,
        ..Frame::default()
    };
    let front = Camera {
        center: [map.width as f32 * 0.5, map.height as f32 * 0.5, 0.],
        zoom: WIDTH as f32 / map.width as f32,
        ..Camera::default()
    };
    let back = Camera {
        center: [372., 330., 160.],
        zoom: 0.8,
        yaw: 121_f32.to_radians(),
        pitch: 29_f32.to_radians(),
    };
    let mut draw = capture()?;
    let mut compare = |camera, label: &str| -> anyhow::Result<usize> {
        let live = draw(Scene::new(camera, &frame), label)?;
        let saved = draw(
            Scene::preview(camera, complete.clone(), 1),
            &format!("{label}-editor"),
        )?;
        assert!(live == saved, "{label} changed in the editor");
        let removed = draw(
            Scene::preview(camera, bare.clone(), 2),
            &format!("{label}-bare"),
        )?;
        Ok(live
            .pixels()
            .zip(removed.pixels())
            .filter(|(a, b)| a != b)
            .count())
    };
    assert_eq!(compare(front, "stage")?, 0, "back panels poke through");
    assert!(compare(back, "backstage")? > 40_000, "back panels missing");
    Ok(())
}

#[test]
#[ignore = "requires a wgpu adapter"]
fn custom_light_windows_go_dark_on_the_assigned_break_bit() -> anyhow::Result<()> {
    let mut draw = capture()?;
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
            draw(Scene::new(camera, &frame), &format!("{}-{label}", map.slug))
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
        if bulanci_core::arena::scenery::mesh(&link.mesh)
            .unwrap()
            .animated
        {
            let mut background = Map::preview(&Map::source(id))?;
            let emitter = background.scenery.iter_mut().find(|m| *m == link).unwrap();
            emitter.origin[0] += 512.;
            let mut empty = Scene::preview(camera, Arc::new(background), 3);
            empty.broken_lights = 1u64 << index;
            let clear = draw(empty, &format!("{}-clear", map.slug))?;
            let residue = (186..355)
                .flat_map(|y| (286..514).map(move |x| (x, y)))
                .filter(|&(x, y)| clear.get_pixel(x, y) != dark.get_pixel(x, y))
                .count();
            assert_eq!(residue, 0, "{} leaves ash visible when off", link.mesh);
        }
        count += 1;
    }
    assert!(count > 0);
    Ok(())
}

#[test]
#[ignore = "requires a wgpu adapter"]
fn roofs_reveal_players_without_fading_the_rest_of_the_building() -> anyhow::Result<()> {
    use bulanci_core::arena::{content, Actor, Point};
    let map = (0..Map::count())
        .map(Map::get)
        .find(|m| !m.ground_texture.is_empty())
        .unwrap();
    let mut source = Map::source(map.id);
    let center = Point::new(map.width / 2, map.height / 2, 0);
    source["atlas"] = json!(map.ground_texture);
    source["cutouts"] = json!([{
        "origin":[center.x,center.y+200,90], "size":[690,400], "tilt":std::f32::consts::FRAC_PI_2,
        "roof":true,"cast_shadow":false
    }]);
    let camera = Camera {
        center: vector(center),
        zoom: 1.,
        yaw: 0.,
        pitch: std::f32::consts::FRAC_PI_2,
    };
    let mut frame = Frame {
        map: map.id,
        phase: Phase::Live,
        playtest: Some(content::playtest(&source)?),
        players: vec![Actor {
            connected: true,
            hp: 100,
            pos: center,
            ..Actor::default()
        }],
        ..Frame::default()
    };
    let mut draw = capture()?;
    let closed = draw(Scene::new(camera, &frame), "roof")?;
    frame.players[0].visible = true;
    let open = draw(Scene::new(camera, &frame), "roof-clearing")?;
    frame.players[0].hp = 0;
    let restored = draw(Scene::new(camera, &frame), "roof-restored")?;
    assert!(closed == restored, "the roof stayed open after death");
    let mut center_pixels = 0;
    for (x, y, color) in closed.enumerate_pixels() {
        let delta = color
            .0
            .iter()
            .zip(open.get_pixel(x, y).0)
            .map(|(&a, b)| a.abs_diff(b))
            .max()
            .unwrap();
        let d = (x as i32 - 400).pow(2) + (y as i32 - 300).pow(2);
        if d < 60 * 60 && delta > 12 {
            center_pixels += 1;
        }
        if d > 145 * 145 {
            assert!(delta <= 2, "roof changed at {x},{y}");
        }
    }
    assert!(center_pixels > 1000, "the roof obscures the player");
    Ok(())
}

#[test]
#[ignore = "requires a wgpu adapter"]
fn breeze_moves_linen_hems_but_holds_the_pins_and_rewinds() -> anyhow::Result<()> {
    use bulanci_core::arena::HZ;
    let mut source = Map::source(0);
    for field in ["cutouts", "parts", "lights", "solids", "brushes"] {
        source[field] = json!([]);
    }
    source["interactions"] = json!({});
    source["scenery"] = json!([{"mesh":"rooftops/linen", "origin":[512,512,0]}]);
    let map = Arc::new(Map::preview(&source)?);
    let camera = Camera {
        center: [512., 512., 44.],
        zoom: 3.8,
        yaw: 0.,
        pitch: 0.3,
    };
    let mut draw = capture()?;
    let mut sample = |tick, name| draw(Scene::preview_at(camera, map.clone(), 42, tick), name);
    let quiet = sample(0, "linen")?;
    let gust = sample(HZ / 2, "linen-gust")?;
    let rewound = sample(0, "linen-rewind")?;
    assert!(quiet == rewound, "rewinding changed the fabric");
    let mut hem = 0;
    let mut pins = 0;
    for (x, y, color) in quiet.enumerate_pixels() {
        let changed = color
            .0
            .iter()
            .zip(gust.get_pixel(x, y).0)
            .any(|(&a, b)| a.abs_diff(b) > 12);
        if changed && y > 320 && y < 406 {
            hem += 1;
        }
        if changed && (144..180).contains(&y) {
            pins += 1;
        }
    }
    assert!(hem > 800, "linen did not move ({hem} changed pixels)");
    assert!(pins < 20, "pins came loose ({pins} changed pixels)");
    Ok(())
}
