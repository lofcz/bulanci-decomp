use super::*;
use crate::arena::combat::{Combat, SUBPIXEL};
use crate::arena::{map_id, Command, Phase, SOLO};

fn scene(slug: &str) -> Frame {
    Frame {
        map: map_id(slug).unwrap(),
        phase: Phase::Live,
        tick: 100,
        seed: 414,
        ..Frame::default()
    }
}

fn add_player(frame: &mut Frame, pos: Point) {
    assert!(frame.terrain().fits(pos), "invalid start {pos:?}");
    let mut actor = Actor {
        connected: true,
        id: frame.players.len() as u8,
        team: SOLO,
        ..Actor::default()
    };
    actor.spawn(pos, 0);
    frame.players.push(actor);
}

#[test]
fn the_nest_lands_even_if_the_bird_was_hit_before_its_branch_gave_way() {
    use crate::arena::destruction::{record_impact, Impact};
    for prior in [false, true] {
        let mut frame = scene("retail_bedtime_story");
        let map = frame.level();
        let body = map.parts.iter().position(|p| p.tag == "nestling").unwrap();
        let branch = usize::from(map.parts[body].supports()[0]);
        let fall = map
            .interactions
            .animations
            .iter()
            .find(|c| c.on_break && c.part == Some(body as u16))
            .unwrap();
        let hit = |frame: &mut Frame, id: usize| {
            let part = &map.parts[id];
            record_impact(
                frame,
                Impact {
                    part: Some(id as u16),
                    pos: part.center(),
                    normal: Point::new(-1, 0, 0),
                    energy: u16::MAX,
                    material: part.material,
                    broken: false,
                },
            );
        };
        let altitude = |frame: &Frame| {
            fall.placement(
                &map,
                frame.tick,
                frame.seed,
                &frame.interactions,
                &frame.destruction,
            )
            .unwrap()
            .0
            .z
        };
        if prior {
            hit(&mut frame, body);
            frame.tick += HZ;
            assert_eq!(altitude(&frame), fall.anchor.z);
        }
        hit(&mut frame, branch);
        assert!(frame.destruction.broken(body));
        assert_eq!(altitude(&frame), fall.anchor.z);
        let reaction = &frame.interactions.reactions[0];
        assert_eq!(reaction.start, frame.tick - HZ * u32::from(prior));
        assert_eq!(reaction.detached, Some(frame.tick));
        assert!(frame.interactions.valid(&map, 0, frame.tick));
        let before = frame.clone();
        frame.tick += HZ / 2;
        assert!((1..fall.anchor.z).contains(&altitude(&frame)));
        if !prior {
            let damage =
                crate::arena::destruction::State::preview(&map, [(branch as u16, u16::MAX)]);
            let mut preview = State::default();
            preview.preview_collapses(&map, &damage);
            assert_eq!(damage, frame.destruction);
            assert_eq!(
                fall.placement(&map, HZ / 2, 0, &preview, &damage),
                fall.placement(
                    &map,
                    frame.tick,
                    frame.seed,
                    &frame.interactions,
                    &frame.destruction
                )
            );
        }
        let after = frame.clone();
        let mut view = frame.clone();
        crate::arena::net::interpolate(&mut view, &before, &after, 0.5, None);
        assert!(altitude(&view) > altitude(&after));
        assert!(altitude(&view) < altitude(&before));
        frame.tick += HZ;
        assert_eq!(altitude(&frame), 0);
        let packed = postcard::to_allocvec(&frame).unwrap();
        let replay: Frame = postcard::from_bytes(&packed).unwrap();
        assert_eq!(replay, frame);
        assert_eq!(altitude(&replay), 0);
    }
}

