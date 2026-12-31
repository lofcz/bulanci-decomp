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
    let released = preview.draw(&frame, None, "stack_released")?;
    for _ in 0..HZ / 3 {
        ticks(&mut combat, &mut preview.fx, &mut frame, Command::default());
    }
    let record = frame.clone();
    let falling = preview.draw(&record, None, "stack_falling")?;
    let mut hidden = record.clone();
    hidden.destruction = hidden.destruction.fractures();
    let absent = preview.draw(&hidden, None, "")?;
    assert!(difference(&falling, &absent) > 500);
    assert!(difference(&falling, &released) > 500);
    assert!(record
        .destruction
        .falling(level, record.tick)
        .all(|p| p.drop > 8));
    for part in [index, top] {
        assert!(frame.destruction.descending(part as u16));
        assert!(!preview
            .fx
            .history
            .fragments(&record)
            .iter()
            .any(|f| f.part() == part));
    }
    for _ in 0..HZ / 3 {
        ticks(&mut combat, &mut preview.fx, &mut frame, Command::default());
    }
    assert!(!frame.destruction.has_falls());
    for part in [index, top] {
        assert!(preview
            .fx
            .history
            .fragments(&frame)
            .iter()
            .any(|f| f.part() == part));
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

#[test]
#[ignore = "requires a wgpu adapter"]
fn warehouse_shelf_strikes_the_runner_but_can_be_dodged() -> Result<()> {
    use bulanci_core::arena::{destruction::COLLAPSE, map::Map, MAX_HEALTH};
    let level = Map::get(0);
    let (index, board) = level
        .parts
        .iter()
        .enumerate()
        .find(|(_, p)| p.tag == "warehouse shelf")
        .unwrap();
    let center = board.center();
    let mut preview = Preview::new(center - Point::new(0, 0, 20), 2.85)?;
    preview.camera.pitch = 31_f32.to_radians();
    preview.camera.yaw = (-12_f32).to_radians();
    for escape in [false, true] {
        let mut frame = match_at(&[
            Point::new(center.x, center.y + 88, 0),
            Point::new(center.x + 3, center.y, 0),
        ]);
        frame.players[0].team = 0;
        frame.players[1].team = 1;
        preview.fx.reset();
        let mut combat = combat::Combat::default();
        for &id in board.supports() {
            while frame.tick + 1 < frame.players[0].fire_ready {
                ticks(&mut combat, &mut preview.fx, &mut frame, Command::default());
            }
            let shot = Command {
                fire: true,
                weapon: Some(Weapon::Sniper),
                scoped: true,
                aim: level.parts[usize::from(id)].center(),
                ..Default::default()
            };
            ticks(&mut combat, &mut preview.fx, &mut frame, shot);
            assert!(frame.destruction.broken(usize::from(id)));
        }
        assert!(frame.destruction.descending(index as u16));
        let released = preview.draw(&frame, None, if escape { "" } else { "rack_release" })?;
        let mut struck = None;
        for elapsed in 1..HZ {
            let dodge = Command {
                my: if escape { -1 } else { 0 },
                dash: escape,
                ..Default::default()
            };
            frame.tick += 1;
            frame.events.clear();
            combat.step(&mut frame, &[Command::default(), dodge]);
            preview.fx.observe(&frame);

            if elapsed == HZ / 3 {
                let flying = preview.draw(
                    &frame,
                    None,
                    if escape { "rack_dodge" } else { "rack_flight" },
                )?;
                assert!(difference(&released, &flying) > 500);
            }
            if frame.events.iter().any(|e| {
                matches!(
                    e,
                    Event::Hit {
                        player: COLLAPSE,
                        victim: 1,
                        ..
                    }
                )
            }) && struck.is_none()
            {
                let contact = preview.draw(&frame, None, "rack_contact")?;
                assert!(difference(&released, &contact) > 500);
                struck = Some((frame.clone(), contact));
            }
        }
        let landed = preview.draw(
            &frame,
            None,
            if escape { "rack_safe" } else { "rack_landed" },
        )?;
        assert!(difference(&released, &landed) > 500);
        assert_eq!(frame.players[1].hp == MAX_HEALTH, escape);
        assert_eq!(struck.is_none(), escape);
        if let Some((record, contact)) = struck {
            assert_eq!(contact, preview.draw(&record, None, "")?);
        }
    }
    Ok(())
}
