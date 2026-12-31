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

fn cycling(frame: &image::RgbaImage) -> usize {
    let scale = frame.width() as f32 / 800.;
    frame
        .enumerate_pixels()
        .filter(|(_, row, pixel)| {
            let [r, g, b, _] = pixel.0;
            (482. ..505.).contains(&(*row as f32 / scale))
                && r.abs_diff(GOLD.r) < 36
                && g.abs_diff(GOLD.g) < 30
                && b.abs_diff(GOLD.b) < 30
        })
        .count()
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
    let mut render = |feed: &Feed, label: &str, scale: f32| -> Result<_> {
        renderer.set_arena_scale(Some(scale));
        let mut canvas = Canvas::new();
        feed.draw(&mut canvas, &font, &cast);
        renderer.draw(&canvas)?;
        let image = renderer.capture()?;
        if let Some(dir) = std::env::var_os("BULANCI_HUD_CAPTURE_DIR") {
            image.save(std::path::PathBuf::from(dir).join(format!("{label}.png")))?;
        }
        Ok(image)
    };
    for (slug, a, b, crossing) in [
        (
            "castle",
            Point::new(1664, 1314, 0),
            Point::new(1664, 1056, 64),
            Some(Point::new(1664, 1278, 0)),
        ),
        (
            "mill",
            Point::new(192, 800, 0),
            Point::new(96, 704, 63),
            None,
        ),
        (
            "rooftops",
            Point::new(1996, 1560, 106),
            Point::new(1996, 1302, 0),
            None,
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
        let normal = render(&feed, slug, 1.)?;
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
        let [cx, cy] = feed.controls.camera.project(target);
        let radius = feed.controls.camera.zoom * combat::RADIUS as f32;
        let mut scope = |scale: f32, label: &str| -> Result<_> {
            let scoped = render(&feed, &format!("{label}_scope"), scale)?;
            assert_eq!(
                scoped.dimensions(),
                ((800. * scale) as u32, (600. * scale) as u32)
            );
            feed.screen.as_mut().unwrap().players[1].visible = false;
            let hidden = render(&feed, &format!("{label}_hidden"), scale)?;
            feed.screen.as_mut().unwrap().players[1].visible = true;
            let exposed_pixels = scoped
                .enumerate_pixels()
                .filter(|(x, y, p)| {
                    let [r, g, b, _] = p.0;
                    (*x as f32 / scale - cx).abs() < radius
                        && (*y as f32 / scale - cy).abs() < radius
                        && r > g.saturating_add(32)
                        && r > b.saturating_add(32)
                        && **p != hidden[(*x, *y)]
                })
                .count();
            assert!(
                exposed_pixels as f32 > 100. * scale.powi(2),
                "{label} only {exposed_pixels} visible player pixels"
            );
            Ok(scoped)
        };
        let scoped = scope(1., slug)?;
        assert_ne!(normal, scoped);
        if slug == "rooftops" {
            scope(1.5, "rooftops_scaled")?;
        }
        let (x, y) = input.mouse;
        if let Some(pos) = crossing {
            let mut lane = frame.clone();
            lane.mode = Mode::Tdm;
            lane.players[0].team = 0;
            lane.players[1].team = 1;
            let mut mate = lane.players[0].clone();
            mate.id = 2;
            mate.name = "Leaf".to_owned();
            mate.spawn(pos, 0);
            lane.players.push(mate);
            feed.from_game(SILENT, &lane, Some(0));
            let warning = render(&feed, "friendly", 1.)?;
            let red = warning
                .enumerate_pixels()
                .filter(|(px, py, p)| {
                    let [r, g, b, _] = p.0;
                    (482..505).contains(py)
                        && r > 224
                        && g < 164
                        && b < 164
                        && **p != scoped[(*px, *py)]
                })
                .count();
            assert!(red > 50, "{red} warning pixels");
            feed.from_game(SILENT, &frame, Some(0));
        }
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
        let impact = render(&feed, &format!("{slug}_impact"), 1.)?;
        assert_ne!(scoped, impact);
        assert!(
            cycling(&impact) > 100,
            "{slug} missing the rifle cycling readout"
        );
        assert_eq!(
            feed.effects.sniper_impact(&frame, 0),
            Some((target, 1.)),
            "{slug}"
        );
        assert!(feed.effects.sniper_impact(&frame, 1).is_none());
        if slug == "rooftops" {
            let scaled = render(&feed, "rooftops_scaled_impact", 1.5)?;
            assert!(cycling(&scaled) > 100);
            frame.events.clear();
            frame.tick += HZ / 8;
            feed.from_game(SILENT, &frame, Some(0));
            let burst = render(&feed, "rooftops_burst", 1.)?;
            assert!(cycling(&burst) > 100);
            let (_, strength) = feed.effects.sniper_impact(&frame, 0).unwrap();
            assert!((0. ..1.).contains(&strength));
            frame.tick += HZ / 4;
            feed.from_game(SILENT, &frame, Some(0));
            let settled = render(&feed, "rooftops_settled", 1.)?;
            assert!(feed.effects.sniper_impact(&frame, 0).is_none());
            assert!(cycling(&settled) < 100);
            let changed = burst
                .enumerate_pixels()
                .filter(|(x, y, p)| {
                    (*x as f32 - cx).abs() < radius
                        && (*y as f32 - cy).abs() < radius
                        && **p != settled[(*x, *y)]
                })
                .count();
            assert!(changed > 200, "only {changed} pixels of the visible impact");
        }
    }
    Ok(())
}
