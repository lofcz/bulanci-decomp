use super::*;
use crate::gfx::Canvas;
use crate::gpu::Renderer;

mod altitude;
mod clouds;
mod moving;

fn draw(
    scene: Scene,
    canvas: &mut Canvas,
    renderer: &mut Renderer,
) -> anyhow::Result<image::RgbaImage> {
    canvas.clear();
    canvas.world = Some(scene);
    canvas.draw_rectangle(5, 5, 2, 2, Color::WHITE);
    renderer.draw(canvas)?;
    renderer.capture()
}

#[test]
#[ignore = "requires a wgpu adapter"]
fn flashes_reach_nearby_cloth_but_stop_at_walls_and_between_castle_floors() -> anyhow::Result<()> {
    use crate::competition::studio::Cast;
    use bulanci_core::arena::{Actor, Phase, HZ};

    let mut renderer = futures_lite::future::block_on(Renderer::new(None))?;
    let mut canvas = Canvas::new();
    let cast = Cast::load()?;
    for (map, source, receiver) in [
        (0, Point::new(376, 188, 28), Point::new(376, 91, 0)),
        (0, Point::new(376, 188, 1), Point::new(376, 91, 0)),
        (3, Point::new(1456, 1200, 26), Point::new(1456, 1200, 64)),
        (3, Point::new(1456, 1200, 90), Point::new(1456, 1200, 128)),
    ] {
        let camera = Camera {
            center: vector(receiver),
            zoom: 1.75,
            pitch: std::f32::consts::FRAC_PI_2,
            ..Default::default()
        };
        let mut frame = Frame {
            map,
            mode: Mode::Tdm,
            phase: Phase::Live,
            tick: HZ,
            ..Default::default()
        };
        let mut actor = Actor {
            connected: true,
            ..Default::default()
        };
        actor.spawn(receiver, frame.tick);
        actor.aim = receiver + Point::new(95, 0, 18);
        frame.players.push(actor);
        let mut shot = |position: Option<Point>| {
            let mut scene = Scene::new(camera, &frame);
            scene.focus(receiver);
            cast.scene(&mut scene, camera, &frame, None);
            if let Some(p) = position {
                scene.light(p, [252, 187, 86], 240., 3.8);
            }
            draw(scene, &mut canvas, &mut renderer)
        };
        let dark = shot(None)?;
        let blocked = shot(Some(source))?;
        let lit = shot(Some(receiver + Point::new(-16, 3, 28)))?;
        let changed = |other: &image::RgbaImage| {
            (250..315)
                .flat_map(|y| (368..432).map(move |x| (x, y)))
                .filter(|&(x, y)| dark.get_pixel(x, y) != other.get_pixel(x, y))
                .count()
        };
        assert!(changed(&lit) > 800);
        assert_eq!(
            changed(&blocked),
            0,
            "leaked light from {source:?} onto {receiver:?}"
        );
    }
    Ok(())
}

#[test]
#[ignore = "requires a wgpu adapter"]
fn castle_crossing_keeps_the_actor_visible_and_each_level_distinct() -> anyhow::Result<()> {
    use crate::competition::studio::Cast;
    use bulanci_core::arena::{Actor, Phase, HZ};

    let mut renderer = futures_lite::future::block_on(Renderer::new(None))?;
    let mut canvas = Canvas::new();
    let cast = Cast::load()?;
    let mut frame = Frame {
        map: 3,
        mode: Mode::Tdm,
        phase: Phase::Live,
        tick: HZ,
        ..Default::default()
    };
    let mut floors = Vec::new();
    for z in [0, 64, 128] {
        let feet = Point::new(1456, 1200, z);
        assert_eq!(frame.map().support(feet), z);
        let camera = Camera {
            center: vector(feet),
            zoom: 1.28,
            yaw: -0.31,
            ..Default::default()
        };
        let mut scene = Scene::new(camera, &frame);
        scene.focus(feet);
        let background = draw(scene, &mut canvas, &mut renderer)?;
        let cloth = image::imageops::crop_imm(&background, 374, 274, 52, 52).to_image();
        let color = std::array::from_fn::<_, 3, _>(|i| {
            cloth.pixels().map(|p| u32::from(p[i])).sum::<u32>() / (52 * 52)
        });
        for earlier in &floors {
            let distance: u32 = color
                .into_iter()
                .zip(*earlier)
                .map(|(a, b)| a.abs_diff(b))
                .sum();
            assert!(
                distance > 30,
                "crossing at {z} blends into another level: {color:?} vs {earlier:?}"
            );
        }
        floors.push(color);
        let mut actor = Actor {
            connected: true,
            ..Default::default()
        };
        actor.spawn(feet, frame.tick);
        actor.aim = feet + Point::new(117, 50, 15);
        frame.players.push(actor);
        let mut scene = Scene::new(camera, &frame);
        scene.focus(feet);
        cast.scene(&mut scene, camera, &frame, None);
        let foreground = draw(scene, &mut canvas, &mut renderer)?;
        let mut body = 0;
        for x in 380..420 {
            for y in 248..292 {
                let before = background.get_pixel(x, y);
                let after = foreground.get_pixel(x, y);
                if (0..3).any(|c| before[c].abs_diff(after[c]) > 18) {
                    body += 1;
                }
            }
        }
        assert!(body > 400, "actor has only {body} visible pixels at z={z}");
        frame.players.clear();
    }
    Ok(())
}

