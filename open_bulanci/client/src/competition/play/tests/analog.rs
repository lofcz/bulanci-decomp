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
        Self::on_map("castle")
    }

    fn on_map(slug: &str) -> Result<Self> {
        let mut settings = Settings::new(Mode::Tdm);
        settings.map = bulanci_core::arena::map_id(slug)?;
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
            self.step(Duration::from_nanos(1_000_000_000u64.div_ceil(HZ.into())))?;
        }
        Ok(())
    }

    fn step(&mut self, dt: Duration) -> Result<()> {
        assert!(!self.game.update(SILENT, &self.input, dt, None)?);
        self.input.reset();
        self.input.set_touch_mode(self.game.touch_mode());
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
fn a_touch_shot_at_a_crest_plays_back_identically_from_real_spawn_positions() -> Result<()> {
    let settings = Settings {
        map: bulanci_core::arena::map_id("castle")?,
        seed: 4486,
        seats: 2,
        ..Settings::new(Mode::Lives)
    };
    let mut game = Match::new(settings, true)?;
    game.assign(Pilot::human(0, "Iris"))?;
    game.assign(Pilot::human(1, "Bell"))?;
    for _ in 0..50 {
        game.set(
            0,
            Command {
                weapon: Some(Weapon::Sniper),
                ..Default::default()
            },
        )?;
        game.set(
            1,
            Command {
                my: 1,
                ..Default::default()
            },
        )?;
        game.step()?;
    }
    let mut pad = Pad {
        game: Play::new(Source::Local(game), "Iris".to_string(), SILENT, None, None)?,
        input: Input::default(),
    };
    pad.input.set_touch_mode(pad.game.touch_mode());
    let camera = pad.game.feed.controls.camera;
    let eye = aim_at(pad.actor());
    let center = aim_at(&pad.frame().players[1]);
    let exposed = combat::body_target(pad.frame(), eye, center).unwrap();
    assert!(exposed.z > center.z && center.z > eye.z);
    let [x, y] = camera.project(eye);
    let [a, b] = camera.project(exposed);
    let scale = 67. / (a - x).hypot(b - y);
    pad.tap(209., 401.);
    pad.send(
        2,
        Started,
        711. + ((a - x) * scale) as f64,
        398. + ((b - y) * scale) as f64,
    );
    pad.step(Duration::ZERO)?;
    let cmd = pad.game.feed.controls.pending();
    assert!(cmd.scoped && cmd.fire);
    assert_eq!(cmd.aim.z, exposed.z);
    pad.tick(1)?;
    assert!(
        !pad.frame().players[1].alive(),
        "{:?} {cmd:?}",
        pad.frame().events
    );
    pad.verify()
}

#[test]
fn both_sticks_follow_all_eight_screen_directions_without_changing_pace() -> Result<()> {
    let mut pad = Pad::new()?;
    let directions = [
        (1., 0.),
        (1., 1.),
        (0., 1.),
        (-1., 1.),
        (-1., 0.),
        (-1., -1.),
        (0., -1.),
        (1., -1.),
    ];
    pad.send(1, Started, 89., 401.);
    pad.send(2, Started, 711., 398.);
    let mut base = None;
    for (dx, dy) in directions {
        pad.send(1, Moved, 89. + dx * 51., 401. + dy * 51.);
        pad.send(2, Moved, 711. - dx * 24., 398. - dy * 24.);
        pad.step(Duration::ZERO)?;
        let cmd = pad.game.feed.controls.pending();
        pad.tick(9)?;
        let actor = pad.actor();
        let view = &pad.game.feed.controls;
        let eye = aim_at(actor);
        let [x, y] = view.camera.project(eye);
        let heading = |at| {
            let [u, v] = view.camera.project(at);
            let (a, b) = (u - x, v - y);
            (a * dx as f32 + b * dy as f32) / a.hypot(b) / dx.hypot(dy) as f32
        };
        let wish = Point::new(cmd.mx.into(), cmd.my.into(), 0);
        assert!(heading(eye + wish) > 0.999, "{dx} {dy}: {wish:?}");
        assert!(heading(eye + actor.velocity) > 0.98);
        assert!(heading(Point::new(actor.aim.x, actor.aim.y, eye.z)) < -0.999);
        let speed = actor.velocity.distance_squared(Point::default()).isqrt();
        assert!((speed - *base.get_or_insert(speed)).abs() <= 2);
        assert_eq!(actor.fire_ready, 0);
    }
    pad.send(1, Ended, 140., 350.);
    pad.send(2, Ended, 687., 422.);
    pad.tick(8)?;
    assert_eq!(pad.actor().velocity, Point::default());
    pad.verify()
}

#[test]
fn a_flick_between_ticks_fires_once_in_the_tapped_direction_while_running() -> Result<()> {
    let mut pad = Pad::new()?;
    pad.send(1, Started, 149., 401.);
    pad.tick(6)?;
    let ammo = |pad: &Pad| pad.actor().ammo[Weapon::Pistol as usize];
    let before = ammo(&pad);
    pad.tap(711., 374.);
    pad.tick(1)?;
    assert_eq!(ammo(&pad), before);
    pad.tap(711., 338.);
    pad.step(Duration::from_millis(4))?;
    let pending = pad.game.feed.controls.pending();
    assert!(pending.fire && pending.aim.y < pad.actor().pos.y);
    assert_eq!(pending.aim.x, pad.actor().pos.x);
    pad.step(Duration::from_millis(4))?;
    assert_eq!(pad.game.feed.controls.pending().aim, pending.aim);
    pad.tick(1)?;
    assert_eq!(pad.actor().aim, pending.aim);
    assert!(pad.actor().velocity.x > 0);
    pad.send(1, Ended, 149., 401.);
    pad.tick(HZ as usize)?;
    assert_eq!(ammo(&pad), before - 1);
    pad.verify()
}

#[test]
fn held_thumbs_walk_aim_jump_and_fire_independently() -> Result<()> {
    let mut pad = Pad::new()?;
    pad.send(1, Started, 117., 391.);
    pad.send(2, Started, 736., 408.);
    pad.tick(8)?;
    let v = pad.actor().velocity;
    assert!(v.x > 0 && v.y < 0 && v.x != -v.y);
    let walking = (v.x * v.x + v.y * v.y).isqrt();
    assert!(walking.abs_diff(2 * combat::SUBPIXEL) <= 2);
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
    let running = (v.x * v.x + v.y * v.y).isqrt();
    assert!(running.abs_diff(4 * combat::SUBPIXEL) <= 2);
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
        let tick = pad.frame().tick;
        pad.step(Duration::from_millis(4))?;
        pad.step(Duration::from_millis(4))?;
        assert_eq!(pad.frame().tick, tick);
        assert_eq!(ammo(&pad), count);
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
    let view = &pad.game.feed.controls;
    let eye = aim_at(pad.actor());
    let [screen_x, _] = view.camera.project(eye);
    let radius = combat::RADIUS as f32 * view.camera.zoom;
    assert!(
        screen_x - radius >= 238.,
        "shooter overlaps zoom at {screen_x}"
    );
    let stop = pad
        .frame()
        .terrain()
        .trace(eye, pad.actor().aim)
        .unwrap()
        .pos;
    assert_eq!(view.scope_cover(), Some(stop));
    assert_eq!(view.reticle, view.camera.project(stop));
    let ammo = |pad: &Pad| pad.actor().ammo[Weapon::Sniper as usize];
    let held = ammo(&pad);
    render(&pad, "scope")?;
    pad.send(2, Moved, 765., 372.);
    pad.tick(1)?;
    assert_eq!(ammo(&pad), held - 1);
    render(&pad, "precision")?;
    pad.verify()?;
    let mut pad = Pad::on_map("mill")?;
    pad.send(1, Started, 89., 460.);
    pad.tick(210)?;
    pad.send(1, Ended, 89., 460.);
    assert_eq!(pad.actor().pos.y, pad.frame().map().height - combat::RADIUS);
    pad.select(Weapon::Sniper)?;
    for _ in 0..5 {
        pad.tap(209., 338.);
        pad.tick(1)?;
    }
    pad.send(2, Started, 711., 424.);
    pad.tap(209., 401.);
    pad.tick(30)?;
    let view = &pad.game.feed.controls;
    let [_, y] = view.camera.project(aim_at(pad.actor()));
    assert!(view.scoped && view.camera.zoom > 4.4);
    assert!(y + view.camera.zoom * (combat::RADIUS as f32) < 520.);
    assert!(view.reticle[1] + 86. < 520.);
    render(&pad, "boundary")?;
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
    pad.tap(196., 30.);
    pad.tick(1)?;
    assert!(pad.game.feed.hud.modal());
    render(&pad, "help")?;
    pad.tap(400., 300.);
    pad.tick(1)?;
    assert!(pad.game.feed.hud.modal());
    assert!(!pad
        .frame()
        .events
        .iter()
        .any(|e| matches!(e, Event::Shot { player: 0, .. })));
    pad.tick(1)?;
    assert!(!pad.game.feed.hud.modal());
    pad.verify()
}
