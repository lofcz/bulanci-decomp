use super::*;
use crate::gfx::Rect;
use bulanci_core::arena::{combat, Actor, Event, Weapon};
use winit::{
    dpi::PhysicalPosition,
    event::{DeviceId, Touch, TouchPhase, TouchPhase::*, WindowEvent},
};

struct Pad {
    game: Play,
    input: Input,
}

impl Pad {
    fn new() -> Result<Self> {
        let mut settings = Settings::new(Mode::Tdm);
        settings.map = bulanci_core::arena::map_id("castle")?;
        settings.seats = 2;
        let source = Source::play(settings, "Iris", false, None, None, None)?;
        let game = Play::new(source, "Iris".to_owned(), SILENT, None, None)?;
        let mut input = Input::default();
        input.set_touch_mode(game.touch_mode());
        Ok(Self { game, input })
    }

    fn send(&mut self, id: u64, phase: TouchPhase, x: f64, y: f64) {
        self.input.handle(
            &WindowEvent::Touch(Touch {
                device_id: DeviceId::dummy(),
                phase,
                location: PhysicalPosition::new(224. + 2. * x, 2. * y),
                force: None,
                id,
            }),
            Rect::viewport(2048, 1200),
        );
    }

    fn tap(&mut self, x: f64, y: f64) {
        self.send(3, Started, x, y);
        self.send(3, Ended, x, y);
    }

    fn tick(&mut self, count: usize) -> Result<()> {
        for _ in 0..count {
            let end =
                self.game
                    .update(SILENT, &self.input, Duration::from_nanos(16_666_667), None)?;
            assert!(!end);
            self.input.reset();
            self.input.set_touch_mode(self.game.touch_mode());
        }
        Ok(())
    }

    fn frame(&self) -> &Frame {
        self.game.source.frame().unwrap()
    }

    fn actor(&self) -> &Actor {
        &self.frame().players[0]
    }

    fn select(&mut self, weapon: Weapon) -> Result<()> {
        for _ in Weapon::ALL {
            if self.actor().weapon == weapon {
                return Ok(());
            }
            self.tap(588., 330.);
            self.tick(1)?;
        }
        anyhow::bail!("could not switch to {weapon:?}")
    }

    fn verify(mut self) -> Result<()> {
        let final_frame = self.frame().clone();
        let data = self.game.finish()?.unwrap().encode()?;
        assert_eq!(Tape::decode(&data)?.verify()?, final_frame);
        if let Some(dir) = std::env::var_os("BULANCI_TOUCH_CAPTURE_DIR") {
            let digest: String = bulanci_core::arena::tape::digest(&final_frame)
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect();
            std::fs::write(
                std::path::PathBuf::from(dir).join(format!("{digest}.obr")),
                data,
            )?;
        }
        Ok(())
    }
}

#[test]
fn held_thumbs_walk_aim_jump_and_fire_independently() -> Result<()> {
    let mut pad = Pad::new()?;
    pad.send(1, Started, 117., 391.);
    pad.send(2, Started, 736., 408.);
    pad.tick(8)?;
    let v = pad.actor().velocity;
    assert!(v.x > 0 && v.y < 0 && v.x != -v.y);
    assert!((510..=512).contains(&(v.x * v.x + v.y * v.y).isqrt()));
    assert_eq!(pad.actor().fire_ready, 0);
    let eye = aim_at(pad.actor());
    let camera = pad.game.feed.controls.camera;
    let [x, y] = camera.project(eye);
    let [a, b] = camera.project(pad.actor().aim);
    assert!(((b - y) / (a - x) - 10. / 25.).abs() < 0.01);
    let [a, b] = camera.project(eye + v);
    assert!(((b - y) / (a - x) + 10. / 28.).abs() < 0.02);
    pad.send(1, Moved, 151., 379.);
    pad.tick(7)?;
    let v = pad.actor().velocity;
    assert!((1022..=1024).contains(&(v.x * v.x + v.y * v.y).isqrt()));
    pad.tap(676., 278.);
    pad.send(2, Moved, 773., 422.);
    pad.tick(1)?;
    assert!(pad.actor().motion.airborne());
    assert!(pad
        .frame()
        .events
        .iter()
        .any(|e| matches!(e, Event::Shot { player: 0, .. })));
    pad.tick(11)?;
    assert!(pad.actor().pos.z >= combat::HEIGHT);
    pad.send(1, Ended, 151., 379.);
    pad.send(2, Ended, 773., 422.);
    pad.tick(28)?;
    assert!(!pad.actor().motion.airborne());
    pad.verify()
}

