use super::*;
use crate::arena::{
    combat::{blast_damage, predict_detonation, predict_throw, throw_preview, ThrowPreview},
    content::Playtest,
};
use serde_json::{json, Value};
use std::sync::Arc;

fn range(solids: Value) -> Frame {
    let mut source = empty_source();
    source["solids"] = solids;
    Frame {
        playtest: Some(Playtest(Arc::new(Map::preview(&source).unwrap()))),
        mode: Mode::Lives,
        phase: Phase::Live,
        players: vec![participant(0, Point::new(192, 192, 0))],
        ..Frame::default()
    }
}

fn throw(frame: &mut Frame, weapon: Weapon, aim: Point) -> ThrowPreview {
    release(frame, weapon, aim, 0, 0)
}

fn release(frame: &mut Frame, weapon: Weapon, aim: Point, mx: i8, my: i8) -> ThrowPreview {
    frame.players[0].weapon = weapon;
    let before = frame.clone();
    let launch = Command {
        aim,
        mx,
        my,
        fire: true,
        weapon: Some(weapon),
        ..Default::default()
    };
    let mut runner = frame.players[0].clone();
    let mut next = frame.clone();
    next.tick += 1;
    Combat::predict(
        &next,
        &mut runner,
        Command {
            fire: false,
            ..launch
        },
    );
    let preview = throw_preview(frame, &runner, aim).unwrap();
    let from = aim_at(&runner);
    if frame.players.len() == 1 {
        let expected = if runner.velocity == Point::default() {
            predict_throw(frame.terrain(), weapon, from, aim)
        } else {
            crate::arena::combat::predict_throw_moving(
                frame.terrain(),
                weapon,
                from,
                aim,
                runner.velocity,
            )
        };
        assert_eq!(preview.landing, expected);
    }
    assert_eq!(frame.destruction, before.destruction);
    assert_eq!(frame.broken_lights, before.broken_lights);
    let mut combat = Combat::default();
    tick(&mut combat, frame, &[launch]);
    let first = frame.tick;
    while let Some(p) = frame.ordnance.first() {
        assert!(p.pos.z >= 2);
        if frame.players.len() == 1 {
            assert_eq!(
                predict_detonation(frame, p),
                preview.landing,
                "tick {}",
                frame.tick
            );
        }
        assert!(
            preview.path.contains(&p.pos),
            "{:?} missing in {:?}",
            p.pos,
            preview.path
        );
        assert!(frame.tick < p.expires);
        tick(&mut combat, frame, &[]);
    }
    assert_eq!(frame.tick - first, preview.ticks);
    assert!(frame
        .events
        .iter()
        .any(|e| matches!(e,Event::Blast{pos,weapon:w} if *pos==preview.landing && *w==weapon)));
    preview
}

fn joint(reverse: bool) -> Frame {
    let mut parts = json!([
        {"min":[270,192,0],"max":[274,270,120],"material":"Glass","tag":"window"},
        {"min":[192,270,0],"max":[270,278,120],"material":"Steel","tag":"frame"}
    ]);
    if reverse {
        parts.as_array_mut().unwrap().reverse();
    }
    let mut frame = panel_range(parts);
    frame.players = vec![participant(0, Point::new(192, 192, 0))];
    frame
}

#[test]
fn the_same_corner_takes_the_same_hits_in_both_authoring_orders() {
    let mut paths = Vec::new();
    for reverse in [false, true] {
        let mut frame = joint(reverse);
        let mut shot = frame.clone();
        let start = aim_at(&shot.players[0]);
        shot.players.push(participant(1, Point::new(320, 320, 0)));
        let trace =
            preview_shot(shot.map(), start, aim_at(&shot.players[1]), Weapon::Pistol).unwrap();
        assert_eq!(trace.remaining, 0);
        assert_eq!(trace.impacts[0].material, Material::Steel);
        let hits = pistol_contacts(&mut shot);
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].material, Material::Steel);
        assert_eq!(shot.players[1].hp, MAX_HEALTH);

        let aim = Point::new(544, 544, 16);
        let mut still = frame.clone();
        let glancing = throw(&mut still, Weapon::Smoke, aim);
        assert!(glancing.landing.x < 268 && glancing.landing.y < 268);
        let glass = usize::from(reverse);
        let steel = usize::from(!reverse);
        assert!(!still.destruction.broken(glass));
        assert_eq!(
            still.destruction.damage(glass),
            still.destruction.damage(steel)
        );
        let path = release(&mut frame, Weapon::Smoke, aim, 1, 1);
        assert_eq!(path.contacts[0].x, 268);
        assert_eq!(path.contacts[0].y, 268);
        assert!(path.landing.x > 270 && path.landing.y < 268);
        assert!(frame.destruction.broken(glass));
        assert!(frame.destruction.damage(steel) > still.destruction.damage(steel));
        paths.push(path.path);
    }
    assert_eq!(paths[0], paths[1]);
}

