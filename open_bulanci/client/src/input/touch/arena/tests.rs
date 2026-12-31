use super::*;
use crate::gfx::Rect;
use winit::dpi::PhysicalPosition;
use winit::event::{DeviceId, Touch, TouchPhase::*, WindowEvent};

fn arena() -> Input {
    let mut input = Input::default();
    input.set_touch_mode(TouchMode::Arena { team: true });
    input
}

fn center(button: Button) -> (f32, f32) {
    (button.x as f32, button.y as f32)
}

#[test]
fn web_contacts_move_diagonally_and_aim_continuously_in_a_letterboxed_canvas() {
    let viewport = Rect::viewport(2048, 1200);
    let mut input = arena();
    let send = |input: &mut Input, id, phase, x, y| {
        input.handle(
            &WindowEvent::Touch(Touch {
                device_id: DeviceId::dummy(),
                phase,
                location: PhysicalPosition::new(224. + 2. * x, 2. * y),
                force: None,
                id,
            }),
            viewport,
        );
    };
    send(&mut input, 11, Started, 89., 401.);
    send(&mut input, 21, Started, 711., 398.);
    assert_eq!(input.arena_touch(), Some(ArenaTouch::default()));
    send(&mut input, 11, Moved, 129., 361.);
    send(&mut input, 21, Moved, 741., 438.);
    let movement = input.arena_touch().unwrap();
    assert_eq!((movement.mx, movement.my), (1, -1));
    assert_eq!(movement.aim, Some((0.6, 0.8)));
    assert!(movement.fire && !input.left_down && input.changes.is_empty());
    input.reset();
    send(&mut input, 11, Moved, 400., 402.);
    send(&mut input, 21, Moved, 300., 398.);
    let movement = input.arena_touch().unwrap();
    assert_eq!((movement.mx, movement.my), (1, 0));
    assert_eq!(movement.aim, Some((-1., 0.)));
    send(&mut input, 21, Ended, 300., 398.);
    assert_eq!(
        input.arena_touch(),
        Some(ArenaTouch {
            mx: 1,
            aim: Some((-1., 0.)),
            pull: 1.,
            released: true,
            ..ArenaTouch::default()
        })
    );
    input.reset();
    send(&mut input, 11, Cancelled, 400., 402.);
    assert_eq!(input.arena_touch(), Some(ArenaTouch::default()));
    assert!(!input.left_pressed && !input.left_released);
}

#[test]
fn android_pointer_transitions_keep_the_other_thumb_in_control() {
    let viewport = Rect::viewport(800, 600);
    let mut input = arena();
    input.touch_pointer(4, Started, true, (89., 350.), viewport);
    input.touch_pointer(4, Started, false, (137., 401.), viewport);
    input.touch_pointer(7, Started, true, (711., 344.), viewport);
    assert_eq!(
        input.arena_touch(),
        Some(ArenaTouch {
            mx: 1,
            aim: Some((0., -1.)),
            pull: (54. - DEAD_ZONE) / (STICK_RADIUS as f32 - DEAD_ZONE),
            fire: true,
            ..ArenaTouch::default()
        })
    );
    input.reset();
    input.touch_pointer(4, Ended, true, (137., 401.), viewport);
    input.touch_pointer(7, Ended, false, (761., 398.), viewport);
    assert_eq!(
        input.arena_touch(),
        Some(ArenaTouch {
            aim: Some((1., 0.)),
            pull: (50. - DEAD_ZONE) / (STICK_RADIUS as f32 - DEAD_ZONE),
            fire: true,
            ..ArenaTouch::default()
        })
    );
    input.touch_pointer(7, Cancelled, false, center(AIM), viewport);
    assert_eq!(input.arena_touch(), Some(ArenaTouch::default()));
}

#[test]
fn a_short_press_survives_to_the_next_sample_and_hold_actions_remain_down() {
    let viewport = Rect::viewport(800, 600);
    let mut input = arena();
    input.touch(5, Started, center(AIM), viewport);
    input.touch(5, Ended, (771., 398.), viewport);
    for (i, button) in [DASH, SWITCH, USE, JUMP].into_iter().enumerate() {
        input.touch(i as u64, Started, center(button), viewport);
    }
    let before = input.arena_touch().unwrap();
    assert!(before.interact && before.fire && before.cycle && before.dash && before.jump);
    assert_eq!(before.aim, Some((1., 0.)));
    input.reset();
    assert_eq!(
        input.arena_touch(),
        Some(ArenaTouch {
            interact: true,
            ..ArenaTouch::default()
        })
    );
    for (i, button) in [DASH, SWITCH, USE, JUMP].into_iter().enumerate() {
        input.touch(i as u64, Ended, center(button), viewport);
    }
    assert_eq!(input.arena_touch(), Some(ArenaTouch::default()));
    input.touch(9, Started, center(DASH), viewport);
    input.touch(9, Cancelled, center(DASH), viewport);
    assert!(!input.arena_touch().unwrap().dash);
    input.touch(9, Started, center(DASH), viewport);
    input.touch(9, Ended, center(DASH), viewport);
    assert!(input.arena_touch().unwrap().dash);
    input.reset();
    assert!(!input.arena_touch().unwrap().dash);
}

