use super::super::studio::Cast;
use super::*;
use crate::gpu::Renderer;
use bulanci_core::arena::{Actor, Command, Event, Smoke, SOLO};
use image::RgbaImage;

#[path = "collapse.rs"]
mod collapse;
#[path = "push.rs"]
mod push;

fn match_at(players: &[Point]) -> Frame {
    let players = players
        .iter()
        .enumerate()
        .map(|(i, &pos)| {
            let mut actor = Actor {
                id: i as u8,
                team: SOLO,
                connected: true,
                ..Actor::default()
            };
            actor.spawn(pos, 0);
            actor
        })
        .collect();
    Frame {
        players,
        ..Frame::default()
    }
}

fn ticks(combat: &mut combat::Combat, fx: &mut Effects, frame: &mut Frame, command: Command) {
    frame.tick += 1;
    frame.events.clear();
    combat.step(frame, &[command]);
    fx.observe(frame);
}

#[test]
#[ignore = "requires a wgpu adapter and the supplied executable in orig"]
fn teleport_entry_and_exit_render_all_six_frames_then_clear_on_both_timelines() -> Result<()> {
    use super::portal::{FRAMES, FRAME_MS, TICKS};
    let assets = RetailAssets::load(
        &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../orig/bulanci.exe"),
    )?;
    let map = bulanci_core::arena::map_id("retail_eight_bit").unwrap();
    let entrance = &bulanci_core::arena::map::Map::get(map).interactions.portals[0];
    let start = Point {
        z: entrance.max.z + 1,
        ..entrance.landing
    };
    let mut frame = match_at(&[start]);
    frame.map = map;
    frame.phase = Phase::Live;
    frame.players[0].velocity.z = -4 * combat::SUBPIXEL;
    let mut preview = Preview::new(start, 3.8)?;
    ticks(
        &mut combat::Combat::default(),
        &mut preview.fx,
        &mut frame,
        Command::default(),
    );
    let [Event::Portal { pos: entry }, Event::Portal { pos: exit }] = frame.events[..] else {
        panic!("no crossing {:?}", frame.events)
    };
    let tick = frame.tick;
    assert_ne!(entry, exit);
    preview.fx.attach(&assets);
    assert!(preview.fx.portal.iter().all(Option::is_some));
    for (name, point) in [("entry", entry), ("exit", exit)] {
        preview.camera.center = center(point + Point::new(0, 0, combat::HEIGHT / 2));
        frame.tick = tick + TICKS;
        let done = preview.draw(&frame, None, &format!("portal-{name}-done"))?;
        assert_eq!(preview.fx.history.active(&frame).count(), 0);
        let mut visible = 0;
        let mut moments = vec![];
        for i in 0..FRAMES {
            frame.tick = tick + (i as u32 * FRAME_MS * HZ).div_ceil(1000);
            let live = preview.draw(&frame, None, &format!("portal-{name}-{i}"))?;
            let art = std::mem::take(&mut preview.fx.portal);
            let fallback = preview.draw(&frame, None, &format!("warp-{name}-{i}"))?;
            preview.fx.portal = art;
            assert!(
                difference(&done, &fallback) > 25,
                "fallback {name} frame {i}"
            );
            assert!(difference(&live, &fallback) > 25, "{name} frame {i}");
            if difference(&live, &done) > 25 {
                visible += 1;
            }
            moments.push((frame.tick, live));
        }
        assert!(visible >= FRAMES - 1);
        for (now, sample) in moments.into_iter().rev() {
            frame.tick = now;
            assert_eq!(difference(&sample, &preview.draw(&frame, None, "")?), 0);
        }
    }
    Ok(())
}

#[test]
fn observed_effects_are_single_shots_with_bounded_replay_history() {
    let mut history = History::default();
    let mut frame = Frame::default();
    frame.events.push(Event::Light { index: 0 });
    history.observe(&frame);
    history.observe(&frame);
    let first = frame.clone();
    assert_eq!(history.active(&first).count(), 1);
    frame.tick = 5;
    history.observe(&frame);
    assert_eq!(history.active(&first).count(), 1);
    assert_eq!(history.active(&frame).count(), 2);
    frame.round += 1;
    frame.tick += 1;
    history.observe(&frame);
    assert_eq!(history.active(&frame).count(), 1);
    frame.tick += 41 * HZ;
    history.observe(&frame);
    assert_eq!(history.active(&first).count(), 0);
    history.observe(&first);
    assert_eq!(history.active(&first).count(), 1);
}