#[test]
fn reaching_the_corner_exactly_at_the_end_of_a_tick_still_stops_the_round() {
    let scene = joint(false);
    for origin in 186..=202 {
        let mut frame = scene.clone();
        frame.players[0].spawn(Point::new(origin, origin, 0), 0);
        frame.players.push(participant(1, Point::new(320, 320, 0)));
        let hits = pistol_contacts(&mut frame);
        assert_eq!(hits.len(), 1, "origin {origin}");
        assert_eq!(hits[0].material, Material::Steel);
        assert_eq!(frame.players[1].hp, MAX_HEALTH);
    }
}

fn moving_shelf(elapsed: u32) -> Frame {
    let mut frame = panel_range(json!([
        {"min":[270,223,0],"max":[278,239,100],"material":"Glass","tag":"support"},
        {"min":[270,164,100],"max":[322,239,104],"material":"Timber","tag":"shelf","mass_grams":42000}
    ]));
    frame.players = vec![participant(0, Point::new(192, 192, 0))];
    frame.destruction = State::preview_at(frame.map(), [(0, u16::MAX)], elapsed);
    frame.tick = elapsed;
    frame
}

#[test]
fn moving_cover_uses_release_time_in_the_guide_live_flight_and_bot_forecast() {
    let aim = Point::new(600, 192, 16);
    for elapsed in [15, 16, 19, 25, 27, 30] {
        let map = moving_shelf(elapsed);
        for weapon in [Weapon::Explosive, Weapon::Smoke, Weapon::Flash] {
            let path = throw(&mut map.clone(), weapon, aim);
            if elapsed == 25 {
                assert!(path.contacts[0].x <= 322);
            }
        }
    }
}

#[test]
fn a_descending_shelf_sweeps_into_grenades_even_between_subpixel_steps() {
    let frame = moving_shelf(30);
    let at = |tick| {
        100 - frame
            .destruction
            .falling(frame.map(), tick)
            .next()
            .unwrap()
            .drop
    };
    let speed = at(30) - at(31);
    assert!(speed > 0);
    for velocity in [
        Point::default(),
        Point::new(0, 0, 320),
        Point::new(1024, 0, 320),
    ] {
        let mut scene = frame.clone();
        let start = Point::new(296, 192, at(30) - 3);
        scene.ordnance.push(crate::arena::Projectile {
            owner: 0,
            weapon: Weapon::Smoke,
            pos: start,
            velocity,
            expires: scene.tick + 3 * HZ,
            ..Default::default()
        });
        tick(&mut Combat::default(), &mut scene, &[]);
        let grenade = &scene.ordnance[0];
        assert!(grenade.velocity.z < -speed * crate::arena::combat::SUBPIXEL);
        assert!(grenade.pos.z <= at(31) - 2);
        let mut hits = scene.events.iter().filter_map(|e| {
            if let Event::Impact(hit) = e {
                Some(hit)
            } else {
                None
            }
        });
        let hit = hits.next().unwrap();
        assert_eq!(hit.material, Material::Timber);
        assert_eq!(hit.normal, Point::new(0, 0, -1));
        assert!(hit.energy > 0);
        assert!(hits.next().is_none());
    }
}

