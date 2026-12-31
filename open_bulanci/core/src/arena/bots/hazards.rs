use super::super::combat::{view_range, BULLET_SPEED};
use super::super::interactions::{can_damage_at, Lane, Sentry};
use super::*;

fn sidestep(frame: &Frame, actor: &Actor, lane: &Lane, cmd: &mut Command) {
    let horizontal = lane.facing.x != 0;
    let (near, far) = if horizontal {
        (actor.pos.y - lane.min.y, lane.max.y - actor.pos.y)
    } else {
        (actor.pos.x - lane.min.x, lane.max.x - actor.pos.x)
    };
    let forward = if horizontal {
        (lane.min.x..=lane.max.x).contains(&actor.pos.x)
    } else {
        (lane.min.y..=lane.max.y).contains(&actor.pos.y)
    };
    if !forward || near.min(far) < 0 || !(lane.min.z..=lane.max.z).contains(&actor.pos.z) {
        return;
    }
    let mut options = [(-1, near), (1, far)];
    options.sort_by_key(|&(_, distance)| distance);
    for (sign, distance) in options {
        let (mx, my) = if horizontal { (0, sign) } else { (sign, 0) };
        let travel = distance + RADIUS;
        let edge = frame.terrain().walk(actor.pos, mx * travel, my * travel);
        if within(actor.pos, edge, distance)
            || frame.mode == Mode::BattleRoyale
                && frame.objectives.zone.contains(actor.pos)
                && !frame.objectives.zone.contains(edge)
        {
            continue;
        }
        cmd.mx = mx as i8;
        cmd.my = my as i8;
        cmd.dash = frame.tick >= actor.dash_ready;
        cmd.scoped = false;
        cmd.walk = false;
        cmd.fire = false;
        return;
    }
}

fn counter(frame: &Frame, actor: &Actor, sentry: &Sentry, cmd: &mut Command) {
    if cmd.fire
        || cmd.interact
        || actor.fire_ready > frame.tick + 1
        || tactics::urgent(frame, actor)
    {
        return;
    }
    let body = usize::from(sentry.body);
    let terrain = frame.terrain();
    let part = &terrain.parts[body];
    let mut aim = part.center();
    aim.z = (actor.pos.z + EYES.z).clamp(part.min.z, part.max.z);
    let from = aim_at(actor);
    if terrain.breach(from, aim) != Some(body) {
        return;
    }
    let range = aim.distance_squared(from).isqrt() as u32;
    let arrival = frame.tick + 1 + range * SUBPIXEL as u32 / BULLET_SPEED as u32;
    if !can_damage_at(&terrain, &frame.interactions, sentry.body, arrival) {
        return;
    }
    let Some(gun) = [Weapon::MachineGun, Weapon::Pistol, Weapon::Shotgun]
        .into_iter()
        .find(|&w| actor.ammo[w as usize] != 0)
    else {
        return;
    };
    if !shooting::ally_at_risk(frame, actor, aim, gun) {
        cmd.aim = aim;
        cmd.weapon = Some(gun);
        cmd.fire = true;
        cmd.scoped = false;
    }
}