struct Preview {
    renderer: Renderer,
    cast: Cast,
    fx: Effects,
    camera: Camera,
}

impl Preview {
    fn new(pos: Point, zoom: f32) -> Result<Self> {
        Ok(Self {
            renderer: futures_lite::future::block_on(Renderer::new(None))?,
            cast: Cast::load()?,
            fx: Effects::new()?,
            camera: Camera {
                center: center(pos),
                zoom,
                ..Camera::default()
            },
        })
    }

    fn delayed_break(&mut self, before: &Frame, after: &Frame, name: &str) -> Result<()> {
        use bulanci_core::arena::net::interpolate;

        let mut sample = after.clone();
        sample.events.retain(|event| {
            matches!(event, Event::Light { .. })
                || matches!(event, Event::Impact(hit) if hit.broken)
        });
        let mut draw = sample.clone();
        interpolate(&mut draw, before, &sample, 0.5, None);
        let playback = std::mem::replace(&mut self.fx, Effects::new()?);
        let intact = self.draw(&draw, None, "")?;
        let bare = self.draw(&sample, None, "")?;
        self.fx.observe(&sample);
        let waiting = self.draw(&draw, None, &format!("{name}_waiting"))?;
        assert_eq!(difference(&intact, &waiting), 0, "eager {name} particles");
        interpolate(&mut draw, before, &sample, 1., None);
        let now = self.draw(&draw, None, &format!("{name}_arrival"))?;
        assert!(difference(&bare, &now) > 40, "missing {name} particles");
        self.fx = playback;
        Ok(())
    }

    fn draw(&mut self, frame: &Frame, local: Option<u8>, name: &str) -> Result<RgbaImage> {
        let mut scene = Scene::new(self.camera, frame);
        self.cast.scene(&mut scene, self.camera, frame, None);
        self.fx.scene(&mut scene, frame, self.camera, &self.cast);
        let mut canvas = Canvas::new();
        canvas.world = Some(scene);
        self.fx.overlay(&mut canvas, frame, self.camera, local);
        self.renderer.draw(&canvas)?;
        let image = self.renderer.capture()?;
        if !name.is_empty() {
            if let Some(dir) = std::env::var_os("BULANCI_EFFECTS_CAPTURE_DIR") {
                image.save(std::path::PathBuf::from(dir).join(format!("{name}.png")))?;
            }
        }
        Ok(image)
    }
}

fn difference(a: &RgbaImage, b: &RgbaImage) -> usize {
    a.pixels()
        .zip(b.pixels())
        .filter(|(l, r)| l.0.iter().zip(r.0).any(|(&u, v)| u.abs_diff(v) > 16))
        .count()
}

#[test]
#[ignore = "requires a wgpu adapter"]
fn smoke_hides_actors_at_depth_and_flash_only_whitens_the_players_view() -> Result<()> {
    let foot = Point::new(415, 394, 0);
    let mut frame = match_at(&[foot]);
    let mut preview = Preview::new(foot, 1.9)?;
    let clear = preview.draw(&frame, None, "clear")?;
    let cloud = Smoke {
        pos: foot + Point::new(0, 0, 1),
        expires: combat::SMOKE_TICKS,
    };
    frame.smokes.push(cloud);
    frame.tick = 2 * HZ;
    let smoked = preview.draw(&frame, None, "smoked")?;
    let marked = preview.draw(&frame, Some(0), "footing")?;
    let marker = difference(&smoked, &marked);
    assert!((20..225).contains(&marker), "{marker} locator pixels");
    for (x, y, pixel) in marked.enumerate_pixels() {
        if !(380..420).contains(&x) || !(300..316).contains(&y) {
            assert_eq!(pixel, smoked.get_pixel(x, y));
        }
    }
    frame.players[0].visible = false;
    let cloud_alone = preview.draw(&frame, None, "")?;
    assert!(difference(&clear, &smoked) > 10_000);
    let leaked = difference(&smoked, &cloud_alone);
    assert!(leaked < 20, "{leaked} pixels showed through the smoke");
    frame.players[0].visible = true;
    let deck = Point::new(1024, 768, 96);
    let mut above = match_at(&[deck]);
    above.tick = frame.tick;
    let camera = preview.camera;
    preview.camera.center = center(deck);
    preview.camera.pitch = std::f32::consts::FRAC_PI_2;
    let upper = preview.draw(&above, None, "")?;
    above.smokes.push(Smoke {
        pos: Point { z: 1, ..deck },
        ..cloud
    });
    let under = preview.draw(&above, None, "underpass")?;
    assert_eq!(difference(&under, &preview.draw(&above, Some(0), "")?), 0);
    for y in 230..350 {
        for x in 353..447 {
            assert_eq!(upper.get_pixel(x, y), under.get_pixel(x, y));
        }
    }
    preview.camera = camera;
    frame.tick = cloud.expires;
    assert_eq!(difference(&clear, &preview.draw(&frame, None, "")?), 0);
    frame.players[0].flash_until = frame.tick + combat::FLASH_TICKS;
    let flash = preview.draw(&frame, Some(0), "blind")?;
    let observer = preview.draw(&frame, None, "")?;
    assert_eq!(difference(&clear, &observer), 0);
    assert!(difference(&clear, &flash) > 400_000);
    frame.tick = frame.players[0].flash_until;
    assert_eq!(difference(&clear, &preview.draw(&frame, Some(0), "")?), 0);
    Ok(())
}