#[test]
fn the_crease_of_a_steep_ramp_and_wall_resolves_both_faces_once() {
    use crate::arena::{combat::SUBPIXEL, Projectile};
    let mut exits = Vec::new();
    for (ramp, left, wall, direction) in [("East", 200, 216, 1), ("West", 248, 284, -1)] {
        let mut frame = range(json!([
            [[left, 130, 0], [left + 64, 260, 128], ramp, "Timber"],
            [[wall, 130, 0], [wall + 12, 260, 128], "Flat", "Steel"]
        ]));
        frame.players[0].spawn(Point::new(96, 192, 0), 0);
        let velocity = Point::new(-4 * direction * SUBPIXEL, 0, -12 * SUBPIXEL);
        frame.ordnance.push(Projectile {
            owner: 0,
            weapon: Weapon::Smoke,
            pos: Point::new(256 - 24 * direction, 192, 72),
            velocity,
            expires: 3 * HZ,
            ..Default::default()
        });
        tick(&mut Combat::default(), &mut frame, &[]);
        let after = frame.ordnance[0].velocity;
        let x = direction * after.x;
        assert!(
            x > 0 && after.z > 2 * x,
            "bounce {after:?}, {:?}",
            frame.events
        );
        assert!(
            after.distance_squared(Point::default()) < velocity.distance_squared(Point::default())
        );
        let impacts = frame
            .events
            .iter()
            .filter_map(|e| {
                if let Event::Impact(hit) = e {
                    Some(hit.material)
                } else {
                    None
                }
            })
            .collect::<Vec<_>>();
        assert_eq!(impacts, [Material::Steel, Material::Timber]);
        exits.push((x, after.z));
    }
    assert_eq!(exits[0], exits[1]);
}

#[test]
fn an_airburst_uses_only_the_ticks_remaining_before_the_fuse() {
    let mut frame = range(json!([]));
    let mut combat = Combat::default();
    let launch = Command {
        aim: Point::new(575, 192, 20),
        fire: true,
        weapon: Some(Weapon::Explosive),
        ..Default::default()
    };
    tick(&mut combat, &mut frame, &[launch]);
    frame.ordnance[0].expires = frame.tick + 2;
    let expected = predict_detonation(&frame, &frame.ordnance[0]);
    assert!(expected.x > frame.ordnance[0].pos.x && expected.z > frame.ordnance[0].pos.z);
    tick(&mut combat, &mut frame, &[]);
    let p = &frame.ordnance[0];
    assert_eq!(p.pos, expected);
    assert_eq!(predict_detonation(&frame, p), expected);
    let player = &frame.players[0];
    let damage = blast_damage(frame.terrain(), p.pos, p.weapon, aim_at(player), player.aim);
    assert!(damage > 0);
    let surviving_hp = (i64::from(player.hp) - damage).max(0);
    tick(&mut combat, &mut frame, &[]);
    assert_eq!(i64::from(frame.players[0].hp), surviving_hp);
    assert!(frame
        .events
        .iter()
        .any(|e| matches!(e,Event::Blast{pos,..} if *pos==expected)));
}

#[test]
fn a_hard_bank_creates_one_material_impact_on_the_actual_wall() {
    let mut frame = range(json!([[[270, 100, 0], [286, 440, 116], "Flat", "Steel"]]));
    let mut combat = Combat::default();
    let command = Command {
        aim: Point::new(448, 320, 16),
        fire: true,
        weapon: Some(Weapon::Smoke),
        ..Default::default()
    };
    tick(&mut combat, &mut frame, &[command]);
    let mut hits = Vec::new();
    for _ in 0..24 {
        tick(&mut combat, &mut frame, &[]);
        for event in &frame.events {
            if let Event::Impact(hit) = event {
                if hit.material == Material::Steel {
                    hits.push(*hit);
                }
            }
        }
    }
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].pos.x, 270);
    assert_eq!(hits[0].normal, Point::new(-1, 0, 0));
    assert!(hits[0].energy > 0 && !hits[0].broken && hits[0].part.is_none());
}

#[test]
fn oblique_bank_shots_respond_to_all_pack_materials() {
    let mut rebounds = Vec::new();
    for surface in &Map::get(0).surfaces {
        let material = format!("{:?}", surface.material);
        let mut frame = range(json!([[[270, 100, 0], [286, 440, 116], "Flat", material]]));
        let path = throw(&mut frame, Weapon::Smoke, Point::new(448, 320, 16));
        assert_eq!(path.contacts[0].x, 268);
        assert!(path.path.iter().all(|p| p.x <= 268));
        let delta = path.contacts[1] - path.contacts[0];
        assert!(delta.x < 0 && delta.y > 0, "{material}");
        assert_eq!(path.normal, Point::new(0, 0, 1));
        rebounds.push((surface.material, -delta.x));
    }
    let range = |mat| rebounds.iter().find(|(m, _)| *m == mat).unwrap().1;
    assert!(range(Material::Steel) > range(Material::Carpet));
}

