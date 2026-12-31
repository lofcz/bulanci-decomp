use super::*;

#[path = "collapse.rs"]
mod collapse;
#[path = "multiplayer.rs"]
mod multiplayer;
#[path = "push.rs"]
mod push;
#[path = "throws.rs"]
mod throws;
use crate::arena::{
    combat::{aim_at, dash_ticks, Combat, RADIUS},
    Actor, Command, Event, Mode, Phase, Weapon, HZ, MAX_HEALTH, SOLO,
};

fn participant(id: u8, pos: Point) -> Actor {
    let mut actor = Actor {
        id,
        connected: true,
        team: SOLO,
        ..Actor::default()
    };
    actor.spawn(pos, 0);
    actor
}

fn scene(material: Material, tag: &str, distance: i32) -> (Frame, usize) {
    let mut frame = Frame {
        mode: Mode::Lives,
        phase: Phase::Live,
        ..Frame::default()
    };
    let map = &*frame.level();
    let (index, part) = map
        .parts
        .iter()
        .enumerate()
        .find(|(_, part)| part.material == material && part.tag == tag)
        .expect("missing test cover");
    let center = part.center();
    for (id, sign) in [1, -1].into_iter().enumerate() {
        let feet = Point::new(center.x, center.y + sign * distance, part.min.z);
        assert!(frame.terrain().fits(feet), "{feet:?}");
        frame.players.push(participant(id as u8, feet));
    }
    (frame, index)
}

fn window() -> (Frame, usize) {
    scene(Material::Glass, "display pane", 56)
}

fn tick(combat: &mut Combat, frame: &mut Frame, commands: &[Command]) {
    frame.tick += 1;
    frame.events.clear();
    combat.step(frame, commands);
}

fn fire(combat: &mut Combat, frame: &mut Frame, weapon: Weapon) {
    let command = Command {
        fire: true,
        weapon: Some(weapon),
        aim: aim_at(&frame.players[1]),
        ..Command::default()
    };
    tick(combat, frame, &[command]);
}

#[test]
fn pistol_penetrates_glass_once_and_opens_the_same_hole_for_movement_and_sight() {
    let (mut frame, index) = window();
    let map = &*frame.level();
    let pane = &map.parts[index];
    let center = pane.center();
    let feet = Point::new(center.x, center.y, 0);
    let from = aim_at(&frame.players[0]);
    let to = aim_at(&frame.players[1]);
    let terrain = frame.terrain();
    assert_eq!(terrain.breach(from, to), Some(index));
    assert!(!terrain.clear(from, to));
    assert!(!terrain.fits(feet));
    assert_eq!(
        terrain.support(Point::new(center.x, center.y, pane.max.z)),
        pane.max.z
    );
    let mut combat = Combat::default();
    let mut impacts = Vec::new();
    fire(&mut combat, &mut frame, Weapon::Pistol);
    for _ in 0..HZ {
        for event in &frame.events {
            if let Event::Impact(hit) = event {
                impacts.push(*hit);
            }
        }
        if frame.ordnance.is_empty() {
            break;
        }
        tick(&mut combat, &mut frame, &[]);
    }
    assert_eq!(impacts.len(), 1);
    let hit = impacts[0];
    assert_eq!(hit.part, Some(index as u16));
    assert!(hit.broken);
    assert_eq!(hit.normal, Point::new(0, 1, 0));
    assert_eq!(hit.pos.y, pane.max.y);
    assert!(frame.destruction.valid(map));
    assert_eq!(frame.destruction.remaining(map, index), 0);
    assert!(frame.terrain().clear(from, to));
    assert!(frame.terrain().fits(feet));
    assert_eq!(
        frame
            .terrain()
            .support(Point::new(center.x, center.y, pane.max.z)),
        0
    );
    let damage = MAX_HEALTH - frame.players[1].hp;
    assert!((1..hit.energy as i16).contains(&damage));
}