fn changed_behind_cover(clear: &RgbaImage, burst: &RgbaImage) -> usize {
    (260..334)
        .flat_map(|y| (360..440).map(move |x| (x, y)))
        .filter(|&(x, y)| clear.get_pixel(x, y) != burst.get_pixel(x, y))
        .count()
}

#[test]
#[ignore = "requires a wgpu adapter"]
fn smoke_stays_on_its_side_of_cover_when_the_observer_turns() -> Result<()> {
    let actor = Point::new(376, 98, 0);
    let pos = Point::new(376, 170, 1);
    let mut preview = Preview::new(actor, 2.)?;
    for (yaw, pitch) in [(0_f32, 90_f32), (90., 43.), (-90., 56.)] {
        let mut frame = match_at(&[actor]);
        frame.tick = 2 * HZ;
        preview.camera.yaw = yaw.to_radians();
        preview.camera.pitch = pitch.to_radians();
        let clear = preview.draw(&frame, None, &format!("wall-{yaw}-clear"))?;
        frame.smokes.push(Smoke {
            pos,
            expires: combat::SMOKE_TICKS,
        });
        let smoked = preview.draw(&frame, None, &format!("wall-{yaw}-smoke"))?;
        assert!(difference(&clear, &smoked) > 5000);
        let leaked = changed_behind_cover(&clear, &smoked);
        assert_eq!(leaked, 0, "smoke visible through a wall at {yaw}°");
    }
    Ok(())
}

#[test]
#[ignore = "requires a wgpu adapter"]
fn detonation_halos_and_ground_effects_stop_at_the_wall() -> Result<()> {
    let actor = Point::new(376, 98, 0);
    let pos = Point::new(376, 164, 1);
    let mut preview = Preview::new(actor, 2.)?;
    preview.camera.pitch = std::f32::consts::FRAC_PI_2;
    for (weapon, age) in [(Weapon::Flash, 1), (Weapon::Explosive, 6)] {
        let mut frame = match_at(&[actor]);
        preview.fx.reset();
        frame.tick = 2 * HZ;
        let clear = preview.draw(&frame, None, "")?;
        frame.tick += 1;
        frame.events.push(Event::Blast { weapon, pos });
        preview.fx.observe(&frame);
        frame.tick += age;
        let burst = preview.draw(&frame, None, &format!("wall-{weapon:?}"))?;
        assert!(difference(&clear, &burst) > 1500);
        let leaked = changed_behind_cover(&clear, &burst);
        assert_eq!(leaked, 0, "{weapon:?} visible through a wall");
    }
    Ok(())
}

