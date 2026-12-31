use super::*;
use std::collections::HashSet;

#[test]
fn authored_callouts_cover_landings_objectives_and_stacked_routes() -> Result<()> {
    use crate::arena::content::NAVIGATION_CELL;
    let mid = |tile| tile * NAVIGATION_CELL + NAVIGATION_CELL / 2;
    for (slug, center, floors) in [
        (
            "mill",
            (32, 24),
            &[(0, "Under Bridge"), (96, "Steel Bridge")][..],
        ),
        (
            "grove",
            (128, 127),
            &[(0, "Stone Tunnel"), (96, "Stone Bridge")][..],
        ),
        (
            "fair",
            (36, 28),
            &[(0, "Under Bridge"), (96, "Stone Bridge")][..],
        ),
        (
            "castle",
            (45, 37),
            &[(0, "Low Crossing"), (64, "Gallery"), (128, "High Bridge")][..],
        ),
        (
            "rooftops",
            (53, 37),
            &[(0, "Underpass"), (64, "Catwalk"), (128, "High Bridge")][..],
        ),
    ] {
        let map = Map::get(crate::arena::map_id(slug)?);
        for &point in map
            .spawns
            .iter()
            .flatten()
            .chain(&map.flags)
            .chain(&map.drops)
            .chain(&map.loot)
        {
            assert!(map.callout(point).is_some(), "{slug} {point:?}");
        }
        for (site, &point) in ["A ", "B "].iter().zip(&map.sites) {
            assert!(
                map.callout(point).unwrap().starts_with(site),
                "{slug} {point:?}"
            );
        }
        for &(z, label) in floors {
            let point = Point::new(mid(center.0), mid(center.1), z);
            assert_eq!(map.callout(point), Some(label), "{slug} {point:?}");
        }
    }
    Ok(())
}

#[test]
fn callouts_follow_floors_and_prefer_the_smallest_containing_volume() -> Result<()> {
    let mut source = Map::source(0);
    source["zones"] = serde_json::json!([
        {"name":"North", "min":[0,0,0], "max":[512,512,256]},
        {"name":"Dílna", "min":[96,128,0], "max":[192,256,96]},
        {"name":"Bridge", "min":[96,128,96], "max":[192,256,176]}
    ]);
    let map = Map::preview(&source)?;
    assert_eq!(map.callout(Point::new(96, 128, 95)), Some("Dílna"));
    assert_eq!(map.callout(Point::new(96, 128, 96)), Some("Bridge"));
    assert_eq!(map.callout(Point::new(192, 128, 96)), Some("North"));
    assert_eq!(map.callout(Point::new(512, 128, 96)), None);
    source["zones"][1]["name"] = serde_json::json!("   ");
    assert!(Map::preview(&source).is_err());
    Ok(())
}

fn walk_route(map: &Map, from: Point, to: Point) -> i64 {
    let waypoints = map.route(from, to);
    assert_eq!(waypoints.last(), Some(&to));
    let mut at = from;
    let mut length = 0;
    for &next in &waypoints {
        let reached = map.walk(at, next.x - at.x, next.y - at.y);
        assert_eq!(
            reached, next,
            "{} blocked {at:?} → {next:?}, path {from:?} {waypoints:?}",
            map.name
        );
        assert_eq!(reached.z, map.support(reached));
        assert!(map.fits(reached));
        length += at.distance_squared(next).isqrt();
        at = reached;
    }
    length
}

#[test]
fn all_starts_and_goals_are_on_the_connected_walkable_mesh() {
    for id in 0..MAP_COUNT {
        let map = Map::get(id);
        assert_eq!(map.width % SECTOR, 0);
        assert_eq!(map.height % SECTOR, 0);
        assert_eq!(map.drops.len(), 100);
        assert_eq!(
            map.drops.iter().collect::<HashSet<_>>().len(),
            map.drops.len()
        );
        assert!((1..=64).contains(&map.lights.len()));
        for &goal in map
            .spawns
            .iter()
            .flatten()
            .chain(&map.drops)
            .chain(&map.flags)
            .chain(&map.sites)
            .chain(&map.loot)
        {
            assert!(map.fits(goal), "{} {goal:?}", map.name);
            assert_eq!(goal.z, map.floor(goal));
            walk_route(map, map.flags[0], goal);
            walk_route(map, goal, map.flags[1]);
        }
    }
}

