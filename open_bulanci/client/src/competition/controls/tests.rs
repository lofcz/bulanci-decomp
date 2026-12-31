use super::*;
use bulanci_core::arena::{Arena, Mode, Settings};

#[test]
fn pointer_elevation_respects_occlusion_smoke_and_allies() -> anyhow::Result<()> {
    use bulanci_core::arena::{combat::SMOKE_TICKS, Smoke};
    let mut frame = Arena::new(Settings::new(Mode::Tdm))?.frame;
    frame.map = 0;
    frame.players.truncate(2);
    frame.broken_lights = u64::MAX;
    let base = Point::new(80, 260, 0);
    frame.players[0].spawn(base, 0);
    frame.players[1].spawn(base + Point::new(72, 0, 22), 0);
    frame.players[0].team = 0;
    frame.players[1].team = 1;
    let mut view = Controls::new(None);
    view.focus(&frame, &frame.players[0], Duration::ZERO);
    let at = |f: &Frame| {
        let target = aim_at(&f.players[1]);
        let cursor = view.camera.project(target + Point::new(3, 0, 0));
        aim(f, &f.players[0], view.camera, cursor, Weapon::Pistol)
    };
    let floor = aim_at(&frame.players[0]).z;
    assert_eq!(at(&frame), aim_at(&frame.players[1]) + Point::new(3, 0, 0));
    frame.players[1].team = 0;
    assert_eq!(at(&frame).z, floor);
    frame.players[1].team = 1;
    frame.players[0].flash_until = frame.tick + 1;
    assert_eq!(at(&frame).z, floor);
    frame.players[0].flash_until = 0;
    frame.smokes.push(Smoke {
        pos: base,
        expires: frame.tick + SMOKE_TICKS,
    });
    assert_eq!(at(&frame).z, floor);
    frame.smokes.clear();
    frame.players[1].pos = base + Point::new(220, 0, 22);
    assert_eq!(at(&frame).z, floor);
    Ok(())
}

#[test]
fn scope_survives_sampling_and_is_cleared_on_weapon_switch_or_input_loss() -> anyhow::Result<()> {
    let mut frame = Arena::new(Settings::new(Mode::Tdm))?.frame;
    frame.players[0].spawn(Point::new(80, 48, 0), 0);
    let player = &frame.players[0];
    let mut controls = Controls::new(None);
    controls.focus(&frame, player, Duration::ZERO);
    let mut input = Input::default();
    input.key(Digit7, true);
    input.right_pressed_at = Some((474., 330.));
    controls.sample(&frame, player, &input, false, VoteCommand::None);
    assert_eq!(controls.pending().weapon, Some(Weapon::Sniper));
    assert!(controls.pending().scoped);
    controls.consume();
    assert!(controls.pending().scoped);
    input.reset();
    input.key(Digit1, true);
    controls.sample(&frame, player, &input, false, VoteCommand::None);
    assert!(!controls.pending().scoped);
    controls.sample(&frame, player, &input, true, VoteCommand::None);
    assert!(!controls.scoped && !controls.pending().scoped);
    Ok(())
}