#[test]
#[ignore = "requires a wgpu adapter"]
fn sniper_replays_the_same_tracer_and_feathers_after_the_scene_has_moved_on() -> Result<()> {
    let center = Point::new(1024, 768, 96);
    let mut frame = match_at(&[
        center - Point::new(105, 0, 0),
        center + Point::new(105, 0, 0),
    ]);
    let mut preview = Preview::new(center, 2.4)?;
    let mut combat = combat::Combat::default();
    let aim = combat::aim_at(&frame.players[1]);
    let shot = Command {
        weapon: Some(Weapon::Sniper),
        fire: true,
        aim,
        ..Command::default()
    };
    ticks(&mut combat, &mut preview.fx, &mut frame, shot);
    assert!(!frame.players[1].alive());
    ticks(&mut combat, &mut preview.fx, &mut frame, Command::default());
    let highlighted = frame.clone();
    let shot = preview.draw(&highlighted, None, "tracer")?;
    let dying = preview.draw(&highlighted, Some(1), "death")?;
    assert!(difference(&dying, &shot) > 20_000);
    for _ in 0..15 {
        ticks(&mut combat, &mut preview.fx, &mut frame, Command::default());
    }
    let feathers = preview.draw(&frame, None, "fray")?;
    for _ in 0..90 {
        ticks(&mut combat, &mut preview.fx, &mut frame, Command::default());
    }
    let later = preview.draw(&frame, None, "rest")?;
    assert!(difference(&shot, &later) > 800);
    let scattered = difference(&feathers, &later);
    assert!(scattered > 200, "only {scattered} feather pixels");
    assert_eq!(difference(&shot, &preview.draw(&highlighted, None, "")?), 0);
    Ok(())
}

#[test]
#[ignore = "requires a wgpu adapter"]
fn explosive_and_broken_lamp_light_and_fade_in_the_final_target() -> Result<()> {
    let mut preview = Preview::new(Point::default(), 2.3)?;
    let mut frame = Frame::default();
    let lamp = frame.map().lights[0].pos;
    preview.camera.center = center(lamp);
    let lit = frame.clone();
    frame.tick += 4;
    frame.broken_lights = 1;
    let dark = preview.draw(&frame, None, "")?;
    frame.events.push(Event::Light { index: 0 });
    preview.delayed_break(&lit, &frame, "lamp")?;
    preview.fx.observe(&frame);
    frame.tick += 4;
    let sparks = preview.draw(&frame, None, "shatter")?;
    assert!(difference(&dark, &sparks) > 200);
    frame.tick += HZ;
    assert_eq!(difference(&dark, &preview.draw(&frame, None, "")?), 0);
    frame.events.clear();
    let pos = Point::new(400, 295, 4);
    preview.camera.center = center(pos);
    frame.events.push(Event::Blast {
        weapon: Weapon::Explosive,
        pos,
    });
    preview.fx.observe(&frame);
    frame.tick += 6;
    let blast = preview.draw(&frame, None, "blast")?;
    let retail = RetailAssets::game_file(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .as_path(),
    );
    if retail.exists() {
        preview.fx.attach(&RetailAssets::load(&retail)?);
        assert!(preview.fx.flames.len() > 6 && !preview.fx.fray.is_empty());
        assert!(difference(&blast, &preview.draw(&frame, None, "retail_blast")?) > 400);
        let mut dying = match_at(&[pos]);
        dying.players[0].hp = 0;
        dying.tick = frame.tick;
        dying.events.push(Event::Kill {
            killer: 0,
            victim: 0,
            weapon: Weapon::Explosive,
        });
        dying.round = 1;
        let quiet = preview.draw(&dying, None, "")?;
        preview.fx.observe(&dying);
        assert!(difference(&quiet, &preview.draw(&dying, None, "retail_fray")?) > 400);
    }
    frame.tick += 2 * HZ;
    assert!(difference(&blast, &preview.draw(&frame, None, "")?) > 4_000);
    Ok(())
}