#[test]
fn landing_only_exits_do_not_teleport_or_hide_an_overlapping_source() {
    let mut frame = scene("retail_eight_bit");
    let mut src = Map::source(frame.map);
    let portals = src["interactions"]["portals"].as_array_mut().unwrap();
    portals[0]["exits"] = serde_json::json!([]);
    portals[1]["exits"] = serde_json::json!([0]);
    portals.insert(1, portals[1].clone());
    portals[1]["exits"] = serde_json::json!([]);
    let map = std::sync::Arc::new(Map::preview(&src).unwrap());
    map.interactions.validate(&map).unwrap();
    frame.playtest = Some(crate::arena::content::Playtest(map.clone()));
    let portals = &map.interactions.portals;
    let mut actor = Actor::default();
    actor.spawn(portals[1].landing, 0);
    assert!(teleport(&frame, &mut actor, Point::default()));
    assert_eq!(actor.pos, portals[0].landing);
    assert!(!teleport(&frame, &mut actor, Point::default()));
}

#[test]
fn portal_crossings_predict_the_same_exit_and_keep_aim_without_phantom_steps() {
    let source = scene("retail_eight_bit");
    let portals = &source.map().interactions.portals;
    assert_eq!(portals.len(), 3);
    for portal in portals {
        let mut frame = source.clone();
        let start = Point::new(portal.min.x - 1, portal.landing.y, 0);
        add_player(&mut frame, start);
        frame.players[0].velocity.x = 4 * SUBPIXEL;
        let cmd = Command {
            mx: 1,
            aim: start + Point::new(298, 0, HEIGHT / 2),
            fire: true,
            ..Command::default()
        };
        let mut predicted = frame.players[0].clone();
        Combat::predict(&frame, &mut predicted, cmd);
        Combat::default().step(&mut frame, &[cmd]);
        let actual = &frame.players[0];
        assert_eq!(&predicted, actual);
        assert!(portal
            .exits
            .iter()
            .any(|&id| actual.pos == portals[usize::from(id)].landing));
        assert_eq!(actual.velocity, Point::default());
        assert_eq!(actual.remainder, Point::default());
        assert!(!frame.events.iter().any(|e| matches!(e, Event::Step { .. })));
        assert!(frame
            .events
            .iter()
            .any(|e| matches!(e, Event::Shot { from, to, .. }
            if *from == actual.pos + Point::new(0,0,HEIGHT/2) && to.x > from.x && to.y == from.y)));
        assert!(!teleport(&frame, &mut predicted, actual.pos));
    }
}

#[test]
fn portal_falls_back_to_free_exit_and_never_telefrags() {
    let mut frame = scene("retail_eight_bit");
    let portals = &frame.level().interactions.portals;
    let source = &portals[0];
    add_player(&mut frame, source.landing);
    let start = Point::new(source.min.x - 1, source.landing.y, 0);
    let mut first = frame.players[0].clone();
    assert!(teleport(&frame, &mut first, start));
    add_player(&mut frame, first.pos);
    let mut second = frame.players[0].clone();
    assert!(teleport(&frame, &mut second, start));
    assert_ne!(first.pos, second.pos);
    add_player(&mut frame, second.pos);
    let mut stuck = frame.players[0].clone();
    assert!(!teleport(&frame, &mut stuck, start));
    assert_eq!(stuck.pos, source.landing);
}

