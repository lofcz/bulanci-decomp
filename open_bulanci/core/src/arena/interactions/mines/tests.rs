use super::*;
use crate::arena::{content::Playtest, map_id, Command, Event, Phase, Weapon, SOLO};
use serde_json::json;
use std::sync::Arc;

fn map(points: Vec<Point>) -> Frame {
    let id = map_id("retail_exitus").unwrap();
    let mut source = Map::source(id);
    source["interactions"] = json!({"mines":points});
    let map = Arc::new(Map::preview(&source).unwrap());
    Frame {
        map: id,
        playtest: Some(Playtest(map)),
        phase: Phase::Live,
        ..Default::default()
    }
}

fn world_step(combat: &mut Combat, frame: &mut Frame) -> usize {
    frame.tick += 1;
    frame.events.clear();
    let commands = vec![Command::default(); frame.players.len()];
    combat.step(frame, &commands);
    assert!(frame
        .interactions
        .valid(frame.map(), frame.players.len(), frame.tick));
    frame
        .events
        .iter()
        .filter(|e| {
            matches!(
                e,
                Event::Blast {
                    weapon: Weapon::Mine,
                    ..
                }
            )
        })
        .count()
}

#[test]
fn clusters_are_indexed_once_and_fire_only_after_two_seconds_of_live_play() {
    let ground = Point::new(768, 672, 0);
    let far = Point::new(1104, 272, 0);
    let mut frame = map(vec![ground, ground, far]);
    let mut combat = Combat::default();
    let mut player = Actor {
        connected: true,
        team: SOLO,
        ..Default::default()
    };
    player.spawn(ground, 0);
    frame.players.push(player);
    for _ in 1..MINE_ARM_TICKS {
        assert_eq!(world_step(&mut combat, &mut frame), 0);
        assert!(frame.ordnance.is_empty());
        assert_eq!(frame.mines_near(ground, 30).count(), 2);
        assert_eq!(frame.mines().count(), 3);
    }
    assert_eq!(world_step(&mut combat, &mut frame), 2);
    assert_eq!(frame.mines().count(), 1);
    assert!(!frame.players[0].alive());
    assert_eq!(frame.players[0].kills, 0);
    frame.tick += 90 * crate::arena::HZ;
    assert_eq!(world_step(&mut combat, &mut frame), 0);
    assert_eq!(frame.mines().count(), 1);
}

#[test]
fn blast_chains_are_bounded_and_resume_at_the_same_detonation_after_seek() {
    let ground = Point::new(768, 672, 0);
    let count = 1253;
    let mut frame = map(vec![ground; count]);
    let mut combat = Combat::default();
    world_step(&mut combat, &mut frame);
    frame.tick = MINE_ARM_TICKS;
    frame.ordnance.push(Projectile {
        pos: ground + Point::new(12, 0, 1),
        owner: 0,
        weapon: Weapon::Explosive,
        expires: frame.tick,
        ..Default::default()
    });
    let mut total = world_step(&mut combat, &mut frame);
    assert_eq!(total, CHAIN_BUDGET);
    let packed = postcard::to_allocvec(&frame.interactions).unwrap();
    assert!(packed.len() < 512);
    let mut replay = frame.clone();
    replay.interactions = postcard::from_bytes(&packed).unwrap();
    let mut rewind = combat.clone();
    for _ in 0..count.div_ceil(CHAIN_BUDGET) {
        let n = world_step(&mut combat, &mut frame);
        assert!(n <= CHAIN_BUDGET);
        total += n;
        assert_eq!(n, world_step(&mut rewind, &mut replay));
        assert_eq!(frame, replay);
    }
    assert_eq!(total, count);
    assert_eq!(frame.mines().count(), 0);
}

#[test]
fn deployed_and_authored_mines_relay_blasts_without_igniting_fresh_charges() {
    let left = Point::new(768, 672, 0);
    let right = left + Point::new(60, 0, 0);
    for (fixed, planted) in [(left, right), (right, left)] {
        let mut frame = map(vec![fixed]);
        let mut combat = Combat::default();
        world_step(&mut combat, &mut frame);
        frame.tick = MINE_ARM_TICKS;
        let fresh = Projectile {
            owner: 1,
            ..Projectile::map_mine(3, right + Point::new(24, 0, 0), frame.tick)
        };
        frame.ordnance = vec![
            fresh,
            Projectile {
                owner: 1,
                ..Projectile::map_mine(2, planted, 0)
            },
            Projectile {
                id: 1,
                weapon: Weapon::Rocket,
                pos: left + Point::new(-72, 0, 1),
                expires: frame.tick,
                ..Default::default()
            },
        ];
        let total: usize = (0..3).map(|_| world_step(&mut combat, &mut frame)).sum();
        assert_eq!(total, 2);
        assert_eq!(frame.mines().count(), 0);
        assert_eq!(frame.ordnance, vec![fresh]);
    }
}

