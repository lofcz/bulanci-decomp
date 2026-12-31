use super::super::{vector, Camera, Scene};
use crate::{gfx::Canvas, gpu::Renderer};
use bulanci_core::arena::{
    combat::Combat,
    interactions::{on_break, Watch},
    map::Map,
    Frame, Phase, HZ,
};
use serde_json::json;

mod sentries;

struct Gallery {
    capture: Option<std::path::PathBuf>,
    canvas: Canvas,
    renderer: Renderer,
}

impl Gallery {
    fn new() -> anyhow::Result<Self> {
        let capture = std::env::var_os("BULANCI_CAPTURE_LANDMARKS").map(std::path::PathBuf::from);
        if let Some(dir) = &capture {
            std::fs::create_dir_all(dir)?;
        }
        Ok(Self {
            capture,
            canvas: Canvas::new(),
            renderer: futures_lite::future::block_on(Renderer::new(None))?,
        })
    }

    fn draw(&mut self, scene: Scene) -> anyhow::Result<image::RgbaImage> {
        self.canvas.clear();
        self.canvas.world = Some(scene);
        self.renderer.draw(&self.canvas)?;
        self.renderer.capture()
    }
}

#[test]
#[ignore = "requires a wgpu adapter"]
fn every_landmark_track_reaches_the_final_image() -> anyhow::Result<()> {
    let mut gallery = Gallery::new()?;
    let mut tracks = 0;
    for id in 0..Map::count() {
        let map = Map::get(id);
        for clip in &map.interactions.animations {
            let mut frame = Frame {
                map: id,
                phase: Phase::Live,
                tick: (clip.pauses_ms.first().copied().unwrap_or_default() + clip.duration() / 6)
                    * HZ
                    / 1000,
                ..Frame::default()
            };
            let mut broken = Vec::new();
            if let Some(shield) = map
                .interactions
                .sentries
                .iter()
                .find(|s| Some(s.body) == clip.part)
                .and_then(|s| s.shield)
            {
                broken.push(shield);
                on_break(&mut frame, shield);
            }
            if let Some([index, lane]) = clip.trigger {
                let sentry = &map.interactions.sentries[usize::from(index)];
                frame.interactions.watches.push(Watch {
                    index,
                    lane,
                    start: sentry.interval,
                });
                frame.tick = sentry.interval + sentry.windup;
            }
            if clip.on_break {
                let part = clip.part.unwrap();
                broken.push(part);
                on_break(&mut frame, part);
                let start = clip
                    .stages
                    .len()
                    .checked_sub(1)
                    .map_or(0, |i| clip.frames[i].end_ms);
                frame.tick += (clip.duration() - start) * HZ / 4000;
            }
            broken.sort_unstable();
            let parts: Vec<_> = broken
                .into_iter()
                .map(|id| {
                    let hp = map.parts[usize::from(id)].hit_points(map);
                    json!({"index":id,"amount":hp,"broken":true})
                })
                .collect();
            frame.destruction = serde_json::from_value(json!({"parts":parts}))?;
            assert!(frame.destruction.valid(map));
            let cel = clip
                .sample(
                    frame.tick,
                    frame.seed,
                    &frame.interactions,
                    &frame.destruction,
                )
                .unwrap();
            let feet = clip.anchor + cel.offset;
            let [x, y, z] = vector(feet);
            let height = f32::from(clip.height) * f32::from(clip.scale) * 0.001;
            let camera = Camera {
                center: [x, y, z + height * 0.7],
                zoom: (300. / height).min(1.75),
                ..Camera::default()
            };
            let mut background = Scene::new(camera, &frame);
            let old = background.sprites.len();
            background.sprites.retain(|s| s.feet != feet);
            assert_eq!(background.sprites.len() + 1, old, "{}", clip.texture);
            let before = gallery.draw(background)?;
            let during = gallery.draw(Scene::new(camera, &frame))?;
            if let Some(dir) = &gallery.capture {
                let name = std::path::Path::new(&clip.texture).file_name().unwrap();
                during.save(dir.join(name))?;
            }
            let changed = before
                .pixels()
                .zip(during.pixels())
                .filter(|(a, b)| a != b)
                .count();
            assert!(
                changed > 100,
                "{} is occluded ({changed} pixels)",
                clip.texture
            );
            if let Some([index, _]) = clip.trigger.filter(|_| !clip.on_break) {
                let sentry = &map.interactions.sentries[usize::from(index)];
                let mut empty = frame.clone();
                Combat::default().step(&mut empty, &[]);
                if sentry.retreat_if_empty {
                    let retract = sentry.exposure.unwrap()[1];
                    empty.tick += (sentry.duration - retract) / 3;
                    frame.tick = empty.tick;
                    let shot = gallery.draw(Scene::new(camera, &frame))?;
                    let empty_lane = gallery.draw(Scene::new(camera, &empty))?;
                    empty.interactions.watches.clear();
                    let hidden = gallery.draw(Scene::new(camera, &empty))?;
                    if let Some(dir) = &gallery.capture {
                        let name = std::path::Path::new(&clip.texture).file_name().unwrap();
                        empty_lane.save(dir.join(format!("retreat-{}", name.to_string_lossy())))?;
                    }
                    for other in [&hidden, &shot] {
                        let changed = other
                            .pixels()
                            .zip(empty_lane.pixels())
                            .filter(|(a, b)| a != b)
                            .count();
                        assert!(changed > 100, "missing retraction for {}", clip.texture);
                    }
                } else {
                    let empty_lane = gallery.draw(Scene::new(camera, &empty))?;
                    assert!(during == empty_lane, "interrupted {}", clip.texture);
                }
            }
            tracks += 1;
        }
    }
    assert!(tracks > 0);
    Ok(())
}