#[test]
fn timber_stops_a_pistol_and_reduces_damage_from_a_sniper() {
    let (mut pistol, index) = scene(Material::Timber, "yarn spool", 45);
    let mut rifle = pistol.clone();
    let mut combat = Combat::default();
    fire(&mut combat, &mut pistol, Weapon::Pistol);
    for _ in 0..HZ {
        if pistol.ordnance.is_empty() {
            break;
        }
        tick(&mut combat, &mut pistol, &[]);
    }
    assert_eq!(pistol.players[1].hp, MAX_HEALTH);
    assert!(!pistol.destruction.broken(index));
    assert_ne!(pistol.destruction.damage(index), 0);
    assert_eq!(pistol.destruction.fractures(), State::default());
    assert!(pistol.destruction.valid(pistol.map()));
    let mut combat = Combat::default();
    fire(&mut combat, &mut rifle, Weapon::Sniper);
    assert!(rifle.destruction.broken(index));
    let end = rifle
        .events
        .iter()
        .find_map(|event| match event {
            Event::Shot { to, .. } => Some(*to),
            _ => None,
        })
        .unwrap();
    let target = &rifle.players[1];
    assert!(end.y < rifle.map().parts[index].min.y);
    assert!((end.y - target.pos.y).abs() <= RADIUS + 1);
    assert!((1..MAX_HEALTH).contains(&rifle.players[1].hp));
    assert_eq!(rifle.players[1].velocity, Point::default());
    assert!(!pistol.destruction.broken(index));
}

#[test]
fn blast_samples_are_resolved_against_cover_before_it_breaks() {
    let (mut frame, index) = window();
    let mut open = frame.clone();
    let origin = frame.players[0].pos;
    open.destruction.harm(frame.map(), index as u16, u16::MAX);
    let protected = frame.terrain().transmission(
        origin + Point::new(0, 0, 8),
        aim_at(&frame.players[1]),
        None,
    );
    assert!((1..100).contains(&protected));
    for test in [&mut frame, &mut open] {
        test.ordnance.push(crate::arena::Projectile {
            weapon: Weapon::Explosive,
            owner: 0,
            pos: origin + Point::new(0, 0, 8),
            expires: 1,
            ..Default::default()
        });
        tick(&mut Combat::default(), test, &[]);
    }
    assert!(frame.destruction.broken(index));
    let blocked = &frame.players[1];
    let direct = &open.players[1];
    assert!(blocked.hp < MAX_HEALTH && blocked.hp > direct.hp);
    assert!(blocked.velocity.y < 0 && blocked.velocity.y > direct.velocity.y);
    assert!(blocked.velocity.z > 0);
}

#[test]
fn a_dash_breaks_only_the_pane_it_strikes_and_carries_momentum_through() {
    let (mut frame, index) = window();
    let center = frame.map().parts[index].center();
    let mut combat = Combat::default();
    let cmd = Command {
        my: -1,
        dash: true,
        ..Command::default()
    };
    for _ in 0..dash_ticks() {
        let mut predicted = frame.players[0].clone();
        frame.tick += 1;
        Combat::predict(&frame, &mut predicted, cmd);
        combat.step(&mut frame, &[cmd]);
        assert_eq!(frame.players[0].pos, predicted.pos);
        assert_eq!(frame.players[0].velocity, predicted.velocity);
    }
    assert!(frame.destruction.broken(index));
    assert_eq!(frame.destruction.parts.len(), 1);
    assert!(frame.players[0].pos.y < center.y);
}

#[test]
fn shoulder_charge_spends_fracture_energy_then_carries_the_mass_it_breaks() {
    let impact = |mass, health, seam| {
        let mut parts = vec![serde_json::json!({
            "min":[96,122,0],"max":[if seam {132} else {168},132,56],
            "material":"Glass","tag":"screen","mass_grams":mass,"health":health
        })];
        if seam {
            parts.push(serde_json::json!({
                "min":[132,122,0],"max":[168,132,56],
                "material":"Steel","tag":"column","mass_grams":82_000
            }));
        }
        let mut frame = panel_range(serde_json::Value::Array(parts));
        frame.players[0].spawn(Point::new(132, 132 + RADIUS, 0), 0);
        let command = Command {
            my: -1,
            dash: true,
            ..Default::default()
        };
        let mut predicted = frame.players[0].clone();
        frame.tick += 1;
        Combat::predict(&frame, &mut predicted, command);
        Combat::default().step(&mut frame, &[command]);
        assert_eq!(frame.players[0].velocity, predicted.velocity);
        assert!(frame.destruction.broken(0));
        if seam {
            assert!(!frame.destruction.broken(1));
            assert!(frame.destruction.damage(1) > 0);
        }
        -frame.players[0].velocity.y
    };
    let light = impact(4_000, 12, false);
    let heavy = impact(48_000, 12, false);
    assert!(heavy > 0 && light > heavy);
    assert!(impact(4_000, 30, false) < light);
    assert_eq!(impact(4_000, 12, true), 0);
}

