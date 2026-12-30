use super::*;
use crate::arena::{
    combat::{aim_at, Combat, DASH_TICKS, RADIUS},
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
    for _ in 0..DASH_TICKS {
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
    for _ in 0..HZ {
        tick(&mut combat, &mut frame, &[]);
        live.observe(&frame);
        replay.observe(&frame);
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
    let (mut frame, _) = window();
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
        let start = std::time::Instant::now();
        debris.observe(&frame);
        std::hint::black_box(debris.fragments().last());
        samples.push(start.elapsed());
    }
    samples.sort_unstable();
    println!(
        "{count} bodies, first break {initialization:?}, median {:?}, p95 {:?}, max {:?}",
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
