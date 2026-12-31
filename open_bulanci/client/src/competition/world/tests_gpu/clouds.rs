use super::{draw, vector, Camera, Canvas, Frame, Map, Point, Renderer, Scene};
use crate::competition::{effects::Effects, studio::Cast};
use bulanci_core::arena::{combat, content, Smoke, HZ};
use std::sync::Arc;

#[test]
#[ignore = "requires a wgpu adapter"]
fn smoke_turns_under_side_light_and_loses_the_glow_from_a_broken_lamp() -> anyhow::Result<()> {
    let mut source = Map::source(0);
    for field in [
        "cutouts", "parts", "lights", "solids", "brushes", "scenery", "walkable",
    ] {
        source[field] = serde_json::json!([]);
    }
    for key in ["loot", "drops"] {
        for p in source[key].as_array_mut().unwrap() {
            p[2] = serde_json::json!(0);
        }
    }
    source["interactions"] = serde_json::json!({});
    let origin = Point::new(512, 512, 1);
    let frame = Frame {
        playtest: Some(content::playtest(&source)?),
        smokes: vec![Smoke {
            pos: origin,
            expires: combat::SMOKE_TICKS,
        }],
        tick: 2 * HZ,
        ..Default::default()
    };
    let camera = Camera {
        center: vector(origin),
        pitch: std::f32::consts::FRAC_PI_2,
        zoom: 1.75,
        ..Default::default()
    };
    let mut renderer = futures_lite::future::block_on(Renderer::new(None))?;
    let mut canvas = Canvas::new();
    let cast = Cast::load()?;
    let fx = Effects::new()?;
    let mut shot = |label: &str, x: f32, lamp: Option<bool>, smoke: bool| {
        let mut map = Map::preview(&source)?;
        map.lighting.sun = [x, 0.];
        if lamp.is_some() {
            map.lights.push(bulanci_core::arena::map::Light {
                pos: origin + Point::new(-58, 2, 63),
                radius: 172,
                color: [255, 95, 21],
            });
        }
        let mut scene = Scene::preview(
            camera,
            Arc::new(map),
            if lamp.is_some() {
                3
            } else if x > 0. {
                1
            } else {
                2
            },
        );
        scene.broken_lights = u64::from(lamp == Some(false));
        if smoke {
            fx.scene(&mut scene, &frame, camera, &cast);
        }
        let picture = draw(scene, &mut canvas, &mut renderer)?;
        if let Some(dir) = std::env::var_os("BULANCI_EFFECTS_CAPTURE_DIR") {
            picture.save(std::path::PathBuf::from(dir).join(format!("mist_{label}.png")))?;
        }
        Ok::<_, anyhow::Error>(picture)
    };
    let east = shot("east", 1.3, None, true)?;
    let west = shot("west", -1.3, None, true)?;
    let off = shot("off", -1.3, Some(false), true)?;
    let warm = shot("warm", -1.3, Some(true), true)?;
    let dark = shot("snuffed", -1.3, Some(false), true)?;
    let clear = shot("clear", -1.3, None, false)?;
    assert!(dark == off);
    let mut follow = [0; 2];
    let mut embers = 0;
    for y in 218..382 {
        for x in 279..521 {
            let cold = west.get_pixel(x, y);
            let opposite = east.get_pixel(x, y);
            let hot = warm.get_pixel(x, y);
            if x < 380 && cold[1] > opposite[1].saturating_add(25) {
                follow[0] += 1;
            }
            if x > 420 && opposite[1] > cold[1].saturating_add(25) {
                follow[1] += 1;
            }
            let cold = dark.get_pixel(x, y);
            if x < 327 {
                continue;
            }
            if hot[0] > cold[0].saturating_add(40) && hot[0] > hot[2].saturating_add(32) {
                embers += 1;
            }
        }
    }
    assert!(
        follow.into_iter().all(|count| count > 500),
        "stationary highlights {follow:?}"
    );
    assert!(embers > 500, "lamp colored {embers} pixels");
    let rim = |range| camera.project(origin + Point::new(range, 0, 0))[0].round() as u32;
    let start = rim(combat::SMOKE_RADIUS * 5 / 4);
    let end = rim(combat::SMOKE_RADIUS * 4 / 3);
    let shaded = (start..end)
        .flat_map(|x| (250..350).map(move |y| (x, y)))
        .filter(|&(x, y)| clear.get_pixel(x, y)[1] > west.get_pixel(x, y)[1].saturating_add(12))
        .count();
    assert!(
        shaded > 1000,
        "cloud shaded only {shaded} pixels beyond its outline"
    );
    Ok(())
}