#[test]
fn brushing_along_glass_and_dashing_away_do_not_shatter_it() {
    for sign in [0, 1] {
        let (mut frame, index) = window();
        let pane = &frame.level().parts[index];
        frame.players[0].pos.y = pane.max.y + RADIUS;
        let command = Command {
            dash: true,
            my: sign,
            mx: 1 - sign,
            ..Command::default()
        };
        tick(&mut Combat::default(), &mut frame, &[command]);
        assert_eq!(frame.destruction.damage(index), 0);
    }
}

#[test]
fn impact_fractures_have_mass_contacts_and_reproducible_angular_motion() {
    let (mut frame, index) = window();
    let mut combat = Combat::default();
    let mut live = Debris::default();
    let mut replay = Debris::default();
    fire(&mut combat, &mut frame, Weapon::Pistol);
    while !frame.destruction.broken(index) && frame.tick < HZ {
        live.observe(&frame);
        assert!(live.fragments().next().is_none());
        tick(&mut combat, &mut frame, &[]);
    }
    live.observe(&frame);
    replay.observe(&frame);
    let at_impact: Vec<_> = live.fragments().collect();
    assert!(at_impact.len() >= 2 && at_impact.len() <= 16);
    live.observe(&frame);
    assert_eq!(live.fragments().count(), at_impact.len());
    let break_events = frame.events.clone();
    for step in 0..HZ {
        tick(&mut combat, &mut frame, &[]);
        replay.observe(&frame);
        if step == 0 {
            frame.events.clone_from(&break_events);
        }
        live.observe(&frame);
        assert!(live.fragments().eq(replay.fragments()));
        assert!(live.fragments().all(|f| f.pos[2] > -1.0));
    }
    assert!(live.fragments().zip(&at_impact).any(|(new, old)| {
        new.pos[1] < old.pos[1] && new.rotation != old.rotation && new.life < old.life
    }));
    frame.tick = 0;
    live.observe(&frame);
    assert_eq!(live.fragments().count(), 0);
    for _ in 0..8 {
        frame.tick += HZ / 2;
        replay.observe(&frame);
    }
    assert_eq!(replay.fragments().count(), 0);
}

#[test]
#[ignore]
fn profile_full_debris_budget() {
    let (frame, _) = window();
    measure_debris(frame);
    let mut royale = Frame {
        map: 1,
        mode: Mode::BattleRoyale,
        ..Frame::default()
    };
    royale.players = royale
        .map()
        .drops
        .iter()
        .enumerate()
        .map(|(i, &pos)| participant(i as u8, pos))
        .collect();
    measure_debris(royale);
}

fn measure_debris(mut frame: Frame) {
    let map = &*frame.level();
    let mut debris = Debris::default();
    for (index, part) in map.parts.iter().enumerate() {
        let hit = Impact {
            pos: part.center(),
            normal: Point::new(1, 0, 0),
            material: part.material,
            energy: part.hit_points(map),
            part: Some(index as u16),
            broken: false,
        };
        record_impact(&mut frame, hit);
    }
    let started = std::time::Instant::now();
    debris.observe(&frame);
    let initialization = started.elapsed();
    let count = debris.fragments().count();
    assert_eq!(count, 96);
    frame.events.clear();
    let mut samples = Vec::new();
    for _ in 0..3 * HZ {
        frame.tick += 1;
        for player in &mut frame.players {
            player.pos.x += if (frame.tick + u32::from(player.id)) % 16 < 8 {
                2
            } else {
                -2
            };
        }
        let start = std::time::Instant::now();
        debris.observe(&frame);
        std::hint::black_box(debris.fragments().last());
        samples.push(start.elapsed());
    }
    samples.sort_unstable();
    println!(
        "{} players, {count} bodies, first break {initialization:?}, median {:?}, p95 {:?}, max {:?}", frame.players.len(),
        samples[samples.len() / 2],
        samples[samples.len() * 95 / 100],
        samples.last().unwrap()
    );
}