#[test]
fn pipe_contacts_reemit_a_real_bullet_after_two_seconds_at_the_paired_outlet() {
    let source = scene("retail_steel_works");
    let pipes = &source.map().interactions.pipes;
    assert_eq!(pipes.len(), 5);
    for (inlet, pipe) in pipes.iter().enumerate() {
        let mut frame = source.clone();
        let muzzle = pipe.exit + Point::new(pipe.facing.x * 64, pipe.facing.y * 64, 0);
        add_player(&mut frame, muzzle - Point::new(0, 0, HEIGHT / 2));
        let fire = Command {
            fire: true,
            aim: pipe.exit,
            ..Command::default()
        };
        let mut combat = Combat::default();
        for tick in 0..30 {
            frame.tick += 1;
            frame.events.clear();
            combat.step(
                &mut frame,
                &[if tick == 0 { fire } else { Command::default() }],
            );
            if !frame.interactions.shots.is_empty() {
                break;
            }
        }
        let [shot] = frame.interactions.shots.as_slice() else {
            panic!("no delivery for {pipe:?} from {muzzle:?}");
        };
        let due = shot.due;
        assert_eq!(due, frame.tick + 2 * HZ);
        assert_eq!(usize::from(shot.inlet), inlet);
        let output = &pipes[usize::from(pipe.outlet)];
        let checkpoint = postcard::to_allocvec(&frame).unwrap();
        frame = postcard::from_bytes(&checkpoint).unwrap();
        while frame.tick < due {
            frame.tick += 1;
            frame.events.clear();
            combat.step(&mut frame, &[Command::default()]);
            if frame.tick < due {
                assert!(frame.ordnance.is_empty());
            }
        }
        let [bullet] = frame.ordnance.as_slice() else {
            panic!("no shot at {output:?}")
        };
        assert_eq!(bullet.owner, 0);
        assert_eq!(bullet.weapon, Weapon::Pistol);
        assert_eq!(
            (bullet.velocity.x.signum(), bullet.velocity.y.signum()),
            (output.facing.x, output.facing.y)
        );
        assert!(frame
            .events
            .iter()
            .any(|e| matches!(e, Event::Shot{from, ..} if *from==output.exit)));
    }
}

#[test]
fn wildlife_plays_each_track_in_sequence_and_shuffles_whole_takes_on_later_loops() {
    let source = scene("retail_bedtime_story");
    let mut animals = 0;
    for clip in &source.map().interactions.animations {
        if clip.variants.is_empty() {
            continue;
        }
        animals += 1;
        let sequence = |epoch: u32, seed| {
            let at = |i: u32| (i * clip.duration() * HZ).div_ceil(1000);
            let mut frames = (at(epoch)..at(epoch + 1))
                .map(|tick| {
                    clip.sample(tick, seed, &source.interactions, &source.destruction)
                        .unwrap()
                        .end_ms
                })
                .collect::<Vec<_>>();
            frames.dedup();
            frames
        };
        let original: Vec<_> = clip.frames.iter().map(|f| f.end_ms).collect();
        assert_eq!(sequence(0, 0), original);
        let mut orders = std::collections::BTreeSet::new();
        for seed in 0..16 {
            let order = sequence(17, seed);
            orders.insert(order.clone());
            assert_eq!(order, sequence(17, seed));
            for &first in &clip.variants {
                let from = usize::from(first);
                let end = clip
                    .variants
                    .iter()
                    .find(|&&i| i > first)
                    .map_or(original.len(), |&i| usize::from(i));
                let take = &original[from..end];
                assert!(order.windows(take.len()).any(|w| w == take));
            }
            assert_eq!(order.len(), original.len());
        }
        assert!(orders.len() > 1);
    }
    assert_eq!(animals, 3);
}

#[test]
fn foundry_crane_observes_the_seeded_delivery_delay_and_unload_pause_on_seek() {
    let source = scene("retail_steel_works");
    let crane = &source.map().interactions.animations[0];
    assert_eq!(crane.frames.len(), 120);
    assert_eq!(crane.duration(), 18_591);
    let at = |seed, tick| crane.sample(tick, seed, &source.interactions, &source.destruction);
    let mut observed = Vec::new();
    for seed in 0..7 {
        let start = (30..=60)
            .step_by(5)
            .find(|s| at(seed, s * HZ).is_some())
            .unwrap()
            * HZ;
        observed.push(start / HZ);
        assert!(at(seed, start - 1).is_none());
        assert_eq!(at(seed, start), crane.frames.first());
        assert_eq!(at(seed, start + HZ * 14), crane.frames.get(60));
        assert_eq!(at(seed, start + HZ * 5), crane.frames.get(60));
        assert_ne!(at(seed, start + HZ * 15), crane.frames.get(60));
        assert!(at(seed, start + HZ * 19).is_none());
    }
    observed.sort_unstable();
    assert_eq!(observed, [30, 35, 40, 45, 50, 55, 60]);
}