#[test]
fn royale_landings_have_supplies_but_no_opening_pistol_shots() {
    use super::super::{combat::view_range, Mode, Weapon};
    let map = Map::get(Mode::BattleRoyale.default_map());
    let range = i64::from(view_range(Weapon::Pistol));
    let eye = |p: Point| Point::new(p.x, p.y, p.z + HEIGHT / 2);
    for (i, &landing) in map.drops.iter().enumerate() {
        for &other in &map.drops[..i] {
            if landing.distance_squared(other) <= range * range {
                assert!(
                    !map.clear(eye(landing), eye(other)),
                    "open sightline between drops {landing:?} and {other:?}"
                );
            }
        }
        assert!(
            map.loot
                .iter()
                .any(|&item| landing.distance_squared(item) <= i64::from(SECTOR * 3).pow(2)),
            "no nearby supplies for {landing:?}"
        );
    }
}

#[test]
fn actors_can_cross_every_baked_portal_in_both_directions() {
    for id in 0..MAP_COUNT {
        let map = Map::get(id);
        for portal in &map.portals {
            let a = portal.endpoints(map, portal.a, true);
            let b = portal.endpoints(map, portal.b, true);
            for (p, q) in [(a.0, b.0), (a.1, b.1)] {
                assert!(map.fits(p) && map.fits(q));
                assert_eq!(
                    map.walk(p, q.x - p.x, q.y - p.y),
                    q,
                    "{} {p:?} → {q:?}",
                    map.name
                );
                assert_eq!(
                    map.walk(q, p.x - q.x, p.y - q.y),
                    p,
                    "{} {q:?} → {p:?}",
                    map.name
                );
            }
        }
    }
}

#[test]
fn both_floors_at_the_mill_crossing_work_independently() {
    let map = Map::get(0);
    let ground = Point::new(1024, 768, 0);
    let deck = Point::new(1024, 768, 96);
    assert!(map.fits(ground) && map.fits(deck));
    assert!(!map.fits(Point::new(1024, 768, 52)));
    assert_eq!(map.floor(ground), 0);
    assert_eq!(map.floor(deck), 96);
    walk_route(map, ground, deck);
    walk_route(map, deck, ground);
    assert!(map.clear(Point::new(1024, 600, 16), Point::new(1024, 900, 16)));
    assert!(map.clear(Point::new(860, 768, 112), Point::new(1190, 768, 112)));
    let below = Point::new(1024, 768, 16);
    let above = Point::new(1024, 768, 112);
    assert_eq!(
        map.trace(below, above),
        Some(Hit {
            pos: Point::new(1024, 768, 80),
            normal: Point::new(0, 0, -1)
        })
    );
    assert_eq!(
        map.trace(above, below),
        Some(Hit {
            pos: deck,
            normal: Point::new(0, 0, 1)
        })
    );
    assert!(map.clear(deck, above));
}