#[test]
fn mines_fall_when_their_support_is_shattered() {
    let (mut frame, index) = window();
    let part = &frame.level().parts[index];
    let center = part.center();
    frame.players[0].pos = Point::new(center.x, center.y, part.max.z);
    let mut combat = Combat::default();
    fire(&mut combat, &mut frame, Weapon::Mine);
    let start = frame.ordnance[0].pos.z;
    assert_eq!(start, part.max.z + 1);
    let origin = center + Point::new(0, -30, 0);
    blast(&mut frame, origin, 100, 140);
    assert!(frame.destruction.broken(index));
    tick(&mut combat, &mut frame, &[]);
    assert!(frame.ordnance[0].velocity.z < 0);
    for _ in 0..HZ / 2 {
        tick(&mut combat, &mut frame, &[]);
    }
    assert_eq!(frame.ordnance[0].pos.z, 1);
    assert_eq!(frame.ordnance[0].velocity, Point::default());
}

fn empty_source() -> serde_json::Value {
    let mut source = Map::source(0);
    for field in [
        "parts", "solids", "lights", "scenery", "brushes", "cutouts", "walkable",
    ] {
        source[field] = serde_json::json!([]);
    }
    source
}

pub(super) fn panel_range(parts: serde_json::Value) -> Frame {
    let mut source = empty_source();
    source["parts"] = parts;
    let map = Map::preview(&source).unwrap();
    Frame {
        playtest: Some(crate::arena::content::Playtest(std::sync::Arc::new(map))),
        mode: Mode::Lives,
        phase: Phase::Live,
        players: vec![
            participant(0, Point::new(132, 175, 0)),
            participant(1, Point::new(132, 80, 0)),
        ],
        ..Default::default()
    }
}

fn pistol_contacts(frame: &mut Frame) -> Vec<Impact> {
    let mut combat = Combat::default();
    let mut hits = Vec::new();
    fire(&mut combat, frame, Weapon::Pistol);
    for _ in 0..HZ {
        hits.extend(frame.events.iter().filter_map(|event| match event {
            Event::Impact(hit) => Some(*hit),
            _ => None,
        }));
        if frame.ordnance.is_empty() {
            return hits;
        }
        tick(&mut combat, frame, &[]);
    }
    panic!("projectile failed to finish a close shot");
}

#[test]
fn studio_probe_matches_live_impacts_and_retained_damage_across_touching_panels() {
    let mut frame = panel_range(serde_json::json!([
        {"min":[80,124,0],"max":[184,128,64],"material":"Glass","tag":"inner"},
        {"min":[80,128,0],"max":[184,132,64],"material":"Glass","tag":"outer"}
    ]));
    let from = aim_at(&frame.players[0]);
    let to = aim_at(&frame.players[1]);
    let trace = preview_shot(frame.map(), from, to, Weapon::Pistol).unwrap();
    assert_eq!(trace.impacts.len(), 2);
    assert_eq!(trace.impacts[0].energy, trace.energy);
    assert_eq!(trace.impacts[0].exit, Some(trace.impacts[1].entry));
    assert_eq!(trace.impacts[0].remaining, trace.impacts[1].energy);
    assert_eq!(trace.impacts[1].exit.unwrap().y, 124);
    assert_eq!(trace.impacts[1].remaining, trace.remaining);
    assert!(!frame.terrain().clear(from, to));
    let actual = pistol_contacts(&mut frame);
    assert_eq!(actual.len(), trace.impacts.len());
    for (hit, preview) in actual.iter().zip(&trace.impacts) {
        assert_eq!(hit.pos.y, preview.entry.y);
        assert_eq!(hit.material, preview.material);
        assert_eq!(hit.energy, preview.energy);
        assert_eq!(hit.part, preview.part);
        assert_eq!(hit.broken, preview.broken);
        assert_eq!(preview.solid, None);
    }
    assert_eq!(frame.players[1].hp, MAX_HEALTH - trace.remaining as i16);
}

