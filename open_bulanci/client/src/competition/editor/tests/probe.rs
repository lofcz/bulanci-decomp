use super::super::probe::Action as Test;
use super::*;
use bulanci_core::arena::{combat::HEIGHT, destruction::preview_shot, Point, Weapon};

fn gallery() -> Result<(Sandbox, Editor)> {
    let dir = Sandbox::new()?;
    let mut editor = dir.blank()?;
    let doc = &mut editor.doc;
    doc.put(
        Kind::Part,
        json!({"min":[832,688,0],"max":[836,784,64],"material":"Glass","tag":"window","health":5}),
        false,
    )?;
    doc.put(
        Kind::Solid,
        json!([[1088, 672, 0], [1216, 800, 64], "Flat", "Brick"]),
        false,
    )?;
    Ok((dir, editor))
}

fn click(editor: &mut Editor, at: Pixel) -> Result<()> {
    drag(editor, at, at)
}

#[test]
fn trace_through_cover_then_inspect_and_retest_the_same_line() -> Result<()> {
    let (_dir, mut editor) = gallery()?;
    let original = editor.doc.source.clone();
    key(&mut editor, KeyCode::KeyT)?;
    let a = Point::new(768, 736, 0);
    let b = Point::new(1312, 736, 0);
    let start = editor.view.camera.project(a);
    let end = editor.view.camera.project(b);
    drag(&mut editor, start, end)?;
    let height = Point::new(0, 0, HEIGHT / 2);
    assert_eq!(editor.probe.ends, Some([a, b]));
    assert_eq!(
        editor.probe.shot,
        preview_shot(&editor.doc.full, a + height, b + height, Weapon::Sniper)
    );
    let shot = editor.probe.shot.as_ref().unwrap();
    assert_eq!(shot.remaining, 0);
    assert_eq!(shot.impacts.len(), 2);
    assert!(shot.impacts[0].broken);
    assert_eq!(editor.probe.hit(0), Some(Id(Kind::Part, 0)));
    assert_eq!(editor.probe.hit(1), Some(Id(Kind::Solid, 0)));
    click(&mut editor, [672., 535.])?;
    assert!(editor.logic.preview);
    assert!(editor.preview_inputs(0).1.broken(0));
    assert_eq!(editor.doc.source, original);
    click(&mut editor, [670., 371.])?;
    assert_eq!(editor.doc.active(), Some(Id(Kind::Solid, 0)));
    assert!(!editor.logic.preview);
    editor.modify(field(&editor, "Height"), 0, Some("4"))?;
    key(&mut editor, KeyCode::KeyT)?;
    assert_eq!(editor.probe.ends, Some([a, b]));
    for point in [a, b] {
        assert!(editor.over_world(editor.view.camera.project(point)));
    }
    assert_eq!(editor.probe.shot.as_ref().unwrap().impacts.len(), 1);
    assert!(editor.probe.shot.as_ref().unwrap().remaining > 0);
    editor.probe_action(Test::Reverse)?;
    assert_eq!(editor.probe.ends, Some([b, a]));
    editor.probe_action(Test::Weapon(1))?;
    assert_ne!(editor.probe.weapon, Weapon::Sniper);
    editor.probe_action(Test::Clear)?;
    assert!(editor.probe.shot.is_none());
    key(&mut editor, KeyCode::Escape)?;
    assert_eq!(editor.tab, Tab::Inspect);
    Ok(())
}

#[test]
fn trace_tracks_elevation_preserves_endpoints_and_picks_the_floor_under_a_bridge() -> Result<()> {
    let (_dir, mut editor) = gallery()?;
    key(&mut editor, KeyCode::KeyP)?;
    click(&mut editor, [26., 544.])?;
    let a = Point::new(720, 736, 0);
    let b = Point::new(1152, 736, 64);
    let p = editor.view.camera.project(a);
    let q = editor.view.camera.project(b);
    drag(&mut editor, p, q)?;
    assert_eq!(editor.probe.ends, Some([a, b]));
    let r = Point::new(1300, 672, 0);
    let end = editor.view.camera.project(r);
    drag(&mut editor, q, end)?;
    assert_eq!(editor.probe.ends, Some([a, r]));
    let [start, end] = editor.probe.path().unwrap();
    editor.probe_action(Test::Height(0, 1))?;
    assert_eq!(
        editor.probe.path(),
        Some([start + Point::new(0, 0, 4), end])
    );
    editor.probe_action(Test::Height(0, 0))?;
    assert_eq!(editor.probe.path(), Some([start, end]));
    editor.start_probe(q, true);
    assert_eq!(editor.probe.ends.unwrap()[0].z, 0);
    Ok(())
}
