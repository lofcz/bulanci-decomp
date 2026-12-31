mod collections;
mod gameplay;
mod probe;
mod routes;
use super::document::{Id, Kind};
use super::view::{dist, CENTER};
use super::*;
use bulanci_core::arena::map::Map;
use serde_json::json;
use std::fs;
use std::path::PathBuf;
use winit::keyboard::KeyCode;

struct Sandbox(PathBuf);
impl Sandbox {
    fn new() -> Result<Self> {
        let dir = std::env::temp_dir().join(format!(
            "map-editor-{}-{}",
            std::process::id(),
            fastrand::u64(..)
        ));
        fs::create_dir(&dir)?;
        Ok(Self(dir))
    }
    fn editor(&self) -> Result<Editor> {
        Editor::open(&self.0, 0)
    }
    fn blank(&self) -> Result<Editor> {
        let mut editor = self.editor()?;
        editor.leave(Leave::New, true)?;
        Ok(editor)
    }
}
impl Drop for Sandbox {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn key(editor: &mut Editor, code: KeyCode) -> Result<Action> {
    let mut input = Input::default();
    input.pressed.push(code);
    editor.refresh(&input, Duration::from_millis(16))
}

fn drag(editor: &mut Editor, start: Pixel, end: Pixel) -> Result<()> {
    let mut input = Input::default();
    input.mouse = start.into();
    input.inside = true;
    input.left_pressed = true;
    input.left_down = true;
    editor.refresh(&input, Duration::from_millis(16))?;
    input.mouse = end.into();
    input.left_pressed = false;
    input.left_released = true;
    input.left_down = false;
    editor.refresh(&input, Duration::from_millis(16))?;
    Ok(())
}

#[test]
fn every_template_opens_without_changing_map_data() -> Result<()> {
    let dir = Sandbox::new()?;
    for index in 0..Map::count() {
        let mut editor = Editor::open(&dir.0, index)?;
        let model = Map::get(index);
        let doc = &editor.doc;
        assert!(
            doc.issues.is_empty(),
            "{} has {} issues",
            doc.map.name,
            doc.issues.len()
        );
        assert_eq!(doc.source, Map::source(index));
        assert_eq!(doc.map.solids, model.solids);
        assert_eq!(doc.map.scenery, model.scenery);
        assert_eq!(doc.map.cutouts, model.cutouts);
        assert_eq!(doc.map.lights, model.lights);
        assert!(!doc.dirty);
        for kind in Kind::ALL {
            if !kind.list(&editor.doc.source).is_empty() {
                editor.doc.selected = vec![Id(kind, 0)];
                assert!(editor.rows().len() >= 3);
            }
        }
        let doc = &mut editor.doc;
        doc.change_layer(0, true)?;
        doc.change_layer(0, true)?;
        assert_eq!(doc.source, Map::source(index));
        assert_eq!(doc.map.solids, model.solids);
    }
    Ok(())
}

#[test]
fn view_orbit_zoom_and_layer_pick_use_the_render_projection() -> Result<()> {
    let dir = Sandbox::new()?;
    let mut editor = dir.blank()?;
    let doc = &mut editor.doc;
    let v = &mut editor.view;
    doc.put(
        Kind::Solid,
        json!([[320, 320, 0], [608, 448, 96], "East", "Brick"]),
        true,
    )?;
    doc.put(
        Kind::Solid,
        json!([[320, 320, 192], [608, 448, 208], "Flat", "Brick"]),
        true,
    )?;
    let target = [464., 384., 48.];
    v.focus(target, 1.);
    assert!(dist(v.camera.project_f32(target), CENTER) < 0.001);
    let at = [307., 285.];
    let world = v.camera.unproject(at, target[2]);
    v.zoom(at, 3.);
    for _ in 0..15 {
        v.advance(0.016);
    }
    assert!(dist(v.camera.unproject(at, target[2]), world) < 0.001);
    v.orbit(1., 0.4);
    v.top();
    let pixel = v.camera.project_f32(target);
    assert_eq!(v.pick(doc, pixel), Some(Id(Kind::Solid, 1)));
    assert_eq!(v.pick(doc, pixel), Some(Id(Kind::Solid, 0)));
    doc.change_layer(0, true)?;
    assert_eq!(v.under(doc, pixel), vec![Id(Kind::Solid, 0)]);
    assert_eq!(v.ground(doc, pixel)[2], 48.);
    Ok(())
}

#[test]
fn linked_art_and_walkable_indices_survive_moves_deletion_and_undo() -> Result<()> {
    let dir = Sandbox::new()?;
    let mut doc = dir.blank()?.doc;
    for x in [320, 640] {
        doc.put(
            Kind::Solid,
            json!([[x, 320, 0], [x + 96, 416, 96], "Flat", "Brick"]),
            true,
        )?;
    }
    let mesh = scenery::meshes()[0];
    doc.edit("Attach", |s, _| {
        s["scenery"] = json!([{"mesh":mesh,"origin":[688.,368.,0.],"solid":1}]);
        s["brushes"] =
            json!([{"shape":"block","lo":[640,320,0],"hi":[736,416,96],"edge":1.0,"solid":1}]);
        Ok(())
    })?;
    doc.selected = vec![Id(Kind::Solid, 1), Id(Kind::Mesh, 0)];
    doc.translate([32., 0., 0.])?;
    assert_eq!(doc.source["scenery"][0]["origin"][0], 720.);
    assert_eq!(doc.source["brushes"][0]["lo"][0], 672.);
    doc.selected = vec![Id(Kind::Solid, 0)];
    doc.delete()?;
    assert_eq!(doc.source["walkable"], json!([0]));
    assert_eq!(doc.source["scenery"][0]["solid"], 0);
    assert_eq!(doc.source["brushes"][0]["solid"], 0);
    doc.selected = vec![Id(Kind::Solid, 0)];
    doc.duplicate(128)?;
    assert_eq!(doc.source["scenery"][1]["solid"], 1);
    let copy_x = doc.source["solids"][1][0][0].as_i64().unwrap() as f64;
    assert_eq!(doc.source["scenery"][1]["origin"][0], copy_x + 48.);
    let state = doc.source.clone();
    doc.delete()?;
    assert_eq!(doc.map.scenery.len(), 1);
    doc.undo(false)?;
    assert_eq!(state, doc.source);
    let at = doc.revision;
    assert!(doc.translate([-9999., 0., 0.]).is_err());
    assert_eq!(at, doc.revision);
    assert_eq!(state, doc.source);
    Ok(())
}

#[test]
fn mouse_tools_inspector_and_shortcuts_round_trip() -> Result<()> {
    let dir = Sandbox::new()?;
    let mut editor = dir.blank()?;
    let src = editor.doc.source.clone();
    key(&mut editor, KeyCode::Digit4)?;
    drag(&mut editor, CENTER, [361., 338.])?;
    assert_eq!(editor.doc.map.solids.len(), 1);
    let id = Id(Kind::Solid, 0);
    assert_eq!(editor.doc.active(), Some(id));
    let before = id.position(&editor.doc.source);
    key(&mut editor, KeyCode::ArrowRight)?;
    assert_eq!(id.position(&editor.doc.source)[0], before[0] + 32.);
    let row = editor
        .rows()
        .iter()
        .position(|row| row.label == "Penetration")
        .unwrap();
    editor.modify(row, 0, Some("115"))?;
    assert_eq!(editor.rows()[row].value, "115");
    key(&mut editor, KeyCode::Delete)?;
    assert!(editor.doc.map.solids.is_empty());
    let deleted = editor.doc.source.clone();
    for _ in 0..4 {
        editor.doc.undo(false)?;
    }
    assert_eq!(editor.doc.source, src);
    for _ in 0..4 {
        editor.doc.undo(true)?;
    }
    assert_eq!(editor.doc.source, deleted);
    Ok(())
}

#[test]
fn diagnose_blocked_markers_and_overlaps_without_losing_a_draft() -> Result<()> {
    let dir = Sandbox::new()?;
    let mut editor = dir.blank()?;
    let doc = &mut editor.doc;
    let spawn = doc.map.spawns[0][0];
    let x = spawn.x.div_euclid(32) * 32;
    let y = spawn.y.div_euclid(32) * 32;
    let block = json!([[x, y, 0], [x + 32, y + 32, 64], "Flat", "Brick"]);
    doc.put(Kind::Solid, block.clone(), false)?;
    assert!(doc
        .issues
        .iter()
        .any(|issue| issue.target == Id(Kind::Blue, 0)));
    doc.put(Kind::Solid, block, false)?;
    assert!(doc
        .issues
        .iter()
        .any(|issue| issue.message.contains("overlaps")));
    doc.undo(false)?;
    doc.duplicate(32)?;
    assert!(!doc
        .issues
        .iter()
        .any(|issue| issue.message.contains("overlaps")));
    doc.undo(false)?;
    doc.undo(false)?;
    assert!(doc.issues.is_empty());
    assert!(doc.dirty);
    editor.project.save(doc)?;
    assert!(!doc.dirty);
    doc.undo(true)?;
    assert!(doc.dirty);
    doc.undo(false)?;
    assert!(!doc.dirty);
    Ok(())
}

fn field(editor: &Editor, label: &str) -> usize {
    editor
        .rows()
        .iter()
        .position(|row| row.label == label)
        .expect("property")
}

#[test]
fn fitting_collision_keeps_rotated_pack_art_linked_to_the_object() -> Result<()> {
    let dir = Sandbox::new()?;
    let mut editor = dir.blank()?;
    editor.tool = Tool::Mesh;
    let draft = editor.draft([576., 608., 0.], CENTER)?;
    editor.doc.put(draft.kind, draft.value, false)?;
    editor.modify(field(&editor, "Yaw"), 0, Some("37"))?;
    let art = editor.doc.active().unwrap();
    let (lo, hi) = art.bounds(&editor.doc.source).envelope(1);
    editor.collider(Kind::Solid)?;
    let solid = editor.doc.active().unwrap();
    assert_eq!(art.owner(&editor.doc.source), Some(solid));
    assert!(editor.doc.map.scenery[0].replace);
    let b = solid.bounds(&editor.doc.source);
    for i in 0..3 {
        assert!(b.lo[i] <= lo[i] as f32 && b.hi[i] >= hi[i] as f32);
    }
    editor.doc.undo(false)?;
    editor.collider(Kind::Part)?;
    assert_eq!(art.owner(&editor.doc.source), Some(Id(Kind::Part, 0)));
    editor.doc.delete()?;
    assert!(editor.doc.map.scenery.is_empty());
    editor.doc.undo(false)?;
    assert_eq!(editor.doc.map.scenery[0].part, Some(0));
    Ok(())
}

#[test]
fn multi_block_sprites_keep_their_full_shape_across_edits() -> Result<()> {
    let dir = Sandbox::new()?;
    let mut doc = dir.blank()?.doc;
    let atlas = (0..Map::count())
        .map(Map::get)
        .find(|m| !m.atlas.is_empty())
        .unwrap()
        .atlas
        .clone();
    doc.edit("Set sprite", |source, _| {
        source["atlas"] = json!(atlas);
        source["solids"] = json!([
            [[128, 128, 0], [160, 160, 40], "Flat", "Brick"],
            [[160, 128, 0], [192, 160, 40], "Flat", "Brick"]
        ]);
        source["cutouts"] =
            json!([{"origin":[160.,144.,0.],"size":[64.,48.],"uv":[0.,0.,1.,1.],"solids":[0,1]}]);
        Ok(())
    })?;
    doc.selected = Id(Kind::Cutout, 0).group(&doc.source);
    doc.translate([32., 32., 0.])?;
    assert_eq!(doc.map.cutouts[0].origin, [192., 176., 0.]);
    assert_eq!(doc.map.solids[1].min.x, 192);
    doc.duplicate(96)?;
    assert_eq!(doc.map.cutouts[1].solids, [2, 3]);
    assert_eq!(doc.map.cutouts[1].origin[0], doc.map.solids[3].min.x as f32);
    doc.selected = Id(Kind::Cutout, 0).group(&doc.source);
    doc.delete()?;
    assert_eq!(doc.map.cutouts.len(), 1);
    assert_eq!(doc.map.cutouts[0].solids, [0, 1]);
    Ok(())
}

#[test]
fn textured_surfaces_follow_edits_and_reject_empty_space_in_their_bounds() -> Result<()> {
    let dir = Sandbox::new()?;
    let mut editor = dir.blank()?;
    let atlas = (0..Map::count())
        .map(Map::get)
        .find(|m| !m.atlas.is_empty())
        .unwrap()
        .atlas
        .clone();
    let id = Id(Kind::Cutout, 0);
    editor.doc.edit("Set surface", |source, selected| {
        source["atlas"] = json!(atlas);
        source["cutouts"] = json!([{
            "origin":[320,320,0], "size":[64,64], "indices":[0,1,2], "vertices":[
                [288,320,0,0,1],[352,320,0,1,1],[288,256,64,0,0]
            ]
        }]);
        *selected = vec![id];
        Ok(())
    })?;
    editor.view.top();
    editor.view.focus([320., 288., 0.], 1.);
    let p = editor.view.camera.project_f32([304., 304., 0.]);
    let q = editor.view.camera.project_f32([336., 272., 0.]);
    assert!(editor.view.under(&editor.doc, p).contains(&id));
    assert!(!editor.view.under(&editor.doc, q).contains(&id));
    let b = id.bounds(&editor.doc.source);
    assert_eq!(b.lo, [288., 256., 0.]);
    assert_eq!(b.hi, [352., 320., 64.]);
    editor.doc.translate([32., 32., 32.])?;
    assert_eq!(
        editor.doc.map.cutouts[0].vertices[1],
        [384., 352., 32., 1., 1.]
    );
    editor.modify(field(&editor, "Width"), 0, Some("128"))?;
    assert_eq!(
        editor.doc.map.cutouts[0].vertices[1],
        [416., 352., 32., 1., 1.]
    );
    editor.modify(field(&editor, "Yaw"), 0, Some("90"))?;
    let p = editor.doc.map.cutouts[0].vertices[1];
    assert!(dist([p[0], p[1]], [352., 416.]) < 0.001);
    editor.modify(field(&editor, "U max"), 0, Some("0.5"))?;
    assert_eq!(editor.doc.map.cutouts[0].vertices[1][3], 0.5);
    editor.modify(field(&editor, "Effect"), 1, None)?;
    assert_eq!(editor.doc.map.cutouts[0].fx, scenery::CutoutFx::Wind);
    editor.modify(field(&editor, "Canopy"), 0, None)?;
    assert!(editor.doc.map.cutouts[0].canopy);
    editor.modify(field(&editor, "Roof"), 0, None)?;
    assert!(editor.doc.map.cutouts[0].roof);
    assert_eq!(
        editor.button_at([605., 533.]),
        Some(Cmd::Collider(Kind::Solid))
    );
    editor.collider(Kind::Part)?;
    editor.doc.translate([16., 16., 16.])?;
    let moved = editor.doc.map.cutouts[0].vertices[1];
    assert!(dist([moved[0], moved[1]], [368., 432.]) < 0.001);
    editor.project.save(&mut editor.doc)?;
    let reopened = Editor::open(&editor.project.path, 0)?;
    assert_eq!(reopened.doc.map.cutouts, editor.doc.map.cutouts);
    Ok(())
}

#[test]
fn region_picker_places_a_pack_image_and_preserves_its_source_on_undo() -> Result<()> {
    let dir = Sandbox::new()?;
    let mut editor = dir.blank()?;
    let click = |editor: &mut Editor, p| drag(editor, p, p);
    let initial = editor.doc.source.clone();
    click(&mut editor, [752., 65.])?;
    click(&mut editor, [744., 102.])?;
    assert!(editor.browse_images);
    click(&mut editor, [670., 134.])?;
    assert!(matches!(editor.modal, Some(Modal::Image(_))));
    drag(&mut editor, [378., 270.], [490., 291.])?;
    click(&mut editor, [668., 522.])?;
    let stamp = editor.stamp.unwrap();
    assert!(stamp.uv[0] > 0. && stamp.uv[2] < 1.);
    assert_eq!(editor.doc.source, initial);
    click(&mut editor, CENTER)?;
    let sprite = &editor.doc.map.cutouts[0];
    let corners = sprite.corners().map(|p| editor.view.camera.project_f32(p));
    let ratio = dist(corners[0], corners[1]) / dist(corners[0], corners[3]);
    assert!((ratio - stamp.size[0] / stamp.size[1]).abs() < 0.001);
    assert_eq!(sprite.uv, stamp.uv);
    assert_eq!(editor.doc.map.atlas, stamp.atlas);
    assert!((sprite.size[0] / sprite.size[1] - stamp.size[0] / stamp.size[1]).abs() < 0.001);
    click(&mut editor, [752., 65.])?;
    click(&mut editor, [670., 161.])?;
    assert_ne!(editor.button_at([668., 522.]), Some(Cmd::Sprite));
    click(&mut editor, [415., 522.])?;
    assert_eq!(editor.doc.map.ground_texture, editor.images[1]);
    assert_eq!(editor.doc.map.atlas, stamp.atlas);
    editor.doc.undo(false)?;
    editor.doc.undo(false)?;
    assert_eq!(editor.doc.source, initial);
    Ok(())
}

#[test]
fn sentries_keep_their_shields_trigger_lanes_and_clips_when_parts_change() -> Result<()> {
    let dir = Sandbox::new()?;
    let editor = dir.blank()?;
    let mut doc = editor.doc;
    doc.edit("Set sentry", |src, _| {
        src["parts"] = json!([
            {"min":[64,128,0],"max":[96,160,40],"material":"Timber","tag":"box"},
            {"min":[320,320,0],"max":[352,352,40],"material":"Timber","tag":"shield"},
            {"min":[288,320,0],"max":[320,352,40],"material":"Timber","tag":"guard"}
        ]);
        src["interactions"] = json!({
            "sentries":[{"body":2,"shield":1,"weapon":"Pistol","interval":180,"windup":26,
                "duration":90,"exposure":[22,64],"lanes":[
                    {"min":[352,256,0],"max":[768,416,48],"muzzle":[352,336,16],"facing":[1,0,0]}
                ]}],
            "animations":[{"part":2,"trigger":[0,0],"texture":editor.images[0],
                "anchor":[304,336,0],"width":32,"height":32,"scale":1000,
                "frames":[[128,0,0,[0,0,0]]]}]
        });
        Ok(())
    })?;
    doc.map.interactions.validate(&doc.map)?;
    doc.selected = vec![Id(Kind::Part, 0)];
    doc.delete()?;
    let s = &doc.map.interactions.sentries[0];
    assert_eq!((s.body, s.shield), (1, Some(0)));
    doc.selected = vec![Id(Kind::Part, 1), Id(Kind::Part, 0)];
    doc.translate([32., 32., 0.])?;
    assert_eq!(doc.map.interactions.sentries[0].lanes[0].muzzle.x, 384);
    assert_eq!(doc.map.interactions.animations[0].anchor.x, 336);
    doc.duplicate(128)?;
    let s = &doc.map.interactions.sentries[1];
    assert_eq!((s.body, s.shield), (2, Some(3)));
    let clip = &doc.map.interactions.animations[1];
    assert_eq!((clip.part, clip.trigger), (Some(2), Some([1, 0])));
    assert_eq!(clip.anchor.x, doc.map.parts[2].min.x + 16);
    doc.map.interactions.validate(&doc.map)?;
    doc.selected = vec![Id(Kind::Part, 1), Id(Kind::Part, 0)];
    doc.delete()?;
    let s = &doc.map.interactions.sentries[0];
    assert_eq!((s.body, s.shield), (0, Some(1)));
    let clip = &doc.map.interactions.animations[0];
    assert_eq!((clip.part, clip.trigger), (Some(0), Some([0, 0])));
    doc.map.interactions.validate(&doc.map)?;
    Ok(())
}

#[test]
fn invalid_sources_never_replace_the_last_drawable_map() -> Result<()> {
    let dir = Sandbox::new()?;
    let mut editor = dir.editor()?;
    let initial = editor.doc.revision;
    for (path, value) in [
        ("/surfaces/0/density", json!(0)),
        ("/surfaces/0/penetration", json!(301)),
        ("/solids/0/1/0", json!(-1)),
        ("/scenery/0/mesh", json!("missing/preview_model")),
        ("/scenery/0/solid", json!(65535)),
        ("/brushes/0", json!({"shape":"runner","solid":65535})),
        ("/ground_texture", json!("not_in_pack.png")),
    ] {
        assert!(
            editor
                .doc
                .edit("Change", |level, _| {
                    *level.pointer_mut(path).expect("editable property") = value;
                    Ok(())
                })
                .is_err(),
            "{path}"
        );
        assert_eq!(editor.doc.revision, initial);
        assert!(!editor.doc.can_step(false));
    }
    Ok(())
}

#[test]
fn new_camera_light_links_and_manual_mass_survive_pack_preview() -> Result<()> {
    let dir = Sandbox::new()?;
    let mut editor = dir.blank()?;
    editor.view.orbit(0.8, 0.07);
    editor.view.focus([832., 544., 24.], 0.72);
    let at = field(&editor, "Lobby");
    editor.modify(at, 0, None)?;
    editor.view.fit(&editor.doc);
    editor.modify(field(&editor, "Camera"), 0, None)?;
    assert!(dist(editor.view.camera.project_f32([832., 544., 24.]), CENTER) < 0.001);
    let color = [255, 225, 164];
    for x in [288, 896] {
        editor
            .doc
            .put(Kind::Light, json!([[x, 256, 80], 256, color]), false)?;
    }
    editor.modify(field(&editor, "Pulse"), 0, None)?;
    editor.doc.duplicate(32)?;
    assert_eq!(editor.doc.map.interactions.pulses.len(), 2);
    editor.doc.selected = vec![Id(Kind::Light, 0)];
    editor.doc.delete()?;
    assert_eq!(editor.doc.map.interactions.pulses[0].light, 0);
    assert_eq!(editor.doc.map.interactions.pulses[1].light, 1);
    editor.doc.put(Kind::Part,json!({"min":[288,704,0],"max":[320,736,32],"tag":"parcel","material":"Timber","mesh":editor.meshes[0]}),false)?;
    editor.modify(field(&editor, "Mass (g)"), 0, Some("125000"))?;
    assert_eq!(editor.doc.map.parts[0].mass_grams, 125000);
    editor.modify(field(&editor, "Anchored"), 0, None)?;
    assert!(editor.doc.map.parts[0].anchored);
    editor.project.save(&mut editor.doc)?;
    let again = Editor::open(&editor.project.path, 0)?;
    assert_eq!(again.doc.source, editor.doc.source);
    assert_eq!(
        again.doc.map.interactions.pulses,
        editor.doc.map.interactions.pulses
    );
    Ok(())
}

#[test]
fn inferred_mass_and_hit_points_track_the_material_until_overridden() -> Result<()> {
    let dir = Sandbox::new()?;
    let mut editor = dir.blank()?;
    editor.doc.put(Kind::Part,json!({"min":[288,704,0],"max":[320,736,32],"tag":"parcel","material":"Timber","mesh":editor.meshes[0]}),false)?;
    let mass = field(&editor, "Mass (g)");
    let health = field(&editor, "Health");
    let check = |editor: &Editor, automatic: bool| {
        let map = &editor.doc.full;
        let part = &map.parts[0];
        let rows = editor.rows();
        assert_eq!(rows[mass].value, part.mass(map).to_string());
        assert_eq!(rows[health].value, part.hit_points(map).to_string());
        assert_eq!(rows[mass].automatic, automatic);
        assert_eq!(rows[health].automatic, automatic);
    };
    check(&editor, true);
    let initial_mass = editor.doc.full.parts[0].mass(&editor.doc.full);
    let rev = editor.doc.revision;
    editor.modify(mass, 0, None)?;
    let Some(Modal::Edit { draft, title, .. }) = editor.modal.as_ref() else {
        panic!("mass field")
    };
    assert_eq!(draft, "0");
    assert!(title.contains(&initial_mass.to_string()));
    key(&mut editor, KeyCode::Enter)?;
    assert_eq!(editor.doc.revision, rev);
    editor.modify(field(&editor, "Width"), 0, Some("64"))?;
    editor.modify(field(&editor, "Strength"), 0, Some("86"))?;
    check(&editor, true);
    let heavier = editor.doc.full.parts[0].mass(&editor.doc.full);
    assert!(heavier > initial_mass);
    editor.modify(mass, 1, None)?;
    editor.modify(health, -1, None)?;
    check(&editor, false);
    assert_eq!(editor.doc.full.parts[0].mass_grams, heavier + 100);
    assert_eq!(editor.doc.full.parts[0].health, 81);
    editor.modify(field(&editor, "Density"), 0, Some("900"))?;
    editor.modify(field(&editor, "Strength"), 0, Some("70"))?;
    check(&editor, false);
    editor.modify(mass, 0, Some("0"))?;
    editor.modify(health, 0, Some("0"))?;
    check(&editor, true);
    assert_eq!(editor.rows()[health].value, "70");
    assert_ne!(editor.rows()[mass].value, heavier.to_string());
    editor.project.save(&mut editor.doc)?;
    let mut again = Editor::open(&editor.project.path, 0)?;
    again.doc.selected = vec![Id(Kind::Part, 0)];
    check(&again, true);
    Ok(())
}

#[test]
fn navigation_alignment_applies_only_to_walkable_platforms_and_slopes() -> Result<()> {
    let dir = Sandbox::new()?;
    let mut editor = dir.blank()?;
    editor.view.grid = 1;
    editor.doc.put(
        Kind::Solid,
        json!([[481, 481, 0], [514, 514, 31], "Flat", "Brick"]),
        false,
    )?;
    let needs_grid = |editor: &Editor| {
        editor
            .doc
            .issues
            .iter()
            .any(|issue| issue.message.contains("grid"))
    };
    assert!(!needs_grid(&editor));
    assert_eq!(editor.horizontal_grid(), 1);
    let id = editor.doc.active().unwrap();
    editor.doc.toggle_floor(id)?;
    assert!(needs_grid(&editor));
    assert_eq!(editor.horizontal_grid(), super::audit::CELL);
    editor.doc.toggle_floor(id)?;
    editor.modify(field(&editor, "Slope"), 1, None)?;
    assert!(needs_grid(&editor));
    Ok(())
}

#[test]
fn navigation_audit_locates_disconnected_platforms_and_markers() -> Result<()> {
    let dir = Sandbox::new()?;
    let mut editor = dir.blank()?;
    let doc = &mut editor.doc;
    let deck = Id(Kind::Solid, 0);
    doc.put(
        Kind::Solid,
        json!([[736, 256, 80], [928, 384, 96], "Flat", "Timber"]),
        true,
    )?;
    assert!(doc
        .issues
        .iter()
        .any(|issue| issue.target == deck && issue.message.contains("path")));
    doc.put(
        Kind::Solid,
        json!([[448, 256, 0], [736, 384, 96], "East", "Timber"]),
        true,
    )?;
    assert!(!doc.issues.iter().any(|issue| issue.target == deck));
    doc.undo(false)?;
    doc.undo(false)?;
    let x = doc.map.width / 2;
    let h = doc.map.height;
    doc.put(
        Kind::Solid,
        json!([[x, 0, 0], [x + 32, h, 96], "Flat", "Brick"]),
        false,
    )?;
    let red = Id(Kind::Flag, 1);
    assert!(doc
        .issues
        .iter()
        .any(|issue| issue.target == red && issue.message.contains("path")));
    drag(&mut editor, [690., 584.], [690., 584.])?;
    assert_eq!(editor.doc.active(), Some(red));
    editor.doc.undo(false)?;
    assert!(editor.doc.issues.is_empty());
    Ok(())
}

#[test]
fn keyboard_chords_survive_press_and_release_between_two_frames() -> Result<()> {
    let dir = Sandbox::new()?;
    let mut editor = dir.editor()?;
    let mut input = Input::default();
    input.key(KeyCode::ControlLeft, true);
    input.key(KeyCode::KeyS, true);
    input.key(KeyCode::KeyS, false);
    input.key(KeyCode::ControlLeft, false);
    editor.refresh(&input, Duration::from_millis(32))?;
    assert!(editor.project.path.is_file());
    input.reset();
    input.key(KeyCode::ControlLeft, true);
    editor.refresh(&input, Duration::from_millis(32))?;
    input.reset();
    input.key(KeyCode::KeyN, true);
    input.key(KeyCode::KeyN, false);
    input.key(KeyCode::ControlLeft, false);
    editor.refresh(&input, Duration::from_millis(32))?;
    assert_eq!(editor.doc.map.name, "Untitled");
    let grid = editor.view.grid;
    input.reset();
    input.key(KeyCode::ControlLeft, true);
    input.key(KeyCode::ControlLeft, false);
    input.key(KeyCode::KeyN, true);
    input.key(KeyCode::KeyN, false);
    editor.refresh(&input, Duration::from_millis(32))?;
    assert!(editor.modal.is_none());
    assert_ne!(grid, editor.view.grid);
    input.reset();
    input.key(KeyCode::SuperLeft, true);
    input.key(KeyCode::ShiftRight, true);
    editor.refresh(&input, Duration::from_millis(32))?;
    input.reset();
    input.key(KeyCode::KeyS, true);
    input.key(KeyCode::KeyS, false);
    input.key(KeyCode::ShiftRight, false);
    input.key(KeyCode::SuperLeft, false);
    editor.refresh(&input, Duration::from_millis(32))?;
    assert!(matches!(
        editor.modal,
        Some(Modal::Edit { field: None, .. })
    ));
    Ok(())
}

#[test]
fn keyboard_shortcuts_keep_their_order_across_frame_boundaries() -> Result<()> {
    let dir = Sandbox::new()?;
    let mut editor = dir.editor()?;
    let mut input = Input::default();
    use KeyCode::*;
    for (key, down) in [
        (ControlLeft, true),
        (KeyN, true),
        (KeyN, false),
        (ControlLeft, false),
        (Digit6, true),
        (Digit6, false),
    ] {
        input.key(key, down);
    }
    editor.refresh(&input, Duration::from_millis(32))?;
    assert_eq!(editor.doc.map.name, "Untitled");
    assert_eq!(editor.tool, Tool::Deck);
    input.reset();
    let grid = editor.view.grid;
    for (key, down) in [
        (KeyN, true),
        (KeyN, false),
        (ControlLeft, true),
        (KeyN, true),
        (KeyN, false),
        (ControlLeft, false),
        (Delete, true),
        (Delete, false),
    ] {
        input.key(key, down);
    }
    editor.refresh(&input, Duration::from_millis(32))?;
    assert_ne!(grid, editor.view.grid);
    assert!(matches!(editor.modal, Some(Modal::Confirm(Leave::New))));
    Ok(())
}

#[test]
fn applying_a_field_includes_text_typed_in_the_same_frame() -> Result<()> {
    let dir = Sandbox::new()?;
    let mut editor = dir.editor()?;
    drag(&mut editor, [728., 138.], [728., 138.])?;
    assert!(matches!(editor.modal, Some(Modal::Edit { .. })));
    let mut input = Input::default();
    input.text.push_str("Noční dvůr");
    input.key(KeyCode::Enter, true);
    input.key(KeyCode::Enter, false);
    editor.refresh(&input, Duration::from_millis(32))?;
    assert!(editor.modal.is_none());
    assert_eq!(editor.doc.map.name, "Noční dvůr");
    Ok(())
}

#[test]
fn typing_in_the_frame_a_field_opens_never_activates_a_placement_tool() -> Result<()> {
    let dir = Sandbox::new()?;
    let mut editor = dir.editor()?;
    let mut input = Input::default();
    input.mouse = (737., 137.);
    input.left_pressed = true;
    input.inside = true;
    input.text = "Node 0".into();
    for code in [
        KeyCode::KeyN,
        KeyCode::KeyO,
        KeyCode::KeyD,
        KeyCode::KeyE,
        KeyCode::Space,
        KeyCode::Digit0,
        KeyCode::Enter,
    ] {
        input.key(code, true);
        input.key(code, false);
    }
    let grid = editor.view.grid;
    editor.refresh(&input, Duration::from_secs(1))?;
    assert_eq!(editor.doc.full.name, "Node 0");
    assert_eq!(editor.tool, Tool::Select);
    assert_eq!(editor.view.grid, grid);
    assert!(editor.modal.is_none());
    let mut input = Input::default();
    input.key(KeyCode::ControlLeft, true);
    input.key(KeyCode::KeyO, true);
    input.key(KeyCode::KeyO, false);
    input.key(KeyCode::ControlLeft, false);
    input.text = "#0".into();
    editor.refresh(&input, Duration::from_secs(1))?;
    let Some(Modal::Open(browser)) = &editor.modal else {
        panic!("browser")
    };
    assert_eq!(browser.query, "#0");
    Ok(())
}

#[test]
fn lighting_cycles_through_pack_profiles_and_survives_reopen() -> Result<()> {
    let dir = Sandbox::new()?;
    let mut editor = dir.editor()?;
    let base = editor.doc.source.clone();
    let row = field(&editor, "Lighting");
    let mut themes = std::collections::BTreeSet::new();
    assert!(editor.lighting.len() > 1);
    for _ in 0..editor.lighting.len() {
        editor.modify(row, 1, None)?;
        let map = &editor.doc.map;
        assert!(themes.insert(map.theme.clone()));
        assert_eq!(editor.doc.source["theme"], map.theme);
        let path = format!("lighting/{}.json", map.theme);
        let data = bulanci_core::arena::content::read(&path).unwrap();
        let sky: bulanci_core::arena::map::Lighting = serde_json::from_slice(data)?;
        assert_eq!(map.lighting, sky);
    }
    assert_eq!(editor.doc.source, base);
    editor.doc.undo(false)?;
    assert_ne!(editor.doc.source["theme"], base["theme"]);
    editor.project.save(&mut editor.doc)?;
    let reloaded = Editor::open(&editor.project.path, 0)?;
    assert_eq!(reloaded.doc.source, editor.doc.source);
    assert_eq!(reloaded.doc.map.lighting, editor.doc.map.lighting);
    Ok(())
}

#[test]
fn saved_sources_keep_surface_inheritance_and_reopen_with_the_full_palette() -> Result<()> {
    let dir = Sandbox::new()?;
    let mut editor = dir.editor()?;
    let profiles = editor.doc.source["surfaces"].clone();
    let path = editor.project.path.clone();
    let saved = || -> Result<serde_json::Value> { Ok(serde_json::from_slice(&fs::read(&path)?)?) };
    editor.project.save(&mut editor.doc)?;
    assert!(saved()?.get("surfaces").is_none());
    editor.doc.edit("Harden timber", |level, _| {
        level["surfaces"]
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .find(|p| p["material"] == "Timber")
            .unwrap()["toughness"] = json!(93);
        Ok(())
    })?;
    editor.project.save(&mut editor.doc)?;
    assert_eq!(saved()?["surfaces"].as_array().unwrap().len(), 1);
    let reopened = Editor::open(&path, 0)?;
    assert_eq!(reopened.doc.source, editor.doc.source);
    assert_eq!(
        reopened.doc.full.surfaces.len(),
        profiles.as_array().unwrap().len()
    );
    editor.doc.undo(false)?;
    editor.project.save(&mut editor.doc)?;
    assert!(saved()?.get("surfaces").is_none());
    Ok(())
}

#[test]
fn editable_json_reopens_and_rejects_lost_updates() -> Result<()> {
    let dir = Sandbox::new()?;
    let mut editor = dir.editor()?;
    editor.project.save(&mut editor.doc)?;
    let path = editor.project.path.clone();
    let mut other = dir.editor()?;
    editor.modify(0, 0, Some("Paper lantern"))?;
    editor.project.save(&mut editor.doc)?;
    assert!(!editor.doc.dirty);
    assert!(other.project.save(&mut other.doc).is_err());
    let again = Editor::open(&path, 0)?;
    assert_eq!(editor.doc.source, again.doc.source);
    assert_eq!(again.doc.map.name, "Paper lantern");
    assert!(editor
        .project
        .save_as(&mut editor.doc, "../unsafe")
        .is_err());
    editor.project.save_as(&mut editor.doc, "lantern")?;
    let copy = Editor::open(&dir.0.join("lantern.json"), 0)?;
    assert_eq!(copy.doc.map.id, Map::count());
    assert_eq!(copy.doc.map.slug, "lantern");
    assert_eq!(copy.doc.map.name, "Paper lantern");
    assert_ne!(again.doc.map.id, copy.doc.map.id);
    Ok(())
}

#[test]
#[ignore = "builds a complete content pack"]
fn compile_and_playtest_do_not_commit_unsaved_changes() -> Result<()> {
    let dir = Sandbox::new()?;
    let mut editor = dir.editor()?;
    editor.modify(0, 0, Some("In progress"))?;
    editor.modify(field(&editor, "Lighting"), 1, None)?;
    let worker = editor.project.start(&editor.doc, None)?;
    let result = worker.receiver.recv_timeout(Duration::from_secs(180))??;
    assert!(result.is_none());
    let path = editor.project.path.with_extension("pack");
    assert!(path.metadata()?.len() > 0);
    let maps = bulanci_core::arena::content::inspect(&path)?;
    assert_eq!(maps[0].2, "In progress");
    assert!(!editor.project.path.exists());
    key(&mut editor, KeyCode::F5)?;
    let (settings, _playtest) = editor
        .job
        .take()
        .unwrap()
        .receiver
        .recv_timeout(Duration::from_secs(180))??
        .unwrap();
    assert_eq!(settings.mode, editor.mode);
    let game = bulanci_core::arena::Match::playtest(settings, _playtest)?;
    assert_eq!(game.frame().map().name, "In progress");
    assert_eq!(game.frame().map().lighting, editor.doc.map.lighting);
    assert!(editor.doc.dirty);
    Ok(())
}

#[test]
#[ignore = "requires a wgpu adapter"]
fn live_editor_preview_rebuilds_and_undo_restores_the_rendered_scene() -> Result<()> {
    use crate::font::load_bitmap_font_from_bytes;
    use crate::gpu::Renderer;
    let font = load_bitmap_font_from_bytes(
        include_bytes!("../../../../assets/fonts/bitmap/font_large.png"),
        include_bytes!("../../../../assets/fonts/bitmap/font_large.json"),
    )?;
    let font = Font(&font);
    let mut renderer = futures_lite::future::block_on(Renderer::new(None))?;
    let mut canvas = Canvas::new();
    let cast = super::super::studio::Cast::load()?;
    let mut draw = |editor: &Editor, name: &str| -> Result<image::RgbaImage> {
        canvas.clear();
        editor.draw(&mut canvas, &font, &cast);
        renderer.draw(&canvas)?;
        let image = renderer.capture()?;
        if let Some(folder) = std::env::var_os("BULANCI_EDITOR_CAPTURE") {
            image.save(Path::new(&folder).join(format!("{name}.png")))?;
        }
        Ok(image)
    };
    routes::render(&mut draw)?;
    let dir = Sandbox::new()?;
    for index in 0..Map::count() {
        let template = Editor::open(&dir.0, index)?;
        draw(&template, &template.doc.map.slug)?;
    }
    let mut editor = dir.blank()?;
    editor.view.focus([832., 576., 0.], 1.);
    editor.clean_view = true;
    let before = draw(&editor, "blank")?;
    editor.clean_view = false;
    key(&mut editor, KeyCode::Digit4)?;
    drag(&mut editor, [220., 215.], [407., 380.])?;
    let selected = draw(&editor, "selected")?;
    editor.clean_view = true;
    let edited = draw(&editor, "placed")?;
    let changed = |a: &image::RgbaImage, b: &image::RgbaImage| {
        a.pixels().zip(b.pixels()).filter(|(x, y)| x != y).count()
    };
    assert!(changed(&before, &edited) > 8000);
    assert!(changed(&selected, &edited) > 50000);
    editor.doc.undo(false)?;
    let restored = draw(&editor, "restored")?;
    assert_eq!(changed(&before, &restored), 0);
    let mut lighting = dir.editor()?;
    let initial = lighting.doc.source.clone();
    let revision = lighting.doc.revision;
    lighting.clean_view = true;
    let base = draw(&lighting, "lighting_original")?;
    lighting.modify(field(&lighting, "Lighting"), 1, None)?;
    assert_ne!(lighting.doc.source["theme"], initial["theme"]);
    assert!(lighting.doc.revision > revision);
    assert!(lighting
        .lighting
        .iter()
        .any(|name| lighting.doc.source["theme"] == *name));
    let adjusted = draw(&lighting, "lighting_adjusted")?;
    assert!(changed(&base, &adjusted) > 4000);
    lighting.clean_view = false;
    draw(&lighting, "lighting_inspector")?;
    lighting.doc.undo(false)?;
    lighting.clean_view = true;
    let restored = draw(&lighting, "lighting_restored")?;
    assert_eq!(changed(&base, &restored), 0);
    assert_eq!(lighting.doc.source, initial);
    assert!(!lighting.doc.dirty);
    let (map, sprite) = (0..Map::count())
        .find_map(|index| {
            Map::get(index)
                .cutouts
                .iter()
                .position(|v| !v.vertices.is_empty())
                .map(|i| (index, i))
        })
        .unwrap();
    let mut editor = Editor::open(&dir.0, map)?;
    editor.doc.selected = vec![Id(Kind::Cutout, sprite)];
    editor.view.frame_selection(&editor.doc);
    draw(&editor, "surface_inspect")?;
    editor.clean_view = true;
    let before = draw(&editor, "surface")?;
    editor.doc.translate([128., 0., 0.])?;
    let moved = draw(&editor, "surface_shifted")?;
    assert!(changed(&before, &moved) > 4000);
    editor.doc.undo(false)?;
    let restored = draw(&editor, "surface_restored")?;
    assert_eq!(changed(&before, &restored), 0);
    let (at, clip) = (0..Map::count())
        .find_map(|index| {
            Map::get(index)
                .interactions
                .animations
                .iter()
                .find(|a| {
                    a.trigger.is_none()
                        && !a.on_break
                        && a.pauses_ms.is_empty()
                        && a.frames.len() > 1
                })
                .map(|clip| (index, clip))
        })
        .unwrap();
    let mut editor = Editor::open(&dir.0, at)?;
    let p = clip.anchor;
    editor.view.focus([p.x as f32, p.y as f32, p.z as f32], 1.2);
    key(&mut editor, KeyCode::KeyK)?;
    editor.refresh(&Input::default(), Duration::from_millis(450))?;
    key(&mut editor, KeyCode::KeyK)?;
    assert!(!editor.running);
    assert!(editor.timeline > 1.);
    let frame = editor.timeline.floor();
    key(&mut editor, KeyCode::BracketLeft)?;
    assert_eq!(editor.timeline, frame - 1.);
    draw(&editor, "timeline")?;
    editor.clean_view = true;
    let moving = draw(&editor, "timeline_play")?;
    editor.clean_view = false;
    key(&mut editor, KeyCode::KeyJ)?;
    editor.clean_view = true;
    let start = draw(&editor, "timeline_zero")?;
    assert!(changed(&start, &moving) > 100);
    let (mut stack, a, b, _) = gameplay::supported_load(&dir)?;
    stack.select(a, false);
    stack.select(b, true);
    stack.view.frame_selection(&stack.doc);
    let initial = stack.doc.source.clone();
    stack.modify(field(&stack, "Preview"), -1, None)?;
    stack.running = false;
    draw(&stack, "fall-inspector")?;
    stack.clean_view = true;
    let lifted = draw(&stack, "fall-start")?;
    stack.timeline = 20.;
    let dropping = draw(&stack, "fall-moving")?;
    stack.timeline = 600.;
    let landed = draw(&stack, "fall-finished")?;
    assert!(changed(&lifted, &dropping) > 200);
    assert!(changed(&dropping, &landed) > 200);
    stack.clean_view = false;
    key(&mut stack, KeyCode::KeyJ)?;
    stack.clean_view = true;
    let rewind = draw(&stack, "fall-rewind")?;
    assert_eq!(changed(&lifted, &rewind), 0);
    assert_eq!(stack.doc.source, initial);
    for (name, template, id, tick) in [
        ("guard", "retail_bedtime_story", Id(Kind::Sentry, 0), 26),
        ("shield", "retail_eight_bit", Id(Kind::Part, 3), 30),
        ("vampire", "retail_exitus", Id(Kind::Vampire, 0), 18),
    ] {
        let mut scene = gameplay::template(&dir, template)?;
        scene.select(id, false);
        scene.clean_view = true;
        scene.timeline = tick as f64;
        let original = scene.doc.source.clone();
        let off = draw(&scene, &format!("{name}-off"))?;
        scene.modify(field(&scene, "Preview"), -1, None)?;
        scene.timeline = tick as f64;
        let active = draw(&scene, &format!("{name}-active"))?;
        assert!(
            changed(&off, &active) > 80,
            "preview for {name} has no visible effect"
        );
        scene.clean_view = false;
        draw(&scene, &format!("{name}-inspector"))?;
        assert_eq!(scene.doc.source, original);
        scene.logic.preview = false;
        scene.clean_view = true;
        let stopped = draw(&scene, &format!("{name}-reset"))?;
        assert_eq!(changed(&off, &stopped), 0);
    }

    assert!(!editor.doc.dirty);
    Ok(())
}

#[test]
fn map_browser_filters_diacritics_ids_and_large_source_lists_before_enter() -> Result<()> {
    let dir = Sandbox::new()?;
    let mut editor = dir.editor()?;
    let paths = (0..220)
        .map(|id| {
            let path = dir.0.join(format!("project-{id:03}.json"));
            let name = path.file_name().unwrap().to_string_lossy().to_string();
            (Location::File(path), name)
        })
        .collect();
    let mut catalog = browser::Browser::new(paths, 0);
    catalog.scroll(250);
    assert_eq!(catalog.start, 220 - browser::ROWS);
    assert_eq!(catalog.visible().last().unwrap().2, "project-219.json");
    let mut input = Input::default();
    input.text = "project_202".into();
    catalog.type_search(&input, 0);
    assert_eq!(catalog.start, 0);
    assert_eq!(catalog.len(), 1);
    assert_eq!(catalog.visible().next().unwrap().2, "project-202.json");
    let original = editor.doc.full.slug.clone();
    editor.modal = Some(Modal::Open(browser::Browser::new(
        editor.project.entries(),
        0,
    )));
    input.text = "no such map".into();
    input.pressed = vec![KeyCode::Enter];
    editor.refresh(&input, Duration::ZERO)?;
    assert_eq!(original, editor.doc.full.slug);
    assert!(matches!(editor.modal, Some(Modal::Open(_))));
    for query in ["pradelna nad mestem", "rooftops", "#10"] {
        editor.modal = Some(Modal::Open(browser::Browser::new(
            editor.project.entries(),
            0,
        )));
        input.text = query.into();
        editor.refresh(&input, Duration::ZERO)?;
        assert_eq!(editor.doc.full.slug, "rooftops");
        assert!(editor.modal.is_none());
    }
    Ok(())
}
#[test]
fn every_mode_uses_the_edited_scene_on_playtest() -> Result<()> {
    let dir = Sandbox::new()?;
    let mut editor = dir.blank()?;
    editor.modify(0, 0, Some("Paper Court"))?;
    for &mode in &Mode::ALL {
        editor.mode = mode;
        key(&mut editor, KeyCode::F5)?;
        let (settings, source) = editor
            .job
            .take()
            .unwrap()
            .receiver
            .recv_timeout(Duration::from_secs(60))??
            .unwrap();
        assert_eq!(settings.mode, mode);
        let game = bulanci_core::arena::Match::playtest(settings, source)?;
        assert_eq!(game.frame().map().name, "Paper Court");
        assert!(editor.doc.dirty);
        assert!(!editor.project.path.exists());
    }
    Ok(())
}