pub(super) fn sentries(frame: &Frame, actor: &Actor, style: Style, cmd: &mut Command) {
    for watch in &frame.interactions.watches {
        let Some(sentry) = frame
            .map()
            .interactions
            .sentries
            .get(usize::from(watch.index))
        else {
            continue;
        };
        let Some(lane) = sentry.lanes.get(usize::from(watch.lane)) else {
            continue;
        };
        let age = frame.tick.saturating_sub(watch.start);
        let eye = aim_at(actor);
        if age < style.reaction
            || age >= sentry.duration
            || !within(eye, lane.muzzle, view_range(actor.weapon))
            || !perception::in_cone(actor.aim - eye, lane.muzzle - eye)
            || !visible(frame, eye, lane.muzzle)
        {
            continue;
        }
        if age < sentry.windup {
            sidestep(frame, actor, lane, cmd);
        } else {
            counter(frame, actor, sentry, cmd);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::{
        bots::tests::encounter,
        combat::{Combat, SMOKE_TICKS},
        map_id, Event, Smoke,
    };

    fn guard_scenario(name: &str, index: usize) -> Frame {
        let mut frame = encounter();
        frame.players.truncate(1);
        frame.map = map_id(name).unwrap();
        let map = frame.level();
        let sentry = &map.interactions.sentries[0];
        let lane = &sentry.lanes[index];
        if let Some(shield) = sentry.shield {
            assert!(frame.destruction.harm(&map, shield, u16::MAX));
        }
        let bot = &mut frame.players[0];
        bot.pos = Point::new(
            lane.muzzle.x + 159 * lane.facing.x,
            lane.muzzle.y + 159 * lane.facing.y,
            0,
        );
        bot.aim = lane.muzzle;
        frame.tick = sentry.interval;
        frame
    }

    #[test]
    fn sidesteps_visible_warnings_before_a_sentry_retracts_or_fires() {
        for name in ["retail_eight_bit", "retail_bedtime_story"] {
            for index in 0..2 {
                let mut frame = guard_scenario(name, index);
                let mut combat = Combat::default();
                combat.step(&mut frame, &[]);
                let map = frame.level();
                let sentry = &map.interactions.sentries[0];
                assert_eq!(frame.interactions.watches.len(), 1);
                let start = frame.tick;
                let style = Style {
                    skill: 98,
                    reaction: 10,
                    ..Style::default()
                };
                let health = frame.players[0].hp;
                let mut evaded = false;
                while frame.tick < start + sentry.windup {
                    let mut cmd = Command::default();
                    utility::avoid(&frame, &frame.players[0], style, &mut cmd);
                    if frame.tick < start + style.reaction {
                        assert_eq!(cmd, Command::default());
                    }
                    if cmd.dash {
                        evaded = true;
                        assert!(!cmd.fire);
                        let mut hidden = frame.clone();
                        hidden.smokes.push(Smoke {
                            pos: sentry.lanes[index].muzzle,
                            expires: frame.tick + SMOKE_TICKS,
                        });
                        let mut blind = Command::default();
                        utility::avoid(&hidden, &hidden.players[0], style, &mut blind);
                        assert_eq!(blind, Command::default());
                    }
                    frame.tick += 1;
                    combat.step(&mut frame, &[cmd]);
                }
                assert!(evaded, "{name} lane {index}");
                let lane = &sentry.lanes[index];
                let pos = frame.players[0].pos;
                assert!(
                    !(lane.min.x..=lane.max.x).contains(&pos.x)
                        || !(lane.min.y..=lane.max.y).contains(&pos.y)
                );
                let fired = frame
                    .events
                    .iter()
                    .any(|e| matches!(e, Event::Shot { from, .. } if *from == lane.muzzle));
                assert_eq!(fired, !sentry.retreat_if_empty);
                assert_eq!(frame.ordnance.is_empty(), sentry.retreat_if_empty);
                while !frame.ordnance.is_empty() && frame.tick < start + sentry.duration {
                    frame.tick += 1;
                    combat.step(&mut frame, &[]);
                }
                assert_eq!(frame.players[0].hp, health, "{name} lane {index}");
            }
        }
    }

    #[test]
    fn fires_at_the_exposed_sentry_only_while_a_round_can_reach_it() {
        let mut frame = guard_scenario("retail_bedtime_story", 0);
        let mut combat = Combat::default();
        combat.step(&mut frame, &[]);
        let map = frame.level();
        let sentry = &map.interactions.sentries[0];
        let start = frame.tick;
        frame.tick = start + sentry.windup;
        let mut late = frame.clone();
        late.tick = start + sentry.exposure.unwrap()[1] - 1;
        let style = Style {
            skill: 98,
            reaction: 10,
            ..Style::default()
        };
        let mut cmd = Command::default();
        utility::avoid(&late, &late.players[0], style, &mut cmd);
        assert!(!cmd.fire);
        utility::avoid(&frame, &frame.players[0], style, &mut cmd);
        assert!(cmd.fire);
        frame.tick += 1;
        combat.step(&mut frame, &[cmd]);
        while !frame.ordnance.is_empty() && frame.tick < start + sentry.duration {
            frame.tick += 1;
            combat.step(&mut frame, &[]);
        }
        assert!(frame.destruction.damage(sentry.body.into()) > 0);
    }
}
