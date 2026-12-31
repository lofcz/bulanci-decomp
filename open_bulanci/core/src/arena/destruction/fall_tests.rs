use super::*;
use crate::arena::combat::HEIGHT;
use serde_json::json;

fn shelf(height: i32, material: Material, mass: u32) -> Frame {
    let mut scene = panel_range(json!([
        {"min":[80,112,0],"max":[96,144,height],"material":"Glass","tag":"support"},
        {"min":[80,112,height],"max":[168,144,height+18],"material":material,"mass_grams":mass,"tag":"shelf"}
    ]));
    scene.players[0].spawn(Point::new(132, 128, 0), 0);
    scene.players[1].spawn(Point::new(132, 24, 0), 0);
    assert!(scene.terrain().fits(scene.players[0].pos));
    scene
}

fn result(height: i32, material: Material, mass: u32, escape: bool) -> Frame {
    let mut scene = shelf(height, material, mass);
    break_part(&mut scene, 0);
    let mut combat = Combat::default();
    let command = Command {
        my: i8::from(escape),
        dash: escape,
        ..Default::default()
    };
    for _ in 0..HZ {
        tick(&mut combat, &mut scene, &[command]);
        if !scene.destruction.has_falls() {
            return scene;
        }
    }
    panic!("fall should resolve in the first second")
}

#[test]
fn a_fast_falling_load_cannot_cross_an_airborne_player_between_ticks() {
    let flight = (1..HZ * 10)
        .find(|&t| drop_distance(t) - drop_distance(t - 1) > HEIGHT + 2)
        .unwrap();
    let height = drop_distance(flight);
    let mut scene = shelf(height, Material::Timber, 42_000);
    break_part(&mut scene, 0);
    let last = (1..HZ * 10)
        .find(|&t| {
            scene
                .destruction
                .falling(scene.map(), t)
                .next()
                .unwrap()
                .drop
                >= height
        })
        .unwrap();
    scene.tick = last - 1;
    scene.players[0].pos.z = 2;
    assert!(scene.terrain().fits(scene.players[0].pos));
    tick(&mut Combat::default(), &mut scene, &[]);
    assert!(scene.players[0].pos.z > 0);
    assert_eq!(scene.players[0].hp, 0);
    assert!(!scene.destruction.has_falls());
}

#[test]
fn riding_on_top_of_a_thin_falling_platform_never_counts_as_a_crush() {
    let mut scene = panel_range(json!([
        {"min":[80,112,0],"max":[96,144,128],"material":"Glass","tag":"support"},
        {"min":[80,112,128],"max":[168,144,130],"material":"Steel","mass_grams":42000,"tag":"platform"}
    ]));
    let atop = Point::new(132, 128, 130);
    scene.players[0].spawn(atop, 0);
    assert_eq!(scene.terrain().support(atop), atop.z);
    break_part(&mut scene, 0);
    let mut combat = Combat::default();
    for _ in 0..HZ {
        tick(&mut combat, &mut scene, &[]);
        assert_eq!(scene.players[0].hp, MAX_HEALTH);
    }
    assert!(!scene.destruction.has_falls());
    assert_eq!(scene.players[0].pos.z, 0);
}

#[test]
fn overhead_load_scales_with_mass_height_and_stiffness_but_allows_a_dash() {
    let heavy = result(80, Material::Timber, 42_000, false);
    let low = result(48, Material::Timber, 42_000, false);
    let light = result(80, Material::Timber, 12_000, false);
    let soft = result(80, Material::Canvas, 42_000, false);
    let lethal = result(96, Material::Steel, 80_000, false);
    let escaped = result(80, Material::Timber, 42_000, true);
    let hp = |f: &Frame| f.players[0].hp;
    assert!((1..MAX_HEALTH).contains(&hp(&heavy)));
    for lower in [&low, &light, &soft] {
        assert!(hp(&heavy) < hp(lower) && hp(lower) < MAX_HEALTH);
    }

    assert_eq!(hp(&lethal), 0);
    assert!(matches!(
        lethal.events.last(),
        Some(Event::Kill {
            killer: COLLAPSE,
            victim: 0,
            ..
        })
    ));
    assert_eq!(hp(&escaped), MAX_HEALTH);
    assert!(escaped.players[0].pos.y > 144 + RADIUS);
    assert!(heavy.players[0].velocity.x > low.players[0].velocity.x);
    assert!(heavy.tick >= HZ / 4 && heavy.tick < escaped.tick);
    assert!(heavy
        .events
        .iter()
        .any(|e| matches!(e,Event::Impact(hit) if hit.broken && hit.pos.z.abs_diff(HEIGHT) <= 4)));
    for state in [&heavy, &low, &light, &soft, &lethal, &escaped] {
        assert_eq!(state.players[1].hp, MAX_HEALTH);
    }
}