#[test]
fn grenades_wait_for_release_and_a_centered_or_cancelled_stick_disarms() -> Result<()> {
    for weapon in [Weapon::Flash, Weapon::Smoke, Weapon::Explosive] {
        let mut pad = Pad::new()?;
        pad.select(weapon)?;
        let ammo = |pad: &Pad| pad.actor().ammo[weapon as usize];
        let count = ammo(&pad);
        pad.send(2, Started, 736., 398.);
        pad.tick(4)?;
        let from = aim_at(pad.actor());
        let near = from.distance_squared(pad.actor().aim);
        pad.send(2, Moved, 779., 398.);
        pad.tick(12)?;
        assert!(near * 4 < from.distance_squared(pad.actor().aim));
        assert_eq!(ammo(&pad), count);
        pad.send(2, Cancelled, 779., 398.);
        pad.tick(1)?;
        pad.send(2, Started, 779., 398.);
        pad.tick(1)?;
        pad.send(2, Ended, 711., 398.);
        pad.tick(1)?;
        assert_eq!(ammo(&pad), count);
        pad.send(2, Started, 752., 382.);
        pad.tick(3)?;
        let target = pad.actor().aim;
        let guide = combat::throw_preview(pad.frame(), pad.actor(), target).unwrap();
        pad.send(2, Ended, 752., 382.);
        pad.tick(1)?;
        assert_eq!(ammo(&pad), count - 1);
        assert_eq!(pad.actor().aim, target);
        pad.tick(guide.ticks as usize)?;
        assert!(pad.frame().events.iter().any(
            |e| matches!(e, Event::Blast{pos,weapon:w} if *pos == guide.landing && *w == weapon)
        ));
        pad.verify()?;
    }
    Ok(())
}

#[test]
#[ignore = "requires a wgpu adapter"]
fn both_sticks_remain_readable_in_scope_and_during_throws() -> Result<()> {
    use crate::gpu::Renderer;
    let cast = Cast::load()?;
    let large = crate::font::load_bitmap_font_from_bytes(
        include_bytes!("../../../../../assets/fonts/bitmap/font_large.png"),
        include_bytes!("../../../../../assets/fonts/bitmap/font_large.json"),
    )?;
    let font = Font(&large);
    let mut renderer = futures_lite::future::block_on(Renderer::new(None))?;
    let mut render = |pad: &Pad, label: &str| -> Result<_> {
        let mut canvas = Canvas::new();
        pad.game.draw(&mut canvas, &font, &cast);
        pad.input.draw_touch(&mut canvas);
        renderer.draw(&canvas)?;
        let image = renderer.capture()?;
        if let Some(dir) = std::env::var_os("BULANCI_TOUCH_CAPTURE_DIR") {
            image.save(std::path::PathBuf::from(dir).join(format!("{label}.png")))?;
        }
        Ok(image)
    };
    let mut pad = Pad::new()?;
    pad.send(1, Started, 117., 391.);
    pad.send(2, Started, 736., 408.);
    pad.tick(6)?;
    let walk = render(&pad, "walk")?;
    for (x, y) in [(117, 391), (736, 408)] {
        let [r, g, b, _] = walk[(x, y)].0;
        assert!(g > r && b > r);
    }
    pad.send(1, Moved, 151., 379.);
    pad.tick(8)?;
    pad.send(2, Moved, 773., 422.);
    pad.send(3, Started, 676., 278.);
    pad.tick(6)?;
    let leap = render(&pad, "jump")?;
    for (x, y) in [(137, 384), (758, 416)] {
        let [r, g, b, _] = leap[(x, y)].0;
        assert!(r > b && g > b);
    }
    pad.send(1, Ended, 151., 379.);
    pad.send(2, Ended, 773., 422.);
    pad.send(3, Ended, 676., 278.);
    pad.tick(26)?;
    pad.select(Weapon::Sniper)?;
    let before = pad.game.feed.controls.camera;
    pad.send(2, Started, 738., 385.);
    pad.tap(209., 401.);
    pad.tick(21)?;
    assert!(pad.game.feed.controls.scoped);
    assert!(pad.game.feed.controls.camera.zoom > before.zoom);
    assert_ne!(pad.game.feed.controls.camera.center, before.center);
    let ammo = |pad: &Pad| pad.actor().ammo[Weapon::Sniper as usize];
    let held = ammo(&pad);
    render(&pad, "scope")?;
    pad.send(2, Moved, 765., 372.);
    pad.tick(1)?;
    assert_eq!(ammo(&pad), held - 1);
    render(&pad, "precision")?;
    pad.verify()?;
    let mut pad = Pad::new()?;
    pad.select(Weapon::Explosive)?;
    pad.send(2, Started, 737., 394.);
    pad.tick(24)?;
    let short = render(&pad, "toss")?;
    pad.send(2, Moved, 772., 381.);
    pad.tick(24)?;
    let far = render(&pad, "throw")?;
    assert!(short != far);
    let ammo = pad.actor().ammo[Weapon::Explosive as usize];
    pad.send(2, Ended, 772., 381.);
    pad.tick(4)?;
    assert_eq!(pad.actor().ammo[Weapon::Explosive as usize], ammo - 1);
    let live = render(&pad, "flight")?;
    assert!(far != live);
    pad.verify()
}