#[test]
fn studio_probe_identifies_static_steel_and_excludes_non_ballistic_tools() {
    let mut source = empty_source();
    source["solids"] = serde_json::json!([[[64, 112, 0], [192, 132, 64], "Flat", "Steel"]]);
    let map = Map::preview(&source).unwrap();
    let from = Point::new(132, 175, 16);
    let to = Point::new(132, 80, 16);
    for weapon in Weapon::ALL {
        let trace = preview_shot(&map, from, to, weapon);
        assert_eq!(trace.is_some(), ballistic(weapon));
        if let Some(trace) = trace {
            assert_eq!(trace.remaining, 0);
            assert_eq!(trace.impacts.len(), 1);
            let wall = trace.impacts[0];
            assert_eq!(wall.solid, Some(0));
            assert_eq!(wall.material, Material::Steel);
            assert_eq!(wall.entry, Point::new(132, 132, 16));
            assert_eq!(wall.exit, None);
            assert_eq!(wall.part, None);
            assert!(!wall.broken);
        }
    }
}

#[test]
fn adjacent_panes_on_a_sector_boundary_hit_in_order() {
    let mut frame = panel_range(serde_json::json!([
        {"min":[80,124,0],"max":[184,128,64],"material":"Glass","tag":"inner"},
        {"min":[80,128,0],"max":[184,132,64],"material":"Glass","tag":"outer"}
    ]));
    let mut one_layer = frame.clone();
    let map = one_layer.level();
    one_layer.destruction.harm(&map, 0, u16::MAX);
    let from = aim_at(&frame.players[0]);
    let to = aim_at(&frame.players[1]);
    let pressure = frame.terrain().transmission(from, to, None);
    assert!((1..one_layer.terrain().transmission(from, to, None)).contains(&pressure));
    let hits = pistol_contacts(&mut frame);
    assert_eq!(hits.len(), 2);
    assert_eq!(hits[0].part, Some(1));
    assert_eq!(hits[1].part, Some(0));
    assert!(hits[1].energy < hits[0].energy);
    assert_eq!(pistol_contacts(&mut one_layer).len(), 1);
    assert!(frame.players[1].hp > one_layer.players[1].hp);
    assert!(frame.players[1].hp < MAX_HEALTH);
    assert!(frame.terrain().clear(from, to));
    assert_eq!(frame.terrain().transmission(from, to, None), 100);
    assert!(frame.destruction.valid(frame.map()));
}

#[test]
fn lingering_in_a_soft_panel_does_not_charge_the_same_collision_twice() {
    let mut frame = panel_range(serde_json::json!([
        {"min":[64,112,0],"max":[192,132,64],"material":"Canvas","tag":"bale","health":200}
    ]));
    let mut diagonal = frame.clone();
    diagonal.players[0].pos.x -= 36;
    diagonal.players[1].pos.x += 36;
    let hits = pistol_contacts(&mut frame);
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].energy, frame.destruction.damage(0));
    assert!(!hits[0].broken);
    assert!(frame.players[1].hp < MAX_HEALTH);
    assert_eq!(pistol_contacts(&mut diagonal).len(), 1);
    assert_eq!(diagonal.players[1].hp, MAX_HEALTH);
}

#[test]
fn a_reinforced_panel_stops_the_beam_and_shields_its_far_side() {
    let mut frame = panel_range(serde_json::json!([
        {"min":[64,112,0],"max":[192,132,64],"material":"Steel","tag":"shield"}
    ]));
    let from = aim_at(&frame.players[0]);
    let to = aim_at(&frame.players[1]);
    assert_eq!(frame.terrain().transmission(from, to, None), 0);
    fire(&mut Combat::default(), &mut frame, Weapon::Sniper);
    assert_eq!(frame.players[1].hp, MAX_HEALTH);
    assert!(matches!(frame.events.first(), Some(Event::Shot { to, .. }) if to.y == 132));
    assert_ne!(frame.destruction.damage(0), 0);
    assert!(!frame.destruction.broken(0));
    assert!(!frame.terrain().clear(from, to));
}