#[test]
fn hud_taps_and_zoom_leave_the_control_fingers_alone() {
    let viewport = Rect::viewport(800, 600);
    let mut input = arena();
    input.touch(1, Started, (50., 401.), viewport);
    input.touch(7, Started, (400., 68.), viewport);
    input.touch(8, Started, (700., 540.), viewport);
    input.touch(8, Ended, (700., 540.), viewport);
    input.touch(2, Started, center(ZOOM_IN), viewport);
    input.touch(2, Ended, center(ZOOM_IN), viewport);
    input.touch(3, Started, center(ZOOM_OUT), viewport);
    input.touch(3, Cancelled, center(ZOOM_OUT), viewport);
    assert_eq!(input.wheel, 1.);
    assert!(input.left_pressed && input.left_down);
    assert_eq!(input.mouse, (400., 68.));
    assert_eq!(input.arena_touch().unwrap().mx, -1);
    input.reset();
    input.touch(3, Started, center(ZOOM_OUT), viewport);
    input.touch(3, Ended, center(ZOOM_OUT), viewport);
    assert_eq!(input.wheel, -1.);
    input.touch(7, Ended, (400., 68.), viewport);
    assert!(input.left_released && !input.left_down);
    input.touch(1, Started, center(PAUSE), viewport);
    assert!(input.just_pressed(KeyCode::Escape));
    assert_eq!(input.arena_touch().unwrap().mx, 0);
    input.touch(1, Cancelled, center(PAUSE), viewport);
    assert!(!input.just_pressed(KeyCode::Escape));
}

#[test]
fn scope_toggles_once_without_retargeting_or_releasing_the_trigger() {
    let viewport = Rect::viewport(800, 600);
    let mut input = arena();
    input.touch(1, Started, (711., 348.), viewport);
    input.touch(2, Started, center(SCOPE), viewport);
    let mut sample = input.arena_touch().unwrap();
    assert!(sample.fire && sample.scope);
    assert_eq!(sample.aim, Some((0., -1.)));
    assert!(!input.left_pressed && input.right_pressed_at.is_none());
    input.reset();
    sample.scope = false;
    assert_eq!(input.arena_touch(), Some(sample));
    input.touch(2, Ended, center(SCOPE), viewport);
    assert_eq!(input.arena_touch(), Some(sample));
    input.touch(2, Started, center(SCOPE), viewport);
    input.touch(2, Ended, center(SCOPE), viewport);
    assert!(input.arena_touch().unwrap().scope);
    assert_eq!(input.wheel, 0.);
}

