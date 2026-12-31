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
    for (name, weapon, start, aim, zoom) in [
        ("flash", Weapon::Flash, [436, 558], [678, 524], 1.9),
        ("bank", Weapon::Explosive, [224, 456], [450, 624], 2.1),
        ("pane", Weapon::Smoke, [1488, 264], [1488, 90], 2.4),
    ] {
        let start = Point::new(start[0], start[1], 0);
        let aim = Point::new(aim[0], aim[1], 0);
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
            tick: 60,
            phase: Phase::Live,
            players: vec![actor],
            ..Default::default()
        };
        assert!(frame.terrain().fits(start));
        let mut controls = Controls::new(Some(zoom));
        controls.camera.center = [
            (start.x + aim.x) as f32 * 0.5,
            (start.y + aim.y) as f32 * 0.5,
            10.,
        ];
        controls.reticle = controls.camera.project(aim);
        controls.pointing = true;
        let aim = controls.target(&frame, &frame.players[0]);
        let guide = throw_preview(&frame, &frame.players[0], aim).unwrap();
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
        render(&frame, &effects, false, "blast")?;
    }
    Ok(())
}