#[test]
#[ignore = "requires a wgpu adapter"]
fn wildlife_takes_keep_the_same_pose_in_studio_and_play_after_seeking() -> anyhow::Result<()> {
    let mut gallery = Gallery::new()?;
    let id = bulanci_core::arena::map_id("retail_bedtime_story").unwrap();
    let mut frame = Frame {
        map: id,
        phase: Phase::Live,
        ..Default::default()
    };
    let map = frame.level();
    let mut poses = 0;
    for clip in &map.interactions.animations {
        if clip.variants.is_empty() {
            continue;
        }
        let epoch = |n: u32| (clip.duration() * n * HZ).div_ceil(1000);
        let mut keys = clip
            .variants
            .iter()
            .enumerate()
            .map(|(i, &first)| {
                let from = usize::from(first);
                let end = clip
                    .variants
                    .get(i + 1)
                    .map_or(clip.frames.len(), |&v| usize::from(v));
                (from + end) / 2
            })
            .collect::<Vec<_>>();
        let mut gallery_frames = Vec::new();
        for tick in epoch(8)..epoch(9) {
            let cel = clip
                .sample(tick, 0, &frame.interactions, &frame.destruction)
                .unwrap();
            let Some(i) = keys.iter().position(|&id| &clip.frames[id] == cel) else {
                continue;
            };
            gallery_frames.push((tick, keys.swap_remove(i), clip.anchor + cel.offset));
        }
        assert!(keys.is_empty());
        for (tick, key, feet) in gallery_frames.into_iter().rev() {
            frame.tick = tick;
            let [x, y, z] = vector(feet);
            let height = f32::from(clip.height) * f32::from(clip.scale) * 0.001;
            let camera = Camera {
                center: [x, y, z + height * 0.6],
                zoom: (250. / height).min(4.0),
                ..Camera::default()
            };
            let scene = Scene::new(camera, &frame);
            assert!(scene.sprites.iter().any(|s| s.feet == feet));
            let live = gallery.draw(scene)?;
            let edited = gallery.draw(Scene::preview_at(camera, map.clone(), 1, tick))?;
            assert!(live == edited, "{} frame {key}", clip.texture);
            if let Some(dir) = &gallery.capture {
                let name = std::path::Path::new(&clip.texture)
                    .file_stem()
                    .unwrap()
                    .to_string_lossy();
                live.save(dir.join(format!("{name}-{key}.png")))?;
            }
            poses += 1;
        }
    }
    assert!(poses >= 3);
    Ok(())
}

