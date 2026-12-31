use super::*;
use bulanci_core::arena::{content, interactions, Point};

fn game(editor: &Editor) -> Result<bulanci_core::arena::Match> {
    let source = content::playtest(&editor.doc.source)?;
    bulanci_core::arena::Match::playtest(Settings::new(editor.mode), source)
}

fn template(dir: &Sandbox, slug: &str) -> Result<Editor> {
    let id = (0..Map::count())
        .find(|&n| Map::get(n).slug == slug)
        .context("Missing template")?;
    Editor::open(&dir.0, id)
}

fn paint(editor: &mut Editor, kind: Kind, a: [f32; 3], b: [f32; 3]) -> Result<()> {
    editor.choose_tool(Tool::Logic(kind));
    let cam = editor.view.camera;
    drag(editor, cam.project_f32(a), cam.project_f32(b))
}

#[test]
fn portal_pairs_route_players_between_edited_landings_and_remap_after_deletion() -> Result<()> {
    let dir = Sandbox::new()?;
    let mut e = dir.blank()?;
    paint(&mut e, Kind::Portal, [384., 640., 0.], [1024., 864., 0.])?;
    assert_eq!(e.doc.active(), Some(Id(Kind::Portal, 0)));
    let initial = e.doc.map.interactions.portals.clone();
    assert_eq!(initial[0].exits, [1]);
    assert_eq!(initial[1].exits, [0]);
    e.modify(field(&e, "View"), 0, None)?;
    e.doc.translate([64., 32., 0.])?;
    let map = game(&e)?;
    let frame = map.frame();
    let portals = &frame.map().interactions.portals;
    let delta = Point::new(64, 32, 0);
    assert_eq!(portals[1].min, initial[1].min + delta);
    assert_eq!(portals[1].max, initial[1].max + delta);
    assert_eq!(portals[1].landing, initial[1].landing + delta);
    let mut actor = frame.players[0].clone();
    actor.pos = portals[0].landing;
    assert!(interactions::teleport(frame, &mut actor, Point::default()));
    assert_eq!(actor.pos, portals[1].landing);
    e.doc.delete()?;
    assert!(e.doc.map.interactions.portals.is_empty());
    e.doc.undo(false)?;
    assert_eq!(&e.doc.map.interactions.portals, portals);
    Ok(())
}

#[test]
fn edit_destination_time_and_facing_in_a_foundry_pipe() -> Result<()> {
    let dir = Sandbox::new()?;
    let mut e = template(&dir, "retail_steel_works")?;
    let id = Id(Kind::Pipe, 0);
    e.select(id, false);
    let initial = e.doc.map.interactions.pipes[0].clone();
    e.modify(field(&e, "Ticks"), 0, Some("63"))?;
    e.modify(field(&e, "Facing"), 1, None)?;
    e.modify(field(&e, "Outlet"), 1, None)?;
    e.doc.translate([32., 32., 0.])?;
    let arena = game(&e)?;
    let pipes = &arena.frame().map().interactions.pipes;
    let pipe = &pipes[0];
    assert_eq!(pipe.delay, 63);
    assert_ne!(pipe.facing, initial.facing);
    assert_eq!(pipe.outlet, (initial.outlet + 1) % pipes.len() as u16);
    assert_eq!(pipe.exit, initial.exit + Point::new(32, 32, 0));
    assert_eq!(pipe.min, initial.min + Point::new(32, 32, 0));
    assert_eq!(pipe.max, initial.max + Point::new(32, 32, 0));
    Ok(())
}

