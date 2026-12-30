use super::*;
use crate::gfx::Canvas;
use crate::gpu::Renderer;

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
