use super::{draw, vector, Camera, Canvas, Frame, Point, Renderer, Scene};
use crate::competition::studio::Cast;
use bulanci_core::arena::{Actor, Mode, Phase, HZ};
use image::RgbaImage;

#[test]
#[ignore = "requires a wgpu adapter"]
fn moving_bodies_block_lamps_and_flashes_at_their_actual_heights() -> anyhow::Result<()> {
    let mut renderer = futures_lite::future::block_on(Renderer::new(None))?;
    let mut canvas = Canvas::new();
    let cast = Cast::load()?;
    let mut frame = Frame {
        mode: Mode::Tdm,
        phase: Phase::Live,
        tick: HZ,
        ..Default::default()
    };
    let light = frame.map().lights[0].pos;
    let floor = Point { z: 0, ..light };
    let camera = Camera {
        center: vector(floor + Point::new(-34, 0, 0)),
        zoom: 3.2,
        pitch: 60_f32.to_radians(),
        ..Camera::default()
    };
    let foot = floor + Point::new(-42, -17, 0);
    let mut shot = |name: &str, position: Option<Point>, lamp: bool, flash: bool| {
        frame.players.clear();
        frame.broken_lights = u64::MAX - u64::from(lamp);
        if let Some(pos) = position {
            let mut actor = Actor {
                connected: true,
                ..Default::default()
            };
            actor.spawn(pos, 0);
            actor.aim = light;
            frame.players.push(actor);
        }
        let mut scene = Scene::new(camera, &frame);
        if position.is_some() {
            scene.focus(foot);
        }
        cast.scene(&mut scene, camera, &frame, None);
        if flash {
            scene.light(light, [105, 189, 255], 216., 2.4);
        }
        let picture = draw(scene, &mut canvas, &mut renderer)?;
        if let Some(dir) = std::env::var_os("BULANCI_EFFECTS_CAPTURE_DIR") {
            picture.save(std::path::PathBuf::from(dir).join(format!("caster_{name}.png")))?;
        }
        Ok::<_, anyhow::Error>(picture)
    };
    let empty = shot("empty", None, true, false)?;
    let near = shot("near", Some(foot), true, false)?;
    let moved = shot("moved", Some(foot + Point::new(54, 57, 0)), true, false)?;
    let lifted = shot("lifted", Some(foot + Point::new(0, 0, 35)), true, false)?;
    let dark = shot("out", Some(foot), false, false)?;
    let clear = shot("dark", None, false, false)?;
    let burst = shot("flash", Some(foot), false, true)?;
    let base = shot("flash_empty", None, false, true)?;
    assert!(near == shot("rewind", Some(foot), true, false)?);
    let loss = |background: &RgbaImage, image: &RgbaImage, channel: usize| {
        let mut sum = 0;
        for x in 25..40 {
            for y in -16..-4 {
                let [u, v] = camera.project(foot + Point::new(-x, y, 0));
                let at =
                    |picture: &RgbaImage| i32::from(picture.get_pixel(u as u32, v as u32)[channel]);
                sum += at(background) - at(image);
            }
        }
        sum / 180
    };
    let [u, v] = camera.project(light);
    for y in v as u32 - 6..v as u32 + 6 {
        for x in u as u32 - 10..u as u32 + 10 {
            assert_eq!(
                near.get_pixel(x, y),
                empty.get_pixel(x, y),
                "clipped lamp at {x},{y}"
            );
        }
    }
    assert!(loss(&empty, &near, 0) > 20);
    assert!(loss(&empty, &moved, 0) <= 1);
    assert!(loss(&empty, &lifted, 0) < 6);
    assert!(loss(&clear, &dark, 0) <= 1);
    assert!(loss(&base, &burst, 2) > 20);
    Ok(())
}