#[test]
#[ignore = "requires a wgpu adapter"]
fn payloads_appear_over_their_shadows_and_a_dash_leaves_short_ghosts() -> Result<()> {
    let center = Point::new(1024, 768, 96);
    let mut preview = Preview::new(center, 3.8)?;
    let mut frame = Frame::default();
    let empty = preview.draw(&frame, None, "")?;
    let payloads = [
        Weapon::Mine,
        Weapon::Explosive,
        Weapon::Smoke,
        Weapon::Flash,
        Weapon::Rocket,
    ];
    for (i, weapon) in payloads.into_iter().enumerate() {
        frame.ordnance.push(Projectile {
            id: i as u32,
            weapon,
            expires: HZ * 90,
            pos: center
                + Point::new(
                    (i as i32 - 2) * 38,
                    0,
                    if weapon == Weapon::Mine { 1 } else { 20 },
                ),
            velocity: Point::new(5 * combat::SUBPIXEL, 0, 0),
            ..Projectile::default()
        });
    }
    let payloads = preview.draw(&frame, None, "payloads")?;
    for (i, projectile) in frame.ordnance.iter().enumerate() {
        let [x, y] = preview.camera.project(projectile.pos);
        let mut pixels = 0;
        for row in (y as u32 - 35)..(y as u32 + 15) {
            for col in (x as u32 - 28)..(x as u32 + 28) {
                if empty.get_pixel(col, row) != payloads.get_pixel(col, row) {
                    pixels += 1;
                }
            }
        }
        assert!(pixels > 180, "payload {i} covered {pixels} pixels");
    }
    frame.ordnance.truncate(1);
    let safe = preview.draw(&frame, None, "")?;
    frame.tick = combat::MINE_ARM_TICKS;
    let live = preview.draw(&frame, None, "live")?;
    assert!(difference(&safe, &live) > 30);
    let mut frame = match_at(&[center - Point::new(60, 0, 0)]);
    let mut combat = combat::Combat::default();
    let run = Command {
        mx: 1,
        dash: true,
        aim: center + Point::new(150, 0, 16),
        ..Command::default()
    };
    for _ in 0..combat::dash_ticks() {
        ticks(&mut combat, &mut preview.fx, &mut frame, run);
    }
    let dash = preview.draw(&frame, None, "dash")?;
    frame.tick += 13;
    let still = preview.draw(&frame, None, "")?;
    assert!(difference(&dash, &still) > 900);
    Ok(())
}

#[test]
#[ignore = "requires a wgpu adapter"]
fn planted_alarm_flashes_red_in_sync_with_the_fuse() -> Result<()> {
    use bulanci_core::arena::{rules::BOMB_TIMER, Mode};
    let mut frame = Frame {
        mode: Mode::Competitive,
        phase: Phase::Live,
        ..Frame::default()
    };
    let pos = frame.map().sites[0];
    frame.objectives.bomb.pos = pos;
    frame.objectives.bomb.site = Some(0);
    frame.objectives.bomb.explodes_at = BOMB_TIMER;
    let mut preview = Preview::new(pos, 2.4)?;
    frame.tick = HZ - 1;
    let dark = preview.draw(&frame, None, "charge_dim")?;
    frame.tick = HZ;
    let lit = preview.draw(&frame, None, "charge_pulse")?;
    let red = lit
        .pixels()
        .zip(dark.pixels())
        .filter(|(l, d)| l[0] > d[0].saturating_add(24))
        .count();
    assert!(red > 200, "the alarm lit only {red} pixels");
    frame.phase = Phase::RoundOver;
    assert!(!charge_lit(&frame));
    frame.phase = Phase::Live;
    frame.tick += PULSE_TICKS;
    assert!(!charge_lit(&frame));
    Ok(())
}

#[test]
fn point_blank_shots_leave_sparks_on_the_shooters_side_of_cover() {
    let mut frame = match_at(&[Point::new(179, 260, 0)]);
    let aim = Point::new(354, 260, 16);
    let mut combat = combat::Combat::default();
    let command = Command {
        aim,
        fire: true,
        ..Command::default()
    };
    frame.tick += 1;
    combat.step(&mut frame, &[command]);
    let mut effects = History::default();
    effects.observe(&frame);
    if !frame.ordnance.is_empty() {
        frame.tick += 1;
        frame.events.clear();
        combat.step(&mut frame, &[Command::default()]);
        effects.observe(&frame);
    }
    assert!(frame.ordnance.is_empty());
    let marks = effects.active(&frame).map(|(m, _)| m).collect::<Vec<_>>();
    assert!(marks
        .iter()
        .any(|m| matches!(m.cue, Cue::Impact(hit) if hit.normal.x < 0 && hit.energy==34)));
    assert!(marks.iter().any(|m| matches!(m.cue, Cue::Fired(..))));
    assert!(marks.iter().all(|m| m.pos.x < 192));
}

