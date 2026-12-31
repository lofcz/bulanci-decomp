use super::super::routes::{Action as Route, End};
use super::*;
use bulanci_core::arena::Point;

fn wait(editor: &mut Editor) -> Result<()> {
    let now = std::time::Instant::now();
    while editor.routes.status().is_some() && now.elapsed() < Duration::from_secs(120) {
        std::thread::park_timeout(Duration::from_millis(10));
        editor.refresh(&Input::default(), Duration::ZERO)?;
    }
    assert!(editor.routes.status().is_none());
    assert!(editor.routes.error.is_none(), "{:?}", editor.routes.error);
    Ok(())
}

pub(super) fn climb(dir: &Sandbox) -> Result<Editor> {
    let mut editor = dir.blank()?;
    editor.doc.put(
        Kind::Solid,
        json!([[736, 256, 80], [928, 384, 96], "Flat", "Timber"]),
        true,
    )?;
    editor.doc.put(
        Kind::Solid,
        json!([[448, 256, 0], [736, 384, 96], "East", "Timber"]),
        true,
    )?;
    if editor
        .doc
        .issues
        .iter()
        .any(|issue| issue.target.0.marker())
    {
        editor.doc.fit_pins()?;
    }
    assert!(editor.doc.issues.is_empty());
    key(&mut editor, KeyCode::KeyR)?;
    key(&mut editor, KeyCode::KeyP)?;
    let a = Point::new(384, 320, 0);
    let b = Point::new(832, 320, 96);
    let x = editor.view.camera.project(a);
    let y = editor.view.camera.project(b);
    drag(&mut editor, x, y)?;
    wait(&mut editor)?;
    assert_eq!(editor.routes.points(&editor.doc), Some([a, b]));
    assert_eq!(editor.routes.plan.first(), Some(&a));
    assert_eq!(editor.routes.plan.last(), Some(&b));
    editor.doc.change_layer(0, true)?;
    assert!(editor.doc.sliced);
    editor.route_action(Route::Run)?;
    assert!(!editor.doc.sliced);
    wait(&mut editor)?;
    Ok(editor)
}

#[test]
fn spawn_routes_use_the_draft_and_refresh_after_geometry_changes() -> Result<()> {
    let dir = Sandbox::new()?;
    let mut editor = dir.blank()?;
    let old = editor.doc.source.clone();
    editor.select(Id(Kind::Red, 0), false);
    key(&mut editor, KeyCode::KeyR)?;
    wait(&mut editor)?;
    let initial = editor.routes.ends.unwrap();
    assert_eq!(initial[0], End::Marker(Id(Kind::Red, 0)));
    for i in 0..2 {
        let team = &editor.routes.teams[i];
        assert_eq!(team.lines.len(), editor.doc.full.spawns[i].len());
        assert_eq!(team.exposed, team.lines.len());
        assert!(team.longest >= team.shortest);
    }
    editor.route_action(Route::Team(1))?;
    assert_eq!(editor.routes.team, Some(1));
    editor.route_action(Route::Cycle(1, 1))?;
    assert_ne!(editor.routes.ends.unwrap()[1], initial[1]);
    editor.route_action(Route::Swap)?;
    editor.route_action(Route::Kind(1))?;
    assert_eq!(editor.doc.source, old);
    key(&mut editor, KeyCode::Escape)?;
    editor.doc.put(
        Kind::Solid,
        json!([[736, 256, 80], [928, 384, 96], "Flat", "Timber"]),
        true,
    )?;
    key(&mut editor, KeyCode::KeyR)?;
    assert!(editor.routes.error.is_some());
    assert!(editor.routes.plan.is_empty());
    assert_eq!(editor.button_at([655., 303.]), Some(Cmd::Locate));
    drag(&mut editor, [655., 303.], [655., 303.])?;
    assert_eq!(editor.doc.active(), Some(Id(Kind::Solid, 0)));
    assert_eq!(editor.tab, Tab::Inspect);
    editor.doc.undo(false)?;
    key(&mut editor, KeyCode::KeyR)?;
    wait(&mut editor)?;
    assert!(!editor.routes.plan.is_empty());
    Ok(())
}

