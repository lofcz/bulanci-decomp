use super::*;
use crate::arena::{
    combat::{Combat, MINE_ARM_TICKS, MINE_PROXIMITY},
    content::Playtest,
    destruction,
    interactions::mines,
    map_id, Projectile, MAX_HEALTH,
};
use serde_json::json;
use std::sync::Arc;

fn arrivals(mut map: Map, base: Point, fallback: Point) -> Frame {
    map.spawns[0] = vec![base];
    map.drops = vec![fallback];
    Frame {
        tick: 1,
        map: map.id,
        playtest: Some(Playtest(Arc::new(map))),
        phase: Phase::Live,
        mode: Mode::Tdm,
        players: vec![Actor {
            connected: true,
            team: 0,
            respawn_at: 1,
            ..Actor::default()
        }],
        ..Frame::default()
    }
}

#[test]
fn respawns_avoid_both_types_of_armed_mines_without_suppressing_the_trap() {
    let source = Map::source(map_id("retail_exitus").unwrap());
    for authored in [false, true] {
        let mut source = source.clone();
        let base = Point::new(768, 672, 0);
        let fallback = Point::new(1008, 672, 0);
        source["interactions"] = json!({"mines": if authored {vec![base]} else {vec![]}});
        let mut frame = arrivals(Map::preview(&source).unwrap(), base, fallback);
        let mut combat = Combat::default();
        combat.step(&mut frame, &[]);
        if !authored {
            frame.ordnance.push(Projectile {
                owner: 1,
                ..Projectile::map_mine(1, base, 0)
            });
        }
        let mut cold = frame.clone();
        respawns(&mut cold);
        assert_eq!(cold.players[0].pos, base);
        frame.tick = MINE_ARM_TICKS;
        respawns(&mut frame);
        assert_eq!(frame.players[0].pos, fallback);
        combat.step(&mut frame, &[]);
        assert_eq!(frame.players[0].hp, MAX_HEALTH);
        frame.players[0].pos = base;
        frame.tick += 1;
        combat.step(&mut frame, &[]);
        assert!(frame.players[0].hp < MAX_HEALTH);
    }
}

#[test]
fn respawns_consider_a_queued_chain_beyond_the_pressure_radius() {
    let mut source = Map::source(map_id("retail_exitus").unwrap());
    let mine = Point::new(768, 672, 0);
    let base = mine + Point::new(MINE_PROXIMITY + 1, 0, 0);
    let fallback = Point::new(1008, 672, 0);
    source["interactions"] = json!({"mines":[mine]});
    let mut frame = arrivals(Map::preview(&source).unwrap(), base, fallback);
    let mut combat = Combat::default();
    combat.step(&mut frame, &[]);
    frame.tick = MINE_ARM_TICKS;
    let mut quiet = frame.clone();
    respawns(&mut quiet);
    assert_eq!(quiet.players[0].pos, base);
    mines::blast(&mut frame, mine + Point::new(0, 0, 2), MINE_PROXIMITY);
    frame.tick += 1;
    respawns(&mut frame);
    assert_eq!(frame.players[0].pos, fallback);
    combat.step(&mut frame, &[]);
    assert_eq!(frame.players[0].hp, MAX_HEALTH);
    assert_eq!(frame.mines().count(), 0);
}

#[test]
fn active_guard_and_mouse_lanes_lose_spawn_priority_until_disabled() {
    for slug in ["retail_eight_bit", "retail_bedtime_story"] {
        let map = Map::preview(&Map::source(map_id(slug).unwrap())).unwrap();
        let sentry = map.interactions.sentries[0].clone();
        let lane = &sentry.lanes[0];
        let base = Point::new(
            lane.muzzle.x + lane.facing.x * 159,
            lane.muzzle.y + lane.facing.y * 159,
            0,
        );
        let fallback = map
            .drops
            .iter()
            .copied()
            .find(|&p| {
                sentry
                    .lanes
                    .iter()
                    .all(|l| p.x < l.min.x || p.x > l.max.x || p.y < l.min.y || p.y > l.max.y)
            })
            .unwrap();
        let mut frame = arrivals(map, base, fallback);
        frame.tick = sentry.interval;
        if let Some(shield) = sentry.shield {
            let mut closed = frame.clone();
            respawns(&mut closed);
            assert_eq!(closed.players[0].pos, base);
            frame.destruction = destruction::State::preview(frame.map(), [(shield, u16::MAX)]);
        }
        let mut active = frame.clone();
        respawns(&mut active);
        assert_eq!(active.players[0].pos, fallback);
        Combat::default().step(&mut active, &[]);
        assert!(active.interactions.watches.is_empty());
        frame.destruction = destruction::State::preview(
            frame.map(),
            sentry
                .shield
                .into_iter()
                .chain([sentry.body])
                .map(|id| (id, u16::MAX)),
        );
        respawns(&mut frame);
        assert_eq!(frame.players[0].pos, base);
    }
}