#[test]
fn grenades_pass_under_a_deck_bounce_off_its_underside_or_land_on_top() {
    let deck = json!([[[240, 144, 48], [608, 240, 64], "Flat", "Timber"]]);
    let low = throw(
        &mut range(deck.clone()),
        Weapon::Smoke,
        Point::new(348, 192, 2),
    );
    assert!(low.landing.x > 240 && low.landing.z == 2);
    let ceiling = throw(
        &mut range(deck.clone()),
        Weapon::Flash,
        Point::new(484, 192, 30),
    );
    assert_eq!(ceiling.contacts[0].z, 46);
    assert!(ceiling.path.iter().all(|p| p.z <= 46));
    let mut frame = range(deck);
    frame.players[0].pos.x = 64;
    let high = throw(&mut frame, Weapon::Explosive, Point::new(404, 192, 68));
    assert_eq!(high.contacts[0].z, 66);
    assert_eq!(high.landing.z, 66);
}

#[test]
fn an_intact_lamp_changes_landing_and_the_projection_sees_it_break() {
    let mut frame = range(json!([]));
    let map = Arc::get_mut(&mut frame.playtest.as_mut().unwrap().0).unwrap();
    map.lights.push(crate::arena::map::Light {
        pos: Point::new(280, 192, 34),
        radius: 100,
        color: [255; 3],
    });
    let mut clear = frame.clone();
    clear.broken_lights = 1;
    let aim = Point::new(432, 192, 16);
    let lamp = throw(&mut frame, Weapon::Smoke, aim);
    let through = throw(&mut clear, Weapon::Smoke, aim);
    assert_eq!(frame.broken_lights, 1);
    assert!(lamp.landing.x < 280 && through.landing.x > 280);
}

#[test]
fn a_shattered_glass_base_releases_the_upper_crate_in_forecast_and_live_play() {
    let mut frame = panel_range(json!([
        {"min":[64,124,0],"max":[192,132,26],"material":"Glass","tag":"base"},
        {"min":[64,124,26],"max":[192,132,60],"material":"Timber","tag":"crate"}
    ]));
    frame.players.truncate(1);
    let path = throw(&mut frame, Weapon::Smoke, Point::new(132, 15, 16));
    assert!(frame.destruction.broken(0));
    assert!(frame.destruction.broken(1));
    assert!(path.landing.y < 124);
}

#[test]
fn mirrored_ramps_use_hull_contact_and_steep_slopes_cannot_trap_a_grenade() {
    for rise in [48, 64, 128, 176, 384] {
        let mut mirrored = None;
        for (ramp, dx, dy) in [
            ("East", 1, 0),
            ("West", -1, 0),
            ("South", 0, 1),
            ("North", 0, -1),
        ] {
            let mut frame = range(json!([[[224, 224, 0], [352, 352, rise], ramp, "Timber"]]));
            frame.players[0].pos = Point::new(288 - 160 * dx, 288 - 160 * dy, 0);
            let aim = Point::new(288 + 64 * dx, 288 + 64 * dy, 16);
            let path = throw(&mut frame, Weapon::Smoke, aim);
            for &p in &path.path {
                let along = (p.x - 288) * dx + (p.y - 288) * dy + 64;
                if (-2..=130).contains(&along) {
                    let top = ((along + 2).min(128) * rise + 127) / 128;
                    assert!(p.z >= top + 2, "{ramp} slope {rise}: {p:?} < {top}+2");
                }
            }
            if rise >= 128 {
                assert_eq!(path.landing.z, 2, "{ramp} slope {rise}: {path:?}");
            }
            let end = (path.landing.x - 288) * dx + (path.landing.y - 288) * dy;
            let position = (end, path.landing.z);
            assert_eq!(position, *mirrored.get_or_insert(position));
        }
    }
}

#[test]
fn an_exposed_shoulder_takes_part_of_a_blast_behind_a_corner() {
    fn injury(half_width: i32) -> i16 {
        let wall = if half_width == 0 {
            json!([])
        } else {
            json!([[[100, 116, 0], [132 + half_width, 136, 68], "Flat", "Steel"]])
        };
        let mut frame = range(wall);
        let source = Point::new(132, 166, 16);
        frame.players[0].pos = Point::new(132, 84, 0);
        frame.players[0].aim = source;
        frame.ordnance.push(crate::arena::Projectile {
            pos: source,
            weapon: Weapon::Explosive,
            expires: 1,
            ..Default::default()
        });
        let cmd = Command {
            aim: source,
            ..Default::default()
        };
        tick(&mut Combat::default(), &mut frame, &[cmd]);
        MAX_HEALTH - frame.players[0].hp
    }
    let full = injury(0);
    let exposed = injury(2);
    assert!(exposed > 0 && exposed < full / 4, "{exposed} of {full}");
    assert_eq!(injury(32), 0);
}