#[test]
fn castle_crossing_has_three_interconnected_but_separately_exposed_lanes() {
    let map = Map::get(super::super::map_id("castle").unwrap());
    let at = |x, y, z| Point::new(x * 32 + 16, y * 32 + 16, z);
    let decks = [0, 64, 128].map(|z| at(45, 37, z));
    let mut surfaces = map
        .walkable_surfaces()
        .filter(|(a, b)| (a.x..=b.x).contains(&decks[0].x) && (a.y..=b.y).contains(&decks[0].y))
        .map(|(a, b)| (a.z, b.z))
        .collect::<Vec<_>>();
    surfaces.sort_unstable();
    assert_eq!(surfaces, decks.map(|p| (p.z, p.z)));
    for &from in &decks {
        assert!(map.fits(from));
        assert_eq!(map.support(from), from.z);
        for &to in &decks {
            if from != to {
                walk_route(map, from, to);
                let eye = Point::new(0, 0, HEIGHT / 2);
                assert!(!map.clear(from + eye, to + eye));
            }
        }
    }
    for (from, to) in [
        (at(45, 19, 16), at(45, 56, 16)),
        (at(29, 37, 80), at(66, 37, 80)),
        (at(45, 19, 144), at(45, 56, 144)),
    ] {
        assert!(map.clear(from, to) && map.clear(to, from));
    }
}

#[test]
fn routes_from_open_ground_clear_the_corners_of_narrow_passages() {
    let map = Map::get(super::super::map_id("castle").unwrap());
    for (from, to) in [
        (Point::new(2847, 891, 0), map.sites[0]),
        (Point::new(2050, 467, 128), map.sites[1]),
        (Point::new(2623, 781, 0), map.sites[0]),
        (Point::new(1138, 1529, 0), Point::new(1115, 1459, 0)),
    ] {
        walk_route(map, from, to);
        walk_route(map, to, from);
    }
}

#[test]
fn castle_defenders_can_reach_either_site_before_attackers_and_rotate() {
    let map = Map::get(super::super::map_id("Peřinový hrad").unwrap());
    assert_eq!(map.theme, "Castle");
    let [throne, cellar] = map.sites;
    assert!(throne.z > cellar.z);
    for site in map.sites {
        let run = |&spawn| walk_route(map, spawn, site);
        let first_attacker = map.spawns[0].iter().map(run).min().unwrap();
        let last_defender = map.spawns[1].iter().map(run).max().unwrap();
        assert!(last_defender < first_attacker);
    }
    walk_route(map, throne, cellar);
    walk_route(map, cellar, throne);
}

#[test]
fn all_ramp_directions_share_surface_and_trace_geometry() {
    for id in 0..MAP_COUNT {
        let map = Map::get(id);
        for solid in map.solids.iter().filter(|s| s.ramp != Ramp::Flat) {
            let x = (solid.min.x + solid.max.x) / 2;
            let y = (solid.min.y + solid.max.y) / 2;
            let z = solid.top(x, y);
            let hit = map
                .trace(Point::new(x, y, z + 32), Point::new(x, y, 0))
                .unwrap();
            assert_eq!(hit.pos, Point::new(x, y, z));
            assert_eq!(hit.normal.z, 3);
            assert_eq!(map.floor(hit.pos), z);
            assert!(map.fits(hit.pos));
        }
    }
}

#[test]
fn dash_stops_at_thin_walls_and_slides_along_flat_surfaces() {
    let map = Map::get(0);
    let from = Point::new(430, 678, 0);
    let impact = map.walk(from, 148, 80);
    assert_eq!(impact, Point::new(480 - RADIUS, 758, 0));
    let muzzle = Point::new(from.x, from.y, 23);
    assert_eq!(
        map.trace(muzzle, Point::new(600, 678, 23)),
        Some(Hit {
            pos: Point::new(480, 678, 23),
            normal: Point::new(-1, 0, 0)
        })
    );
    assert!(map.clear(Point::new(480, 678, 23), muzzle));
    assert!(!map.clear(muzzle, Point::new(480, 678, 23)));
}