#[test]
fn bullets_cannot_hit_a_withdrawn_sentry_or_pass_a_closed_guard_shield() {
    for slug in ["retail_eight_bit", "retail_bedtime_story"] {
        let start = scene(slug);
        let map = start.level();
        let sentry = &map.interactions.sentries[0];
        let body = &map.parts[usize::from(sentry.body)];
        let target = Point::new(body.center().x, body.center().y, HEIGHT / 2);
        let lane = &sentry.lanes[usize::from(sentry.shield.is_some())];
        let from = Point::new(
            target.x + 168 * lane.facing.x,
            target.y + 168 * lane.facing.y,
            0,
        );
        let shoot = |frame: &mut Frame| {
            let mut combat = Combat::default();
            let input = Command {
                aim: target,
                fire: true,
                ..Command::default()
            };
            for i in 0..18 {
                combat.step(frame, &[if i == 0 { input } else { Command::default() }]);
                frame.tick += 1;
            }
        };
        let mut frame = start.clone();
        add_player(&mut frame, from);
        if let Some(shield) = sentry.shield {
            let screen = map
                .interactions
                .animations
                .iter()
                .find(|a| a.part == Some(shield))
                .unwrap();
            let image = |frame: &Frame| {
                screen.sample(
                    frame.tick,
                    frame.seed,
                    &frame.interactions,
                    &frame.destruction,
                )
            };
            assert_eq!(image(&frame), screen.frames.first());
            shoot(&mut frame);
            assert!(frame.destruction.damage(shield.into()) > 0);
            assert!(!frame.destruction.broken(shield.into()));
            assert_eq!(image(&frame), screen.frames.get(1));
            shoot(&mut frame);
            assert!(frame.destruction.broken(shield.into()));
            let reaction = &frame.interactions.reactions[0];
            assert_eq!(reaction.part, shield);
            assert_eq!(
                screen.sample(
                    reaction.start,
                    frame.seed,
                    &frame.interactions,
                    &frame.destruction
                ),
                screen.frames.get(2)
            );
            assert_eq!(image(&frame), screen.frames.last());
            let bytes = postcard::to_allocvec(&frame).unwrap();
            let replay = postcard::from_bytes(&bytes).unwrap();
            assert_eq!(image(&replay), image(&frame));
            assert!(replay.interactions.valid(&map, 1, frame.tick));
        }
        shoot(&mut frame);
        assert!(frame
            .events
            .iter()
            .any(|e| matches!(e, Event::Impact(hit) if hit.part == Some(sentry.body))));
        assert_eq!(frame.destruction.damage(sentry.body.into()), 0);
        frame.tick = sentry.interval;
        tick(&mut frame);
        let exposed = sentry.exposure.unwrap()[0];
        frame.tick += exposed;
        assert!(can_damage(&frame, sentry.body));
        shoot(&mut frame);
        assert_eq!(frame.destruction.damage(sentry.body.into()), 34);
        if frame.destruction.broken(sentry.body.into()) {
            let fall = frame
                .interactions
                .reactions
                .iter()
                .find(|r| r.part == sentry.body)
                .unwrap();
            assert_eq!(fall.trigger, Some([0, 0]));
        }
    }
}

fn sentry_target(frame: &mut Frame, lane: &Lane) {
    add_player(
        frame,
        Point::new(
            lane.muzzle.x + lane.facing.x * 159,
            lane.muzzle.y + lane.facing.y * 159,
            0,
        ),
    );
}