#[test]
fn descending_cover_stops_shots_then_strikes_the_platform_above_players() {
    for (ramp, top) in [("Flat", 64), ("East", 52), ("North", 55)] {
        let mut source = empty_source();
        source["solids"] = json!([[[85, 88, 40], [181, 152, 64], ramp, "Steel"]]);
        source["parts"] = json!([
            {"min":[64,110,0],"max":[80,146,96],"material":"Glass","tag":"support"},
            {"min":[70,110,96],"max":[133,146,116],"material":"Stone","tag":"beam","mass_grams":110000}
        ]);
        let map = Map::preview(&source).unwrap();
        let mut frame = Frame {
            playtest: Some(crate::arena::content::Playtest(std::sync::Arc::new(map))),
            mode: Mode::Lives,
            phase: Phase::Live,
            players: vec![participant(0, Point::new(112, 128, 0))],
            ..Default::default()
        };
        break_part(&mut frame, 0);
        let mut combat = Combat::default();
        let mut in_flight = false;
        while frame.destruction.has_falls() && frame.tick < HZ {
            tick(&mut combat, &mut frame, &[]);
            let state = frame.destruction.falling(frame.map(), frame.tick).next();

            if let Some(state) = state {
                assert_eq!(state.floor, top);
                if state.drop >= 20 {
                    let from = Point::new(112, 60, 106 - state.drop);
                    let to = Point::new(112, 180, 106 - state.drop);
                    assert!(!frame.terrain().clear(from, to));
                    assert_eq!(frame.terrain().trace(from, to).unwrap().pos.y, 110);
                    assert!(frame
                        .terrain()
                        .clear(Point::new(112, 60, 106), Point::new(112, 180, 106)));
                    in_flight = true;
                }
            }
        }
        assert!(in_flight);
        assert!(frame
            .events
            .iter()
            .any(|e| matches!(e,Event::Impact(hit) if hit.pos.z==top)));
        assert_eq!(frame.players[0].hp, MAX_HEALTH);
        assert_eq!(frame.players[0].velocity, Point::default());
    }
}

#[test]
fn a_second_failure_extends_the_same_fall_without_hanging_in_midair() {
    let mut scene = panel_range(json!([
        {"min":[80,112,0],"max":[96,144,92],"material":"Glass","tag":"support"},
        {"min":[80,112,92],"max":[168,144,110],"material":"Timber","mass_grams":42000,"tag":"shelf"},
        {"min":[112,112,0],"max":[164,144,56],"material":"Glass","tag":"lower"}
    ]));
    break_part(&mut scene, 0);
    let mut combat = Combat::default();
    for _ in 0..HZ / 4 {
        tick(&mut combat, &mut scene, &[]);
    }
    let body = scene
        .destruction
        .falling(scene.map(), scene.tick)
        .next()
        .unwrap();
    assert!(body.drop > 0);
    assert_eq!(body.floor, 56);
    break_part(&mut scene, 2);
    while scene.tick < HZ && scene.destruction.has_falls() {
        tick(&mut combat, &mut scene, &[]);
    }
    assert!(scene
        .events
        .iter()
        .any(|e| matches!(e,Event::Impact(hit) if hit.pos.z == 0)));
    assert!(scene.tick < HZ * 3 / 4);
}

#[test]
fn adjacent_rafters_combine_into_one_capped_push_and_one_damage_event() {
    let mut scene = panel_range(json!([
        {"min":[80,112,0],"max":[96,144,74],"material":"Glass","tag":"post"},
        {"min":[80,112,74],"max":[168,128,92],"material":"Timber","mass_grams":24000,"tag":"beam"},
        {"min":[80,128,74],"max":[168,144,92],"material":"Timber","mass_grams":24000,"tag":"beam"}
    ]));
    scene.players[0].spawn(Point::new(132, 128, 0), 0);
    break_part(&mut scene, 0);
    let mut combat = Combat::default();
    while scene.tick < HZ && scene.destruction.has_falls() {
        tick(&mut combat, &mut scene, &[]);
    }
    let one = result(74, Material::Timber, 24_000, false);
    let hurt = |f: &Frame| MAX_HEALTH - f.players[0].hp;
    assert_eq!(hurt(&scene), 2 * hurt(&one));
    assert_eq!(broken(&scene), [1, 2]);
    assert_eq!(
        scene
            .events
            .iter()
            .filter(|e| matches!(
                e,
                Event::Hit {
                    player: COLLAPSE,
                    victim: 0,
                    ..
                }
            ))
            .count(),
        1
    );
    let launch = scene.players[0].velocity;
    assert!(launch.x > one.players[0].velocity.x);
    assert_eq!(launch.y, 0);
    assert!(launch.x <= crate::arena::content::tuning().movement.max_knockback);
}