#[test]
#[ignore = "requires a wgpu adapter"]
fn stationary_view_reuses_only_terrain_and_invalidates_changed_lighting() -> anyhow::Result<()> {
    let mut renderer = futures_lite::future::block_on(Renderer::new(None))?;
    let mut canvas = Canvas::new();
    let frame = Frame::default();
    let lamp = frame.map().lights[0].pos;
    let camera = Camera {
        center: vector(lamp),
        ..Default::default()
    };
    let tag = Texture::from_rgba(1, 1, vec![255, 0, 255, 255])?;
    let actor = lamp + Point::new(0, 0, 110);
    let mut shot = |x: Option<f32>, broken: u64| {
        let mut scene = Scene::new(camera, &frame);
        scene.broken_lights = broken;
        if let Some(x) = x {
            scene.billboard(
                &tag,
                None,
                Rect::new(x, 260., 15., 20.),
                Color::WHITE,
                actor,
            );
        }
        draw(scene, &mut canvas, &mut renderer)
    };
    let clean = shot(None, 0)?;
    let left = shot(Some(310.), 0)?;
    let right = shot(Some(480.), 0)?;
    assert_ne!(left.get_pixel(315, 270), right.get_pixel(315, 270));
    assert_eq!(clean.get_pixel(315, 270), right.get_pixel(315, 270));
    assert_ne!(clean.get_pixel(485, 270), right.get_pixel(485, 270));
    assert!(clean == shot(None, 0)?);
    let dark = shot(None, 1)?;
    assert!(clean != dark);
    assert!(dark == shot(None, 1)?);
    assert!(clean == shot(None, 0)?);
    let mut pulse = |offset: i32, brightness: f32| {
        let mut scene = Scene::new(camera, &frame);
        scene.light(
            lamp + Point::new(offset, 0, 0),
            [60, 180, 255],
            172.,
            brightness,
        );
        draw(scene, &mut canvas, &mut renderer)
    };
    let flash = pulse(-98, 1.)?;
    assert!(flash != clean);
    assert!(flash != pulse(-98, 0.55)?);
    assert!(flash != pulse(98, 1.)?);
    assert!(flash == pulse(-98, 1.)?);
    assert!(clean == pulse(-98, 0.)?);
    Ok(())
}