#[test]
fn a_flanked_guard_waits_under_cover_then_commits_the_volley() {
    let mut scene = scene("retail_eight_bit");
    let map = scene.level();
    let guard = &map.interactions.sentries[0];
    assert!(scene
        .destruction
        .harm(&map, guard.shield.unwrap(), u16::MAX));
    let lanes = &guard.lanes;
    for (side, lane) in lanes.iter().enumerate() {
        let other = &lanes[1 - side];
        for flank in [
            Point::new(495, 82, 0),
            Point::new(454, 265, 0),
            Point::new(496, 256, 45),
            other.muzzle + Point::new(other.facing.x * 159, other.facing.y * 159, -other.muzzle.z),
        ] {
            let mut frame = scene.clone();
            sentry_target(&mut frame, lane);
            add_player(&mut frame, flank);
            frame.tick = guard.interval;
            tick(&mut frame);
            assert!(
                frame.interactions.watches.is_empty(),
                "{flank:?} did not hold lane {side}"
            );
            assert!(frame.events.is_empty());
            frame.players[1].hp = 0;
            frame.tick += guard.interval;
            tick(&mut frame);
            assert_eq!(frame.interactions.watches[0].lane, side as u16);
            frame.players[1].spawn(flank, frame.tick);
            frame.tick += guard.windup;
            tick(&mut frame);
            assert!(frame
                .events
                .iter()
                .any(|e| matches!(e,Event::Shot { from, .. } if *from==lane.muzzle)));
        }
    }
}

#[test]
fn legacy_sentries_pick_an_occupied_lane_and_validate_opt_in_exclusions() {
    let mut frame = scene("retail_eight_bit");
    let map = frame.level();
    let guard = &map.interactions.sentries[0];
    let mut data = crate::arena::map::Map::source(frame.map);
    let source = &mut data["interactions"]["sentries"][0];
    source.as_object_mut().unwrap().remove("exclusions");
    source.as_object_mut().unwrap().remove("crossfire_lockout");
    frame.playtest = Some(crate::arena::content::playtest(&data).unwrap());
    assert!(frame
        .destruction
        .harm(&map, guard.shield.unwrap(), u16::MAX));
    for lane in &guard.lanes {
        sentry_target(&mut frame, lane);
    }
    frame.tick = guard.interval;
    tick(&mut frame);
    assert_eq!(frame.interactions.watches.len(), 1);
    let mut settings = guard.clone();
    settings.exclusions[0].min.x = -1;
    assert!(settings.validate(&map).is_err());
    settings.exclusions = vec![guard.exclusions[0].clone(); Sentry::MAX_EXCLUSIONS + 1];
    assert!(settings.validate(&map).is_err());
}

#[test]
fn an_empty_lane_sends_the_mouse_back_under_cover_but_cannot_cancel_guard_buckshot() {
    for (slug, retreat) in [("retail_bedtime_story", true), ("retail_eight_bit", false)] {
        let start = scene(slug);
        let map = start.level();
        let sentry = &map.interactions.sentries[0];
        for (i, lane) in sentry.lanes.iter().enumerate() {
            let mut frame = start.clone();
            if let Some(shield) = sentry.shield {
                assert!(frame.destruction.harm(&map, shield, u16::MAX));
            }
            sentry_target(&mut frame, lane);
            frame.tick = sentry.interval;
            tick(&mut frame);
            assert_eq!(frame.interactions.watches[0].lane, i as u16);
            frame.players[0].pos = Point::new(72, 686, 0);
            assert!(frame.terrain().fits(frame.players[0].pos));
            frame.tick += sentry.windup;
            tick(&mut frame);
            assert_eq!(frame.ordnance.is_empty(), retreat);
            assert_eq!(can_damage(&frame, sentry.body), !retreat);
            let track = map
                .interactions
                .animations
                .iter()
                .find(|a| !a.on_break && a.trigger == Some([0, i as u16]))
                .unwrap();
            let sample = |f: &Frame| track.sample(f.tick, f.seed, &f.interactions, &f.destruction);
            let marker = if retreat { 15 } else { 10 };
            assert_eq!(sample(&frame), track.frames.get(marker));
            let bytes = postcard::to_allocvec(&frame).unwrap();
            let mut replay: Frame = postcard::from_bytes(&bytes).unwrap();
            assert_eq!(sample(&replay), sample(&frame));
            replay.tick += sentry.duration
                - if retreat {
                    sentry.exposure.unwrap()[1]
                } else {
                    sentry.windup
                };
            tick(&mut replay);
            assert!(replay.interactions.watches.is_empty());
            assert!(sample(&replay).is_none());
        }
    }
}

