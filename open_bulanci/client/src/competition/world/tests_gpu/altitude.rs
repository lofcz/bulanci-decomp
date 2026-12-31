use super::{draw, Camera, Canvas, Map, Renderer, Scene};
use serde_json::json;
use std::sync::Arc;

#[test]
#[ignore = "requires a wgpu adapter"]
fn contact_and_sunlight_follow_decks_to_the_top_of_the_build_volume() -> anyhow::Result<()> {
    let mut renderer = futures_lite::future::block_on(Renderer::new(None))?;
    let mut canvas = Canvas::new();
    let mut source = Map::source(0);
    for field in [
        "cutouts", "parts", "lights", "solids", "walkable", "scenery",
    ] {
        source[field] = json!([]);
    }
    source["interactions"] = json!({});
    let mut revision = 0;
    for z in [96, 352, 1024, 4000] {
        let camera = Camera {
            center: [512., 512., z as f32],
            zoom: 2.5,
            pitch: std::f32::consts::FRAC_PI_2,
            ..Camera::default()
        };
        source["solids"] = json!([[[240, 256, z - 16], [784, 768, z], "Flat", "Tile"]]);
        let mut shot = |name: &str, shade: bool, lamp: bool| {
            source["brushes"] = json!([
                {"shape":"block","solid":0,"replace":true,"lo":[240,256,z-16],"hi":[784,768,z],"edge":0.}
            ]);
            if shade {
                source["brushes"].as_array_mut().unwrap().push(json!({
                    "shape":"block","lo":[336,448,z+88],"hi":[462,576,z+96],"edge":0.
                }));
            }
            source["lights"] = if lamp {
                json!([[[592, 512, z + 58], 100, [248, 172, 80]]])
            } else {
                json!([])
            };
            let mut map = Map::preview(&source)?;
            map.lighting.sun = [-1., 0.];

            revision += 1;
            let mut scene = Scene::preview(camera, Arc::new(map), revision);
            scene.broken_lights = u64::MAX;
            let image = draw(scene, &mut canvas, &mut renderer)?;
            if let Some(dir) = std::env::var_os("BULANCI_EFFECTS_CAPTURE_DIR") {
                image.save(std::path::PathBuf::from(dir).join(format!("deck_{z}_{name}.png")))?;
            }
            Ok::<_, anyhow::Error>(image)
        };
        let clear = shot("empty", false, false)?;
        let blocked = shot("shaded", true, true)?;
        let darker = |x: u32, y: u32| {
            let at = |image: &image::RgbaImage| i32::from(image.get_pixel(x, y)[1]);
            at(&clear) - at(&blocked)
        };
        let sun = (350..460)
            .flat_map(|x| (220..380).map(move |y| (x, y)))
            .filter(|&(x, y)| darker(x, y) > 24)
            .count();
        let base = (566..581)
            .flat_map(|x| (289..311).map(move |y| (x, y)))
            .filter(|&(x, y)| darker(x, y) > 10)
            .count();
        assert!(sun > 11000, "deck {z} shaded only {sun} pixels");
        assert!(base > 200, "deck {z} shaded only {base} pixels under lamp");
    }
    Ok(())
}
