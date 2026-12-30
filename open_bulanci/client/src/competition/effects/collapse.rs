use super::*;

#[test]
#[ignore = "requires a wgpu adapter"]
fn warehouse_stack_collapses_after_the_second_shot_and_rewinds() -> Result<()> {
    let level = bulanci_core::arena::map::Map::get(0);
    let (index, bridge) = level
        .parts
        .iter()
        .enumerate()
        .find(|(_, p)| p.supports().len() == 2 && !p.loads().is_empty())
        .unwrap();
    let top = usize::from(bridge.loads()[0]);
    let center = bridge.center();
    let mut frame = match_at(&[Point::new(center.x, center.y - 52, 0)]);
    let mut preview = Preview::new(center, 3.8)?;
    preview.camera.yaw = (-148_f32).to_radians();
    preview.camera.pitch = 41_f32.to_radians();
    let initial = preview.draw(&frame, None, "stack_loaded")?;
    let mut combat = combat::Combat::default();
    let fire = |i: usize| Command {
        fire: true,
        weapon: Some(Weapon::Sniper),
        scoped: true,
        aim: level.parts[usize::from(bridge.supports()[i])].center(),
        ..Default::default()
    };
    ticks(&mut combat, &mut preview.fx, &mut frame, fire(0));
    assert!(frame.destruction.broken(usize::from(bridge.supports()[0])));
    assert!(!frame.destruction.broken(index));
    while frame.tick + 1 < frame.players[0].fire_ready {
        ticks(&mut combat, &mut preview.fx, &mut frame, Command::default());
    }
    let one_post = preview.draw(&frame, None, "stack_overhang")?;
    assert!(difference(&initial, &one_post) > 500);
    ticks(&mut combat, &mut preview.fx, &mut frame, fire(1));
    assert!(frame.destruction.broken(index) && frame.destruction.broken(top));
    for _ in 0..8 {
        ticks(&mut combat, &mut preview.fx, &mut frame, Command::default());
    }
    let record = frame.clone();
    let falling = preview.draw(&record, None, "stack_falling")?;
    for part in [index, top] {
        assert!(preview
            .fx
            .history
            .fragments(&record)
            .iter()
            .any(|f| f.part() == part));
    }
    for _ in 0..HZ / 2 {
        ticks(&mut combat, &mut preview.fx, &mut frame, Command::default());
    }
    let rubble = preview.draw(&frame, None, "stack_rubble")?;
    let replay = preview.draw(&record, None, "")?;
    assert_eq!(falling, replay);
    assert!(difference(&falling, &rubble) > 500);
    preview.fx.reset();
    let gone = preview.draw(&frame, None, "stack_clear")?;
    assert!(difference(&one_post, &gone) > 500);
    assert!(difference(&gone, &rubble) > 80);
    Ok(())
}
