use super::*;
use bulanci_core::arena::{content, interactions, Point};

fn game(editor: &Editor) -> Result<bulanci_core::arena::Match> {
    let source = content::playtest(&editor.doc.source)?;
    bulanci_core::arena::Match::playtest(Settings::new(editor.mode), source)
}

pub(super) fn template(dir: &Sandbox, slug: &str) -> Result<Editor> {
    let id = (0..Map::count())
        .find(|&n| Map::get(n).slug == slug)
        .context("Missing template")?;
    Editor::open(&dir.0, id)
}

pub(super) fn supported_load(dir: &Sandbox) -> Result<(Editor, Id, Id, Id)> {
    let editor = template(dir, "mill")?;
    let (index, load) = editor
        .doc
        .full
        .parts
        .iter()
        .enumerate()
        .find(|(_, p)| p.supports().len() == 2 && !p.mesh.is_empty())
        .context("Missing supported model")?;
    let first = Id(Kind::Part, usize::from(load.supports()[0]));
    let second = Id(Kind::Part, usize::from(load.supports()[1]));
    Ok((editor, first, second, Id(Kind::Part, index)))
}

#[test]
fn following_a_load_reveals_it_above_the_current_slice() -> Result<()> {
    let dir = Sandbox::new()?;
    let (mut editor, a, _, load) = supported_load(&dir)?;
    let level = editor.doc.full.parts[load.1].min.z;
    editor.doc.put(
        Kind::Solid,
        json!([[384, 320, 0], [448, 384, level], "Flat", "Brick"]),
        true,
    )?;
    editor.doc.change_layer(0, true)?;
    assert!(editor.doc.marks.iter().any(|&(id, _)| id == a));
    assert!(!editor.doc.marks.iter().any(|&(id, _)| id == load));
    editor.select(a, false);
    editor.modify(field(&editor, "Carries"), 0, None)?;
    assert!(!editor.doc.sliced);
    assert_eq!(editor.doc.active(), Some(load));
    assert!(editor.doc.marks.iter().any(|&(id, _)| id == load));
    Ok(())
}

#[test]
fn previews_follow_the_support_graph_and_scrub_falling_cover() -> Result<()> {
    use winit::keyboard::KeyCode::*;
    let dir = Sandbox::new()?;
    let (mut editor, a, b, load) = supported_load(&dir)?;
    let original = editor.doc.source.clone();
    editor.select(load, false);
    editor.modify(field(&editor, "Resting on"), 0, None)?;
    assert_eq!(editor.doc.active(), Some(a));
    editor.modify(field(&editor, "Carries"), 0, None)?;
    assert_eq!(editor.doc.active(), Some(load));
    editor.select(a, false);
    editor.modify(field(&editor, "Preview"), -1, None)?;
    let (_, one) = editor.preview_inputs(0);
    assert!(one.broken(a.1) && !one.broken(load.1));
    editor.select(load, false);
    editor.modify(field(&editor, "Supports"), 0, None)?;
    assert_eq!(editor.doc.selected, [a, b]);
    editor.modify(field(&editor, "Preview"), -1, None)?;
    let (_, pair) = editor.preview_inputs(0);
    assert!(pair.broken(a.1) && pair.broken(b.1));
    assert!(pair.descending(load.1 as u16));
    let drop_at = |tick| {
        editor
            .preview_inputs(tick)
            .1
            .falling(&editor.doc.map, tick)
            .find(|p| usize::from(p.index) == load.1)
            .map(|p| p.drop)
    };
    assert_eq!(drop_at(0), Some(0));
    assert!(drop_at(20).is_some_and(|d| d > 0));
    assert_eq!(drop_at(600), None);
    key(&mut editor, KeyJ)?;
    assert!(!editor.running);
    assert_eq!(editor.timeline, 0.);
    assert_eq!(editor.doc.source, original);
    editor.select(load, false);
    editor.modify(field(&editor, "Anchored"), 0, None)?;
    assert!(editor.doc.full.parts[load.1].supports().is_empty());
    assert!(!editor.rows().iter().any(|r| r.label == "Resting on"));
    editor.select(a, false);
    editor.select(b, true);
    editor.modify(field(&editor, "Preview"), -1, None)?;
    assert!(!editor.preview_inputs(0).1.broken(load.1));
    Ok(())
}

fn paint(editor: &mut Editor, kind: Kind, a: [f32; 3], b: [f32; 3]) -> Result<()> {
    editor.choose_tool(Tool::Logic(kind));
    let cam = editor.view.camera;
    drag(editor, cam.project_f32(a), cam.project_f32(b))
}