#[test]
fn rays_stay_in_the_world_and_can_leave_a_surface() {
    for id in 0..MAP_COUNT {
        let map = Map::get(id);
        let ceiling = map.solids.iter().map(|s| s.max.z).max().unwrap_or(0) + 16;
        let at = Point::new(3, 5, ceiling);
        assert_eq!(map.trace(at, Point::new(-2, 5, ceiling)).unwrap().pos.x, 0);
        assert_eq!(map.trace(at, Point::new(3, -2, ceiling)).unwrap().pos.y, 0);
        let ground = map
            .drops
            .iter()
            .find(|p| p.z == 0)
            .copied()
            .expect("landing on ground");
        let airborne = ground + Point::new(0, 0, 16);
        assert_eq!(
            map.trace(airborne, ground - Point::new(0, 0, 2))
                .unwrap()
                .pos
                .z,
            0
        );
        assert_eq!(map.trace(Point::new(0, 1, ceiling), at), None);
        assert_eq!(map.trace(ground, airborne), None);
        assert_eq!(map.trace(at, at), None);
        assert!(map.clear(at, Point::new(map.width - 1, map.height - 1, ceiling)));
        assert_eq!(
            map.trace(at, Point::new(map.width + 100, 2, ceiling))
                .unwrap()
                .pos
                .x,
            map.width
        );
    }
}

#[test]
fn lights_are_exposed_to_the_room() {
    for id in 0..MAP_COUNT {
        let map = Map::get(id);
        for light in &map.lights {
            let mut bottom = light.pos;
            bottom.z -= super::super::combat::LIGHT_RADIUS;
            assert!(map.clear(bottom, light.pos), "{} {light:?}", map.name);
        }
    }
}

#[test]
fn approaching_a_wall_from_either_side_leaves_the_same_clearance() {
    let map = Map::get(0);
    let west = map.walk(Point::new(442, 688, 0), 60, 0);
    let east = map.walk(Point::new(539, 688, 0), -60, 0);
    assert_eq!(west.x, 480 - RADIUS);
    assert_eq!(east.x, 512 + RADIUS);
}

#[test]
fn cross_map_runs_do_not_detour_along_the_outer_walls() {
    for id in 0..MAP_COUNT {
        let map = Map::get(id);
        for side in 0..2 {
            let goal = map.flags[1 - side];
            for &start in map.spawns[side].iter().chain([&map.flags[side]]) {
                let length = walk_route(map, start, goal);
                assert!(
                    length * 2 < start.distance_squared(goal).isqrt() * 3,
                    "{} detour from {start:?} to {goal:?} via {:?}",
                    map.name,
                    map.route(start, goal)
                );
            }
        }
    }
}

#[test]
fn rooftops_defenders_can_cover_both_sites_and_rotate_on_foot() {
    let map = Map::get(super::super::map_id("rooftops").unwrap());
    for site in map.sites {
        let run = |&spawn| walk_route(map, spawn, site);
        let first = map.spawns[0].iter().map(run).min().unwrap();
        let last = map.spawns[1].iter().map(run).max().unwrap();
        assert!(last < first, "{site:?} attack {first} defense {last}");
    }
    let [a, b] = map.sites;
    assert!(a.z > b.z);
    assert_eq!(map.callout(a), Some("A Air Dry"));
    assert_eq!(map.callout(b), Some("B Laundry"));
    for (from, to) in [(a, b), (b, a)] {
        let distance = walk_route(map, from, to);
        assert!(distance < 2 * from.distance_squared(to).isqrt());
    }
}

#[test]
fn rooftops_mid_has_separate_lanes_for_all_three_floors() {
    let map = Map::get(super::super::map_id("rooftops").unwrap());
    let at = |z| Point::new(53 * 32 + 16, 37 * 32 + 16, z);
    let crossings = [(0, "Underpass"), (64, "Catwalk"), (128, "High Bridge")];
    let eye = Point::new(0, 0, HEIGHT / 2);
    for (z, name) in crossings {
        let origin = at(z);
        assert_eq!(map.floor(origin), z);
        assert_eq!(map.callout(origin), Some(name));
        for (height, _) in crossings {
            if height != z {
                walk_route(map, origin, at(height));
                assert!(!map.clear(origin + eye, at(height) + eye));
            }
        }
    }
}
