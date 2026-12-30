use super::*;
use bulanci_core::arena::{Arena, Mode, Settings};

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