#[test]
fn changing_viewport_mode_or_focus_aborts_stale_actions() {
    let mut input = arena();
    let original = Rect::viewport(800, 600);
    input.touch(5, Started, (145., 401.), original);
    input.touch(7, Started, (711., 445.), original);
    input.touch(9, Started, center(SWITCH), original);
    input.touch(9, Ended, center(SWITCH), original);
    input.remap(Rect::viewport(640, 800));
    assert_eq!(
        input.arena_touch(),
        Some(ArenaTouch {
            cycle: true,
            ..ArenaTouch::default()
        })
    );
    input.touch(7, Ended, (711., 445.), original);
    input.touch(5, Started, (142., 401.), original);
    input.handle(&WindowEvent::Focused(false), original);
    assert_eq!(input.arena_touch(), Some(ArenaTouch::default()));
    input.handle(&WindowEvent::Focused(true), original);
    input.touch(2, Started, center(USE), original);
    input.set_touch_mode(TouchMode::Play { shared: false });
    assert_eq!(input.arena_touch(), None);
    input.touch(2, Ended, center(USE), original);
    assert!(input.changes.is_empty());
    assert!(!input.touch.held.contains(&true));
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
#[ignore = "requires an offscreen GPU"]
fn twin_sticks_and_actions_render_over_the_world_and_leave_the_hud_clear() -> anyhow::Result<()> {
    use crate::competition::world::{Camera, Scene};
    use crate::gfx::Color;
    use crate::gpu::{ColorDepth, Renderer};
    use bulanci_core::arena::Frame;
    let mut input = arena();
    let viewport = Rect::viewport(800, 600);
    for (id, point) in [(1, (129., 361.)), (2, (741., 438.)), (3, center(DASH))] {
        input.touch(id, Started, point, viewport);
    }
    input.reset();
    for depth in [ColorDepth::TrueColor, ColorDepth::Rgb565] {
        let frame = Frame::default();
        let mut renderer = futures_lite::future::block_on(Renderer::with_color_depth(None, depth))?;
        let mut canvas = Canvas::new();
        canvas.world = Some(Scene::new(
            Camera {
                center: [1024., 768., 96.],
                ..Camera::default()
            },
            &frame,
        ));
        renderer.draw(&canvas)?;
        let base = renderer.capture()?;
        input.draw_touch(&mut canvas);
        renderer.draw(&canvas)?;
        let shown = renderer.capture()?;
        let controls = [
            PAUSE, MOVE, AIM, SWITCH, USE, DASH, JUMP, MARK, ZOOM_IN, SCOPE, ZOOM_OUT,
        ];
        let mut changed = vec![0; controls.len()];
        for (x, y, pixel) in shown.enumerate_pixels() {
            if *pixel == base[(x, y)] {
                continue;
            }
            let point = (x as f32, y as f32);
            let owner = controls
                .iter()
                .position(|button| button.hit(point))
                .unwrap_or_else(|| panic!("touch controls outside the reserved area at {x},{y}"));
            changed[owner] += 1;
        }
        assert!(changed.iter().all(|&count| count > 900));
        for (x, y) in [(121, 369), (741, 438), (590, 396 + 66)] {
            let [r, g, b, _] = shown[(x, y)].0;
            assert!(
                r > 175 && g > 125 && b < 120,
                "missing held accent at {x},{y} got {r},{g},{b}"
            );
        }
        if let Some(dir) = std::env::var_os("BULANCI_MENU_CAPTURE_DIR") {
            std::fs::create_dir_all(&dir)?;
            shown.save(std::path::Path::new(&dir).join(format!("arena-controls-{depth:?}.png")))?;
        }
        canvas.clear();
        canvas.draw_rectangle(0, 0, 800, 600, Color::BLACK);
        for stick in [MOVE, AIM] {
            canvas.draw_rectangle(stick.x, stick.y - 16, 16, 32, Color::WHITE);
        }
        input.draw_touch(&mut canvas);
        renderer.draw(&canvas)?;
        let contrast = renderer.capture()?;
        for stick in [MOVE, AIM] {
            let (x, y) = (stick.x as u32, stick.y as u32);
            let dark = contrast[(x - 8, y)].0[1];
            let bright = contrast[(x + 8, y)].0[1];
            assert!(
                bright.saturating_sub(dark) > 127,
                "held stick at {x},{y} obscures the world ({dark} to {bright})"
            );
        }
    }
    Ok(())
}

#[test]
fn the_inside_of_the_stick_walks_quietly_before_the_outer_ring_runs() {
    let area = Rect::viewport(800, 600);
    let mut pad = arena();
    pad.touch_pointer(1, Started, true, center(MOVE), area);
    pad.touch_pointer(
        1,
        Moved,
        true,
        (MOVE.x as f32 + DEAD_ZONE + 6., MOVE.y as f32),
        area,
    );
    let walk = pad.arena_touch().unwrap();
    assert!(walk.walk && !walk.dash);
    assert_eq!((walk.mx, walk.my), (1, 0));
    pad.reset();
    pad.touch_pointer(
        1,
        Moved,
        true,
        ((MOVE.x + STICK_RADIUS) as f32, MOVE.y as f32),
        area,
    );
    let run = pad.arena_touch().unwrap();
    assert!(!run.walk && !run.dash);
    assert_eq!((run.mx, run.my), (1, 0));
}

#[test]
fn noisy_thumb_motion_at_the_ring_does_not_repeat_fire_or_change_pace() {
    let mut pad = arena();
    let area = Rect::viewport(800, 600);
    for (i, radius) in [24., 41., 40., 42., 51., 39., 41., 35.]
        .into_iter()
        .enumerate()
    {
        let phase = if i == 0 { Started } else { Moved };
        for (finger, button) in [(0, MOVE), (1, AIM)] {
            let (x, y) = center(button);
            pad.touch(finger, phase, (x + radius, y), area);
        }
        let sample = pad.arena_touch().unwrap();
        let outer = (4..7).contains(&i);
        assert_eq!(sample.walk, !outer);
        assert_eq!(sample.fire, outer);
        assert_eq!(sample.aim, Some((1., 0.)));
        pad.reset();
    }
}

#[test]
fn team_marks_use_the_release_point_and_leave_the_other_stick_active() {
    let v = Rect::viewport(800, 600);
    let mut input = arena();
    let dest = (422., 219.);
    input.touch(1, Started, (135., 401.), v);
    input.touch(2, Started, center(MARK), v);
    input.touch(2, Moved, dest, v);
    assert_eq!(input.arena_touch().unwrap().mark, None);
    input.reset();
    input.touch(2, Ended, dest, v);
    let touch = input.arena_touch().unwrap();
    assert_eq!(touch.mark, Some(TouchMark::Location(dest.0, dest.1)));
    assert_eq!(touch.mx, 1);
    assert!(!input.left_pressed && !touch.fire);
    input.reset();
    assert_eq!(input.arena_touch().unwrap().mark, None);
    input.touch(2, Started, center(MARK), v);
    input.touch(2, Cancelled, dest, v);
    assert_eq!(input.arena_touch().unwrap().mark, None);
    input.touch(2, Started, center(MARK), v);
    input.touch(2, Ended, center(MARK), v);
    assert_eq!(input.arena_touch().unwrap().mark, Some(TouchMark::Here));
    input.set_touch_mode(TouchMode::Arena { team: false });
    assert!(!input.touch.actions().any(|a| a == Mark));
}
