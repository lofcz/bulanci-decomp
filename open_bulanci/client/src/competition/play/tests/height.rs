use super::*;
use bulanci_core::arena::{
    combat::{self, Combat},
    map_id, Actor, Weapon, SOLO,
};

fn scene(slug: &str, a: Point, b: Point) -> Result<Frame> {
    let mut frame = Frame {
        map: map_id(slug)?,
        mode: Mode::Lives,
        tick: 60,
        phase: Phase::Live,
        ..Default::default()
    };
    for (id, pos) in [a, b].into_iter().enumerate() {
        let mut p = Actor {
            id: id as u8,
            name: if id == 0 { "Iris" } else { "Bell" }.into(),
            connected: true,
            visible: true,
            team: SOLO,
            ..Default::default()
        };
        p.spawn(pos, 0);
        p.weapon = Weapon::Sniper;
        frame.players.push(p);
    }
    Ok(frame)
}

#[test]
#[ignore = "requires a wgpu adapter"]
fn scoped_mouse_peeks_on_decks_show_a_hittable_target() -> Result<()> {
    use crate::gpu::Renderer;
    let cast = Cast::load()?;
    let large = crate::font::load_bitmap_font_from_bytes(
        include_bytes!("../../../../../assets/fonts/bitmap/font_large.png"),
        include_bytes!("../../../../../assets/fonts/bitmap/font_large.json"),
    )?;
    let font = Font(&large);
    let mut renderer = futures_lite::future::block_on(Renderer::new(None))?;
    let mut render = |feed: &Feed, label: &str| -> Result<_> {
        let mut canvas = Canvas::new();
        feed.draw(&mut canvas, &font, &cast);
        renderer.draw(&canvas)?;
        let image = renderer.capture()?;
        if let Some(dir) = std::env::var_os("BULANCI_HUD_CAPTURE_DIR") {
            image.save(std::path::PathBuf::from(dir).join(format!("{label}.png")))?;
        }
        Ok(image)
    };
    for (slug, a, b) in [
        (
            "castle",
            Point::new(1664, 1314, 0),
            Point::new(1664, 1056, 64),
        ),
        ("mill", Point::new(192, 800, 0), Point::new(96, 704, 63)),
        (
            "rooftops",
            Point::new(1996, 1560, 106),
            Point::new(1996, 1302, 0),
        ),
    ] {
        let mut frame = scene(slug, a, b)?;
        let mut feed = Feed::new(SILENT, Some(1.), None)?;
        feed.from_game(SILENT, &frame, Some(0));
        feed.focus(SILENT, Duration::ZERO);
        let target = aim_at(&frame.players[1]);
        let exposed = combat::body_target(&frame, aim_at(&frame.players[0]), target).unwrap();
        assert_ne!(target.z, exposed.z);
        let [x, y] = feed.controls.camera.project(target);
        assert!((0.0..800.).contains(&x) && (0.0..600.).contains(&y));
        let mut input = Input::default();
        input.pointer_moved = true;
        input.inside = true;
        input.mouse = (x, y);
        feed.sample(&input);
        let normal = render(&feed, slug)?;
        input.right_pressed_at = Some((x, y));
        input.right_down = true;
        feed.sample(&input);
        input.right_pressed_at = None;
        let mut combat = Combat::default();
        for _ in 0..15 {
            frame.tick += 1;
            combat.step(&mut frame, &[feed.controls.pending()]);
            feed.controls.consume();
            feed.from_game(SILENT, &frame, Some(0));
            feed.focus(SILENT, Duration::from_secs_f32(1. / 60.));
            let [x, y] = feed.controls.camera.project(exposed);
            input.mouse = (x, y);
            feed.sample(&input);
        }
        let scoped = render(&feed, &format!("{slug}_scope"))?;
        assert_ne!(normal, scoped);
        feed.screen.as_mut().unwrap().players[1].visible = false;
        let hidden = render(&feed, &format!("{slug}_hidden"))?;
        feed.screen.as_mut().unwrap().players[1].visible = true;
        let [cx, cy] = feed.controls.camera.project(target);
        let radius = feed.controls.camera.zoom * combat::RADIUS as f32;
        let exposed_pixels = scoped
            .enumerate_pixels()
            .filter(|(x, y, p)| {
                let [r, g, b, _] = p.0;
                (*x as f32 - cx).abs() < radius
                    && (*y as f32 - cy).abs() < radius
                    && r > g.saturating_add(32)
                    && r > b.saturating_add(32)
                    && **p != hidden[(*x, *y)]
            })
            .count();
        assert!(
            exposed_pixels > 100,
            "{slug} only {exposed_pixels} visible player pixels"
        );
        let (x, y) = input.mouse;
        assert!(
            (0.0..800.).contains(&x) && (0.0..600.).contains(&y),
            "{slug} {x} {y}"
        );
        input.left_pressed = true;
        input.left_down = true;
        input.pressed_at = Some(input.mouse);
        feed.sample(&input);
        let command = feed.controls.pending();
        assert!(command.fire && command.scoped, "{command:?}");
        assert_eq!(command.aim, exposed, "{slug}");
        frame.tick += 1;
        combat.step(&mut frame, &[command]);
        assert!(!frame.players[1].alive(), "{slug} {:?}", frame.events);
        feed.from_game(SILENT, &frame, Some(0));
        feed.focus(SILENT, Duration::from_secs_f32(1. / 60.));
        let impact = render(&feed, &format!("{slug}_impact"))?;
        assert_ne!(scoped, impact);
    }
    Ok(())
}