#[test]
fn scoped_callouts_never_pull_the_reticle_or_redirect_a_shot() -> anyhow::Result<()> {
    use crate::{gfx::Rect, input::TouchMode};
    use winit::event::TouchPhase::*;

    let mut frame = Arena::new(Settings::new(Mode::Tdm))?.frame;
    frame.map = 0;
    frame.players.truncate(2);
    let from = Point::new(80, 260, 0);
    frame.players[0].spawn(from, 0);
    frame.players[0].weapon = Weapon::Sniper;
    frame.players[1].spawn(from + Point::new(72, 0, 0), 0);
    let actor = &frame.players[0];
    let mut view = Controls::new(None);
    view.focus(&frame, actor, Duration::ZERO);
    view.scoped = true;
    let mut input = Input::default();
    input.set_touch_mode(TouchMode::Arena { team: true });
    let screen = Rect::viewport(800, 600);
    let sample = |view: &mut Controls, input: &Input| {
        view.sample(&frame, actor, input, false, VoteCommand::None);
        view.pending()
    };
    let button = (124., 278.);
    input.touch(1, Started, button, screen);
    input.touch(1, Ended, button, screen);
    let here = sample(&mut view, &input);
    assert_eq!(here.aim, actor.aim);
    assert_eq!(here.radio_at, Some(aim_at(actor)));
    assert_eq!(here.radio, Some(Radio::Mark));
    assert!(!here.fire);
    view.consume();
    input.reset();

    let enemy = aim_at(&frame.players[1]);
    let [x, y] = view.camera.project(enemy);
    input.touch(2, Started, (711., 398.), screen);
    input.touch(2, Moved, (711., 348.), screen);
    let held = sample(&mut view, &input);
    assert!(held.fire && held.aim.y < actor.pos.y);
    input.touch(3, Started, button, screen);
    input.touch(3, Moved, (x, y), screen);
    input.touch(3, Ended, (x, y), screen);
    let alert = sample(&mut view, &input);
    assert_eq!(alert.aim, held.aim);
    assert_eq!(alert.radio_at, Some(enemy));
    assert_eq!(alert.radio, Some(Radio::Danger));
    assert!(alert.fire);
    input.reset();
    assert_eq!(sample(&mut view, &input), alert);
    view.consume();
    let next = sample(&mut view, &input);
    assert_eq!(next.aim, held.aim);
    assert!(next.radio.is_none() && next.radio_at.is_none());
    Ok(())
}

#[test]
fn scoped_touch_players_stay_clear_of_both_sticks_at_every_map_edge() -> anyhow::Result<()> {
    let frame = Arena::new(Settings::new(Mode::Tdm))?.frame;
    let mut actor = frame.players[0].clone();
    actor.weapon = Weapon::Sniper;
    actor.ammo[Weapon::Sniper as usize] = 2;
    for x in [RADIUS, frame.map().width / 2, frame.map().width - RADIUS] {
        for dir in [-1, 1] {
            actor.pos = Point::new(x, frame.map().height / 2, 0);
            let eye = aim_at(&actor);
            let mut view = Controls::new(Some(3.));
            view.touch_pad = true;
            view.focus(&frame, &actor, Duration::ZERO);
            view.scoped = true;
            view.command.aim = eye + Point::new(dir * SNIPER_RANGE, 0, 0);
            for _ in 0..60 {
                view.focus(&frame, &actor, Duration::from_secs_f32(1. / 60.));
                let [px, _] = view.camera.project(eye);
                let radius = RADIUS as f32 * view.camera.zoom;
                assert!(px - radius >= 238. && px + radius <= WIDTH as f32 - 238.);
            }
        }
    }
    Ok(())
}

#[test]
fn scoped_sticks_frame_the_near_boundary_and_the_player_at_each_zoom() -> anyhow::Result<()> {
    let frame = Arena::new(Settings::new(Mode::Tdm))?.frame;
    let mut actor = frame.players[0].clone();
    actor.weapon = Weapon::Sniper;
    let (w, h) = (frame.map().width, frame.map().height);
    for (x, y, dx, dy) in [
        (RADIUS, h / 2, -1, 0),
        (w - RADIUS, h / 2, 1, 0),
        (w / 2, RADIUS, 0, -1),
        (w / 2, h - RADIUS, 0, 1),
    ] {
        actor.pos = Point::new(x, y, 0);
        let eye = aim_at(&actor);
        let aim = eye + Point::new(dx * SNIPER_RANGE, dy * SNIPER_RANGE, 0);
        let stop = frame.terrain().trace(eye, aim).unwrap().pos;
        for zoom in ZOOM_LIMITS {
            let mut view = Controls::new(Some(zoom));
            view.touch_pad = true;
            view.focus(&frame, &actor, Duration::ZERO);
            view.steering = true;
            view.scoped = true;
            view.command.aim = aim;
            for _ in 0..30 {
                view.focus(&frame, &actor, Duration::from_secs_f32(1. / 60.));
                let [px, py] = view.camera.project(eye);
                let radius = RADIUS as f32 * view.camera.zoom;
                assert!(px - radius >= 238. && px + radius <= WIDTH as f32 - 238.);
                assert!(py - radius > 68. && py + radius < 520.);
                assert_eq!(view.scope_cover(), Some(stop));
                assert_eq!(view.reticle, view.camera.project(stop));
                let [u, v] = view.reticle;
                assert!(u - SCOPE_RADIUS > 238. && u + SCOPE_RADIUS < WIDTH as f32 - 238.);
                assert!(v - SCOPE_RADIUS > 68. && v + SCOPE_RADIUS < 520.);
            }
        }
    }
    Ok(())
}

