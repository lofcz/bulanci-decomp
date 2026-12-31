use super::{vector, Camera, Combat, Frame, Gallery, Phase, Scene};
use crate::competition::{effects::Effects, studio::Cast};
use bulanci_core::arena::{destruction, map_id, Actor, Command, Event, Point, SOLO};

fn attached(scene: &Scene, painted: usize) -> bool {
    let [x, y] = scene.camera.project(scene.flashes[0].pos);
    scene.sprites[..painted].iter().any(|sprite| {
        let u = (x - sprite.screen.x) / sprite.screen.width;
        let v = (y - sprite.screen.y) / sprite.screen.height;
        if !(0.0..=1.0).contains(&u) || !(0.0..=1.0).contains(&v) {
            return false;
        }
        let origin = sprite.source;
        let col = (origin.x + origin.width * u) as i32;
        let row = (origin.y + origin.height * v) as i32;
        let w = sprite.base.width() as i32;
        (row - 1..=row + 1).any(|j| {
            (col - 1..=col + 1).any(|i| {
                sprite
                    .base
                    .rgba()
                    .get(((j * w + i) * 4 + 3) as usize)
                    .is_some_and(|&a| a > 127)
            })
        })
    })
}

#[test]
#[ignore = "requires a wgpu adapter"]
fn a_flank_keeps_the_hatch_clear_in_the_live_frame() -> anyhow::Result<()> {
    let mut gallery = Gallery::new()?;
    let cast = Cast::load()?;
    let map = bulanci_core::arena::map::Map::get(map_id("retail_eight_bit")?);
    let guard = &map.interactions.sentries[0];
    let camera = Camera {
        center: vector(guard.lanes[0].muzzle),
        zoom: 1.75,
        ..Camera::default()
    };
    let mut run = |flank: Option<Point>, label: &str| -> anyhow::Result<image::RgbaImage> {
        let mut frame = Frame {
            tick: guard.interval,
            phase: Phase::Live,
            map: map.id,
            destruction: destruction::State::preview(
                map,
                guard.shield.into_iter().map(|id| (id, u16::MAX)),
            ),
            ..Frame::default()
        };
        let target = guard.lanes[0].muzzle + Point::new(159, 0, -guard.lanes[0].muzzle.z);
        for pos in std::iter::once(target).chain(flank) {
            assert!(frame.terrain().fits(pos));
            let mut player = Actor {
                id: frame.players.len() as u8,
                connected: true,
                visible: true,
                team: SOLO,
                ..Actor::default()
            };
            player.spawn(pos, 0);
            frame.players.push(player);
        }
        let mut combat = Combat::default();
        combat.step(&mut frame, &[Command::default(); 2]);
        frame.players.truncate(1);
        for _ in 0..guard.windup {
            frame.events.clear();
            frame.tick += 1;
            combat.step(&mut frame, &[Command::default()]);
        }
        let shot = frame.events.iter().any(|e| matches!(e, Event::Shot { .. }));
        assert_eq!(shot, flank.is_none());
        let mut fx = Effects::new()?;
        fx.observe(&frame);
        let mut scene = Scene::new(camera, &frame);
        cast.scene(&mut scene, camera, &frame, None);
        fx.scene(&mut scene, &frame, camera, &cast);
        let image = gallery.draw(scene)?;
        if let Some(dir) = &gallery.capture {
            image.save(dir.join(format!("held-{label}.png")))?;
        }
        Ok(image)
    };
    let clear = run(None, "clear")?;
    let rear = run(Some(Point::new(495, 82, 0)), "rear")?;
    let side = run(Some(Point::new(495, 531, 0)), "crossfire")?;
    let hatch = run(Some(Point::new(454, 265, 0)), "hatch")?;
    assert!(rear == side && rear == hatch);
    let changed = rear
        .pixels()
        .zip(clear.pixels())
        .filter(|(a, b)| a != b)
        .count();
    assert!(
        changed > 800,
        "the active sentry only changed {changed} pixels"
    );
    Ok(())
}

fn draw_shot(
    gallery: &mut Gallery,
    frame: &Frame,
    fx: &Effects,
    cast: &Cast,
    camera: Camera,
) -> anyhow::Result<image::RgbaImage> {
    let mut scene = Scene::new(camera, frame);
    assert!(scene.streaks.is_empty());
    let plain = gallery.draw(Scene::new(camera, frame))?;
    let painted = scene.sprites.len();
    fx.scene(&mut scene, frame, camera, cast);
    assert!(
        attached(&scene, painted),
        "muzzle flash detached on {} at {}°",
        frame.map,
        camera.yaw.to_degrees()
    );
    let [x, y] = camera.project(scene.flashes[0].pos).map(|p| p as i32);
    let rendered = gallery.draw(scene)?;
    let mut hot = 0;
    for row in (y - 24).max(0)..(y + 24).min(rendered.height() as i32) {
        for col in (x - 24).max(0)..(x + 24).min(rendered.width() as i32) {
            let pixel = |im: &image::RgbaImage| im.get_pixel(col as u32, row as u32)[0];
            hot += usize::from(pixel(&rendered).saturating_sub(pixel(&plain)) > 32);
        }
    }
    assert!(
        hot > 20,
        "dim muzzle flash on {} at {}° with {hot} pixels",
        frame.map,
        camera.yaw.to_degrees()
    );
    Ok(rendered)
}