#[test]
fn only_damaging_blasts_prime_armed_player_mines_in_either_projectile_order() {
    let ground = Point::new(768, 672, 0);
    for weapon in [Weapon::Explosive, Weapon::Flash, Weapon::Smoke] {
        for reverse in [false, true] {
            let mut frame = map(vec![]);
            frame.tick = MINE_ARM_TICKS;
            let mut combat = Combat::default();
            let planted = Projectile {
                owner: 1,
                ..Projectile::map_mine(1, ground, 0)
            };
            frame.ordnance = vec![
                planted,
                Projectile {
                    pos: ground + Point::new(40, 0, 2),
                    weapon,
                    expires: frame.tick,
                    ..Default::default()
                },
            ];
            if reverse {
                frame.ordnance.reverse();
            }
            assert_eq!(world_step(&mut combat, &mut frame), 0);
            assert_eq!(frame.ordnance[0].owner, planted.owner);
            assert_eq!(frame.ordnance[0].id, planted.id);
            let detonates = weapon == Weapon::Explosive;
            assert_eq!(world_step(&mut combat, &mut frame), usize::from(detonates));
            assert_eq!(frame.ordnance.is_empty(), detonates);
        }
    }
}

#[test]
fn observers_see_the_arm_light_only_once_their_playhead_reaches_the_deadline() {
    let ground = Point::new(768, 672, 0);
    let mut before = map(vec![ground]);
    assert_eq!(
        before.mines_near(ground, 30).count(),
        before.mines().count()
    );
    world_step(&mut Combat::default(), &mut before);
    before.tick = MINE_ARM_TICKS - 2;
    let mut after = before.clone();
    after.tick = MINE_ARM_TICKS + 2;
    let mut view = after.clone();
    view.tick += 3 * crate::arena::HZ;
    for (time, armed) in [(0.25, false), (0.5, true), (1., true)] {
        crate::arena::net::interpolate(&mut view, &before, &after, time, None);
        assert_eq!(
            crate::arena::combat::armed(&view.mines().next().unwrap(), view.tick),
            armed
        );
    }
}

#[test]
fn shopping_time_never_starts_the_arming_clock() {
    use crate::arena::{Arena, Mode, Settings};

    let level = Map::get(map_id("retail_exitus").unwrap());
    let point = *level
        .drops
        .iter()
        .find(|p| {
            level
                .spawns
                .iter()
                .flatten()
                .all(|s| p.distance_squared(*s) > i64::from(MINE_PROXIMITY).pow(2))
        })
        .unwrap();
    let settings = Settings {
        economy: true,
        ..Settings::new(Mode::Competitive)
    };
    let mut game = Arena::create(settings, map(vec![point]).playtest).unwrap();
    let commands = vec![Command::default(); game.frame.players.len()];
    let wait = |arena: &Arena| {
        arena
            .frame
            .mines()
            .next()
            .unwrap()
            .mine_arm_ticks_left(arena.frame.tick)
    };
    while game.frame.phase == Phase::Warmup {
        assert_eq!(wait(&game), MINE_ARM_TICKS);
        game.step(&commands);
    }
    for left in (0..MINE_ARM_TICKS).rev() {
        assert_eq!(wait(&game), left);
        game.step(&commands);
    }
}

#[test]
fn the_viewer_only_receives_known_live_mines() {
    let mut frame = map(vec![Point::new(768, 672, 0), Point::new(1008, 672, 0)]);
    let mut actor = Actor {
        connected: true,
        team: SOLO,
        ..Actor::default()
    };
    actor.spawn(Point::new(608, 672, 0), 0);
    frame.players.push(actor);
    world_step(&mut Combat::default(), &mut frame);
    let seen = |frame: &Frame| crate::arena::net::perspective(frame, 0).0.mines().count();
    assert_eq!(seen(&frame), 2);
    frame.smokes.push(crate::arena::Smoke {
        pos: Point::new(1008, 672, 0),
        expires: frame.tick + crate::arena::combat::SMOKE_TICKS,
    });
    assert_eq!(seen(&frame), 1);
    frame.players[0].flash_until = frame.tick + 1;
    assert_eq!(seen(&frame), 0);
    assert_eq!(frame.mines().count(), 2);
}