#[test]
fn arbitrary_editor_slopes_share_walking_and_raycast_planes() {
    let mut source = empty_source();
    for direction in ["North", "South", "East", "West"] {
        for (span, height) in [(96, 42), (64, 128)] {
            source["solids"] =
                serde_json::json!([[[0, 0, 0], [span, span, height], direction, "Timber"]]);
            let map = Map::preview(&source).unwrap();
            let from = Point::new(span / 2, span / 2, height + 32);
            let to = Point::new(span / 2, span / 2, 0);
            let hit = map.trace(from, to).unwrap();
            assert_eq!(hit.pos.z, height / 2);
            assert!(hit.normal.z > 0);
            assert_eq!(map.floor(hit.pos), hit.pos.z);
        }
    }
}

#[test]
fn throw_forecast_breaks_weak_cover_without_mutating_the_live_map() {
    for (material, shatters) in [("Glass", true), ("Steel", false)] {
        let mut frame = panel_range(serde_json::json!([
            {"min":[64,124,0],"max":[192,132,64],"material":material,"tag":"screen"}
        ]));
        frame.players.truncate(1);
        let from = aim_at(&frame.players[0]);
        let aim = Point::new(132, 15, from.z);
        let expected =
            crate::arena::combat::predict_throw(frame.terrain(), Weapon::Smoke, from, aim);
        assert_eq!(frame.destruction, State::default());
        let mut combat = Combat::default();
        let launch = Command {
            aim,
            fire: true,
            weapon: Some(Weapon::Smoke),
            ..Default::default()
        };
        tick(&mut combat, &mut frame, &[launch]);
        for _ in 0..3 * HZ {
            tick(&mut combat, &mut frame, &[]);
            if !frame.smokes.is_empty() {
                break;
            }
        }
        assert_eq!(frame.destruction.broken(0), shatters);
        assert!(frame.destruction.damage(0) > 0);
        assert_eq!(frame.smokes.len(), 1);
        assert_eq!(frame.smokes[0].pos, expected);
        assert_eq!(expected.y < 124, shatters);
    }
}

fn sentry_range() -> Frame {
    use crate::arena::interactions::{Lane, Sentry, Watch};
    let mut frame = panel_range(serde_json::json!([
        {"min":[64,124,0],"max":[192,132,64],"material":"Glass","tag":"retractable panel"}
    ]));
    let map = std::sync::Arc::get_mut(&mut frame.playtest.as_mut().unwrap().0).unwrap();
    map.interactions.sentries.push(Sentry {
        body: 0,
        shield: None,
        weapon: Weapon::Pistol,
        interval: 120,
        windup: 32,
        duration: 64,
        exposure: Some([24, 45]),
        retreat_if_empty: false,
        exclusions: Vec::new(),
        crossfire_lockout: false,
        lanes: vec![Lane {
            min: Point::default(),
            max: Point::new(32, 32, 32),
            muzzle: Point::new(64, 124, 16),
            facing: Point::new(-1, 0, 0),
        }],
    });
    frame.interactions.watches.push(Watch {
        index: 0,
        lane: 0,
        start: 0,
    });
    frame
}

#[test]
fn retracted_sentries_stop_sniper_rounds_and_block_blast_pressure() {
    for tick in [23, 24, 44, 45] {
        let mut frame = sentry_range();
        let exposed = (24..45).contains(&tick);
        let from = aim_at(&frame.players[0]);
        let to = aim_at(&frame.players[1]);
        frame.tick = tick;
        assert_eq!(frame.terrain().transmission(from, to, None) > 0, exposed);
        frame.tick -= 1;
        fire(&mut Combat::default(), &mut frame, Weapon::Sniper);
        assert_eq!(frame.players[1].hp < MAX_HEALTH, exposed);
        assert_eq!(frame.destruction.damage(0) > 0, exposed);
        assert_eq!(frame.destruction.broken(0), exposed);
    }
}