#[test]
#[ignore = "requires a wgpu adapter"]
fn scoped_underpass_and_flash_redraw_match_a_fresh_frame() -> anyhow::Result<()> {
    let mut renderer = futures_lite::future::block_on(Renderer::new(None))?;
    let mut canvas = Canvas::new();
    let frame = Frame::default();
    let camera = Camera {
        center: [1024., 768., 16.],
        pitch: 70_f32.to_radians(),
        ..Default::default()
    };
    let floor = Point::new(881, 768, 0);
    let target = Point::new(1166, 768, 16);
    for scale in [1., 1.8] {
        renderer.set_arena_scale(Some(scale));
        let mut render = |scoped: bool, flash: bool| {
            let mut scene = Scene::new(camera, &frame);
            scene.focus(floor);
            scene.exposure = scoped.then_some((target, 43.));
            if flash {
                scene.light(target, [255, 75, 12], 70., 2.5);
            }
            draw(scene, &mut canvas, &mut renderer)
        };
        let covered = render(false, false)?;
        let clear = render(true, false)?;
        assert_eq!(
            clear.dimensions(),
            ((800. * scale) as u32, (600. * scale) as u32)
        );
        assert!(clear == render(true, false)?);
        let flash = render(true, true)?;
        assert!(clear == render(true, false)?);
        assert!(covered == render(false, false)?);
        assert!(flash == render(true, true)?);
        let [x, y] = camera.project(target);
        let changed = |other: &image::RgbaImage| {
            clear
                .enumerate_pixels()
                .filter(|(u, v, p)| {
                    let dx = *u as f32 / scale - x;
                    let dy = *v as f32 / scale - y;
                    dx * dx + dy * dy < 30. * 30. && **p != other[(*u, *v)]
                })
                .count()
        };
        assert!(changed(&covered) > 400, "scope at {scale}x");
        assert!(changed(&flash) > 400, "muzzle flash at {scale}x");
        if let Some(dir) = std::env::var_os("BULANCI_EFFECTS_CAPTURE_DIR") {
            let dir = std::path::PathBuf::from(dir);
            for (name, image) in [("floor", covered), ("sight", clear), ("flash", flash)] {
                image.save(dir.join(format!("underpass_{name}_{scale}x.png")))?;
            }
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires a wgpu adapter"]
fn terrain_depth_cutaway_lamps_and_classic_hud_share_the_final_target() -> anyhow::Result<()> {
    let frame = Frame::default();
    let map = frame.map();
    let mut renderer = futures_lite::future::block_on(Renderer::new(None))?;
    let mut canvas = Canvas::new();
    let lamp = map.lights[0].pos;
    let camera = Camera {
        center: vector(lamp),
        ..Camera::default()
    };
    let lit = draw(Scene::new(camera, &frame), &mut canvas, &mut renderer)?;
    let mut broken = Scene::new(camera, &frame);
    broken.broken_lights = 1;
    let dark = draw(broken, &mut canvas, &mut renderer)?;
    let lost = lit
        .pixels()
        .zip(dark.pixels())
        .filter(|(a, b)| a.0[0] > b.0[0].saturating_add(20))
        .count();
    assert!(
        lost > 1000,
        "extinguishing a light darkened only {lost} pixels"
    );
    assert_eq!(lit.get_pixel(5, 5).0, [255; 4]);
    let deck = map.solids.iter().find(|s| s.min.z > 64).unwrap();
    let foot = Point::new(
        (deck.min.x + deck.max.x) / 2,
        (deck.min.y + deck.max.y) / 2,
        0,
    );
    let camera = Camera {
        center: vector(foot),
        pitch: std::f32::consts::FRAC_PI_2,
        ..Camera::default()
    };
    let tag = Texture::from_rgba(1, 1, vec![255, 0, 255, 255])?;
    let baseline = draw(Scene::new(camera, &frame), &mut canvas, &mut renderer)?;
    let mut behind = Scene::new(camera, &frame);
    let area = Rect::new(394., 278., 12., 22.);
    behind.billboard(&tag, None, area, Color::WHITE, foot);
    let covered = draw(behind, &mut canvas, &mut renderer)?;
    assert_eq!(baseline.get_pixel(400, 288), covered.get_pixel(400, 288));
    for (offset, zoom) in [(0, 1.35), (114, 2.7), (254, 1.35), (816, 0.22)] {
        let teammate = foot + Point::new(offset, 0, 0);
        let camera = Camera {
            center: vector(teammate),
            zoom,
            ..camera
        };
        let [x, y] = camera.project(foot);
        let banner = Rect::new(x - 4., y - 8., 8., 8.);
        for selected in [false, true] {
            let mut scene = Scene::new(camera, &frame);
            scene.raised_shadow(teammate + Point::new(0, 0, 32), teammate, 15.);
            scene.shadow(foot, 15.);
            if selected {
                scene.focus(foot);
            }
            scene.billboard(&tag, None, banner, Color::WHITE, foot);
            let image = draw(scene, &mut canvas, &mut renderer)?;
            let [r, g, b, _] = image.get_pixel(x as u32, y as u32 - 4).0;
            assert_eq!(
                r > 100 && b > 100 && g < 40,
                selected,
                "zoom={zoom} offset={offset} {r}/{g}/{b}"
            );
        }
    }
    for (z, expected) in [(12, false), (deck.max.z + 12, true)] {
        let mut scene = Scene::new(camera, &frame);
        scene.streak(
            foot + Point::new(-65, 8, z),
            foot + Point::new(65, 8, z),
            4.,
            Color::WHITE,
        );
        let tracer = draw(scene, &mut canvas, &mut renderer)?;
        assert_eq!(tracer.get_pixel(400, 308).0 == [255; 4], expected);
    }
    for z in [0, deck.max.z] {
        let actor = Point { z, ..foot };
        let mut scene = Scene::new(
            Camera {
                center: vector(actor),
                ..camera
            },
            &frame,
        );
        scene.shadow(actor, 15.);
        scene.focus(actor);
        scene.billboard(&tag, None, area, Color::WHITE, actor);
        let shown = draw(scene, &mut canvas, &mut renderer)?;
        let [r, g, b, _] = shown.get_pixel(400, 288).0;
        assert!(
            r > 100 && b > 100 && g < 40,
            "actor at {z} has color {r}/{g}/{b}"
        );
    }
    canvas.clear();
    renderer.draw(&canvas)?;
    let cleared = renderer.capture()?;
    assert!(cleared.pixels().all(|p| p.0 == [0, 0, 0, 255]));
    Ok(())
}

#[test]
#[ignore = "requires a wgpu adapter"]
fn relief_tints_only_cloth_and_follows_depth_and_colored_flash() -> anyhow::Result<()> {
    let mut renderer = futures_lite::future::block_on(Renderer::new(None))?;
    let mut canvas = Canvas::new();
    let frame = Frame::default();
    let foot = frame.map().spawns[0][0];
    let camera = Camera {
        center: vector(foot),
        ..Camera::default()
    };
    let dye = Texture::from_rgba(2, 1, vec![215; 8])?;
    let normals = Texture::from_rgba(2, 1, [128, 128, 255, 255].repeat(2))?;
    let depth = Texture::from_rgba(2, 1, vec![128, 255, 0, 255, 128, 0, 0, 255])?;
    let mut scene = Scene::new(camera, &frame);
    scene.relief(
        &dye,
        &normals,
        &depth,
        None,
        Rect::new(380., 270., 40., 30.),
        Color::new(255, 24, 24, 255),
        foot,
    );
    let image = draw(scene, &mut canvas, &mut renderer)?;
    let cloth = image.get_pixel(389, 280).0;
    let metal = image.get_pixel(410, 280).0;
    assert!(
        cloth[0] > cloth[1] + 50 && metal[1] > cloth[1] + 40,
        "{cloth:?} {metal:?}"
    );
    let mut burst = Scene::new(camera, &frame);
    burst.light(foot + Point::new(0, 0, 32), [40, 195, 255], 120., 2.);
    let light = draw(burst, &mut canvas, &mut renderer)?;
    let floor = image.get_pixel(400, 304).0;
    let lit = light.get_pixel(400, 304).0;
    assert!(lit[2] > floor[2].saturating_add(12), "{floor:?} {lit:?}");
    Ok(())
}

#[test]
#[ignore = "requires a wgpu adapter"]
fn royale_boundary_crosses_each_floor_and_disappears_when_switching_modes() -> anyhow::Result<()> {
    use bulanci_core::arena::map::Ramp;

    let mut frame = Frame::default();
    let mut renderer = futures_lite::future::block_on(Renderer::new(None))?;
    let mut canvas = Canvas::new();
    let map = frame.map();
    let ramp = map.solids.iter().find(|s| s.ramp == Ramp::East).unwrap();
    let x = (ramp.min.x + ramp.max.x) / 2;
    let y = (ramp.min.y + ramp.max.y) / 2;
    let slope = Point::new(x, y, ramp.top(x, y));
    let deck = map
        .solids
        .iter()
        .find(|s| s.min.z > 64 && (s.max.x - s.min.x) > 128)
        .unwrap();
    let span = Point::new(
        (deck.min.x + deck.max.x) / 2,
        (deck.min.y + deck.max.y) / 2,
        deck.max.z,
    );
    for foot in [slope, span, map.spawns[0][0]] {
        let camera = Camera {
            center: vector(foot),
            ..Camera::default()
        };
        frame.mode = Mode::Tdm;
        frame.objectives.zone.center = foot - Point::new(130, 0, 0);
        frame.objectives.zone.radius = 130;
        let baseline = draw(Scene::new(camera, &frame), &mut canvas, &mut renderer)?;
        frame.mode = Mode::BattleRoyale;
        let ring = draw(Scene::new(camera, &frame), &mut canvas, &mut renderer)?;
        let [r, g, b, _] = ring.get_pixel(400, 300).0;
        assert!(r > 246 && g > 191 && b < 163, "{foot:?} {r}/{g}/{b}");
        assert_eq!(baseline.get_pixel(366, 300), ring.get_pixel(366, 300));
        assert_ne!(baseline.get_pixel(434, 300), ring.get_pixel(434, 300));
        frame.objectives.zone.radius = 86;
        let smaller = draw(Scene::new(camera, &frame), &mut canvas, &mut renderer)?;
        assert_ne!(ring.get_pixel(400, 300), smaller.get_pixel(400, 300));
        frame.mode = Mode::Tdm;
        let clear = draw(Scene::new(camera, &frame), &mut canvas, &mut renderer)?;
        assert!(baseline == clear);
    }
    Ok(())
}

#[test]
#[ignore = "requires a wgpu adapter"]
fn uphill_sprite_and_contact_shadow_clear_the_same_inclined_surface() -> anyhow::Result<()> {
    use bulanci_core::arena::map::Ramp;
    let frame = Frame::default();
    let map = frame.map();
    let ramp = map.solids.iter().find(|s| s.ramp == Ramp::East).unwrap();
    let x = (ramp.min.x + ramp.max.x) / 2;
    let y = (ramp.min.y + ramp.max.y) / 2;
    let foot = Point::new(x, y, ramp.top(x, y));
    let camera = Camera {
        center: vector(foot),
        yaw: std::f32::consts::FRAC_PI_2,
        pitch: std::f32::consts::FRAC_PI_2,
        zoom: 1.,
    };
    let mut renderer = futures_lite::future::block_on(Renderer::new(None))?;
    let mut canvas = Canvas::new();
    let tag = Texture::from_rgba(1, 1, vec![255, 0, 255, 255])?;
    let baseline = draw(Scene::new(camera, &frame), &mut canvas, &mut renderer)?;
    for focused in [false, true] {
        let mut scene = Scene::new(camera, &frame);
        scene.billboard(
            &tag,
            None,
            Rect::new(394., 264., 12., 36.),
            Color::WHITE,
            foot,
        );
        if focused {
            scene.shadow(foot, 11.);
            scene.focus(foot);
        }
        let view = draw(scene, &mut canvas, &mut renderer)?;
        let [r, g, b, _] = view.get_pixel(400, 270).0;
        assert!(
            r > 100 && b > 100 && g < 40,
            "slope obscured actor ({r}/{g}/{b})"
        );
        assert_eq!(view.get_pixel(388, 276), baseline.get_pixel(388, 276));
    }
    Ok(())
}

#[test]
#[ignore = "requires a wgpu adapter"]
fn raising_cover_softens_its_shadow_at_ground_level() -> anyhow::Result<()> {
    use serde_json::json;

    let mut renderer = futures_lite::future::block_on(Renderer::new(None))?;
    let mut canvas = Canvas::new();
    let mut source = Map::source(0);
    for field in ["cutouts", "parts", "lights", "solids", "brushes", "scenery"] {
        source[field] = json!([]);
    }
    source["interactions"] = json!({});
    let camera = Camera {
        center: [512., 512., 0.],
        zoom: 8.,
        pitch: std::f32::consts::FRAC_PI_2,
        ..Default::default()
    };
    let mut sample = |height: i32, end: i32| {
        let x = end - height;
        source["brushes"] = json!([{
            "shape":"block", "lo":[x-96,440,height-1], "hi":[x,592,height], "edge":0.
        }]);
        let mut map = Map::preview(&source)?;
        map.lighting.sun = [-1., 0.];
        let revision = (height * 1024 + end) as u64;
        draw(
            Scene::preview(camera, Arc::new(map), revision),
            &mut canvas,
            &mut renderer,
        )
    };
    let light = sample(112, 448)?;
    let shadow = sample(112, 550)?;
    let transition = |view: &image::RgbaImage| {
        let brightness = |image: &image::RgbaImage, x| {
            image.get_pixel(x, 300).0[..3]
                .iter()
                .map(|&v| i32::from(v))
                .sum::<i32>()
        };
        (340..460)
            .filter(|&x| {
                let dark = brightness(&shadow, x);
                let range = brightness(&light, x) - dark;
                let shade = brightness(view, x) - dark;
                10 * shade > range && 10 * shade < 9 * range
            })
            .count()
    };
    let near = transition(&sample(16, 512)?);
    let far = transition(&sample(112, 512)?);
    assert!(
        near > 1 && far > near + 3,
        "penumbra widths {near} and {far}"
    );
    Ok(())
}

#[test]
#[ignore = "requires a wgpu adapter"]
fn landing_ring_tracks_the_ramp_and_stays_hidden_under_a_bridge() -> anyhow::Result<()> {
    use bulanci_core::arena::map::Ramp;
    let mut renderer = futures_lite::future::block_on(Renderer::new(None))?;
    let mut canvas = Canvas::new();
    let frame = Frame::default();
    let ramp = frame
        .map()
        .solids
        .iter()
        .find(|s| s.ramp == Ramp::East)
        .unwrap();
    let span = ramp.max - ramp.min;
    let x = ramp.min.x + span.x / 2;
    let y = ramp.min.y + span.y / 2;
    let incline = Point::new(x, y, ramp.top(x, y));
    let bridge = Point::new(1024, 768, 96);
    for (name, pos, normal, tint) in [
        (
            "incline",
            incline,
            Point::new(-span.z, 0, span.x),
            Color::new(255, 73, 49, 220),
        ),
        (
            "deck",
            bridge,
            Point::new(0, 0, 1),
            Color::new(75, 193, 248, 220),
        ),
    ] {
        let camera = Camera {
            center: vector(pos),
            zoom: 2.,
            pitch: if pos == incline {
                1.1
            } else {
                std::f32::consts::FRAC_PI_2
            },
            ..Default::default()
        };
        let clear = draw(Scene::new(camera, &frame), &mut canvas, &mut renderer)?;
        let mut mark = |contact| {
            let mut scene = Scene::new(camera, &frame);
            scene.decal(Decal {
                pos: contact,
                normal,
                radius: 20.,
                rotation: 0.,
                finish: Finish::Target,
                tint,
            });
            draw(scene, &mut canvas, &mut renderer)
        };
        let image = mark(pos)?;
        if let Some(dir) = std::env::var_os("BULANCI_EFFECTS_CAPTURE_DIR") {
            image.save(std::path::PathBuf::from(dir).join(format!("landing_{name}.png")))?;
        }
        let mut quarters = [0; 4];
        for (x, y, pixel) in image.enumerate_pixels() {
            if pixel != clear.get_pixel(x, y) {
                let quadrant = usize::from(x < 400) + 2 * usize::from(y < 300);
                quarters[quadrant] += 1;
            }
        }
        assert!(
            quarters.iter().all(|&n| n > 85),
            "{name} lost a sector {quarters:?}"
        );
        if pos == bridge {
            assert_eq!(clear, mark(Point { z: 0, ..pos })?);
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires a wgpu adapter"]
fn tumbling_debris_rotates_around_its_center_without_piercing_cover() -> anyhow::Result<()> {
    let mut renderer = futures_lite::future::block_on(Renderer::new(None))?;
    let mut canvas = Canvas::new();
    let frame = Frame::default();
    let camera = Camera {
        center: [1024., 768., 96.],
        pitch: std::f32::consts::FRAC_PI_2,
        ..Default::default()
    };
    let tag = Texture::from_rgba(1, 1, vec![255, 0, 255, 255])?;
    let empty = draw(Scene::new(camera, &frame), &mut canvas, &mut renderer)?;
    let mut particle = |z, roll| {
        let mut scene = Scene::new(camera, &frame);
        scene.tumble(
            &tag,
            Rect::new(0., 0., 1., 1.),
            [-32., 6.],
            Color::WHITE,
            Point::new(1024, 768, z),
            roll,
        );
        draw(scene, &mut canvas, &mut renderer)
    };
    let a = particle(125, 0.)?;
    let b = particle(125, std::f32::consts::FRAC_PI_2)?;
    for (x, y) in [(388, 288), (412, 312)] {
        assert_ne!(a.get_pixel(x, 300), empty.get_pixel(x, 300));
        assert_eq!(b.get_pixel(x, 300), empty.get_pixel(x, 300));
        assert_ne!(b.get_pixel(400, y), empty.get_pixel(400, y));
    }
    assert_eq!(empty, particle(38, 1.3)?);
    Ok(())
}

#[test]
#[ignore = "requires a wgpu adapter"]
fn falling_fragments_have_material_silhouettes_instead_of_collision_boxes() -> anyhow::Result<()> {
    let mut renderer = futures_lite::future::block_on(Renderer::new(None))?;
    let mut canvas = Canvas::new();
    let frame = Frame::default();
    let camera = Camera {
        center: [415., 394., 112.],
        zoom: 4.,
        pitch: std::f32::consts::FRAC_PI_2,
        ..Default::default()
    };
    let floor = draw(Scene::new(camera, &frame), &mut canvas, &mut renderer)?;
    for material in frame.map().surfaces.iter().map(|s| s.material) {
        let mut scene = Scene::new(camera, &frame);
        scene.fragment(Fragment {
            id: 8,
            pos: camera.center,
            rotation: [0., 0., 0., 1.],
            half: [13., 9., 1.],
            material,
            life: 1.,
        });
        let chips = draw(scene, &mut canvas, &mut renderer)?;
        let rows = (264..336).map(|y| {
            (348..452)
                .filter(|&x| floor.get_pixel(x, y) != chips.get_pixel(x, y))
                .count()
        });
        let coverage = rows.clone().sum::<usize>();
        assert!(
            (1200..6200).contains(&coverage),
            "{material:?} covers {coverage} pixels"
        );
        assert!(rows.filter(|&width| (1..102).contains(&width)).count() > 12);
    }
    Ok(())
}

#[test]
#[ignore = "requires a wgpu adapter"]
fn scars_follow_terrain_depth_and_rotating_debris_leaves_no_retained_pixels() -> anyhow::Result<()>
{
    use bulanci_core::arena::map::Material;
    let mut renderer = futures_lite::future::block_on(Renderer::new(None))?;
    let mut canvas = Canvas::new();
    let frame = Frame::default();
    let foot = Point::new(415, 394, 0);
    let mut camera = Camera {
        center: vector(foot),
        zoom: 2.,
        pitch: std::f32::consts::FRAC_PI_2,
        ..Default::default()
    };
    let decal = Decal {
        pos: foot,
        normal: Point::new(0, 0, 1),
        radius: 20.,
        rotation: 0.72,
        finish: Finish::Blood,
        tint: Color::new(190, 17, 28, 239),
    };
    let shard = Fragment {
        id: 1,
        pos: [415., 394., 14.],
        rotation: [0., 0., 0., 1.],
        half: [9., 3., 5.],
        material: Material::Timber,
        life: 1.,
    };
    let mut painted = |camera, mark: Option<Decal>, piece: Option<Fragment>| {
        let mut scene = Scene::new(camera, &frame);
        if let Some(mark) = mark {
            scene.decal(mark);
        }
        if let Some(piece) = piece {
            scene.fragment(piece);
        }
        draw(scene, &mut canvas, &mut renderer)
    };
    let clear = painted(camera, None, None)?;
    let stained = painted(camera, Some(decal), None)?;
    let pixels = |a: &image::RgbaImage, b: &image::RgbaImage| {
        a.pixels().zip(b.pixels()).filter(|(l, r)| l != r).count()
    };
    assert!(pixels(&clear, &stained) > 400);
    assert_eq!(pixels(&clear, &painted(camera, None, None)?), 0);
    let first = painted(camera, Some(decal), Some(shard))?;
    let turn = std::f32::consts::FRAC_1_SQRT_2;
    let spun = Fragment {
        rotation: [0., 0., turn, turn],
        ..shard
    };
    let second = painted(camera, Some(decal), Some(spun))?;
    assert!(pixels(&first, &second) > 300);
    assert_eq!(pixels(&stained, &painted(camera, Some(decal), None)?), 0);
    camera.center = [1024., 768., 96.];
    let deck = painted(camera, None, None)?;
    let below = Decal {
        pos: Point::new(1024, 768, 0),
        finish: Finish::Scorch,
        ..decal
    };
    let hidden = Fragment {
        pos: [1024., 768., 14.],
        ..shard
    };
    let under = painted(camera, Some(below), Some(hidden))?;
    assert_eq!(pixels(&deck, &under), 0);
    Ok(())
}

#[test]
#[ignore = "requires a wgpu adapter"]
fn packed_backdrops_and_cutouts_survive_a_round_trip_through_the_editor() -> anyhow::Result<()> {
    let mut renderer = futures_lite::future::block_on(Renderer::new(None))?;
    let mut canvas = Canvas::new();
    let mut tested = 0;
    for id in 0..Map::count() {
        let map = Map::get(id);
        if map.ground_texture.is_empty() {
            continue;
        }
        let camera = Camera {
            center: [map.width as f32 * 0.5, map.height as f32 * 0.5, 0.],
            zoom: (WIDTH as f32 / map.width as f32)
                .min(HEIGHT as f32 / (map.height as f32 * Camera::default().pitch.sin())),
            ..Default::default()
        };
        let frame = Frame {
            map: id,
            mode: Mode::Tdm,
            ..Default::default()
        };
        let play = draw(Scene::new(camera, &frame), &mut canvas, &mut renderer)?;
        if let Some(dir) = std::env::var_os("BULANCI_EFFECTS_CAPTURE_DIR") {
            play.save(std::path::PathBuf::from(dir).join(format!("{}.png", map.slug)))?;
        }
        let source = Map::source(id);
        let mut edited = Map::preview(&source)?;
        let changes = |img: &image::RgbaImage| {
            img.pixels()
                .zip(play.pixels())
                .filter(|(p, q)| p != q)
                .count()
        };
        let same = draw(
            Scene::preview(camera, Arc::new(Map::preview(&source)?), 1),
            &mut canvas,
            &mut renderer,
        )?;
        assert_eq!(changes(&same), 0, "{} changed in the editor", map.slug);
        if !edited.cutouts.is_empty() {
            edited.cutouts.clear();
            let plain = draw(
                Scene::preview(camera, Arc::new(edited), 2),
                &mut canvas,
                &mut renderer,
            )?;
            assert!(changes(&plain) > 64, "{} was missing its sprites", map.slug);
        }
        let mut bare = Map::preview(&source)?;
        bare.ground_texture.clear();
        let fallback = draw(
            Scene::preview(camera, Arc::new(bare), 3),
            &mut canvas,
            &mut renderer,
        )?;
        assert!(
            changes(&fallback) > 50000,
            "{} had no painted floor",
            map.slug
        );
        tested += 1;
    }
    assert!(tested > 0);
    Ok(())
}

#[test]
#[ignore = "requires a wgpu adapter"]
fn overhead_foliage_reveals_the_whole_duel_as_the_spectator_turns() -> anyhow::Result<()> {
    use crate::competition::studio::Cast;
    use bulanci_core::arena::{Actor, Phase};
    let mut renderer = futures_lite::future::block_on(Renderer::new(None))?;
    let mut canvas = Canvas::new();
    let cast = Cast::load()?;
    let map = (0..Map::count())
        .map(Map::get)
        .find(|m| m.slug == "retail_malaria")
        .unwrap();
    let feet = map.spawns[0][0];
    let other = feet + Point::new(192, 0, 0);
    let mut frame = Frame {
        map: map.id,
        mode: Mode::Tdm,
        phase: Phase::Live,
        tick: 521,
        ..Default::default()
    };
    for (i, (pos, aim)) in [(feet, other), (other, feet)].into_iter().enumerate() {
        let mut actor = Actor {
            id: i as u8,
            team: i as u8,
            connected: true,
            ..Default::default()
        };
        actor.spawn(pos, 0);
        actor.aim = aim;
        frame.players.push(actor);
    }
    let mut corridor = 0;
    for degrees in [0_f32, 90., 180., 270.] {
        let camera = Camera {
            center: vector(feet + Point::new(96, 0, 16)),
            zoom: 1.35,
            yaw: degrees.to_radians(),
            ..Default::default()
        };
        let mut scene = Scene::new(camera, &frame);
        scene.clearings.clear();
        let hidden = draw(scene, &mut canvas, &mut renderer)?;
        let clear = draw(Scene::new(camera, &frame), &mut canvas, &mut renderer)?;
        let mut duel = Scene::new(camera, &frame);
        cast.scene(&mut duel, camera, &frame, None);
        let fight = draw(duel, &mut canvas, &mut renderer)?;
        if let Some(dir) = std::env::var_os("BULANCI_EFFECTS_CAPTURE_DIR") {
            fight.save(std::path::PathBuf::from(dir).join(format!("duel_{degrees}.png")))?;
        }
        let changed = |a: &image::RgbaImage, b: &image::RgbaImage, xy: [f32; 2], span: u32| {
            let [x, y] = xy.map(|p| p.round() as u32);
            (y - span..y + span)
                .flat_map(|j| (x - span..x + span).map(move |i| (i, j)))
                .filter(|&(i, j)| {
                    let p = a.get_pixel(i, j);
                    let q = b.get_pixel(i, j);
                    p.0.iter().zip(q.0).any(|(&s, t)| s.abs_diff(t) > 14)
                })
                .count()
        };
        for actor in &frame.players {
            let xy = camera.project(actor.pos + Point::new(0, 0, 16));
            let pixels = changed(&clear, &fight, xy, 28);
            assert!(
                pixels > 450,
                "hidden actor {} at {degrees} degrees ({pixels} pixels)",
                actor.id
            );
        }
        corridor += changed(&hidden, &clear, [400., 300.], 65);
    }
    assert!(
        corridor > 1800,
        "only {corridor} pixels cleared between the two combatants"
    );
    Ok(())
}

#[test]
#[ignore = "requires a wgpu adapter"]
fn current_follows_a_bent_stream_and_replays_at_the_same_tick() -> anyhow::Result<()> {
    use bulanci_core::arena::HZ;
    let mut renderer = futures_lite::future::block_on(Renderer::new(None))?;
    let mut canvas = Canvas::new();
    let id = (0..Map::count())
        .find(|&id| Map::get(id).slug == "retail_exitus")
        .unwrap();
    let mut map = Map::preview(&Map::source(id))?;
    for art in &mut map.cutouts {
        art.fx = bulanci_core::arena::scenery::CutoutFx::None;
    }
    let map = Arc::new(map);
    let camera = Camera {
        center: [180., 440., 0.],
        zoom: 2.,
        pitch: std::f32::consts::FRAC_PI_2,
        ..Default::default()
    };
    let mut sample = |tick| {
        draw(
            Scene::preview_at(camera, map.clone(), 1, tick),
            &mut canvas,
            &mut renderer,
        )
    };
    let first = sample(0)?;
    let next = sample(HZ / 2)?;
    assert!(first.as_raw() == sample(16 * HZ)?.as_raw());

    let mut along_bank = 0;
    let mut after_bend = 0;
    for (x, y, p) in first.enumerate_pixels() {
        let q = next.get_pixel(x, y);
        if p.0.iter().zip(q.0).any(|(&s, t)| s.abs_diff(t) > 9) {
            let [u, v] = camera.unproject([x as f32, y as f32], 0.);
            assert!(v < 531., "moving dry ground at {u},{v}");
            if u < 100. {
                along_bank += 1;
            }
            if u > 245. {
                after_bend += 1;
            }
        }
    }
    assert!(
        along_bank > 500 && after_bend > 500,
        "only {along_bank}/{after_bend} animated pixels"
    );
    if let Some(dir) = std::env::var_os("BULANCI_EFFECTS_CAPTURE_DIR") {
        let path = std::path::PathBuf::from(dir);
        first.save(path.join("current_start.png"))?;
        next.save(path.join("current_flow.png"))?;
    }
    Ok(())
}

#[test]
#[ignore = "requires a wgpu adapter"]
fn current_reaches_a_projected_bank_but_stops_below_the_deck() -> anyhow::Result<()> {
    use serde_json::json;
    let mut source = Map::source(0);
    for field in [
        "parts", "lights", "solids", "walkable", "scenery", "brushes",
    ] {
        source[field] = json!([]);
    }
    let paint = &Map::get(bulanci_core::arena::map_id("retail_exitus")?).ground_texture;
    source["atlas"] = json!(paint);
    source["ground_texture"] = json!(paint);
    source["cutouts"] = json!([{
        "origin":[256,352,0],
        "cast_shadow":false,
        "vertices":[
            [192,288,0,0.12,0.18], [320,288,16,0.2,0.18],
            [320,416,16,0.2,0.26], [192,416,0,0.12,0.26]],
        "indices":[0,1,2,0,2,3]
    }]);
    source["interactions"] = json!({"currents":[{"path":[[128,352,0],[384,352,0]],"radius":64}]});
    let map = Arc::new(Map::preview(&source)?);
    let mut renderer = futures_lite::future::block_on(Renderer::new(None))?;
    let mut canvas = Canvas::new();
    let camera = Camera {
        center: [256., 352., 0.],
        zoom: 2.,
        pitch: std::f32::consts::FRAC_PI_2,
        ..Default::default()
    };
    let mut render = |tick| {
        draw(
            Scene::preview_at(camera, map.clone(), 1, tick),
            &mut canvas,
            &mut renderer,
        )
    };
    let a = render(0)?;
    let b = render(bulanci_core::arena::HZ / 2)?;
    let moving = |left: i32| {
        let [x, y] = camera.project(Point::new(left, 332, 0));
        let x = x as u32;
        let y = y as u32;
        (x..x + 40)
            .flat_map(|u| (y..y + 80).map(move |v| (u, v)))
            .filter(|&p| a[p] != b[p])
            .count()
    };
    assert!(moving(198) > 500);
    assert_eq!(moving(270), 0);
    Ok(())
}

#[test]
#[ignore = "requires a wgpu adapter"]
fn crossing_opens_an_entire_engagement_only_from_the_lower_floor() -> anyhow::Result<()> {
    use crate::competition::studio::Cast;
    use bulanci_core::arena::{Actor, Phase};

    let mut renderer = futures_lite::future::block_on(Renderer::new(None))?;
    let mut canvas = Canvas::new();
    let cast = Cast::load()?;
    let mut frame = Frame {
        mode: Mode::Tdm,
        phase: Phase::Live,
        ..Frame::default()
    };
    let floor = Point::new(1024, 768, 0);
    let deck = Point { z: 96, ..floor };
    for (i, (dx, dy)) in [(0, 0), (93, -15), (-100, -14), (-10, -90), (13, 102)]
        .into_iter()
        .enumerate()
    {
        let feet = floor + Point::new(dx, dy, 0);
        let mut actor = Actor {
            id: i as u8,
            connected: true,
            team: (i % 2) as u8,
            ..Actor::default()
        };
        actor.spawn(feet, 0);
        actor.aim = if i == 0 {
            feet + Point::new(68, 0, 16)
        } else {
            floor + Point::new(0, 0, 16)
        };
        assert!(frame.terrain().fits(feet));
        frame.players.push(actor);
    }
    for (name, zoom, pitch, yaw) in [
        ("touch", 1., 55_f32, 0_f32),
        ("shoulder", 1.35, 55., 90.),
        ("macro", 3.25, 41., 0.),
        ("turn", 2., 47., -126.),
        ("overhead", 1.65, 90., 180.),
    ] {
        let camera = Camera {
            center: vector(floor + Point::new(0, 0, 16)),
            zoom,
            pitch: pitch.to_radians(),
            yaw: yaw.to_radians(),
        };
        let mut render = |frame: &Frame, focus| {
            let mut scene = Scene::new(camera, frame);
            scene.focus(focus);
            cast.scene(&mut scene, camera, frame, None);
            draw(scene, &mut canvas, &mut renderer)
        };
        let fight = render(&frame, floor)?;
        if let Some(dir) = std::env::var_os("BULANCI_EFFECTS_CAPTURE_DIR") {
            fight.save(std::path::PathBuf::from(dir).join(format!("crossing_{name}.png")))?;
        }
        let count = |a: &image::RgbaImage, b: &image::RgbaImage| {
            a.pixels()
                .zip(b.pixels())
                .filter(|(l, r)| (0..3).any(|i| l[i].abs_diff(r[i]) > 30))
                .count() as f32
                / (zoom * zoom)
        };
        for id in 0..frame.players.len() {
            let mut filtered = frame.clone();
            filtered.players[id].visible = false;
            let alone = render(&filtered, floor)?;
            let changed = count(&fight, &alone);
            assert!(
                changed > 270.,
                "{name} player {id} reduced to {changed:.0} pixels"
            );
        }
        let bridge = render(&frame, deck)?;
        assert!(count(&bridge, &fight) > 4500.);
        assert!(render(&frame, floor)? == fight);
    }
    Ok(())
}