#[test]
fn sentries_telegraph_every_shot_then_fire_visible_world_projectiles() {
    for slug in ["retail_bedtime_story", "retail_eight_bit"] {
        let start = scene(slug);
        let map = start.level();
        let layout = &map.interactions;
        let [sentry] = layout.sentries.as_slice() else {
            panic!("no sentry")
        };
        for (i, lane) in sentry.lanes.iter().enumerate() {
            let mut frame = start.clone();
            let mut combat = Combat::default();
            let input = &[Command::default()];
            sentry_target(&mut frame, lane);
            frame.tick = sentry.interval;
            if let Some(shield) = sentry.shield {
                combat.step(&mut frame, input);
                assert!(frame.interactions.watches.is_empty());
                assert!(frame.destruction.harm(&map, shield, u16::MAX));
                frame.tick += sentry.interval;
            }
            let start_tick = frame.tick;
            assert!(!can_damage(&frame, sentry.body));
            assert!(layout
                .animations
                .iter()
                .filter(|a| a.trigger.is_some())
                .all(|a| a
                    .sample(
                        frame.tick,
                        frame.seed,
                        &frame.interactions,
                        &frame.destruction
                    )
                    .is_none()));
            combat.step(&mut frame, input);
            let watch = Watch {
                index: 0,
                lane: i as u16,
                start: start_tick,
            };
            assert_eq!(
                frame.interactions.watches,
                vec![watch.clone()],
                "{slug}: {i}"
            );
            assert!(frame.interactions.valid(&map, 1, frame.tick));
            let checkpoint = postcard::to_allocvec(&frame).unwrap();
            frame = postcard::from_bytes(&checkpoint).unwrap();
            let animation = layout
                .animations
                .iter()
                .find(|a| a.trigger == Some([0, i as u16]))
                .unwrap();
            assert!(animation
                .sample(
                    frame.tick,
                    frame.seed,
                    &frame.interactions,
                    &frame.destruction
                )
                .is_some());
            let mut eliminated = frame.clone();
            assert!(eliminated.destruction.harm(&map, sentry.body, u16::MAX));
            assert!(animation
                .sample(
                    eliminated.tick,
                    eliminated.seed,
                    &eliminated.interactions,
                    &eliminated.destruction
                )
                .is_none());
            eliminated.tick += sentry.windup;
            combat.step(&mut eliminated, input);
            assert!(eliminated.interactions.watches.is_empty());
            assert!(eliminated.ordnance.is_empty());
            let mut invalid = frame.interactions.clone();
            invalid.watches.push(watch);
            assert!(!invalid.valid(&map, 1, frame.tick));
            let hit_points = frame.players[0].hp;
            let [expose, retract] = sentry.exposure.unwrap();
            while frame.tick < start_tick + sentry.duration {
                frame.tick += 1;
                frame.events.clear();
                combat.step(&mut frame, input);
                assert_eq!(
                    can_damage(&frame, sentry.body),
                    (expose..retract).contains(&(frame.tick - start_tick))
                );
                let due = frame.tick == start_tick + sentry.windup;
                assert_eq!(frame.events.iter().any(|e| matches!(e, Event::Shot { player, weapon, from, .. }
                    if usize::from(*player) == MAX_PLAYERS && *weapon == sentry.weapon && *from == lane.muzzle)), due);
                if due {
                    assert_eq!(
                        frame.ordnance.len(),
                        if sentry.weapon == Weapon::Shotgun {
                            PELLETS as usize
                        } else {
                            1
                        }
                    );
                }
            }
            assert!(frame.players[0].hp < hit_points, "{slug} lane {i} missed");
            assert!(frame.interactions.watches.is_empty());
            assert!(animation
                .sample(
                    frame.tick,
                    frame.seed,
                    &frame.interactions,
                    &frame.destruction
                )
                .is_none());
        }
    }
}