#[test]
fn framing_on_the_orbit_release_frame_uses_the_final_camera_angle() -> Result<()> {
    let dir = Sandbox::new()?;
    let mut editor = climb(&dir)?;
    editor.view.fit(&editor.doc);
    let initial = editor.view.camera;
    let mut input = Input::default();
    input.inside = true;
    input.mouse = CENTER.into();
    input.key(KeyCode::AltLeft, true);
    input.button(true);
    editor.refresh(&input, Duration::ZERO)?;
    input.reset();
    input.mouse = (CENTER[0] - 40., CENTER[1] - 50.);
    input.button(false);
    input.key(KeyCode::AltLeft, false);
    input.key(KeyCode::KeyF, true);
    input.key(KeyCode::KeyF, false);
    editor.refresh(&input, Duration::ZERO)?;
    let camera = editor.view.camera;
    assert!(editor.drag.is_none());
    assert_ne!(camera.yaw, initial.yaw);
    assert_ne!(camera.pitch, initial.pitch);
    assert!(camera.zoom > initial.zoom);
    for point in editor.routes.points(&editor.doc).unwrap() {
        assert!(editor.over_world(camera.project(point)));
    }
    Ok(())
}

#[test]
fn route_replay_exposes_ground_elevation_and_timeline_steps() -> Result<()> {
    let dir = Sandbox::new()?;
    let mut editor = climb(&dir)?;
    let replay = editor.routes.replay.as_ref().unwrap();
    assert!(replay.arrived);
    assert_eq!(replay.actors[0].pos.z, 0);
    assert_eq!(replay.actors.last().unwrap().pos.z, 96);
    assert!(replay.actors.iter().any(|a| a.pos.z > 0 && a.pos.z < 96));
    let end = editor.routes.ticks();
    editor.refresh(&Input::default(), Duration::from_secs(60))?;
    assert!(!editor.running);
    assert_eq!(editor.timeline, end as f64);
    drag(&mut editor, [599., 441.], [692., 441.])?;
    assert_eq!(editor.timeline, (f64::from(end) / 2.).round());
    let saved = editor.timeline;
    key(&mut editor, KeyCode::BracketRight)?;
    assert_eq!(editor.timeline, saved + 1.);
    key(&mut editor, KeyCode::KeyJ)?;
    assert_eq!(editor.timeline, 0.);
    key(&mut editor, KeyCode::KeyK)?;
    assert!(editor.running);
    editor.route_action(Route::Follow)?;
    let zoom = editor.view.camera.zoom;
    editor.view.zoom(CENTER, -2.);
    editor.refresh(&Input::default(), Duration::from_millis(100))?;
    assert!(editor.view.camera.zoom < zoom);
    let p = editor.routes.actor(editor.timeline as u32).unwrap();
    assert!(dist(editor.view.camera.project(p.pos), CENTER) < 1.);
    editor.route_action(Route::Follow)?;
    let ends = editor.routes.ends.unwrap();
    let feet = editor.view.camera.project(ends[0].point(&editor.doc));
    let label = editor.route_label(feet);
    assert!(dist(feet, label) > 20.);
    drag(&mut editor, label, label)?;
    assert_eq!(editor.routes.ends, Some(ends));
    assert!(editor.routes.replay.is_some());
    let new_start = editor.view.camera.project(Point::new(416, 320, 0));
    drag(&mut editor, label, new_start)?;
    assert_eq!(editor.routes.ends.unwrap()[1], ends[1]);
    assert!(editor.routes.replay.is_none());
    key(&mut editor, KeyCode::Escape)?;
    assert_eq!(editor.tab, Tab::Inspect);
    assert!(!editor.running);
    Ok(())
}

pub(super) fn pane(dir: &Sandbox) -> Result<(Editor, usize, u32)> {
    let mut editor = dir.editor()?;
    let (index, part) = editor
        .doc
        .full
        .parts
        .iter()
        .enumerate()
        .find(|(_, p)| p.tag == "display pane")
        .context("pane")?;
    let c = part.center();
    let a = Point::new(c.x, c.y + 56, part.min.z);
    let b = Point::new(c.x, c.y - 56, part.min.z);
    key(&mut editor, KeyCode::KeyR)?;
    key(&mut editor, KeyCode::KeyP)?;
    editor.view.focus([c.x as f32, c.y as f32, 0.], 2.);
    let from = editor.view.camera.project(a);
    let to = editor.view.camera.project(b);
    drag(&mut editor, from, to)?;
    wait(&mut editor)?;
    editor.route_action(Route::Run)?;
    wait(&mut editor)?;
    let replay = editor.routes.replay.as_ref().unwrap();
    assert!(replay.arrived);
    let tick = replay
        .impacts
        .iter()
        .find(|(_, d)| d.broken(index))
        .context("pane broken on route")?
        .0;
    assert!(!editor
        .routes
        .frame(tick - 1)
        .unwrap()
        .destruction
        .broken(index));
    assert!(editor.routes.frame(tick).unwrap().destruction.broken(index));
    assert!(editor
        .routes
        .frame(tick + 1)
        .unwrap()
        .destruction
        .broken(index));
    Ok((editor, index, tick))
}