#[test]
fn recorded_utility_reproduces_the_flight_contacts_and_detonation_across_seeks(
) -> anyhow::Result<()> {
    use crate::arena::{
        tape::{IndexedPlayback, Recorder, Tape},
        Arena, Settings,
    };
    for (level, weapon) in [
        ("mill", Weapon::Smoke),
        ("castle", Weapon::Flash),
        ("grove", Weapon::Explosive),
    ] {
        let settings = Settings {
            map: crate::arena::map_id(level)?,
            seats: 4,
            ..Settings::new(Mode::Lives)
        };
        let mut game = Arena::new(settings)?;
        let mut recording = Recorder::new(settings);
        let mut commands = vec![Command::default(); game.frame.players.len()];
        game.step(&commands);
        recording.append(&game.frame, &[], &commands)?;
        let actor = &game.frame.players[0];
        let dx = if actor.pos.x < game.frame.map().width / 2 {
            276
        } else {
            -276
        };
        let aim = actor.pos + Point::new(dx, 80, 0);
        commands[0] = Command {
            aim,
            weapon: Some(weapon),
            mx: dx.signum() as i8,
            jump: true,
            ..Default::default()
        };
        let mut before = game.frame.clone();
        before.tick += 1;
        let mut release = actor.clone();
        Combat::predict(&before, &mut release, commands[0]);
        let guide = throw_preview(&before, &release, aim).unwrap();
        commands[0].fire = true;
        let mut frames = vec![game.frame.clone()];

        for elapsed in 0..=guide.ticks {
            game.step(&commands);
            recording.append(&game.frame, &[], &commands)?;
            commands.fill(Command::default());
            if elapsed < guide.ticks {
                let shot = game
                    .frame
                    .ordnance
                    .iter()
                    .find(|p| p.owner == 0 && p.weapon == weapon)
                    .unwrap();
                assert!(
                    guide.path.contains(&shot.pos),
                    "{level} tick {elapsed} missed {:?}",
                    shot.pos
                );
            }
            frames.push(game.frame.clone());
        }
        assert!(game
            .frame
            .events
            .iter()
            .any(|e| matches!(e,Event::Blast{pos,weapon:w} if *pos==guide.landing && *w==weapon)));
        let tape = Tape::decode(&recording.finish()?.encode()?)?;
        let mut replay = IndexedPlayback::new(tape)?;
        for seek in [guide.ticks / 2, 1] {
            replay.restore(seek)?;
            while replay.frame().tick < replay.duration() {
                let frame = replay.advance()?;
                assert_eq!(*frame, frames[frame.tick as usize - 1]);
            }
        }
    }
    Ok(())
}

#[test]
fn a_direct_throw_rebounds_from_visible_bodies_and_never_chips_a_teammate() {
    for allied in [false, true] {
        let mut frame = range(json!([]));
        frame.players.push(participant(1, Point::new(292, 192, 0)));
        frame.players[1].visible = true;
        if allied {
            frame.players[0].team = 1;
            frame.players[1].team = 1;
        }
        let preview = throw(&mut frame, Weapon::Smoke, Point::new(416, 192, 0));
        assert!(preview.contacts[0].x < frame.players[1].pos.x);
        assert!(preview.landing.x < preview.contacts[0].x);
        let damage = MAX_HEALTH - frame.players[1].hp;
        if allied {
            assert_eq!(damage, 0);
        } else {
            assert!(damage > 0 && damage < 10);
        }
    }
}

#[test]
fn aiming_does_not_disclose_a_hidden_player() {
    let mut frame = range(json!([]));
    frame.players[0].weapon = Weapon::Smoke;
    let aim = Point::new(416, 192, 0);
    let bare = throw_preview(&frame, &frame.players[0], aim).unwrap();
    let mut hidden = participant(1, Point::new(292, 192, 0));
    hidden.visible = false;
    frame.players.push(hidden);
    let forecast = throw_preview(&frame, &frame.players[0], aim).unwrap();
    assert_eq!(forecast.path, bare.path);
    assert_eq!(forecast.contacts, bare.contacts);
}