#[test]
#[ignore = "requires a wgpu adapter"]
fn minefield_blinks_in_studio_and_play_and_clears_after_a_contact_blast() -> anyhow::Result<()> {
    use bulanci_core::arena::{
        combat::MINE_ARM_TICKS, content, map_id, Actor, Command, Event, Point, Weapon,
    };
    let mut gallery = Gallery::new()?;
    let id = map_id("retail_exitus").unwrap();
    let mut source = Map::source(id);
    let point = Point::new(768, 672, 0);
    source["interactions"] = json!({"mines":[point]});
    let mut frame = Frame {
        map: id,
        playtest: Some(content::playtest(&source)?),
        tick: 1,
        phase: Phase::Live,
        ..Default::default()
    };
    let mut combat = Combat::default();
    let camera = Camera {
        center: [768., 672., 4.],
        zoom: 5.,
        ..Camera::default()
    };
    let mut render =
        |name: &str, frame: &Frame, preview: bool| -> anyhow::Result<image::RgbaImage> {
            let live = gallery.draw(Scene::new(camera, frame))?;
            if preview {
                let edited =
                    gallery.draw(Scene::preview_at(camera, frame.level(), 1, frame.tick))?;
                assert!(edited == live, "{name} diverged in editor");
            }
            if let Some(dir) = &gallery.capture {
                live.save(dir.join(format!("mine-{name}.png")))?;
            }
            Ok(live)
        };
    combat.step(&mut frame, &[]);
    let cold = render("initial", &frame, true)?;
    frame.tick = HZ / 2;
    let lower = render("settling", &frame, true)?;
    frame.tick = MINE_ARM_TICKS - 1;
    let ready = render("buried", &frame, true)?;
    frame.tick = MINE_ARM_TICKS;
    combat.step(&mut frame, &[]);
    let armed = render("active", &frame, true)?;
    let mut previous = frame.clone();
    previous.tick = HZ / 2;
    assert!(lower == render("rewound", &previous, false)?);
    let mut player = Actor {
        connected: true,
        ..Default::default()
    };
    player.spawn(point, 0);
    frame.players.push(player);
    frame.tick += 1;
    combat.step(&mut frame, &[Command::default()]);
    let empty = render("gone", &frame, false)?;
    assert!(frame.events.iter().any(|e| matches!(
        e,
        Event::Blast {
            weapon: Weapon::Mine,
            ..
        }
    )));
    let changed = |a: &image::RgbaImage, b: &image::RgbaImage| {
        a.pixels().zip(b.pixels()).filter(|(p, q)| p != q).count()
    };
    assert!(changed(&cold, &lower) > 500);
    assert!(changed(&lower, &ready) > 500);
    assert!(changed(&ready, &armed) > 40);
    assert!(changed(&armed, &empty) > 500);
    Ok(())
}

#[test]
#[ignore = "requires a wgpu adapter"]
fn the_nest_drops_to_the_grass_when_the_support_is_shot_away() -> anyhow::Result<()> {
    use bulanci_core::arena::{map_id, Actor, Command, Point, SOLO};
    use std::sync::Arc;
    let mut gallery = Gallery::new()?;
    let id = map_id("retail_bedtime_story").unwrap();
    let mut frame = Frame {
        map: id,
        phase: Phase::Live,
        tick: 1,
        ..Default::default()
    };
    let map = frame.level();
    let preview = Arc::new(Map::preview(&Map::source(id))?);
    let bird = map.parts.iter().position(|p| p.tag == "nestling").unwrap();
    let bush = usize::from(map.parts[bird].supports()[0]);
    let mut actor = Actor {
        connected: true,
        team: SOLO,
        ..Actor::default()
    };
    actor.spawn(Point::new(514, 1250, 0), 0);
    frame.players.push(actor);
    let camera = Camera {
        center: [540., 1030., 48.],
        zoom: 2.,
        pitch: 55f32.to_radians(),
        ..Camera::default()
    };
    let mut capture_state = |tag: &str, frame: &Frame| -> anyhow::Result<u64> {
        let live = gallery.draw(Scene::new(camera, frame))?;
        let edited = gallery.draw(Scene::preview_state(
            camera,
            preview.clone(),
            1,
            frame.tick,
            &frame.interactions,
            &frame.destruction,
        ))?;
        if let Some(dir) = &gallery.capture {
            live.save(dir.join(format!("nest-{tag}.png")))?;
        }
        assert!(live == edited, "{tag} differs in preview");
        let mut hidden = Scene::new(camera, frame);
        let x = map
            .interactions
            .animations
            .iter()
            .find(|c| c.part == Some(bird as u16))
            .unwrap()
            .anchor
            .x;
        hidden.sprites.retain(|s| s.feet.x != x);
        let background = gallery.draw(hidden)?;
        let mut moment = 0u64;
        let mut area = 0u64;
        for (x, y, pixel) in live.enumerate_pixels() {
            if background.get_pixel(x, y) != pixel {
                moment += u64::from(y);
                area += 1;
            }
        }
        assert!(area > 500, "{tag} has only {area} visible pixels");
        Ok(moment / area)
    };
    capture_state("perch", &frame)?;
    let mut combat = Combat::default();
    for _ in 0..3 * HZ {
        frame.tick += 1;
        frame.events.clear();
        combat.step(
            &mut frame,
            &[Command {
                aim: Point::new(514, 1000, 16),
                fire: true,
                ..Default::default()
            }],
        );
        if frame.destruction.broken(bush) {
            break;
        }
    }
    assert!(frame.destruction.broken(bush));
    assert!(frame.destruction.broken(bird));
    let high = capture_state("break", &frame)?;
    frame.tick += HZ / 3;
    let falling = capture_state("fall", &frame)?;
    frame.tick += HZ;
    let low = capture_state("rest", &frame)?;
    assert!(
        falling > high && low > falling && low > high + 70,
        "{high} {falling} {low}"
    );
    Ok(())
}