#[test]
fn rewinding_a_bot_that_dashes_through_a_pane_restores_intact_cover() -> Result<()> {
    let dir = Sandbox::new()?;
    let (mut editor, index, tick) = pane(&dir)?;
    assert!(tick > 0);
    key(&mut editor, KeyCode::KeyJ)?;
    assert!(!editor
        .routes
        .frame(editor.timeline as u32)
        .unwrap()
        .destruction
        .broken(index));
    let mut keyframe = |code| -> Result<_> {
        let mut input = Input::default();
        input.key(KeyCode::ShiftLeft, true);
        input.key(code, true);
        input.key(code, false);
        input.key(KeyCode::ShiftLeft, false);
        editor.refresh(&input, Duration::ZERO)?;
        assert!(!editor.running);
        Ok(editor.timeline as u32)
    };
    let dash = keyframe(KeyCode::BracketRight)?;
    assert!(dash < tick);
    assert_eq!(keyframe(KeyCode::BracketRight)?, tick);
    assert_eq!(keyframe(KeyCode::BracketLeft)?, dash);
    assert_eq!(keyframe(KeyCode::BracketLeft)?, 0);
    assert_eq!(editor.routes.event(dash), Some("Dash"));
    assert_eq!(editor.routes.event(tick), Some("Impact"));
    Ok(())
}

fn through_portal(dir: &Sandbox) -> Result<Editor> {
    let mut editor = Editor::open(&dir.0, bulanci_core::arena::map_id("retail_eight_bit")?)?;
    key(&mut editor, KeyCode::KeyR)?;
    for _ in 0..6 {
        if editor.routes.ends.unwrap()[1] == End::Marker(Id(Kind::Red, 0)) {
            break;
        }
        editor.route_action(Route::Kind(1))?;
    }
    wait(&mut editor)?;
    assert_eq!(
        editor.routes.ends.unwrap()[1],
        End::Marker(Id(Kind::Red, 0))
    );
    editor.route_action(Route::Run)?;
    wait(&mut editor)?;
    let tick = (1..=editor.routes.ticks())
        .find(|&at| editor.routes.event(at) == Some("Portal"))
        .context("portal on the path from blue to red")?;
    editor.timeline = f64::from(tick);
    editor.running = false;
    Ok(editor)
}

fn rooftops(dir: &Sandbox) -> Result<Editor> {
    use bulanci_core::arena::{
        combat::{HEIGHT, RADIUS},
        map_id,
    };
    let mut editor = Editor::open(&dir.0, map_id("rooftops")?)?;
    let solids = &editor.doc.full.solids;
    let (step, deck) = solids
        .iter()
        .find_map(|s| {
            if s.min.z != 0 || s.max.z != HEIGHT {
                return None;
            }
            solids
                .iter()
                .find(|deck| {
                    s.max.x == deck.min.x
                        && s.min.y >= deck.min.y
                        && s.max.y <= deck.max.y
                        && deck.min.z > s.max.z
                        && deck.max.z == HEIGHT * 2
                })
                .map(|deck| (s, deck))
        })
        .context("Rooftops step")?;
    let y = (step.min.y + step.max.y) / 2;
    let a = Point::new(step.min.x - 6 * RADIUS, y, 0);
    let b = Point::new(deck.min.x + 4 * RADIUS, y, deck.max.z);
    key(&mut editor, KeyCode::KeyR)?;
    key(&mut editor, KeyCode::KeyP)?;
    editor
        .view
        .focus([(a.x + b.x) as f32 * 0.5, y as f32, 0.], 1.);
    let start = editor.view.camera.project(a);
    let end = editor.view.camera.project(b);
    drag(&mut editor, start, end)?;
    wait(&mut editor)?;
    assert_eq!(editor.routes.points(&editor.doc), Some([a, b]));
    editor.route_action(Route::Run)?;
    wait(&mut editor)?;
    key(&mut editor, KeyCode::KeyP)?;
    editor.view.orbit(-0.45, -0.5);
    editor.route_action(Route::Frame)?;
    editor.running = false;
    let replay = editor.routes.replay.as_ref().unwrap();
    assert!(replay.arrived);
    assert_eq!(replay.actors.last().unwrap().pos.z, b.z);
    Ok(editor)
}