#[test]
fn light_trimmings_fall_as_cosmetic_debris_only() {
    let mut scene = shelf(80, Material::Canvas, 200);
    break_part(&mut scene, 0);
    assert_eq!(broken(&scene), [0, 1]);
    assert!(!scene.destruction.has_falls());
    let mut debris = Debris::default();
    debris.observe(&scene);
    assert!(debris.fragments().any(|f| f.part() == 1));
}

fn warehouse_collapse() -> Frame {
    let mut parts =
        vec![json!({"min":[64,80,56],"max":[704,720,80],"material":"Glass","tag":"ledger"})];

    let mut players = Vec::new();
    for seat in 0..crate::arena::MAX_PLAYERS {
        let x = 96 + 64 * (seat % 10) as i32;
        let y = 112 + 64 * (seat / 10) as i32;
        players.push(participant(seat as u8, Point::new(x, y, 0)));
        parts.push(json!({"min":[x-16,y-16,80],"max":[x+16,y+16,112],"material":"Timber","mass_grams":42000,"tag":"crate"}));
    }
    parts.push(json!({"min":[64,80,80],"max":[80,96,96],"material":"Timber","mass_grams":6000,"tag":"parcel"}));
    let mut scene = panel_range(serde_json::Value::Array(parts));
    scene.players = players;
    scene
}

#[test]
fn collapse_size_is_bounded_and_filtering_never_exposes_unseen_parts() {
    let mut scene = warehouse_collapse();
    break_part(&mut scene, 0);
    let count = scene.destruction.falling(scene.map(), scene.tick).len();
    assert_eq!(count, scene.players.len());
    assert!(scene.destruction.shattered(count + 1));
    assert_eq!(count + broken(&scene).len(), scene.map().parts.len());
    let limited = scene.destruction.visible(|p| p == 1);
    assert!(limited.valid(scene.map()));
    assert_eq!(limited.falling(scene.map(), scene.tick).len(), 1);
    assert!(limited.descending(1) && !limited.descending(2));
    let mut combat = Combat::default();
    while scene.tick < HZ && scene.destruction.has_falls() {
        tick(&mut combat, &mut scene, &[]);
    }
    assert_eq!(
        scene.players.iter().filter(|p| p.hp < MAX_HEALTH).count(),
        count
    );
    assert_eq!(broken(&scene).len(), count);
    assert!(!scene.destruction.has_falls());
}

#[test]
#[ignore = "profiles simultaneous rigid loads in a full lobby"]
fn collapse_budget() {
    use std::time::{Duration, Instant};
    let setup = warehouse_collapse();
    let mut releases = Vec::new();
    let mut sweep = Vec::new();
    let mut impacts = Vec::new();
    for _ in 0..60 {
        let mut frame = setup.clone();
        let mut combat = Combat::default();
        let start = Instant::now();
        break_part(&mut frame, 0);
        releases.push(start.elapsed());
        while frame.tick < HZ && frame.destruction.has_falls() {
            let start = Instant::now();
            tick(&mut combat, &mut frame, &[]);
            let elapsed = start.elapsed();
            if frame.destruction.has_falls() {
                sweep.push(elapsed)
            } else {
                impacts.push(elapsed)
            }
        }
        assert!(!frame.destruction.has_falls());
    }
    for (stage, mut costs) in [
        ("release", releases),
        ("flight", sweep),
        ("impact", impacts),
    ] {
        costs.sort_unstable();
        let p95 = costs[costs.len() * 95 / 100];
        eprintln!(
            "100-player collapse {stage} median {:?} p95 {p95:?} max {:?}",
            costs[costs.len() / 2],
            costs.last().unwrap()
        );
        if !cfg!(debug_assertions) {
            assert!(p95 < Duration::from_secs(1) / HZ);
        }
    }
}

fn rack(scene: usize) -> (Frame, usize) {
    let level = Map::get(0);
    let (index, board) = level
        .parts
        .iter()
        .enumerate()
        .filter(|(_, part)| part.tag == "warehouse shelf")
        .nth(scene)
        .unwrap();
    let center = board.center();
    let mut frame = Frame {
        phase: Phase::Live,
        mode: Mode::Lives,
        tick: 20,
        players: vec![
            participant(0, Point::new(center.x + 3, center.y, 0)),
            participant(
                1,
                Point::new(center.x, center.y + if scene == 0 { 88 } else { -88 }, 0),
            ),
        ],
        ..Default::default()
    };
    for player in &mut frame.players {
        player.lives = 2;
    }
    for p in &frame.players {
        assert!(frame.terrain().fits(p.pos));
    }
    (frame, index)
}

