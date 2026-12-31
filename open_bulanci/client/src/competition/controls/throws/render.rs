use super::*;
use crate::{
    competition::{effects::Effects, studio::Cast},
    gpu::Renderer,
};
use bulanci_core::arena::{Command, Event, Phase, SOLO};

#[test]
#[ignore = "requires a wgpu adapter"]
fn release_guide_and_live_detonation_share_the_same_scene() -> anyhow::Result<()> {
    let mut renderer = futures_lite::future::block_on(Renderer::new(None))?;
    let cast = Cast::load()?;
    let warehouse = bulanci_core::arena::map::Map::get(bulanci_core::arena::map_id("mill")?);
    let board = warehouse
        .parts
        .iter()
        .find(|p| p.tag == "warehouse shelf")
        .unwrap();
    let shelf = board.center();
    for (name, map, weapon, start, aim, zoom) in [
        (
            "rack",
            "mill",
            Weapon::Smoke,
            [shelf.x, shelf.y, 0],
            [shelf.x, shelf.y + 150, 0],
            2.2,
        ),
        (
            "flash",
            "mill",
            Weapon::Flash,
            [436, 558, 0],
            [678, 524, 0],
            1.9,
        ),
        (
            "bank",
            "mill",
            Weapon::Explosive,
            [224, 456, 0],
            [450, 624, 0],
            2.1,
        ),
        (
            "pane",
            "mill",
            Weapon::Smoke,
            [1488, 264, 0],
            [1488, 90, 0],
            2.4,
        ),
        (
            "ramp",
            "castle",
            Weapon::Smoke,
            [668, 1216, 0],
            [878, 1216, 36],
            2.1,
        ),
        (
            "deck",
            "castle",
            Weapon::Flash,
            [1008, 1216, 64],
            [1232, 1216, 64],
            1.9,
        ),
        (
            "underpass",
            "castle",
            Weapon::Explosive,
            [1456, 1200, 0],
            [1536, 1200, 0],
            2.4,
        ),
        (
            "middle",
            "castle",
            Weapon::Smoke,
            [1392, 1200, 64],
            [1484, 1200, 64],
            2.4,
        ),
    ] {
        let mut start = Point::new(start[0], start[1], start[2]);
        let aim = Point::new(aim[0], aim[1], aim[2]);
        let mut actor = Actor {
            connected: true,
            visible: true,
            team: SOLO,
            ..Default::default()
        };
        actor.spawn(start, 0);
        actor.weapon = weapon;
        actor.aim = aim;
        let mut frame = Frame {
            map: bulanci_core::arena::map_id(map)?,
            tick: 60,
            phase: Phase::Live,
            players: vec![actor],
            ..Default::default()
        };
        if name == "rack" {
            use bulanci_core::arena::destruction::State;
            frame.tick = 18;
            let impacts = board.supports().iter().map(|&id| (id, u16::MAX));
            frame.destruction = State::preview_at(warehouse, impacts, frame.tick);
            start.z = frame.terrain().floor(Point::new(shelf.x, shelf.y, 256));
            assert!(start.z > board.max.z);
            frame.players[0].pos = start;
            frame.players[0].dash_until = frame.tick + 1;
            frame.players[0].velocity.y = 4 * bulanci_core::arena::combat::SUBPIXEL;
        }
        assert!(frame.terrain().fits(start));
        let mut controls = Controls::new(Some(zoom));
        controls.camera.center = [
            (start.x + aim.x) as f32 * 0.5,
            (start.y + aim.y) as f32 * 0.5,
            (start.z + aim.z) as f32 * 0.5 + 10.,
        ];
        controls.reticle = controls.camera.project(aim);
        controls.pointing = true;
        let aim = controls.target(&frame, &frame.players[0]);
        if matches!(name, "underpass" | "middle") {
            assert_eq!(aim.z, start.z);
            assert_eq!(aim.y, start.y);
        }
        let guide = controls.throw_guide(&frame, &frame.players[0]).unwrap();
        let mut effects = Effects::new()?;
        let mut render =
            |frame: &Frame, effects: &Effects, cursor: bool, stage: &str| -> anyhow::Result<_> {
                let camera = controls.camera;
                let mut scene = Scene::new(camera, frame);
                scene.focus(start);
                cast.scene(&mut scene, camera, frame, Some(0));
                effects.scene(&mut scene, frame, camera, &cast);
                let mut canvas = Canvas::new();
                canvas.world = Some(scene);
                effects.overlay(&mut canvas, frame, camera, None);
                if cursor {
                    controls.crosshair(&mut canvas, frame, &frame.players[0]);
                }
                renderer.draw(&canvas)?;
                let image = renderer.capture()?;
                if let Some(dir) = std::env::var_os("BULANCI_EFFECTS_CAPTURE_DIR") {
                    image
                        .save(std::path::PathBuf::from(dir).join(format!("{name}_{stage}.png")))?;
                }
                Ok(image)
            };
        let bare = render(&frame, &effects, false, "bare")?;
        let preview = render(&frame, &effects, true, "guide")?;
        let [cx, cy] = controls.camera.project(guide.landing);
        let changed_at_landing = |image: &image::RgbaImage| {
            image
                .enumerate_pixels()
                .filter(|(x, y, pixel)| {
                    (cx - *x as f32).hypot(cy - *y as f32) < 21. * zoom
                        && *pixel != bare.get_pixel(*x, *y)
                })
                .count()
        };
        assert!(
            changed_at_landing(&preview) > 30,
            "{name} missing landing guide at {cx},{cy}"
        );
        let pixels = bare
            .pixels()
            .zip(preview.pixels())
            .filter(|(a, b)| a != b)
            .count();
        assert!(pixels > 250, "{name}: {pixels} pixels of throw guide");
        let mut combat = Combat::default();
        for elapsed in 0..=guide.ticks {
            let cmd = Command {
                aim,
                weapon: Some(weapon),
                fire: elapsed == 0,
                ..Default::default()
            };
            frame.tick += 1;
            frame.events.clear();
            combat.step(&mut frame, &[cmd]);
            effects.observe(&frame);
            if elapsed == 8 {
                render(&frame, &effects, false, "flight")?;
            }
        }
        assert!(frame
            .events
            .iter()
            .any(|e| matches!(e,Event::Blast{pos,weapon:w} if *pos==guide.landing && *w==weapon)));
        let blast = render(&frame, &effects, false, "blast")?;
        assert!(
            changed_at_landing(&blast) > 250,
            "{name} missing detonation at {cx},{cy}"
        );
    }
    Ok(())
}
