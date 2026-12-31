use super::*;

#[test]
#[ignore = "requires a wgpu adapter"]
fn dropping_a_shipping_crate_breaks_the_lower_glass_counter_and_releases_the_spool() -> Result<()> {
    use bulanci_core::arena::{content, map::Map};
    use serde_json::json;
    let mut source = Map::source(0);
    let parts = source["parts"].as_array_mut().unwrap();
    let base = parts.len();
    parts.extend([
        json!({"min":[1104,100,0],"max":[1120,140,106],"material":"Glass","tag":"tower","mass_grams":26500}),
        json!({"min":[1104,100,106],"max":[1184,140,128],"material":"Timber","tag":"shipping crate","mass_grams":44500,"mesh":"crate"}),
        json!({"min":[1120,68,36],"max":[1168,140,42],"material":"Glass","tag":"lower deck","mass_grams":15200}),
        json!({"min":[1168,100,0],"max":[1184,140,42],"material":"Steel","tag":"beam","mass_grams":16200}),
        json!({"min":[1124,70,42],"max":[1152,96,66],"material":"Timber","tag":"yarn spool","mass_grams":18400,"mesh":"spool"}),
        json!({"min":[1154,69,0],"max":[1167,81,36],"material":"Steel","tag":"counter leg","mass_grams":11900}),
        json!({"min":[1154,127,0],"max":[1167,139,36],"material":"Steel","tag":"counter leg","mass_grams":11900}),
    ]);
    let mut frame = match_at(&[Point::new(1112, 190, 0)]);
    frame.playtest = Some(content::playtest(&source)?);
    let mut preview = Preview::new(Point::new(1144, 120, 56), 3.2)?;
    preview.camera.pitch = 35_f32.to_radians();
    preview.camera.yaw = 40_f32.to_radians();
    let intact = preview.draw(&frame, None, "counter_loaded")?;
    let mut combat = combat::Combat::default();
    let shot = Command {
        fire: true,
        weapon: Some(Weapon::Pistol),
        aim: Point::new(1112, 120, 18),
        ..Default::default()
    };
    ticks(&mut combat, &mut preview.fx, &mut frame, shot);
    for _ in 0..HZ {
        if frame.destruction.descending((base + 4) as u16) {
            break;
        }
        ticks(&mut combat, &mut preview.fx, &mut frame, Command::default());
    }
    assert!(frame.destruction.shattered(base + 1));
    assert!(frame.destruction.shattered(base + 2));
    assert!(frame.destruction.descending((base + 4) as u16));
    assert!(!frame.destruction.broken(base + 3));
    let broken = frame.clone();
    let burst = preview.draw(&broken, None, "counter_strike")?;
    assert!(difference(&intact, &burst) > 500);
    for _ in 0..HZ / 3 {
        ticks(&mut combat, &mut preview.fx, &mut frame, Command::default());
    }
    let falling = preview.draw(&frame, None, "counter_drop")?;
    for _ in 0..HZ / 3 {
        ticks(&mut combat, &mut preview.fx, &mut frame, Command::default());
    }
    assert!(frame.destruction.shattered(base + 4));
    let floor = preview.draw(&frame, None, "counter_fallen")?;
    assert!(difference(&falling, &floor) > 500);
    assert_eq!(burst, preview.draw(&broken, None, "")?);
    Ok(())
}

#[test]
#[ignore = "requires a wgpu adapter"]
fn shoulder_charge_through_heavy_glass_leaves_a_shorter_trail() -> Result<()> {
    use bulanci_core::arena::{
        content,
        map::{Map, Material},
    };
    let mut source = Map::source(0);
    let (index, pane) = Map::get(0)
        .parts
        .iter()
        .enumerate()
        .find(|(_, p)| p.material == Material::Glass && p.tag == "display pane")
        .unwrap();
    let center = pane.center();
    let start = Point::new(center.x, pane.max.y + combat::RADIUS + 10, pane.min.z);
    let mut preview = Preview::new(center, 3.8)?;
    let mut samples = Vec::new();
    for (mass, name) in [(4000, "light"), (48000, "heavy")] {
        source["parts"][index]["mass_grams"] = serde_json::json!(mass);
        let mut frame = match_at(&[start]);
        frame.playtest = Some(content::playtest(&source)?);
        preview.fx.reset();
        let mut combat = combat::Combat::default();
        let dash = Command {
            my: -1,
            dash: true,
            ..Default::default()
        };
        ticks(&mut combat, &mut preview.fx, &mut frame, dash);
        assert!(frame.destruction.shattered(index));
        let impact = frame.clone();
        let burst = preview.draw(&impact, None, &format!("shoulder_{name}_impact"))?;
        for _ in 1..combat::dash_ticks() {
            ticks(&mut combat, &mut preview.fx, &mut frame, dash);
        }
        let after = preview.draw(&frame, None, &format!("shoulder_{name}_exit"))?;
        assert!(difference(&burst, &after) > 500);
        assert_eq!(burst, preview.draw(&impact, None, "")?);
        samples.push((frame.players[0].pos, after));
    }
    let [(light, a), (heavy, b)] = samples.as_slice() else {
        unreachable!()
    };
    assert!(light.y < heavy.y && heavy.y < start.y);
    assert!(difference(a, b) > 500);
    Ok(())
}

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