#[test]
#[ignore = "requires a wgpu adapter"]
fn contact_fades_while_the_suns_shadow_follows_the_jump_and_comes_back() -> anyhow::Result<()> {
    let mut renderer = futures_lite::future::block_on(Renderer::new(None))?;
    let mut canvas = Canvas::new();
    let frame = Frame {
        broken_lights: u64::MAX,
        ..Default::default()
    };
    let floor = Point::new(428, 253, 0);
    let camera = Camera {
        center: vector(floor),
        pitch: std::f32::consts::FRAC_PI_2,
        zoom: 3.,
        ..Camera::default()
    };
    let mut shot = |label: &str, elevation: Option<i32>| {
        let mut scene = Scene::new(camera, &frame);
        scene.focus(floor);
        if let Some(height) = elevation {
            scene.raised_shadow(floor + Point::new(0, 0, height), floor, 21.);
        }
        let picture = draw(scene, &mut canvas, &mut renderer)?;
        if let Some(dir) = std::env::var_os("BULANCI_EFFECTS_CAPTURE_DIR") {
            picture.save(std::path::PathBuf::from(dir).join(format!("sun_{label}.png")))?;
        }
        Ok::<_, anyhow::Error>(picture)
    };
    let clear = shot("empty", None)?;
    let planted = shot("contact", Some(0))?;
    let apex = shot("apex", Some(52))?;
    assert!(planted == shot("landed", Some(0))?);
    let darkening = |picture: &RgbaImage, at: Point| {
        let [x, y] = camera.project(at).map(|p| p.round() as u32);
        let sample = |image: &RgbaImage| i32::from(image.get_pixel(x, y)[1]);
        sample(&clear) - sample(picture)
    };
    let [x, y] = frame
        .map()
        .lighting
        .sun
        .map(|axis| (-axis * 70.).round() as i32);
    let cast = floor + Point::new(x, y, 0);
    assert!(darkening(&planted, floor) > darkening(&apex, floor) + 20);
    assert!(darkening(&apex, cast) > darkening(&planted, cast) + 15);
    Ok(())
}

#[test]
#[ignore = "requires a wgpu adapter"]
fn tumbling_planks_cast_turning_shadows_on_the_floor() -> anyhow::Result<()> {
    use bulanci_core::arena::{destruction::Fragment, map::Material};
    let frame = Frame {
        broken_lights: u64::MAX,
        ..Default::default()
    };
    let origin = Point::new(415, 394, 0);
    let mut renderer = futures_lite::future::block_on(Renderer::new(None))?;
    let mut canvas = Canvas::new();
    let camera = Camera {
        center: vector(origin),
        zoom: 3.5,
        pitch: std::f32::consts::FRAC_PI_2,
        ..Camera::default()
    };
    let mut shot = |label: &str, turn: Option<f32>| {
        let mut scene = Scene::new(camera, &frame);
        if let Some(angle) = turn {
            let (s, c) = (angle * 0.5).sin_cos();
            scene.fragment(Fragment {
                id: 15,
                pos: vector(origin + Point::new(0, 0, 55)),
                half: [21., 3., 1.4],
                rotation: [0., 0., s, c],
                material: Material::Timber,
                life: 1.,
            });
        }
        let picture = draw(scene, &mut canvas, &mut renderer)?;
        if let Some(dir) = std::env::var_os("BULANCI_EFFECTS_CAPTURE_DIR") {
            picture.save(std::path::PathBuf::from(dir).join(format!("splinter_{label}.png")))?;
        }
        Ok::<_, anyhow::Error>(picture)
    };
    let clear = shot("empty", None)?;
    let along = shot("along", Some(0.))?;
    let across = shot("across", Some(std::f32::consts::FRAC_PI_2))?;

    assert_eq!(along, shot("rewind", Some(0.))?);
    let [x, y] = frame
        .map()
        .lighting
        .sun
        .map(|axis| (-axis * 55.).round() as i32);
    let cast = origin + Point::new(x, y, 0);
    let shadow = |view: &RgbaImage, dx, dy| {
        let [u, v] = camera
            .project(cast + Point::new(dx, dy, 0))
            .map(|d| d.round() as u32);
        let sample = |image: &RgbaImage| i32::from(image.get_pixel(u, v)[1]);
        sample(&clear) - sample(view)
    };
    for (dx, dy, lit, shaded) in [(12, 0, &across, &along), (0, 12, &along, &across)] {
        let a = shadow(shaded, dx, dy);
        let b = shadow(lit, dx, dy);
        assert!(a > b + 9, "shadow at {dx},{dy} changed from {b} to {a}");
    }
    Ok(())
}