fn exercise(turns: u32, dt: Duration) -> anyhow::Result<()> {
    let frame = Arena::new(Settings::new(Mode::BattleRoyale))?.frame;
    let mut actor = frame.players[0].clone();
    actor.pos = Point::new(frame.map().width / 2, frame.map().height / 2, 0);
    actor.weapon = Weapon::Sniper;
    actor.ammo[Weapon::Sniper as usize] = 3;
    let mut sight = Controls::new(None);
    sight.focus(&frame, &actor, Duration::ZERO);
    let mut input = Input::default();
    input.mouse = (520., 310.);
    input.inside = true;
    input.pointer_moved = true;
    input.right_pressed_at = Some(input.mouse);
    let sample = |controls: &mut Controls, input: &Input| {
        controls.sample(&frame, &actor, input, false, VoteCommand::None);
        controls.consume();
        controls.focus(&frame, &actor, dt);
    };
    let initial = plane(sight.camera, [520., 310.], aim_at(&actor).z);
    sample(&mut sight, &input);
    input.right_pressed_at = None;
    for _ in 0..turns {
        sample(&mut sight, &input);
    }
    assert!(sight.magnification() > 2.);
    assert_eq!(
        initial,
        plane(sight.camera, sight.reticle, aim_at(&actor).z)
    );
    input.mouse = (799., 300.);
    for _ in 0..turns * 3 {
        sample(&mut sight, &input);
    }
    let at = sight.target(&frame, &actor);
    let eye = aim_at(&actor);
    assert!((at.distance_squared(eye).isqrt() - i64::from(SNIPER_RANGE)).abs() <= 1);
    assert!(at.x > eye.x);
    assert!((at.y - eye.y).abs() <= (initial.y - eye.y).abs());
    input.right_pressed_at = Some(input.mouse);
    sample(&mut sight, &input);
    input.right_pressed_at = None;
    for _ in 0..turns {
        sample(&mut sight, &input);
    }
    assert!(!sight.scoped);
    let [x, y] = sight.camera.project(eye);
    assert!((x - 400.).abs() < 1. && (y - 300.).abs() < 1.);
    Ok(())
}

#[test]
fn the_sniper_holds_aim_through_zoom_and_can_reach_the_full_shot_distance() -> anyhow::Result<()> {
    for rate in [20, 60, 144] {
        exercise(rate, Duration::from_secs_f64(1. / f64::from(rate)))?;
    }
    Ok(())
}

#[test]
fn directional_fire_follows_the_visible_height_without_steering_sideways() -> anyhow::Result<()> {
    let mut frame = Arena::new(Settings::new(Mode::Tdm))?.frame;
    frame.map = 0;
    frame.players.truncate(2);
    frame.broken_lights = u64::MAX;
    let start = Point::new(80, 260, 0);
    frame.players[0].spawn(start, 0);
    let eye = aim_at(&frame.players[0]);
    let line = Point::new(260, 0, 0);
    let aim = |f: &Frame| elevation::along(f, &f.players[0], line, Weapon::Pistol);
    frame.players[1].spawn(start + Point::new(72, 9, 22), 0);
    assert_eq!(aim(&frame), eye + Point::new(72, 0, 22));
    frame.players[0].flash_until = frame.tick + 1;
    assert_eq!(aim(&frame), eye + line);
    frame.players[0].flash_until = frame.tick;
    frame.players[1].visible = false;
    assert_eq!(aim(&frame), eye + line);
    frame.players[1].visible = true;
    frame.players[1].pos.y = start.y + RADIUS + 1;
    assert_eq!(aim(&frame), eye + line);
    frame.players[1].pos = start + Point::new(220, 0, 22);
    assert_eq!(aim(&frame), eye + line);
    frame.players[1].pos = start + Point::new(65, 0, 0);
    frame.players[0].pos.z = 20;
    assert_eq!(aim(&frame), eye + Point::new(65, 0, 0));
    Ok(())
}