#[test]
fn a_resting_smoke_grenade_wakes_when_a_sniper_removes_its_support() {
    use crate::arena::Projectile;
    let mut frame = panel_range(json!([
        {"min":[64,124,0],"max":[192,132,22],"material":"Glass","tag":"support"},
        {"min":[64,124,22],"max":[192,132,42],"material":"Timber","tag":"deck"}
    ]));
    frame.players.truncate(1);
    let at = Point::new(132, 128, 44);
    let smoke = Projectile {
        pos: at,
        weapon: Weapon::Smoke,
        expires: HZ * 3,
        ..Default::default()
    };
    frame.ordnance.push(smoke);
    let mut combat = Combat::default();
    tick(&mut combat, &mut frame, &[]);
    assert_eq!(frame.ordnance[0], smoke);
    let shoot = Command {
        weapon: Some(Weapon::Sniper),
        aim: Point::new(132, 128, 12),
        fire: true,
        scoped: true,
        ..Default::default()
    };
    tick(&mut combat, &mut frame, &[shoot]);
    assert!(frame.destruction.broken(0) && frame.destruction.broken(1));
    assert!(frame.destruction.descending(1));
    assert_eq!(frame.ordnance[0], smoke);
    let predicted = crate::arena::combat::predict_detonation(&frame, &smoke);
    let mut fell = false;
    for _ in frame.tick..smoke.expires {
        tick(&mut combat, &mut frame, &[]);
        if !frame.smokes.is_empty() {
            break;
        }
        fell |= frame.ordnance[0].velocity.z < 0;
    }
    assert!(fell);
    assert_eq!(frame.smokes[0].pos, predicted);
    assert_eq!(frame.smokes[0].pos, Point::new(132, 128, 2));
}

#[test]
#[ignore = "profiles a full lobby of simultaneous throws"]
fn full_royale_utility_budget() {
    use crate::arena::MAX_PLAYERS;
    use std::{hint::black_box, time::Instant};
    let mut frame = Frame {
        map: crate::arena::map_id("grove").unwrap(),
        mode: Mode::BattleRoyale,
        phase: Phase::Live,
        ..Default::default()
    };
    let level = frame.level();
    frame.players = level
        .drops
        .iter()
        .enumerate()
        .map(|(i, &pos)| {
            let mut actor = participant(i as u8, pos);
            actor.visible = true;
            actor.weapon = Weapon::Explosive;
            actor
        })
        .collect();
    assert_eq!(frame.players.len(), MAX_PLAYERS);
    let commands = frame
        .players
        .iter()
        .map(|actor| {
            let dx = if actor.pos.x < level.width / 2 { 1 } else { -1 };
            let dy = if actor.pos.y < level.height / 2 {
                1
            } else {
                -1
            };
            Command {
                aim: actor.pos + Point::new(dx * 355, dy * 177, 0),
                fire: true,
                ..Default::default()
            }
        })
        .collect::<Vec<_>>();
    let mut combat = Combat::default();
    let mut ticks = Vec::new();
    let mut projections = Vec::new();
    for (actor, cmd) in frame.players.iter().zip(&commands) {
        let start = Instant::now();
        black_box(throw_preview(&frame, actor, cmd.aim).unwrap());
        projections.push(start.elapsed());
    }
    tick(&mut combat, &mut frame, &commands);
    assert_eq!(frame.ordnance.len(), MAX_PLAYERS);
    while !frame.ordnance.is_empty() {
        let start = Instant::now();
        tick(&mut combat, &mut frame, &[]);
        ticks.push(start.elapsed());
        assert!(ticks.len() <= 3 * HZ as usize);
    }

    let blasts = frame
        .events
        .iter()
        .filter(|e| {
            matches!(
                e,
                Event::Blast {
                    weapon: Weapon::Explosive,
                    ..
                }
            )
        })
        .count();
    assert_eq!(blasts, MAX_PLAYERS);
    for (name, mut samples) in [("aim", projections), ("combat", ticks)] {
        samples.sort_unstable();
        println!(
            "{MAX_PLAYERS} grenades, {name} median {:?}, p95 {:?}, max {:?}",
            samples[samples.len() / 2],
            samples[samples.len() * 95 / 100],
            samples.last().unwrap()
        );
    }
}