fn shoot_rack(frame: &mut Frame, index: usize, combat: &mut Combat) {
    let map = &*frame.level();
    let board = &map.parts[index];
    for (n, &id) in board.supports().iter().enumerate() {
        let shot = Command {
            fire: true,
            scoped: true,
            weapon: Some(Weapon::Sniper),
            aim: map.parts[usize::from(id)].center(),
            ..Default::default()
        };
        while frame.tick + 1 < frame.players[1].fire_ready {
            tick(combat, frame, &[]);
        }
        tick(combat, frame, &[Command::default(), shot]);
        assert!(
            frame.destruction.broken(usize::from(id)),
            "support {id} {:?}",
            frame.events
        );
        assert_eq!(frame.destruction.descending(index as u16), n == 1);
    }
    assert_eq!(frame.players[0].hp, MAX_HEALTH);
}

#[test]
fn warehouse_shelf_can_be_dodged_on_either_route_and_preview_matches_flight() {
    for lane in 0..2 {
        let (mut frame, index) = rack(lane);
        let mut combat = Combat::default();
        shoot_rack(&mut frame, index, &mut combat);
        let map = &*frame.level();
        let hits = || map.parts[index].supports().iter().map(|&id| (id, u16::MAX));
        let release = frame.tick;

        let dash = Command {
            my: if lane == 0 { -1 } else { 1 },
            dash: true,
            ..Default::default()
        };
        for _ in 0..HZ {
            let time = frame.tick - release;
            let preview = State::preview_at(map, hits(), time);
            assert!(preview
                .falling(map, time)
                .eq(frame.destruction.falling(map, frame.tick)));
            tick(&mut combat, &mut frame, &[dash]);
        }
        assert!(!frame.destruction.has_falls());
        assert_eq!(frame.players[0].hp, MAX_HEALTH);
    }
}

#[test]
fn missing_the_impact_packet_predicts_crush_and_reconciles_the_same_damage() -> anyhow::Result<()> {
    for lane in 0..2 {
        let (mut frame, index) = rack(lane);
        let mut combat = Combat::default();
        shoot_rack(&mut frame, index, &mut combat);
        let release = frame.tick;
        let mut host = Replicator::default();
        let mut peer = Peer::new(Some(0));
        let mut client = Client::new(Some(0));
        let mut struck = false;
        for _ in 0..HZ {
            host.begin_tick(&frame);
            let delay = frame.tick - release;
            let packets = host.try_packets(&mut peer)?;
            if !(24..=31).contains(&delay) {
                for packet in packets {
                    assert!(packet.len() <= DATAGRAM_LIMIT);
                    client.receive(&packet)?;
                }
            }
            if delay == 32 {
                let latest = client.latest().unwrap();
                assert_eq!(latest.players[0].hp, frame.players[0].hp);
                assert!(latest.events.iter().any(|e| matches!(
                    e,
                    Event::Hit {
                        player: COLLAPSE,
                        victim: 0,
                        ..
                    }
                )));
                break;
            }
            let input = client.command(frame.tick + 1, Command::default());
            peer.accept(&input, frame.tick)?;
            let cmd = peer.command(frame.tick + 1);
            tick(&mut combat, &mut frame, &[cmd]);
            let predicted = client.view(f64::from(frame.tick)).unwrap();
            assert!(
                predicted
                    .destruction
                    .falling(predicted.map(), predicted.tick)
                    .eq(frame.destruction.falling(frame.map(), frame.tick)),
                "cover phase lane {lane} delay {delay}"
            );
            let player = &predicted.players[0];
            let truth = &frame.players[0];
            assert_eq!(player.hp, truth.hp, "lane {lane} delay {delay}");

            assert_eq!(player.velocity, truth.velocity, "lane {lane} delay {delay}");
            assert_eq!(player.pos, truth.pos, "lane {lane} delay {delay}");
            if truth.hp < MAX_HEALTH {
                struck = true;
                assert_eq!(client.latest().unwrap().players[0].hp, MAX_HEALTH);
            }
        }
        assert!(struck);
    }
    Ok(())
}