#[test]
#[ignore = "requires a wgpu adapter"]
fn breaking_a_pane_leaves_lit_shards_and_replays_the_same_frame() -> Result<()> {
    use bulanci_core::arena::map::Material;
    let map = bulanci_core::arena::map::Map::get(0);
    let (index, pane) = map
        .parts
        .iter()
        .enumerate()
        .find(|(_, p)| p.material == Material::Glass && p.tag == "display pane")
        .unwrap();
    let center = pane.center();
    let feet = Point {
        z: pane.min.z,
        ..center
    };
    let mut frame = match_at(&[feet + Point::new(0, 56, 0), feet - Point::new(0, 56, 0)]);
    let mut preview = Preview::new(center, 2.7)?;
    let mut combat = combat::Combat::default();
    let intact = frame.clone();
    let before = preview.draw(&frame, None, "display_case")?;
    let shot = Command {
        aim: combat::aim_at(&frame.players[1]),
        fire: true,
        ..Default::default()
    };
    ticks(&mut combat, &mut preview.fx, &mut frame, shot);
    while !frame.destruction.broken(index) && frame.tick < HZ {
        ticks(&mut combat, &mut preview.fx, &mut frame, Command::default());
    }
    assert!(frame.destruction.broken(index));
    let broken = frame.clone();
    preview.delayed_break(&intact, &broken, "glass")?;
    for _ in 0..8 {
        ticks(&mut combat, &mut preview.fx, &mut frame, Command::default());
    }
    let record = frame.clone();
    let shard_count = preview.fx.history.fragments(&record).len();
    assert!(shard_count >= 2);
    let action = preview.draw(&record, None, "display_shards")?;
    let fx = std::mem::replace(&mut preview.fx, Effects::new()?);
    let bare = preview.draw(&record, None, "display_breach")?;
    preview.fx = fx;
    assert!(difference(&before, &bare) > 250);
    assert!(difference(&bare, &action) > 80);
    for _ in 0..HZ / 2 {
        ticks(&mut combat, &mut preview.fx, &mut frame, Command::default());
    }
    let fallen = preview.draw(&frame, None, "display_fallen")?;
    assert!(difference(&action, &fallen) > 180);
    let replay = preview.draw(&record, None, "")?;
    assert_eq!(difference(&replay, &action), 0);
    preview.fx.observe(&broken);
    assert_eq!(preview.fx.history.fragments(&broken).len(), shard_count);
    Ok(())
}

#[test]
#[ignore = "requires a wgpu adapter"]
fn recoil_and_landing_recover_while_the_muzzle_flash_stays_at_the_barrel() -> Result<()> {
    let foot = Point::new(1024, 768, 96);
    let mut preview = Preview::new(foot, 3.)?;
    for (i, weapon) in [
        Weapon::Pistol,
        Weapon::MachineGun,
        Weapon::Shotgun,
        Weapon::Sniper,
        Weapon::Rocket,
    ]
    .into_iter()
    .enumerate()
    {
        let mut frame = match_at(&[foot]);
        let mut combat = combat::Combat::default();
        preview.fx.reset();
        let direction = if i % 2 == 0 { 1 } else { -1 };
        frame.tick = 1;
        combat.step(
            &mut frame,
            &[Command {
                weapon: Some(weapon),
                fire: true,
                aim: foot + Point::new(130 * direction, 0, 16),
                ..Default::default()
            }],
        );
        let mut neutral = frame.clone();
        neutral.ordnance.clear();
        neutral.players[0].motion = Default::default();
        let rest = preview.draw(&neutral, None, "")?;
        let recoil = preview.draw(&frame, None, &format!("kick_{weapon:?}"))?;
        let mut unloaded = frame.clone();
        unloaded.ordnance.clear();
        assert_eq!(
            difference(&recoil, &preview.draw(&unloaded, None, "")?),
            0,
            "{weapon:?} round showed through the barrel"
        );
        let movement = difference(&rest, &recoil);
        assert!(
            movement > 340,
            "{weapon:?} displaced only {movement} pixels"
        );
        preview.fx.observe(&frame);
        let fired = preview.draw(&frame, None, &format!("shot_{weapon:?}"))?;
        let barrel = preview.cast.barrel(weapon).round() as i32;
        let [x, y] = preview
            .camera
            .project(foot + Point::new(barrel * direction, 0, 16));
        let hot = (y as u32 - 14..y as u32 + 14)
            .flat_map(|j| (x as u32 - 14..x as u32 + 14).map(move |k| (k, j)))
            .filter(|&(x, y)| {
                let [r, g, b, _] = fired.get_pixel(x, y).0;
                r.max(b) > 214 && g > 167 && fired.get_pixel(x, y) != recoil.get_pixel(x, y)
            })
            .count();
        assert!(hot > 24, "{weapon:?} lit only {hot} pixels at the barrel");
        if weapon != Weapon::Sniper {
            for _ in 0..5 {
                ticks(&mut combat, &mut preview.fx, &mut frame, Command::default());
            }
            let flight = preview.draw(&frame, None, &format!("flight_{weapon:?}"))?;
            frame.ordnance.clear();
            assert!(
                difference(&flight, &preview.draw(&frame, None, "")?) > 16,
                "{weapon:?} round missing after leaving barrel"
            );
        }
        frame.tick += HZ;
        neutral.tick = frame.tick;
        assert_eq!(
            difference(
                &preview.draw(&neutral, None, "")?,
                &preview.draw(&frame, None, "")?
            ),
            0
        );
    }
    preview.fx.reset();
    let mut frame = match_at(&[foot]);
    let mut combat = combat::Combat::default();
    for tick in 1..HZ {
        ticks(
            &mut combat,
            &mut preview.fx,
            &mut frame,
            Command {
                jump: tick == 1,
                ..Default::default()
            },
        );
        if frame.players[0].motion.landing(frame.tick) {
            break;
        }
    }
    assert!(frame.players[0].motion.landing(frame.tick));
    let compressed = preview.draw(&frame, None, "compression")?;
    for _ in 0..HZ / 4 {
        ticks(&mut combat, &mut preview.fx, &mut frame, Command::default());
    }
    let recovered = preview.draw(&frame, None, "recovery")?;
    assert!(difference(&compressed, &recovered) > 360);
    Ok(())
}