#[test]
#[ignore = "requires a wgpu adapter"]
fn every_sentry_shows_its_aim_before_firing_and_clears_the_glint() -> anyhow::Result<()> {
    let mut gallery = Gallery::new()?;
    let cast = Cast::load()?;
    for slug in ["retail_eight_bit", "retail_bedtime_story"] {
        let map = bulanci_core::arena::map::Map::get(map_id(slug)?);
        for (index, sentry) in map.interactions.sentries.iter().enumerate() {
            for (direction, lane) in sentry.lanes.iter().enumerate() {
                let mut actor = Actor {
                    connected: true,
                    visible: true,
                    team: SOLO,
                    ..Actor::default()
                };
                let pos = Point::new(
                    lane.muzzle.x + 159 * lane.facing.x,
                    lane.muzzle.y + 159 * lane.facing.y,
                    0,
                );
                actor.spawn(pos, 0);
                let mut frame = Frame {
                    map: map.id,
                    tick: sentry.interval,
                    phase: Phase::Live,
                    players: vec![actor],
                    destruction: destruction::State::preview(
                        map,
                        sentry.shield.into_iter().map(|id| (id, u16::MAX)),
                    ),
                    ..Frame::default()
                };
                assert!(frame.terrain().fits(pos));
                let mut combat = Combat::default();
                combat.step(&mut frame, &[Command::default()]);
                let watch = frame
                    .interactions
                    .watches
                    .iter()
                    .find(|w| usize::from(w.index) == index)
                    .expect("lane did not awaken");
                assert_eq!(usize::from(watch.lane), direction);
                let (_, range) = watch.warning(map, &frame.destruction).unwrap();
                let center = vector(lane.muzzle);
                let camera = Camera {
                    center,
                    zoom: 1.75,
                    ..Camera::default()
                };
                let mut windup = None;
                while frame.tick < range.end {
                    frame.tick += 1;
                    frame.events.clear();
                    combat.step(&mut frame, &[Command::default()]);
                    if frame.tick + 1 == range.end {
                        windup = Some(frame.clone());
                    }
                }
                assert!(frame
                    .events
                    .iter()
                    .any(|e| matches!(e, Event::Shot {from,weapon,..}
                        if *from == lane.muzzle && *weapon == sentry.weapon
                    )));
                let mut fx = Effects::new()?;
                fx.observe(&frame);
                let shot = draw_shot(&mut gallery, &frame, &fx, &cast, camera)?;
                let charged = windup.unwrap();
                let mut control = Scene::new(camera, &charged);
                let center = map.parts[usize::from(sentry.body)].center();
                let height = |view: &Scene| {
                    let [_, body] = view.camera.project(center);
                    let [_, tip] = view.camera.project(view.flashes[0].pos);
                    body - tip
                };
                let clearance = height(&control);
                assert!(
                    attached(&control, control.sprites.len()),
                    "{slug}/{direction} detached"
                );
                control.streaks.clear();
                control.flashes.clear();
                let without = gallery.draw(control)?;
                let lit = gallery.draw(Scene::new(camera, &charged))?;
                let count = without
                    .pixels()
                    .zip(lit.pixels())
                    .filter(|(a, b)| a != b)
                    .count();
                assert!(count > 90, "{slug}/{direction} changed {count} pixels");
                let edited = gallery.draw(Scene::preview_state(
                    camera,
                    charged.level(),
                    1,
                    charged.tick,
                    &charged.interactions,
                    &charged.destruction,
                ))?;
                assert!(lit == edited, "{slug}/{direction} windup diverged");
                if let Some(dir) = &gallery.capture {
                    let prefix = format!("{slug}-{direction}");
                    lit.save(dir.join(format!("{prefix}-windup.png")))?;
                    shot.save(dir.join(format!("{prefix}-shot.png")))?;
                }
                for yaw in [45_f32, 180.] {
                    let turn = Camera {
                        yaw: yaw.to_radians(),
                        ..camera
                    };
                    let mut view = Scene::new(turn, &charged);
                    assert!(
                        (height(&view) - clearance).abs() < 2.5,
                        "{slug}/{direction} lifted away from its cover at {yaw} degrees"
                    );
                    assert!(
                        attached(&view, view.sprites.len()),
                        "{slug}/{direction} detached at {yaw}"
                    );
                    view.flashes.clear();
                    view.streaks.clear();
                    let control = gallery.draw(view)?;
                    let lit = gallery.draw(Scene::new(turn, &charged))?;
                    let count = lit
                        .pixels()
                        .zip(control.pixels())
                        .filter(|(a, b)| a != b)
                        .count();
                    assert!(
                        count > 40,
                        "{slug}/{direction} at {yaw} changed {count} pixels"
                    );
                    let shot = draw_shot(&mut gallery, &frame, &fx, &cast, turn)?;
                    if let Some(dir) = &gallery.capture {
                        lit.save(dir.join(format!("{slug}-{direction}-yaw{yaw}.png")))?;
                        shot.save(dir.join(format!("{slug}-{direction}-shot{yaw}.png")))?;
                    }
                }
            }
        }
    }
    Ok(())
}