#[test]
fn the_part_inspector_selects_the_artwork_that_replaces_its_model() -> Result<()> {
    let dir = Sandbox::new()?;
    for (slug, label, kind) in [
        ("rooftops", "Linked mesh", Kind::Mesh),
        ("retail_exitus", "Linked sprite", Kind::Cutout),
        ("retail_eight_bit", "Linked clip", Kind::Actor),
    ] {
        let mut editor = template(&dir, slug)?;
        let artwork = (0..kind.list(&editor.doc.source).len())
            .map(|index| Id(kind, index))
            .find(|id| {
                id.owner(&editor.doc.source)
                    .is_some_and(|p| p.0 == Kind::Part)
            })
            .unwrap();
        let owner = artwork.owner(&editor.doc.source).unwrap();
        editor.select(owner, false);
        assert!(editor.rows().iter().all(|row| row.label != "Mesh"));
        editor.modify(field(&editor, label), 0, None)?;
        assert_eq!(editor.doc.active(), Some(artwork));
        assert!(editor.rows().iter().all(|row| row.label != "Replace"));
        if kind == Kind::Mesh {
            let model = editor.doc.full.scenery[artwork.1].mesh.clone();
            editor.modify(field(&editor, "Mesh"), 1, None)?;
            assert_ne!(editor.doc.full.scenery[artwork.1].mesh, model);
            assert_eq!(artwork.owner(&editor.doc.source), Some(owner));
            editor.bind(false)?;
            assert!(editor.rows().iter().all(|row| row.label != "Replace"));
            editor.select(owner, false);
            assert!(editor.rows().iter().any(|row| row.label == "Mesh"));
        }
    }
    Ok(())
}

#[test]
fn models_keep_authored_dimensions_and_part_profiles_when_placed_or_replaced() -> Result<()> {
    let dir = Sandbox::new()?;
    let mut e = template(&dir, "rooftops")?;
    let (i, part) = e
        .doc
        .full
        .parts
        .iter()
        .enumerate()
        .find(|(_, p)| !p.mesh.is_empty())
        .unwrap();
    let part = part.clone();
    let reference = Id(Kind::Part, i);
    e.select(reference, false);
    let extent = |b: view::Bounds| -> [f32; 3] { std::array::from_fn(|i| b.hi[i] - b.lo[i]) };
    let close = |a: [f32; 3], b: [f32; 3]| {
        for i in 0..3 {
            assert!((a[i] - b[i]).abs() < 0.001, "{a:?} differs from {b:?}");
        }
    };
    let expected = extent(reference.bounds(&e.doc.source));
    e.tool = Tool::Mesh;
    e.asset = e.meshes.iter().position(|name| *name == part.mesh).unwrap();
    let point = [1024., 1024., 0.];
    let draft = e.draft(point, e.cursor)?;
    close(extent(draft.bounds), expected);
    e.doc.put(draft.kind, draft.value, false)?;
    let placed = e.doc.active().unwrap();
    close(extent(placed.bounds(&e.doc.source)), expected);
    e.collider(Kind::Part)?;
    let id = e.doc.active().unwrap();
    let owner = &e.doc.full.parts[id.1];
    assert_eq!(owner.material, part.material);
    assert_eq!(owner.tag, part.tag);
    assert_eq!(owner.mass_grams, part.mass_grams);
    assert_eq!(owner.health, part.health);
    e.select(placed, false);
    e.modify(field(&e, "Yaw"), 0, Some("37"))?;
    let prior = placed.bounds(&e.doc.source);
    e.modify(field(&e, "Mesh"), 1, None)?;
    let replaced = placed.bounds(&e.doc.source);
    close(replaced.center(), prior.center());
    close(extent(replaced), extent(prior));
    assert_ne!(e.doc.full.scenery[placed.1].mesh, part.mesh);
    assert_eq!(placed.owner(&e.doc.source), Some(id));
    e.doc.undo(false)?;
    assert_eq!(e.doc.full.scenery[placed.1].mesh, part.mesh);
    e.select(reference, false);
    e.tool = Tool::Breakable;
    let direct = e.draft(point, e.cursor)?;
    close(extent(direct.bounds), expected);
    e.doc.put(direct.kind, direct.value, false)?;
    let owner = &e.doc.full.parts[e.doc.active().unwrap().1];
    assert_eq!(owner.mesh, part.mesh);
    assert_eq!(owner.material, part.material);
    assert_eq!(owner.tag, part.tag);
    assert_eq!(owner.mass_grams, part.mass_grams);
    Ok(())
}