#[test]
fn throw_forecast_uses_sentry_exposure_on_impact() {
    for (launch, exposed) in [(22, true), (43, false)] {
        let mut frame = sentry_range();
        frame.players.truncate(1);
        frame.tick = launch;
        let from = aim_at(&frame.players[0]);
        let aim = Point::new(132, 15, from.z);
        let forecast =
            crate::arena::combat::predict_throw(frame.terrain(), Weapon::Smoke, from, aim);
        assert_eq!(frame.destruction, State::default());
        let mut combat = Combat::default();
        combat.step(
            &mut frame,
            &[Command {
                aim,
                fire: true,
                weapon: Some(Weapon::Smoke),
                ..Default::default()
            }],
        );
        for _ in 0..3 * HZ {
            tick(&mut combat, &mut frame, &[]);
            if !frame.smokes.is_empty() {
                break;
            }
        }
        assert_eq!(frame.destruction.broken(0), exposed);
        assert_eq!(frame.smokes[0].pos, forecast);
        assert_eq!(forecast.y < 124, exposed);
    }
}

#[test]
fn thin_pane_limit_is_shared_across_ticks_for_fast_and_slow_rounds() {
    for layers in [MAX_PENETRATIONS, MAX_PENETRATIONS + 1] {
        let panels = (0..layers)
            .map(|i| {
                let y = 99 + i * 14;
                serde_json::json!({
                    "min": [64, y, 0], "max": [192, y + 2, 64],
                    "material": "Glass", "tag": "slat"
                })
            })
            .collect();
        let mut pistol = panel_range(serde_json::Value::Array(panels));
        let mut sniper = pistol.clone();
        let impacts = pistol_contacts(&mut pistol);
        fire(&mut Combat::default(), &mut sniper, Weapon::Sniper);
        assert!(pistol.tick > 1);
        assert_eq!(impacts.len(), layers);
        assert_eq!(
            pistol.players[1].hp < MAX_HEALTH,
            layers <= MAX_PENETRATIONS
        );
        assert_eq!(
            sniper.players[1].hp < MAX_HEALTH,
            layers <= MAX_PENETRATIONS
        );
    }
}

#[test]
fn a_survivor_receives_impulse_only_from_explosive_weapons() {
    use crate::arena::{
        combat::{blast_radius, BULLET_SPEED},
        Projectile,
    };
    for weapon in [Weapon::Pistol, Weapon::MachineGun, Weapon::Shotgun] {
        let mut frame = panel_range(serde_json::json!([]));
        frame.ordnance.push(Projectile {
            owner: 0,
            weapon,
            pos: aim_at(&frame.players[1]) + Point::new(0, RADIUS + 2, 0),
            velocity: Point::new(0, -BULLET_SPEED, 0),
            expires: HZ,
            ..Default::default()
        });
        tick(&mut Combat::default(), &mut frame, &[]);
        let victim = &frame.players[1];
        assert!((1..MAX_HEALTH).contains(&victim.hp), "{weapon:?}");
        assert_eq!(victim.velocity, Point::default(), "{weapon:?}");
    }
    for weapon in [
        Weapon::Rocket,
        Weapon::Explosive,
        Weapon::Mine,
        Weapon::Smoke,
        Weapon::Flash,
    ] {
        let mut frame = panel_range(serde_json::json!([]));
        let offset = blast_radius(weapon) * 4 / 5;
        frame.ordnance.push(Projectile {
            owner: 0,
            weapon,
            pos: frame.players[1].pos + Point::new(0, offset, 8),
            expires: 1,
            ..Default::default()
        });
        tick(&mut Combat::default(), &mut frame, &[]);
        let victim = &frame.players[1];
        if matches!(weapon, Weapon::Smoke | Weapon::Flash) {
            assert_eq!(victim.velocity, Point::default());
            assert_eq!(victim.hp, MAX_HEALTH);
        } else {
            assert!((1..MAX_HEALTH).contains(&victim.hp), "{weapon:?}");
            assert!(victim.velocity.y < 0 && victim.velocity.z > 0, "{weapon:?}");
        }
    }
}
