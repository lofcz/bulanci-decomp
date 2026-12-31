use super::{capture, Camera, Frame, Map, Phase, Scene};
use bulanci_core::arena::{content, scenery};
use serde_json::json;
use std::sync::Arc;

const FIXTURES: [(&str, [f32; 3]); 5] = [
    ("water_tower", [110., 110., 170.]),
    ("chimney", [46., 38., 46.]),
    ("linen", [186., 16., 84.]),
    ("washer", [44., 40., 50.]),
    ("skylight", [96., 60., 33.]),
];

#[test]
fn rooftop_meshes_use_bottom_center_origins_and_world_units() {
    for (name, dimensions) in FIXTURES {
        let key = format!("rooftops/{name}");
        let (lo, hi) = scenery::bounds(&key).unwrap();
        for axis in 0..3 {
            let origin = if axis == 2 {
                lo[axis]
            } else {
                (hi[axis] + lo[axis]) * 0.5
            };
            assert!(origin.abs() < 0.001, "misaligned {key}");
            assert!(
                (hi[axis] - lo[axis] - dimensions[axis]).abs() < 0.001,
                "wrong size for {key}"
            );
        }
    }
}

#[test]
#[ignore = "requires a wgpu adapter"]
fn rooftop_fixture_gallery_matches_playtest_at_native_scale() -> anyhow::Result<()> {
    let mut draw = capture()?;
    let mut source = Map::source(0);
    for key in [
        "cutouts", "parts", "lights", "solids", "brushes", "walkable", "props", "scenery",
    ] {
        source[key] = json!([]);
    }
    for key in ["flags", "drops", "sites", "loot"] {
        for marker in source[key].as_array_mut().unwrap() {
            marker[2] = json!(0);
        }
    }
    source["interactions"] = json!({});
    let center = |i: usize| 320 + i * 352;
    for (i, (_, [_, _, height])) in FIXTURES.iter().enumerate() {
        source["lights"].as_array_mut().unwrap().push(json!([
            [center(i) - 62, 602, *height as i32 + 47],
            283,
            [255, 215, 164]
        ]));
    }
    let empty = Arc::new(Map::preview(&source)?);
    for (i, (name, _)) in FIXTURES.iter().enumerate() {
        source["scenery"].as_array_mut().unwrap().push(json!({
            "mesh": format!("rooftops/{name}"), "origin": [center(i), 512, 0],
        }));
    }
    let placed = Arc::new(Map::preview(&source)?);
    let frame = Frame {
        map: placed.id,
        phase: Phase::Live,
        playtest: Some(content::playtest(&source)?),
        ..Frame::default()
    };
    for (i, (name, [width, depth, height])) in FIXTURES.into_iter().enumerate() {
        let camera = Camera {
            center: [center(i) as f32, 512., height * 0.5],
            zoom: (610. / width).min(455. / (height + depth * 0.45)),
            yaw: 0.38,
            pitch: 0.6,
        };
        let flat = draw(
            Scene::preview(camera, empty.clone(), 1),
            &format!("{name}-empty"),
        )?;
        let preview = draw(
            Scene::preview(camera, placed.clone(), 2),
            &format!("{name}-studio"),
        )?;
        let live = draw(Scene::new(camera, &frame), name)?;
        assert!(live == preview, "{name} changed in playtest");
        let change = live
            .pixels()
            .zip(flat.pixels())
            .filter(|(a, b)| a != b)
            .count();
        assert!(change > 10_000, "{name} missing from the rendered scene");
    }
    Ok(())
}