#[test]
fn connect_ramp_to_named_floor_and_refit_only_blocked_markers() -> Result<()> {
    let dir = Sandbox::new()?;
    let mut e = dir.blank()?;
    e.doc.put(
        Kind::Solid,
        json!([[448, 256, 0], [736, 352, 96], "East", "Timber"]),
        true,
    )?;
    e.doc.put(
        Kind::Solid,
        json!([[736, 256, 80], [928, 352, 96], "Flat", "Timber"]),
        true,
    )?;
    let p = [800., 320., 96.];
    e.doc.change_layer(1, false)?;
    key(&mut e, KeyCode::KeyV)?;
    assert!(e.view.planes && e.doc.planes()?.iter().any(|p| p.solid == Some(1)));
    paint(&mut e, Kind::Zone, p, [864., 352., 96.])?;
    e.modify(field(&e, "Callout"), 0, Some("Cloth Bridge"))?;
    e.modify(field(&e, "Bounds"), 0, None)?;
    let zone = &e.doc.full.zones[0];
    assert_eq!(zone.min.z, 96);
    assert_eq!(
        e.doc.full.callout(Point::new(801, 321, 96)),
        Some("Cloth Bridge")
    );
    assert_eq!(e.doc.full.callout(Point::new(801, 321, 0)), None);
    e.doc.set_pin(Kind::Blue, p)?;
    assert_eq!(e.doc.full.spawns[0].last().unwrap().z, 96);
    e.doc.change_layer(0, true)?;
    let before = e.doc.full.spawns[0].clone();
    let a = before[0];
    e.doc.put(
        Kind::Solid,
        json!([
            [a.x - 16, a.y - 16, 0],
            [a.x + 16, a.y + 16, 64],
            "Flat",
            "Brick"
        ]),
        false,
    )?;
    assert_eq!(e.doc.fit_pins()?, 1);
    let after = &e.doc.full.spawns[0];
    assert_eq!(&after[1..], &before[1..]);
    assert_ne!(after[0], before[0]);
    assert!(e.doc.issues.is_empty());
    assert!(game(&e).is_ok());
    e.doc.undo(false)?;
    assert_eq!(e.doc.full.spawns[0], before);
    Ok(())
}

#[test]
fn moving_actor_frame_edits_and_sentry_triggers_survive_save() -> Result<()> {
    let dir = Sandbox::new()?;
    let mut e = dir.blank()?;
    paint(&mut e, Kind::Sentry, [384., 640., 0.], [1024., 640., 0.])?;
    e.modify(field(&e, "Weapon"), 1, None)?;
    e.modify(field(&e, "Exposed"), 0, None)?;
    e.modify(field(&e, "Retreat"), 0, None)?;
    e.modify(field(&e, "Windup"), 1, None)?;
    let guard = &e.doc.full.interactions.sentries[0];
    assert!(guard.retreat_if_empty);
    assert_eq!(guard.weapon, bulanci_core::arena::Weapon::Shotgun);
    let path = e
        .images
        .iter()
        .copied()
        .find(|p| p.ends_with("/bird.png"))
        .unwrap();
    let mut image = ui::images::Sheet::open(path)?;
    image.select(Some([90., 260.]), [127., 284.], false);
    e.stamp = Some(image.stamp());
    paint(&mut e, Kind::Actor, [384., 640., 0.], [640., 640., 0.])?;
    e.modify(field(&e, "Guard"), 1, None)?;
    e.modify(field(&e, "Bound to"), 1, None)?;
    e.modify(field(&e, "Offset Z"), 0, Some("18"))?;
    e.modify(field(&e, "Insert"), 0, None)?;
    e.modify(field(&e, "Frame"), 1, None)?;
    e.modify(field(&e, "Remove"), 0, None)?;
    let track = &e.doc.full.interactions.animations[0];
    assert_eq!(track.trigger, Some([0, 0]));
    assert_eq!(track.frames[0].offset.z, 18);
    assert_eq!(track.part, Some(0));
    assert_ne!(track.frames[0].offset, track.frames[30].offset);
    assert_eq!(
        game(&e)?.frame().map().interactions,
        e.doc.full.interactions
    );
    e.project.save(&mut e.doc)?;
    let again = Editor::open(&e.project.path, 0)?;
    assert_eq!(again.doc.full.interactions, e.doc.full.interactions);
    Ok(())
}