pub(super) fn render(
    draw: &mut impl FnMut(&Editor, &str) -> Result<image::RgbaImage>,
) -> Result<()> {
    use super::super::probe::Action as Probe;
    let dir = Sandbox::new()?;
    let (mut pane, index, tick) = pane(&dir)?;
    pane.running = false;
    draw(&pane, "pane-ui")?;
    pane.clean_view = true;
    let first = draw(&pane, "pane-start")?;
    pane.timeline = f64::from(tick - 1);
    let before = draw(&pane, "pane-before")?;
    pane.timeline += 1.;
    let after = draw(&pane, "pane-impact")?;
    assert!(
        before
            .pixels()
            .zip(after.pixels())
            .filter(|(a, b)| a != b)
            .count()
            > 150
    );
    pane.timeline += 2.;
    draw(&pane, "pane-crossed")?;
    pane.timeline = 0.;
    let rewind = draw(&pane, "pane-rewind")?;
    assert!(first == rewind);
    pane.clean_view = false;
    let [a, b] = pane.routes.points(&pane.doc).unwrap();
    key(&mut pane, KeyCode::KeyT)?;
    let start = pane.view.camera.project(a);
    let end = pane.view.camera.project(b);
    drag(&mut pane, start, end)?;
    assert_eq!(pane.probe.hit(0), Some(Id(Kind::Part, index)));
    draw(&pane, "pane-shot")?;
    pane.probe_action(Probe::Fire)?;
    assert!(pane.preview_inputs(0).1.broken(index));
    draw(&pane, "pane-fired")?;
    let mut tower = rooftops(&dir)?;
    let replay = tower.routes.replay.as_ref().unwrap();
    assert!(replay.distance() < super::super::routes::length(&tower.routes.plan));
    let mut launches = Vec::new();
    for (i, pair) in replay.actors.windows(2).enumerate() {
        if !pair[0].motion.airborne() && pair[1].motion.airborne() {
            launches.push(i + 1);
        }
    }
    assert_eq!(launches.len(), 2);
    let apex = replay
        .actors
        .iter()
        .enumerate()
        .max_by_key(|(_, p)| p.pos.z)
        .unwrap()
        .0;
    for (i, name) in [
        (0, "tower-start"),
        (launches[0], "tower-jump"),
        (launches[1] - 1, "tower-step"),
        (apex, "tower-airborne"),
        (tower.routes.ticks() as usize, "tower-landed"),
    ] {
        tower.timeline = i as f64;
        draw(&tower, name)?;
    }
    let mut graveyard = Editor::open(&dir.0, bulanci_core::arena::map_id("retail_exitus")?)?;
    key(&mut graveyard, KeyCode::KeyR)?;
    wait(&mut graveyard)?;
    graveyard.route_action(Route::Run)?;
    wait(&mut graveyard)?;
    let tick = (bulanci_core::arena::HZ / 2).min(graveyard.routes.ticks());
    let frame = graveyard.routes.frame(tick).unwrap();
    let position = frame.interactions.patrols[0].pos;
    assert!(graveyard
        .routes
        .frame(0)
        .unwrap()
        .interactions
        .patrols
        .is_empty());
    graveyard.view.focus(
        [position.x as f32, position.y as f32, position.z as f32],
        2.,
    );
    graveyard.clean_view = true;
    graveyard.running = false;
    graveyard.timeline = f64::from(tick);
    let with = draw(&graveyard, "route-patrol")?;
    let updates = std::mem::take(&mut graveyard.routes.replay.as_mut().unwrap().interactions);
    let without = draw(&graveyard, "route-no-patrol")?;
    assert!(
        with.pixels()
            .zip(without.pixels())
            .filter(|(a, b)| a != b)
            .count()
            > 350
    );
    graveyard.routes.replay.as_mut().unwrap().interactions = updates;
    let restored = draw(&graveyard, "route-patrol-restored")?;
    assert!(with == restored);
    let mut hub = through_portal(&dir)?;
    draw(&hub, "route-portal-exit")?;
    key(&mut hub, KeyCode::BracketLeft)?;
    draw(&hub, "route-portal-entry")?;
    Ok(())
}
