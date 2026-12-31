use super::super::project::collection::{Collection, Edit};
use super::*;
use bulanci_core::arena::content;
use winit::keyboard::KeyCode::*;

fn press(editor: &mut Editor, keys: &[KeyCode]) -> Result<()> {
    let mut input = Input::default();
    for &code in keys {
        input.key(code, true);
    }
    for &code in keys.iter().rev() {
        input.key(code, false);
    }
    editor.refresh(&input, Duration::from_millis(32))?;
    Ok(())
}

fn dialog(editor: &mut Editor) -> &mut Collection {
    let Some(Modal::Pack(pack)) = &mut editor.modal else {
        panic!("Pack dialog")
    };
    pack
}

fn show(editor: &mut Editor) -> Result<()> {
    press(editor, &[ControlLeft, ShiftLeft, KeyB])?;
    dialog(editor).finish_scan();
    Ok(())
}

fn renamed(dir: &Sandbox, slug: &str, name: &str, id: u8) -> Result<PathBuf> {
    let mut source = Map::source(0);
    source["id"] = json!(id);
    source["slug"] = json!(slug);
    source["name"] = json!(name);
    let path = dir.0.join(format!("{slug}.json"));
    fs::write(&path, serde_json::to_vec(&source)?)?;
    Ok(path)
}

#[test]
fn export_picker_handles_page_changes_and_conflicting_slugs() -> Result<()> {
    let dir = Sandbox::new()?;
    let mut editor = dir.blank()?;
    let mut source = json!({"id":Map::count()});
    for i in 0..28 {
        source["slug"] = json!(format!("map{i:02}"));
        source["name"] = source["slug"].clone();
        fs::write(dir.0.join(format!("local{i:02}.json")), source.to_string())?;
    }
    fs::write(dir.0.join("duplicate.json"), source.to_string())?;
    fs::write(dir.0.join("unrelated.json"), "{}")?;
    show(&mut editor)?;
    assert_eq!(dialog(&mut editor).items.len(), 31);
    press(&mut editor, &[KeyCode::End])?;
    assert_eq!(dialog(&mut editor).cursor, 30);
    assert!(!dialog(&mut editor).items[30].valid());
    press(&mut editor, &[Space])?;
    assert!(!dialog(&mut editor).items[30].picked);
    press(&mut editor, &[PageUp])?;
    assert_eq!(dialog(&mut editor).cursor, 21);
    press(&mut editor, &[ControlLeft, KeyA])?;
    assert!(dialog(&mut editor)
        .issue
        .as_deref()
        .is_some_and(|s| s.contains("map27")));
    press(&mut editor, &[Home])?;
    press(&mut editor, &[ArrowDown])?;
    assert_eq!(dialog(&mut editor).cursor, 1);
    press(&mut editor, &[Space])?;
    assert!(dialog(&mut editor).ready());
    assert_eq!(dialog(&mut editor).total, usize::from(Map::count()) + 29);
    dialog(&mut editor).apply(Edit::All(false), 0);
    assert!(!dialog(&mut editor).ready());
    press(&mut editor, &[Escape])?;
    assert!(editor.modal.is_none());
    Ok(())
}

#[test]
fn export_confirms_replacement_and_detects_a_changed_source() -> Result<()> {
    let dir = Sandbox::new()?;
    let mut editor = dir.blank()?;
    let path = renamed(&dir, "side", "Side", Map::count())?;
    show(&mut editor)?;
    let pack = dialog(&mut editor);
    pack.stem = "../side".into();
    assert!(!pack.ready());
    pack.stem = "side".into();
    pack.apply(Edit::All(true), 0);
    let target = path.with_extension("pack");
    fs::write(&target, b"previous")?;
    press(&mut editor, &[ControlLeft, KeyB])?;
    assert!(dialog(&mut editor).replace);
    assert!(editor.job.is_none());
    fs::write(&path, "{}")?;
    press(&mut editor, &[ControlLeft, KeyB])?;
    let worker = editor.job.take().unwrap();
    let error = worker
        .receiver
        .recv_timeout(Duration::from_secs(30))?
        .unwrap_err();
    assert!(error.to_string().contains("side.json changed"), "{error:#}");
    assert_eq!(fs::read(target)?, b"previous");
    Ok(())
}