#[test]
#[ignore = "requires a wgpu adapter"]
fn vampire_visible_in_play_and_preview_from_patrol_to_ghost() -> anyhow::Result<()> {
    use bulanci_core::arena::{interactions::patrol::Action, map_id, Actor, Command, Point, SOLO};
    use std::sync::Arc;
    let mut gallery = Gallery::new()?;
    let id = map_id("retail_exitus").unwrap();
    let mut frame = Frame {
        map: id,
        phase: Phase::Live,
        tick: 1,
        ..Default::default()
    };
    let preview = Arc::new(Map::preview(&Map::source(id))?);
    let mut combat = Combat::default();
    combat.step(&mut frame, &[]);
    let v = &mut frame.interactions.patrols[0];
    v.pos = Point::new(768, 672, 0);
    v.facing = bulanci_core::RIGHT;
    let mut target = Actor {
        connected: true,
        team: SOLO,
        ..Actor::default()
    };
    target.spawn(Point::new(948, 672, 0), 0);
    frame.players.push(target);
    let mut capture_state = |tag: &str, frame: &Frame, yaw: f32| -> anyhow::Result<()> {
        let v = frame.interactions.patrols[0];
        let [x, y, z] = vector(v.pos);
        let camera = Camera {
            center: [x, y, z + 30.],
            zoom: 5.,
            yaw,
            ..Camera::default()
        };
        let live = gallery.draw(Scene::new(camera, frame))?;
        let edited = gallery.draw(Scene::preview_state(
            camera,
            preview.clone(),
            1,
            frame.tick,
            &frame.interactions,
            &frame.destruction,
        ))?;
        let mut hidden = frame.clone();
        hidden.interactions.patrols.clear();
        let base = gallery.draw(Scene::new(camera, &hidden))?;
        if let Some(dir) = &gallery.capture {
            live.save(dir.join(format!("vampire-{tag}.png")))?;
        }
        assert!(live == edited, "{tag} differs in preview");
        let pixels = base
            .pixels()
            .zip(live.pixels())
            .filter(|(a, b)| a != b)
            .count();
        if v.opacity(frame.tick) == 0 {
            assert_eq!(pixels, 0, "{tag}");
        } else {
            assert!(pixels > 250, "{tag} missing ({pixels} pixels)");
        }
        Ok(())
    };
    for (angle, tag) in [(0., "right"), (90., "up"), (180., "left"), (270., "down")] {
        capture_state(tag, &frame, f32::to_radians(angle))?;
    }
    frame.tick += 2 * HZ;
    combat.step(&mut frame, &[Command::default()]);
    assert_eq!(frame.interactions.patrols[0].action, Action::Aim);
    capture_state("aim", &frame, 0.)?;
    for _ in 0..HZ / 2 + 5 {
        frame.tick += 1;
        combat.step(&mut frame, &[Command::default()]);
    }
    assert_eq!(frame.interactions.patrols[0].action, Action::Burst);
    capture_state("burst", &frame, 0.)?;
    let aim = frame.interactions.patrols[0].center();
    for t in 0..HZ / 2 {
        frame.tick += 1;
        combat.step(
            &mut frame,
            &[Command {
                aim,
                fire: t == 0,
                ..Default::default()
            }],
        );
        if !frame.interactions.patrols[0].alive() {
            break;
        }
    }
    assert_eq!(frame.interactions.patrols[0].action, Action::Fall);
    for age in 1..=158 {
        frame.tick += 1;
        combat.step(&mut frame, &[Command::default()]);
        match age {
            15 => capture_state("fall", &frame, 0.)?,
            84 => capture_state("ghost", &frame, 0.)?,
            128 => capture_state("hidden", &frame, 0.)?,
            158 => capture_state("fade", &frame, 0.)?,
            _ => {}
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires a wgpu adapter"]
fn opponent_identity_shots_and_impacts_reach_the_final_image() -> anyhow::Result<()> {
    use crate::competition::{effects::Effects, studio::Cast};
    use bulanci_core::arena::{content, map_id, Actor, Command, Point, Weapon, SOLO};
    let mut gallery = Gallery::new()?;
    let id = map_id("retail_exitus").unwrap();
    let mut source = Map::source(id);
    source["interactions"]["vampires"] = json!(null);
    source["interactions"]["opponents"] = json!([
        {"color":0,"weapon":"Pistol","hits":1,"speed_percent":100},
        {"color":1,"weapon":"Shotgun","hits":3,"speed_percent":100},
        {"color":5,"weapon":"MachineGun","hits":4,"speed_percent":150},
        {"color":4,"weapon":"Rocket","hits":1,"speed_percent":50}
    ]);
    let mut frame = Frame {
        playtest: Some(content::playtest(&source)?),
        map: id,
        phase: Phase::Live,
        tick: 1,
        ..Frame::default()
    };
    let mut combat = Combat::default();
    let cast = Cast::load()?;
    let mut effects = Effects::new()?;
    combat.step(&mut frame, &[]);
    let start = Point::new(768, 672, 0);
    let mut player = Actor {
        connected: true,
        visible: true,
        team: SOLO,
        ..Actor::default()
    };
    player.spawn(start + Point::new(180, 0, 0), 0);
    player.weapon = Weapon::Sniper;
    player.aim = start + Point::new(0, 0, bulanci_core::arena::combat::HEIGHT / 2);
    frame.players.push(player);

    for (p, offset) in frame.interactions.patrols.iter_mut().zip([0, -76, 76, 152]) {
        p.pos = start + Point::new(0, offset, 0);
        p.facing = bulanci_core::RIGHT;
    }
    let camera = Camera {
        center: [780., 702., 20.],
        zoom: 2.5,
        yaw: -std::f32::consts::FRAC_PI_3,
        ..Camera::default()
    };
    let mut draw = |tag: &str, frame: &Frame, effects: &Effects| -> anyhow::Result<_> {
        let mut scene = Scene::new(camera, frame);
        cast.scene(&mut scene, camera, frame, None);
        effects.scene(&mut scene, frame, camera, &cast);
        let image = gallery.draw(scene)?;
        if let Some(dir) = &gallery.capture {
            image.save(dir.join(format!("patrol_{tag}.png")))?;
        }
        Ok(image)
    };

    effects.observe(&frame);
    let initial = draw("ready", &frame, &effects)?;
    let difference = |a: &image::RgbaImage, b: &image::RgbaImage| {
        a.pixels().zip(b.pixels()).filter(|(p, q)| p != q).count()
    };
    for i in 0..4 {
        let mut hidden = frame.clone();
        let p = hidden.interactions.patrols.remove(i);
        assert!(frame.terrain().fits(p.pos));
        let mut changed = frame.clone();
        changed.interactions.patrols[i].weapon = if p.weapon == Weapon::Pistol {
            Weapon::Shotgun
        } else {
            Weapon::Pistol
        };
        let weapon = draw(&format!("change{i}"), &changed, &effects)?;
        assert!(difference(&initial, &weapon) > 40, "missing weapon {i}");
        let absent = draw(&format!("hide{i}"), &hidden, &effects)?;
        assert!(difference(&initial, &absent) > 500, "missing patrol {i}");
    }
    let fire = Command {
        fire: true,
        aim: frame.players[0].aim,
        ..Command::default()
    };
    frame.tick += 1;
    frame.events.clear();
    combat.step(&mut frame, &[fire]);
    effects.observe(&frame);
    assert!(!frame.interactions.patrols[0].alive());
    assert_eq!(frame.players.len(), 1);
    for _ in 0..8 {
        frame.tick += 1;
        frame.events.clear();
        combat.step(&mut frame, &[Command::default()]);
        effects.observe(&frame);
    }
    let landed = draw("down", &frame, &effects)?;
    let plain = draw("without_fx", &frame, &Effects::new()?)?;
    assert!(difference(&landed, &plain) > 200);
    Ok(())
}
