use anyhow::{ensure, Result};
use bulanci_core::engine::{EngineSimulation, PLAYER_HEIGHT, PLAYER_WIDTH};
use bulanci_core::levels::{LevelEffect, LevelRuntime, LevelState, LevelZone};
use bulanci_core::MapObstacle;
use serde::Serialize;

const MAX_PORTALS: usize = 128;

#[derive(Serialize)]
pub struct Portal {
    min: [i32; 2],
    max: [i32; 2],
    destinations: Vec<[i32; 2]>,
}

pub fn center(area: MapObstacle) -> [i32; 2] {
    let mid = |a: i32, b: i32| ((i64::from(a) + i64::from(b)).div_euclid(2)) as i32;
    [mid(area.x1, area.x2), mid(area.y1, area.y2)]
}

fn trigger(zone: &LevelZone) -> Portal {
    let a = zone.bounds;
    let contain = zone.flags & LevelZone::CONTAIN != 0;
    let bounds = |low: i32, high: i32, size: i32| {
        let start = size / 2;
        let end = size - start;
        if contain {
            (low.saturating_add(start), high.saturating_sub(end))
        } else {
            (low.saturating_sub(end - 1), high.saturating_add(start - 1))
        }
    };
    let (left, right) = bounds(a.x1, a.x2, PLAYER_WIDTH);
    let (top, bottom) = bounds(a.y1, a.y2, PLAYER_HEIGHT);
    Portal {
        min: [left, top],
        max: [right, bottom],
        destinations: Vec::new(),
    }
}

fn probe_seeds(count: usize) -> Result<Vec<u32>> {
    let mut chooser = EngineSimulation::new();
    let mut choices = vec![None; count * 2];
    let last = choices.len() as i32 - 1;
    let mut remaining = choices.len();
    for _ in 0..65536 {
        let seed = chooser.state.rng_state;
        let bin = chooser.rand_range(0, last) as usize;
        if choices[bin].is_none() {
            choices[bin] = Some(seed);
            remaining -= 1;
            if remaining == 0 {
                break;
            }
        }
    }
    ensure!(remaining == 0, "could not sample every teleport choice");
    Ok(choices.into_iter().flatten().collect())
}

pub fn portals(runtime: &mut LevelRuntime, state: &LevelState) -> Result<Vec<Portal>> {
    if state.zones.is_empty() {
        return Ok(Vec::new());
    }
    ensure!(state.zones.len() <= MAX_PORTALS, "too many portal mouths");
    let seeds = probe_seeds(MAX_PORTALS)?;
    let mut portals = Vec::new();
    for zone in &state.zones {
        let mut portal = trigger(zone);
        let mut player = EngineSimulation::new();
        player.add_player(0, 0, -PLAYER_WIDTH, -PLAYER_HEIGHT);
        let mut isolated = state.clone();
        isolated.zones = vec![zone.clone()];
        isolated.zones[0].bounds = player.player(0).unwrap().hitbox();
        for &seed in &seeds {
            let mut probe = player.clone();
            probe.set_seed(seed);
            let mut entry = isolated.clone();
            runtime.tick(&mut entry, &mut probe, &[])?;
            for effect in &entry.effects {
                if let LevelEffect::Teleport { slot: 0, x, y, .. } = *effect {
                    let landing = [
                        x.saturating_add(PLAYER_WIDTH / 2),
                        y.saturating_add(PLAYER_HEIGHT / 2),
                    ];
                    if !portal.destinations.contains(&landing) {
                        portal.destinations.push(landing);
                    }
                }
            }
        }
        if !portal.destinations.is_empty() {
            portals.push(portal);
        }
    }
    Ok(portals)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn portal_probes_ignore_guard_zones_and_leave_the_original_state_untouched() -> Result<()> {
        let mut sim = EngineSimulation::new();
        let (mut runtime, state) =
            LevelRuntime::load(bulanci_core::levels::STOCK_LEVELS[4], 13, &mut sim)?;
        let before = state.clone();
        let routes = portals(&mut runtime, &state)?;
        assert_eq!(state, before);
        assert_eq!(routes.len(), 3);
        assert!(routes.len() < state.zones.len());
        let landings = [(30, 185), (442, 67), (694, 377)]
            .map(|(x, y)| [x + 10 + PLAYER_WIDTH / 2, y + 10 + PLAYER_HEIGHT / 2]);
        for route in routes {
            assert_eq!(route.destinations.len(), 2);
            assert!(route.destinations.iter().all(|p| landings.contains(p)));
        }
        Ok(())
    }

    #[test]
    fn seeded_probes_visit_every_supported_random_destination_in_order() -> Result<()> {
        let probes = probe_seeds(MAX_PORTALS)?;
        let mut sim = EngineSimulation::new();
        for choices in 1..=MAX_PORTALS as i32 {
            let mut observed = Vec::new();
            for seed in &probes {
                sim.set_seed(*seed);
                let roll = sim.rand_range(0, choices - 1);
                if observed.last() != Some(&roll) {
                    observed.push(roll);
                }
            }
            assert_eq!(observed, (0..choices).collect::<Vec<_>>());
        }
        Ok(())
    }

    #[test]
    fn trigger_limits_match_classic_hitbox_containment_and_overlap() {
        let bounds = MapObstacle {
            x1: 17,
            x2: 115,
            y1: 86,
            y2: 159,
        };
        let mut sim = EngineSimulation::new();
        sim.add_player(0, 0, 0, 0);
        let actor = sim.player_mut(0).unwrap();
        for flags in [0, LevelZone::CONTAIN] {
            let p = trigger(&LevelZone {
                id: 2,
                bounds,
                flags,
                occupants: 0,
            });
            for x in -32..160 {
                for y in 40..189 {
                    actor.pos = bulanci_core::Position::new(x, y);
                    let hitbox = actor.hitbox();
                    let [u, v] = center(hitbox);
                    let active =
                        (p.min[0]..=p.max[0]).contains(&u) && (p.min[1]..=p.max[1]).contains(&v);
                    let expected = if flags == 0 {
                        bounds.overlaps(hitbox)
                    } else {
                        bounds.contains(hitbox)
                    };
                    assert_eq!(active, expected, "{x} {y} {flags}");
                }
            }
        }
    }
}