#[test]
#[ignore = "builds and reopens a complete content pack"]
fn export_reindexes_reordered_sources_and_preserves_a_live_draft() -> Result<()> {
    let dir = Sandbox::new()?;
    let mut editor = dir.editor()?;
    editor.modify(0, 0, Some("New tower"))?;
    editor.project.save(&mut editor.doc)?;
    let base = editor.project.path.clone();
    editor.project.save_as(&mut editor.doc, "west")?;
    editor.modify(0, 0, Some("West yard"))?;
    editor.project.save(&mut editor.doc)?;
    let west = editor.project.path.clone();
    editor.project.save_as(&mut editor.doc, "east")?;
    editor.modify(0, 0, Some("East yard"))?;
    let east = editor.project.path.clone();
    let before = editor.doc.source.clone();
    let originals = [fs::read(&base)?, fs::read(&west)?, fs::read(&east)?];
    show(&mut editor)?;
    press(&mut editor, &[ControlLeft, KeyA])?;
    let pack = dialog(&mut editor);
    assert_eq!(pack.changed, 1);
    assert_eq!(pack.total, usize::from(Map::count()) + 2);
    assert_eq!(pack.items[0].slug, "east");
    assert_eq!(pack.items[2].slug, "west");
    press(&mut editor, &[ShiftLeft, ArrowDown])?;
    press(&mut editor, &[ShiftLeft, ArrowDown])?;
    let pack = dialog(&mut editor);
    assert_eq!(pack.items[1].slug, "west");
    assert_eq!(pack.items[1].slot, Some(usize::from(Map::count())));
    assert_eq!(pack.items[2].slug, "east");
    press(&mut editor, &[Tab])?;
    let mut input = Input::default();
    input.text = "winter_yards".into();
    input.key(Enter, true);
    editor.refresh(&input, Duration::ZERO)?;
    assert_eq!(dialog(&mut editor).stem, "winter_yards");
    press(&mut editor, &[ControlLeft, KeyB])?;
    let worker = editor.job.take().context("collection worker")?;
    let output = dir.0.join("winter_yards.pack");
    assert_eq!(worker.output.as_deref(), Some(output.as_path()));
    assert!(worker
        .receiver
        .recv_timeout(Duration::from_secs(180))??
        .is_none());
    let maps = content::inspect(&output)?;
    let n = usize::from(Map::count());
    assert_eq!(maps.len(), n + 2);
    assert_eq!(maps[0].2, "New tower");
    assert_eq!(maps[n], (Map::count(), "west".into(), "West yard".into()));
    assert_eq!(
        maps[n + 1],
        (Map::count() + 1, "east".into(), "East yard".into())
    );
    assert_eq!(editor.doc.source, before);
    assert!(editor.doc.dirty);
    assert_eq!(
        [fs::read(base)?, fs::read(west)?, fs::read(east)?],
        originals
    );
    Ok(())
}

#[test]
#[ignore = "builds and reopens a complete content pack"]
fn compile_and_playtest_follow_the_slug_after_the_pack_has_been_reordered() -> Result<()> {
    let dir = Sandbox::new()?;
    let slug = &content::info(0).slug;
    let path = renamed(&dir, slug, "North yard", 1)?;
    let saved = fs::read(&path)?;
    let mut editor = Editor::open(&path, 0)?;
    assert_eq!(editor.doc.full.id, 1);
    press(&mut editor, &[ControlLeft, KeyB])?;
    let worker = editor.job.take().context("single map export")?;
    assert!(worker
        .receiver
        .recv_timeout(Duration::from_secs(180))??
        .is_none());
    let maps = content::inspect(&path.with_extension("pack"))?;
    assert_eq!(maps.len(), usize::from(Map::count()));
    assert_eq!(maps[0], (0, slug.clone(), "North yard".into()));
    assert_eq!(maps[1].1, content::info(1).slug);
    press(&mut editor, &[F5])?;
    let (settings, playtest) = editor
        .job
        .take()
        .context("playtest")?
        .receiver
        .recv_timeout(Duration::from_secs(30))??
        .context("game")?;
    let game = bulanci_core::arena::Match::playtest(settings, playtest)?;
    assert_eq!(game.frame().map().id, 0);
    assert_eq!(game.frame().map().name, "North yard");
    assert_eq!(fs::read(path)?, saved);
    assert_eq!(editor.doc.full.id, 1);
    assert!(!editor.doc.dirty);
    Ok(())
}

#[test]
fn locate_the_invalid_draft_from_a_failed_export() -> Result<()> {
    let dir = Sandbox::new()?;
    let mut editor = dir.blank()?;
    renamed(&dir, "side", "Side", Map::count())?;
    let spawn = editor.doc.map.spawns[0][0];
    let x = spawn.x.div_euclid(32) * 32;
    let y = spawn.y.div_euclid(32) * 32;
    editor.doc.put(
        Kind::Solid,
        json!([[x, y, 0], [x + 32, y + 32, 64], "Flat", "Brick"]),
        false,
    )?;
    let target = editor.doc.issues[0].target;
    assert_eq!(target, Id(Kind::Blue, 0));
    show(&mut editor)?;
    let button = [466., 478.];
    assert_eq!(editor.button_at(button), Some(Cmd::Locate));
    press(&mut editor, &[Space])?;
    assert_eq!(editor.button_at(button), None);
    press(&mut editor, &[Space])?;
    let (sender, receiver) = std::sync::mpsc::channel();
    sender
        .send(Err(anyhow::anyhow!("A spawn is blocked")))
        .unwrap();
    editor.job = Some(Worker {
        receiver,
        output: Some(dir.0.join("demo.pack")),
    });
    editor.update(&Input::default(), Duration::ZERO);
    editor.update(&Input::default(), Duration::from_secs(30));
    assert_eq!(
        dialog(&mut editor).failure.as_deref(),
        Some("A spawn is blocked")
    );
    let mut input = Input::default();
    input.mouse = button.into();
    input.inside = true;
    input.left_pressed = true;
    editor.refresh(&input, Duration::ZERO)?;
    assert!(editor.modal.is_none());
    assert_eq!(editor.doc.active(), Some(target));
    assert!(editor.doc.dirty);
    assert_eq!(
        editor.notice.as_ref().unwrap().0,
        editor.doc.issues[0].message
    );
    Ok(())
}