#[test]
fn find_reaches_hidden_objects_and_pack_assets_without_mutating_the_map() -> Result<()> {
    use winit::keyboard::KeyCode::*;
    let dir = Sandbox::new()?;
    let mut e = template(&dir, "rooftops")?;
    let source = e.doc.source.clone();
    let find = |e: &mut Editor, query: &str| -> Result<()> {
        let mut input = Input::default();
        for (code, down) in [
            (ControlLeft, true),
            (KeyF, true),
            (KeyF, false),
            (ControlLeft, false),
        ] {
            input.key(code, down);
        }
        e.refresh(&input, Duration::ZERO)?;
        assert!(matches!(e.modal, Some(Modal::Open(_))));
        let mut input = Input::default();
        input.text = query.into();
        e.refresh(&input, Duration::ZERO)?;
        Ok(())
    };
    let (i, part) = e
        .doc
        .full
        .parts
        .iter()
        .enumerate()
        .find(|(_, p)| p.min.z > 0)
        .unwrap();
    let tag = part.tag.to_owned();
    e.doc.change_layer(0, true)?;
    let target = Id(Kind::Part, i);
    assert!(!e.doc.marks.iter().any(|&(id, _)| id == target));
    find(&mut e, &format!("breakable {tag} #{}", i + 1))?;
    assert!(matches!(&e.modal,Some(Modal::Open(b)) if b.len()==1));
    key(&mut e, Enter)?;
    assert_eq!(e.doc.active(), Some(target));
    assert!(!e.doc.sliced);
    let name = e
        .meshes
        .iter()
        .copied()
        .find(|name| name.contains('/'))
        .unwrap();
    find(&mut e, &format!("model {name}"))?;
    key(&mut e, Enter)?;
    assert_eq!(e.tool, Tool::Mesh);
    assert_eq!(e.meshes[e.asset], name);
    let path = e
        .images
        .iter()
        .copied()
        .find(|path| path.ends_with("/bird.png"))
        .unwrap();
    let title = &bulanci_core::arena::content::info(
        (0..Map::count())
            .find(|&id| {
                path.starts_with(&format!(
                    "maps/{}/",
                    bulanci_core::arena::content::info(id).slug
                ))
            })
            .unwrap(),
    )
    .name;
    find(&mut e, &format!("{title} bird.png"))?;
    assert!(matches!(&e.modal,Some(Modal::Open(b)) if b.len()==0));
    key(&mut e, Tab)?;
    key(&mut e, Enter)?;
    assert!(matches!(&e.modal,Some(Modal::Image(sheet)) if sheet.path==path));
    assert_eq!(e.doc.source, source);
    Ok(())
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
#[ignore = "requires a wgpu adapter"]
fn sentry_exclusion_handles_and_labels_reach_the_viewport_and_undo_cleanly() -> Result<()> {
    use crate::{font::load_bitmap_font_from_bytes, gpu::Renderer};
    let font = load_bitmap_font_from_bytes(
        include_bytes!("../../../../../assets/fonts/bitmap/font_large.png"),
        include_bytes!("../../../../../assets/fonts/bitmap/font_large.json"),
    )?;
    let font = Font(&font);
    let mut renderer = futures_lite::future::block_on(Renderer::new(None))?;
    let cast = crate::competition::studio::Cast::load()?;
    let mut canvas = Canvas::new();
    let mut draw = |e: &Editor, name: &str| -> Result<image::RgbaImage> {
        canvas.clear();
        e.draw(&mut canvas, &font, &cast);
        renderer.draw(&canvas)?;
        let image = renderer.capture()?;
        if let Some(folder) = std::env::var_os("BULANCI_EDITOR_CAPTURE") {
            image.save(Path::new(&folder).join(format!("{name}.png")))?;
        }
        Ok(image)
    };
    let dir = Sandbox::new()?;
    let mut e = template(&dir, "retail_eight_bit")?;
    e.select(Id(Kind::Sentry, 0), false);
    e.view.logic = true;
    e.view.frame_selection(&e.doc);
    e.scroll = field(&e, "If flanked").saturating_sub(1);
    let pair = draw(&e, "cover-zones")?;
    e.modify(field(&e, "Remove"), 0, None)?;
    let single = draw(&e, "cover-zone")?;
    let changed = pair
        .enumerate_pixels()
        .filter(|(x, y, p)| *x < 500 && (70..500).contains(y) && *p != single.get_pixel(*x, *y))
        .count();
    assert!(changed > 60, "Only {changed} pixels shown in the 3D view");
    e.doc.undo(false)?;
    let restored = draw(&e, "cover-restored")?;
    assert!(restored
        .enumerate_pixels()
        .all(|(x, y, p)| x < 50 || p == pair.get_pixel(x, y)));
    Ok(())
}

#[test]
fn guard_hold_fire_zones_follow_the_body_and_survive_a_round_trip() -> Result<()> {
    let dir = Sandbox::new()?;
    let mut e = dir.blank()?;
    paint(&mut e, Kind::Sentry, [384., 640., 0.], [1024., 640., 0.])?;
    e.modify(field(&e, "If flanked"), 0, None)?;
    e.modify(field(&e, "Add zone"), 0, None)?;
    let guard = &e.doc.full.interactions.sentries[0];
    assert!(guard.crossfire_lockout);
    let initial = guard.exclusions[0].clone();
    let lane = guard.lanes[0].clone();
    let body = Id(Kind::Part, usize::from(guard.body));
    let cursor = e.view.camera.project(initial.min);
    let handle = e.handle_at(cursor).unwrap();
    let delta = Point::new(-32, -64, 0);
    e.move_handle(handle, [-32., -64., 0.])?;
    let guard = &e.doc.full.interactions.sentries[0];
    assert_eq!(guard.exclusions[0].min, initial.min + delta);
    assert_eq!(guard.exclusions[0].max, initial.max);
    assert_eq!(guard.lanes[0], lane);
    assert!(e
        .view
        .under(&e.doc, e.view.camera.project(initial.min))
        .contains(&Id(Kind::Sentry, 0)));
    e.modify(field(&e, "To Z"), 0, Some("85"))?;
    e.modify(field(&e, "Remove"), 0, None)?;
    assert!(e.doc.full.interactions.sentries[0].exclusions.is_empty());
    e.doc.undo(false)?;
    e.select(body, false);
    let move_by = [128., 32., 0.];
    e.doc.translate(move_by)?;
    let zone = &e.doc.full.interactions.sentries[0].exclusions[0];
    assert_eq!(zone.min, initial.min + delta + Point::new(128, 32, 0));
    assert_eq!(zone.max.z, 85);
    e.doc.duplicate(128)?;
    let guards = &e.doc.full.interactions.sentries;
    let [original, copy] = guards.as_slice() else {
        panic!("missing duplicated guard")
    };
    let displacement = copy.lanes[0].muzzle - original.lanes[0].muzzle;
    assert_ne!(displacement, Point::default());
    assert_eq!(
        copy.exclusions[0].min,
        original.exclusions[0].min + displacement
    );
    assert_eq!(
        copy.exclusions[0].max,
        original.exclusions[0].max + displacement
    );
    e.project.save(&mut e.doc)?;
    let saved = Editor::open(&e.project.path, 0)?;
    assert_eq!(saved.doc.full.interactions, e.doc.full.interactions);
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

#[test]
fn framing_and_editing_tracks_the_visible_actor_and_rejects_bad_atlas_offsets() -> Result<()> {
    let dir = Sandbox::new()?;
    let mut e = dir.blank()?;
    let path = e
        .images
        .iter()
        .copied()
        .find(|p| p.ends_with("/bird.png"))
        .unwrap();
    let mut image = ui::images::Sheet::open(path)?;
    image.select(Some([90., 260.]), [127., 284.], false);
    e.stamp = Some(image.stamp());
    paint(&mut e, Kind::Actor, [384., 640., 0.], [1312., 800., 0.])?;
    for _ in 0..3 {
        e.view.orbit(0.7, -0.13);
        key(&mut e, KeyCode::KeyF)?;
        let clip = &e.doc.full.interactions.animations[0];
        for frame in &clip.frames {
            let [x, y] = e.view.camera.project(clip.anchor + frame.offset);
            assert!(
                (73.0..560.0).contains(&x) && (84.0..498.0).contains(&y),
                "point at {x},{y}"
            );
        }
    }
    let unchanged = e.doc.source.clone();
    assert!(e.modify(field(&e, "Left"), 0, Some("4000")).is_err());
    assert_eq!(e.doc.source, unchanged);
    e.modify(field(&e, "Preview"), 0, None)?;
    e.running = false;
    e.timeline = 29.;
    key(&mut e, KeyCode::BracketRight)?;
    assert_eq!(e.logic.key, 30);
    key(&mut e, KeyCode::KeyJ)?;
    assert_eq!(e.logic.key, 0);
    e.modify(field(&e, "Frame"), 1, None)?;
    assert_eq!(e.logic.key, 1);
    assert_eq!(e.timeline, 1.);
    assert_eq!(e.doc.source, unchanged);
    Ok(())
}

#[test]
fn a_new_vampire_nest_uses_loaded_pack_art_and_survives_move_and_delete() -> Result<()> {
    let dir = Sandbox::new()?;
    let mut e = dir.blank()?;
    for pos in [[384., 640., 0.], [1024., 864., 0.]] {
        paint(&mut e, Kind::Vampire, pos, pos)?;
    }
    e.modify(field(&e, "Speed"), 0, Some("148"))?;
    e.modify(field(&e, "Max alive"), 1, None)?;
    e.doc.translate([32., 0., 0.])?;
    let map = game(&e)?;
    let nest = map.frame().map().interactions.vampires.as_ref().unwrap();
    assert_eq!(nest.speed, 148);
    assert_eq!(nest.limit, 2);
    assert_eq!(nest.spawns.len(), 2);
    assert_eq!(Some(nest), e.doc.full.interactions.vampires.as_ref());
    e.doc.delete()?;
    assert_eq!(e.doc.full.interactions.vampires.as_ref().unwrap().limit, 1);
    e.doc.selected.push(Id(Kind::Vampire, 0));
    e.doc.delete()?;
    assert!(e.doc.full.interactions.vampires.is_none());
    e.doc.undo(false)?;
    e.doc.undo(false)?;
    assert_eq!(Some(nest), e.doc.full.interactions.vampires.as_ref());
    Ok(())
}

#[test]
fn dragging_stream_and_pipe_handles_changes_only_the_chosen_coordinate() -> Result<()> {
    let dir = Sandbox::new()?;
    let mut e = dir.blank()?;
    let shift = |editor: &mut Editor, point: Point, delta: Point| {
        let camera = editor.view.camera;
        drag(editor, camera.project(point), camera.project(point + delta))
    };
    paint(&mut e, Kind::Flow, [384., 640., 0.], [1024., 640., 0.])?;
    e.modify(field(&e, "Split"), 0, None)?;
    assert_eq!(e.logic.key, 1);
    let path = e.doc.full.interactions.currents[0].path.clone();
    let center = e.view.camera.project(path[1]);
    assert_eq!(
        e.view.under(&e.doc, center).first(),
        Some(&Id(Kind::Flow, 0))
    );
    let delta = Point::new(0, 160, 0);
    shift(&mut e, path[1], delta)?;
    assert_eq!(
        e.doc.full.interactions.currents[0].path,
        [path[0], path[1] + delta, path[2]]
    );
    e.doc.undo(false)?;
    assert_eq!(e.doc.full.interactions.currents[0].path, path);
    paint(&mut e, Kind::Pipe, [384., 256., 0.], [1024., 256., 0.])?;
    let before = e.doc.full.interactions.pipes[0].clone();
    shift(&mut e, before.exit, delta)?;
    let after = &e.doc.full.interactions.pipes[0];
    assert_eq!(after.min, before.min);
    assert_eq!(after.max, before.max);
    assert_eq!(after.exit, before.exit + delta);
    assert!(game(&e).is_ok());
    Ok(())
}

#[test]
fn planted_mines_support_rows_duplicates_and_the_live_arming_delay() -> Result<()> {
    use bulanci_core::arena::{
        combat::{Combat, MINE_ARM_TICKS},
        Phase,
    };
    let dir = Sandbox::new()?;
    let mut e = dir.blank()?;
    paint(&mut e, Kind::Mine, [384., 640., 0.], [768., 640., 0.])?;
    let mines = e.doc.full.interactions.mines.clone();
    assert!(mines.len() > 1);
    let pos = [384., 640., 0.];
    paint(&mut e, Kind::Mine, pos, pos)?;
    assert_eq!(e.doc.full.interactions.mines.last(), mines.first());
    e.doc.delete()?;
    assert_eq!(mines, e.doc.full.interactions.mines);
    let mut frame = game(&e)?.frame().clone();
    assert_eq!(frame.map().interactions.mines, mines);
    frame.players.truncate(1);
    frame.phase = Phase::Live;
    frame.players[0].pos = mines[0];
    let mut combat = Combat::default();
    let start = frame.tick;
    for dt in [0, MINE_ARM_TICKS - 1] {
        frame.tick = start + dt;
        combat.step(&mut frame, &[]);
        assert_eq!(frame.mines().count(), mines.len());
    }
    frame.tick = start + MINE_ARM_TICKS;
    combat.step(&mut frame, &[]);
    assert!(frame.mines().count() < mines.len());
    Ok(())
}

#[test]
fn one_way_arrivals_stay_inert_after_adding_and_removing_another_pair() -> Result<()> {
    let dir = Sandbox::new()?;
    let mut e = dir.blank()?;
    paint(&mut e, Kind::Portal, [384., 640., 0.], [960., 768., 0.])?;
    e.select(Id(Kind::Portal, 1), false);
    e.modify(field(&e, "Unlink"), 0, None)?;
    assert!(e.rows().iter().any(|r| r.label == "Arrival only"));
    e.view.fit(&e.doc);
    paint(&mut e, Kind::Portal, [512., 320., 0.], [960., 320., 0.])?;
    e.doc.delete()?;
    assert!(e.doc.full.interactions.portals[1].exits.is_empty());
    let arena = game(&e)?;
    let frame = arena.frame();
    let mut actor = frame.players[0].clone();
    actor.pos = frame.map().interactions.portals[0].landing;
    assert!(interactions::teleport(frame, &mut actor, Point::default()));
    assert_eq!(actor.pos, frame.map().interactions.portals[1].landing);
    assert!(!interactions::teleport(frame, &mut actor, Point::default()));
    e.select(Id(Kind::Portal, 1), false);
    e.modify(field(&e, "Link"), 0, None)?;
    assert_eq!(e.doc.full.interactions.portals[1].exits, [0]);
    Ok(())
}

#[test]
fn roster_and_material_controls_preserve_geometry_and_survive_a_pack_roundtrip() -> Result<()> {
    use bulanci_core::arena::{combat::Combat, interactions::Opponent, Phase};
    let dir = Sandbox::new()?;
    let mut e = dir.blank()?;
    let pristine = e.doc.source.clone();
    let ground = e.doc.full.ground;
    let title = e.doc.full.name.clone();
    e.modify(field(&e, "Profile"), 1, None)?;
    let i = e.logic.surface.expect("selected surface");
    assert_ne!(e.doc.full.surfaces[i].material, ground);
    assert_eq!(e.doc.source, pristine);
    let penetration = e.doc.full.surfaces[i].penetration;
    e.modify(field(&e, "Penetration"), 1, None)?;
    e.modify(field(&e, "Tag"), 0, Some("siding"))?;
    e.open_roster();
    for _ in 0..Opponent::LIMIT {
        e.modify(field(&e, "Rival"), 0, None)?;
    }
    assert!(e.rows().iter().all(|r| r.label != "Rival"));
    e.modify(field(&e, "Opponent"), 1, None)?;
    for weapon in Opponent::WEAPONS {
        e.modify(field(&e, "Weapon"), 1, None)?;
        assert_eq!(e.doc.full.interactions.opponents[0].weapon, Some(weapon));
    }
    let tint = |e: &Editor| e.rows()[field(e, "Color")].swatch;
    assert_eq!(tint(&e), None);
    for id in 0..Opponent::COLORS {
        e.modify(field(&e, "Color"), 1, None)?;
        assert_eq!(tint(&e), Some(crate::arena::player_color(id)));
    }
    e.modify(field(&e, "Color"), 1, None)?;
    assert_eq!(tint(&e), None);
    e.modify(field(&e, "Color"), 1, None)?;
    for limit in [Opponent::SPEED.start(), Opponent::SPEED.end()] {
        e.modify(field(&e, "Speed %"), 0, Some(&limit.to_string()))?;
    }
    e.modify(field(&e, "Speed %"), 0, Some("155"))?;
    e.modify(field(&e, "Hits"), 0, Some("4"))?;
    assert!(e.modify(field(&e, "Speed %"), 0, Some("300")).is_err());
    let arena = game(&e)?;
    let loaded = arena.frame().map();
    let rivals = &loaded.interactions.opponents;
    assert_eq!(rivals.len(), Opponent::LIMIT);
    assert_eq!(rivals[0].weapon, Some(bulanci_core::arena::Weapon::Rocket));
    assert_eq!(rivals[0].hits, 4);
    assert_eq!(rivals[0].color, Some(0));
    assert_eq!(rivals[0].speed_percent, 155);
    let mut frame = arena.frame().clone();
    frame.phase = Phase::Live;
    Combat::default().step(&mut frame, &[]);
    let actors = &frame.interactions.patrols;
    assert_eq!(actors.len(), Opponent::LIMIT);
    for (actor, profile) in actors.iter().zip(rivals) {
        assert_eq!(actor.opponent(loaded), Some(profile));
        assert_eq!(actor.hits, profile.hits);
        assert!(profile.color.is_none_or(|value| value == actor.color));
        assert!(profile.weapon.is_none_or(|value| value == actor.weapon));
        assert!(loaded.drops.contains(&actor.pos));
    }
    assert_eq!(loaded.ground, ground);
    assert_eq!(loaded.name, title);
    assert_eq!(loaded.surfaces[i].penetration, penetration + 5);
    assert_eq!(loaded.surfaces[i].tag, "siding");
    assert_eq!(e.doc.source["solids"], pristine["solids"]);
    assert_eq!(e.doc.source["drops"], pristine["drops"]);
    e.modify(field(&e, "Remove"), 0, None)?;
    assert_eq!(e.doc.full.interactions.opponents.len(), Opponent::LIMIT - 1);
    e.doc.undo(false)?;
    assert_eq!(&e.doc.full.interactions.opponents, rivals);
    Ok(())
}
#[test]
fn guarded_animations_only_offer_compatible_owners() -> Result<()> {
    let dir = Sandbox::new()?;
    let mut e = template(&dir, "retail_eight_bit")?;
    let (clip, track) = e
        .doc
        .full
        .interactions
        .animations
        .iter()
        .enumerate()
        .max_by_key(|(_, a)| a.stages.len())
        .unwrap();
    let threshold = *track.stages.last().expect("damage poses");
    let owner = usize::from(track.part.unwrap());
    let hold = track.hold_last;
    let eligible = e
        .doc
        .full
        .parts
        .iter()
        .enumerate()
        .filter_map(|(i, part)| (part.hit_points(&e.doc.full) > threshold).then_some(i))
        .collect::<Vec<_>>();
    assert!(eligible.len() > 1 && eligible.len() < e.doc.full.parts.len());
    let at = eligible.iter().position(|&i| i == owner).unwrap();
    e.select(Id(Kind::Actor, clip), false);
    e.modify(field(&e, "Bound to"), 1, None)?;
    let next = eligible[(at + 1) % eligible.len()];
    assert_eq!(
        e.doc.full.interactions.animations[clip].part,
        Some(next as u16)
    );
    e.modify(field(&e, "Bound to"), -1, None)?;
    e.modify(field(&e, "Hold last"), 0, None)?;
    let sentry = &e.doc.full.interactions.sentries[0];
    let body = sentry.body;
    let shield = sentry.shield.unwrap();
    let dir = i32::from(shield) - i32::from(body);
    assert_eq!(dir.abs(), 1);
    e.select(Id(Kind::Sentry, 0), false);
    e.modify(field(&e, "Body"), dir, None)?;
    let game = game(&e)?;
    let layout = &game.frame().map().interactions;
    let clip = &layout.animations[clip];
    assert_eq!(clip.part, Some(owner as u16));
    assert_eq!(clip.hold_last, !hold);
    assert_eq!(clip.stages.last(), Some(&threshold));
    assert_eq!(layout.sentries[0].shield, Some(shield));
    assert_eq!(i32::from(layout.sentries[0].body), i32::from(shield) + dir);
    Ok(())
}
#[test]
fn variant_groups_follow_their_frames_and_sound_markers_through_edits() -> Result<()> {
    let dir = Sandbox::new()?;
    let mut e = template(&dir, "retail_bedtime_story")?;
    let (id, clip) = e
        .doc
        .full
        .interactions
        .animations
        .iter()
        .enumerate()
        .find(|(_, a)| {
            a.variants.len() >= 2 && a.cues.as_ref().is_some_and(|c| !c.markers.is_empty())
        })
        .unwrap();
    let before = clip.clone();
    let [cue_frame, sample] = before.cues.as_ref().unwrap().markers[0];
    e.select(Id(Kind::Actor, id), false);
    e.modify(field(&e, "Insert"), 0, None)?;
    let expanded = &e.doc.full.interactions.animations[id];
    assert_eq!(
        expanded.duration(),
        before.duration() + before.frames[0].end_ms
    );
    assert_eq!(expanded.variants[1], before.variants[1] + 1);
    assert_eq!(
        expanded.cues.as_ref().unwrap().markers[0],
        [cue_frame + 1, sample]
    );
    e.modify(field(&e, "Remove"), 0, None)?;
    assert_eq!(e.doc.full.interactions.animations[id], before);
    e.modify(field(&e, "Seek cue"), 1, None)?;
    assert_eq!(e.logic.key, usize::from(cue_frame));
    e.modify(field(&e, "On frame"), 1, None)?;
    let edited = e.doc.full.interactions.animations[id]
        .cues
        .as_ref()
        .unwrap()
        .markers[0];
    assert_ne!(edited[1], sample);
    e.modify(field(&e, "Remove"), 0, None)?;
    assert!(e.doc.full.interactions.animations[id]
        .cues
        .as_ref()
        .unwrap()
        .markers
        .is_empty());
    e.doc.undo(false)?;
    e.modify(field(&e, "Order"), 0, None)?;
    assert!(e.doc.full.interactions.animations[id].variants.is_empty());
    e.modify(field(&e, "Group"), 0, None)?;
    assert_eq!(
        e.doc.full.interactions.animations[id].variants,
        [0, cue_frame]
    );
    e.modify(field(&e, "Variant"), 1, None)?;
    assert_eq!(e.logic.key, 0);
    for _ in 0..4 {
        e.modify(field(&e, "Shuffle"), 0, None)?;
        let clip = &e.doc.full.interactions.animations[id];
        let cel = clip.sample(
            e.timeline as u32,
            0,
            &Default::default(),
            &Default::default(),
        );
        assert_eq!(cel, Some(&clip.frames[e.logic.key]));
    }
    let arena = game(&e)?;
    let saved = &arena.frame().map().interactions.animations[id];
    assert_eq!(saved.cues.as_ref().unwrap().markers[0], edited);
    assert_eq!(saved.variants, [0, cue_frame]);
    e.modify(field(&e, "Guard"), 1, None)?;
    let clip = &e.doc.full.interactions.animations[id];
    assert!(clip.trigger.is_some() && clip.variants.is_empty());
    e.modify(field(&e, "On shot"), 1, None)?;
    e.modify(field(&e, "Break FX"), 1, None)?;
    e.modify(field(&e, "Guard"), -1, None)?;
    for _ in 0..=before.part.unwrap() {
        e.modify(field(&e, "Bound to"), -1, None)?;
    }
    let clip = &e.doc.full.interactions.animations[id];
    let cues = clip.cues.as_ref().unwrap();
    assert_eq!((cues.shot, cues.broken), (None, None));
    assert_eq!(cues.markers[0], edited);
    Ok(())
}
#[test]
fn inserting_damage_poses_and_cutting_them_restores_the_original_track() -> Result<()> {
    let dir = Sandbox::new()?;
    let mut e = template(&dir, "retail_eight_bit")?;
    let id = e
        .doc
        .full
        .interactions
        .animations
        .iter()
        .position(|a| a.stages.len() > 1)
        .unwrap();
    let clip = e.doc.full.interactions.animations[id].clone();
    e.select(Id(Kind::Actor, id), false);
    e.modify(field(&e, "Insert"), 0, None)?;
    let expanded = &e.doc.full.interactions.animations[id];
    assert_eq!(expanded.stages[1], clip.stages[1] / 2);
    assert_eq!(&expanded.stages[2..], &clip.stages[1..]);
    e.modify(field(&e, "Remove"), 0, None)?;
    assert_eq!(e.doc.full.interactions.animations[id], clip);
    Ok(())
}

#[test]
fn pipe_sounds_follow_the_active_bank_in_playtest() -> Result<()> {
    let dir = Sandbox::new()?;
    let mut e = dir.blank()?;
    paint(&mut e, Kind::Pipe, [384., 640., 0.], [1024., 864., 0.])?;
    e.modify(field(&e, "Bank"), 1, None)?;
    let (bank, _) = interactions::cues::banks().next().unwrap();
    let samples = interactions::cues::samples(bank)
        .map(|pair| pair.0)
        .collect::<Vec<_>>();
    e.modify(field(&e, "Intake"), 1, None)?;
    e.modify(field(&e, "Outlet FX"), -1, None)?;
    e.modify(field(&e, "Centered"), 0, None)?;
    let arena = game(&e)?;
    let cues = arena.frame().map().interactions.pipes[0]
        .cues
        .as_ref()
        .unwrap();
    assert_eq!(cues.bank, bank);
    assert_eq!(cues.hit, samples.first().copied());
    assert_eq!(cues.shot, samples.last().copied());
    assert!(cues.centered);
    e.modify(field(&e, "Bank"), -1, None)?;
    assert!(e.doc.full.interactions.pipes[0].cues.is_none());
    e.doc.undo(false)?;
    assert_eq!(e.doc.full.interactions.pipes[0].cues.as_ref(), Some(cues));
    Ok(())
}

#[test]
fn ambient_delays_and_damage_pose_thresholds_drive_the_same_samples_as_the_game() -> Result<()> {
    let dir = Sandbox::new()?;
    let mut e = template(&dir, "retail_bedtime_story")?;
    let i = e
        .doc
        .full
        .interactions
        .animations
        .iter()
        .position(|a| a.part.is_none() && a.trigger.is_none())
        .expect("ambient");
    e.select(Id(Kind::Actor, i), false);
    if !e.doc.full.interactions.animations[i].variants.is_empty() {
        e.modify(field(&e, "Order"), 0, None)?;
        assert!(e.doc.full.interactions.animations[i].variants.is_empty());
    }
    e.modify(field(&e, "Wait"), 0, None)?;
    e.modify(field(&e, "Pause ms"), 0, Some("115000"))?;
    e.modify(field(&e, "Wait"), 0, None)?;
    e.modify(field(&e, "Delay"), -1, None)?;
    e.modify(field(&e, "Frame"), 1, None)?;
    assert!(e.timeline > 6000.);
    let clip = &e.doc.full.interactions.animations[i];
    let actual = clip.sample(
        e.timeline as u32,
        0,
        &Default::default(),
        &Default::default(),
    );
    assert_eq!(actual, Some(&clip.frames[1]));
    e.modify(field(&e, "Reduce"), 0, None)?;
    let mut e = template(&dir, "retail_eight_bit")?;
    let i = e
        .doc
        .full
        .interactions
        .animations
        .iter()
        .position(|a| a.stages.len() >= 2)
        .expect("damage stages");
    e.select(Id(Kind::Actor, i), false);
    let count = e.doc.full.interactions.animations[i].stages.len();
    e.modify(field(&e, "Reduce"), 0, None)?;
    e.modify(field(&e, "Stage"), 0, None)?;
    assert_eq!(e.logic.key, count - 1);
    let upper = e.logic.damage;
    e.modify(field(&e, "At damage"), -1, None)?;
    let now = game(&e)?;
    assert_eq!(
        now.frame().map().interactions.animations[i].stages[count - 1],
        upper - 1
    );
    assert_eq!(e.logic.damage, upper - 1);
    Ok(())
}