#[test]
#[ignore = "requires a wgpu adapter"]
fn broken_foliage_panels_and_masonry_leave_separate_debris_and_rewind() -> Result<()> {
    use bulanci_core::arena::{
        destruction::Impact,
        map::{Map, Material},
    };

    let mut preview = Preview::new(Point::default(), 1.0)?;
    for (slug, material) in [
        ("retail_bedtime_story", Material::Grass),
        ("retail_bedtime_story", Material::Tile),
        ("retail_bedtime_story", Material::Stone),
        ("retail_steel_works", Material::Steel),
    ] {
        let map = (0..Map::count())
            .map(Map::get)
            .find(|m| m.slug == slug)
            .unwrap();
        let (index, part) = map
            .parts
            .iter()
            .enumerate()
            .filter(|(_, p)| p.material == material)
            .max_by_key(|(_, p)| p.max.distance_squared(p.min))
            .unwrap();
        let mut frame = Frame {
            map: map.id,
            ..Default::default()
        };
        preview.fx.reset();
        preview.camera.center = center(part.center());
        let size = part.max - part.min;
        preview.camera.zoom = (460. / size.x.max(size.y) as f32).min(3.6);
        preview.camera.pitch = 1.0;
        preview.camera.yaw = 0.19;
        let loaded = preview.draw(&frame, None, &format!("{material:?}_loaded"))?;
        let amount = part.hit_points(map);
        frame.destruction = serde_json::from_value(
            serde_json::json!({"parts":[{"index":index,"amount":amount,"broken":true}]}),
        )?;
        frame.tick = 1;
        frame.events.push(Event::Impact(Impact {
            pos: Point {
                y: part.max.y,
                ..part.center()
            },
            normal: Point::new(0, 1, 0),
            material,
            energy: amount,
            part: Some(index as u16),
            broken: true,
        }));
        preview.fx.observe(&frame);
        frame.events.clear();
        frame.tick += 9;
        preview.fx.observe(&frame);
        assert!(preview.fx.history.fragments(&frame).len() > 1);
        let sample = frame.clone();
        let cloud = preview.draw(&sample, None, &format!("{material:?}_cloud"))?;
        if material == Material::Steel {
            let incandescent = cloud
                .pixels()
                .filter(|pixel| pixel[0] > 193 && pixel[0] > pixel[2].saturating_add(35))
                .count();
            assert!(
                incandescent > 20,
                "dull impact with {incandescent} hot pixels"
            );
        }
        frame.tick += HZ / 3;
        preview.fx.observe(&frame);
        let rest = preview.draw(&frame, None, &format!("{material:?}_rest"))?;
        let replay = preview.draw(&sample, None, "")?;
        assert_eq!(difference(&cloud, &replay), 0);
        preview.fx.reset();
        let bare = preview.draw(&frame, None, "")?;
        assert!(
            difference(&loaded, &bare) > 250,
            "intact {material:?} invisible"
        );
        assert!(difference(&rest, &bare) > 50, "missing {material:?} debris");
        assert!(
            difference(&cloud, &rest) > 200,
            "static {material:?} debris"
        );
    }
    Ok(())
}