#[test]
fn spectators_use_the_interpolated_tick_to_sample_overhead_cover() {
    let (mut frame, index) = rack(0);
    let mut combat = Combat::default();
    shoot_rack(&mut frame, index, &mut combat);
    let release = frame.tick;
    while frame.tick < release + 20 {
        tick(&mut combat, &mut frame, &[]);
    }
    let previous = frame.clone();
    tick(&mut combat, &mut frame, &[]);
    let sampled = frame.clone();
    tick(&mut combat, &mut frame, &[]);
    let mut draw = frame.clone();
    crate::arena::net::interpolate(&mut draw, &previous, &frame, 0.5, None);
    let positions = |f: &Frame| f.destruction.falling(f.map(), f.tick).collect::<Vec<_>>();
    assert_ne!(positions(&previous), positions(&frame));
    assert_ne!(positions(&sampled), positions(&frame));
    assert_eq!(positions(&draw), positions(&sampled));
}

#[test]
fn the_dropping_beam_is_a_moving_ceiling_and_blocks_an_approach_at_height() {
    let mut scene = shelf(34, Material::Timber, 42_000);
    break_part(&mut scene, 0);
    let leap = Command {
        jump: true,
        ..Default::default()
    };
    let mut combat = Combat::default();
    tick(&mut combat, &mut scene, &[leap]);
    assert!(scene.players[0].pos.z <= 34 - HEIGHT);
    let runner = Point::new(132, 170, 34);
    assert_eq!(scene.terrain().walk(runner, 0, -28).y, 144 + RADIUS);
    assert!(!scene.terrain().fits(Point::new(132, 142, 34)));
    assert!(!scene.terrain().clear_pose(runner, Point::new(132, 82, 34)));
    while scene.tick < HZ && scene.destruction.has_falls() {
        tick(&mut combat, &mut scene, &[]);
        assert!(scene.terrain().fits(scene.players[0].pos));
    }
    assert!(scene.terrain().fits(Point::new(132, 142, 34)));
    assert!(scene.terrain().clear_pose(runner, Point::new(132, 82, 34)));
}

#[test]
fn shelf_contacts_split_by_overlap_and_can_drop_a_second_stack() {
    for (mass, expected) in [(26_000, true), (5_000, false)] {
        let mut frame = panel_range(json!([
            {"min":[80,100,0],"max":[96,140,106],"material":"Glass","tag":"tower"},
            {"min":[80,100,106],"max":[160,140,128],"material":"Steel","mass_grams":mass,"tag":"falling case"},
            {"min":[96,68,36],"max":[144,140,42],"material":"Glass","tag":"lower deck"},
            {"min":[144,100,36],"max":[160,140,42],"material":"Steel","tag":"beam"},
            {"min":[100,70,42],"max":[128,96,66],"material":"Timber","mass_grams":18_000,"tag":"spool"}
        ]));
        frame.players.clear();
        let map = frame.level();
        let mut combat = Combat::default();
        break_part(&mut frame, 0);
        assert!(frame.destruction.descending(1));
        let mut second = false;
        for _ in 0..2 * HZ {
            tick(&mut combat, &mut frame, &[]);
            let preview = State::preview_at(&map, [(0, u16::MAX)], frame.tick);
            assert_eq!(frame.destruction, preview);
            second |= frame.destruction.descending(4);
            if !frame.destruction.has_falls() {
                break;
            }
        }
        assert_eq!(second, expected);
        assert_eq!(frame.destruction.shattered(2), expected);
        assert_eq!(frame.destruction.shattered(4), expected);
        assert!(!frame.destruction.broken(3));
        assert!(frame.destruction.damage(3) > 0);
        assert!(frame.destruction.damage(2) > frame.destruction.damage(3));
    }
}

#[test]
fn suspended_loads_finish_after_a_round_without_changing_the_result() -> anyhow::Result<()> {
    use crate::arena::{Arena, Settings};
    for phase in [Phase::RoundOver, Phase::Finished] {
        let (mut frame, index) = rack(0);
        shoot_rack(&mut frame, index, &mut Combat::default());
        let mut game = Arena::new(Settings {
            seats: 2,
            ..Settings::new(Mode::Lives)
        })?;
        frame.phase = phase;
        frame.phase_end = frame.tick + HZ * 2;
        game.frame = frame;
        let mut hits = Vec::new();
        for _ in 0..HZ {
            game.step(&[Command::default(); 2]);
            assert_eq!(game.frame.phase, phase);
            assert!(game
                .frame
                .players
                .iter()
                .all(|actor| actor.hp == MAX_HEALTH));
            assert!(!game
                .frame
                .events
                .iter()
                .any(|e| matches!(e, Event::Hit { .. } | Event::Kill { .. })));
            hits.extend(broken(&game.frame));
        }
        assert!(hits.contains(&(index as u16)));
        assert!(!game.frame.destruction.has_falls());
    }
    Ok(())
}
