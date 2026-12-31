use super::super::combat::{
    blast_damage, blast_radius, predict_detonation, view_range, Combat, BULLET_SPEED,
};
use super::super::interactions::{can_damage_at, Lane, Sentry};
use super::*;

fn escape(
    frame: &Frame,
    actor: &Actor,
    ticks: u32,
    cmd: &mut Command,
    exposure: impl Fn(&Actor) -> (i64, i64),
) {
    if cmd.interact && exposure(actor).0 < i64::from(actor.hp) {
        return;
    }
    let mut world = travel::forecast(frame);
    let mut simulate = |input: Command| {
        let mut runner = actor.clone();
        let movement = Command {
            fire: false,
            ..input
        };
        for step in 1..=ticks {
            world.tick = frame.tick + step;
            Combat::predict(&world, &mut runner, movement);
        }
        (runner.pos, exposure(&runner))
    };
    let (_, mut best) = simulate(*cmd);
    if best.0 == 0 {
        return;
    }
    let dash = actor.dash_ready <= frame.tick + 1 && !actor.motion.airborne();
    for &(x, y) in &tactics::DIRECTIONS {
        let turn = Command {
            mx: x.signum() as i8,
            my: y.signum() as i8,
            walk: false,
            scoped: false,
            interact: false,
            jump: false,
            fire: false,
            dash,
            ..*cmd
        };
        let (spot, score) = simulate(turn);
        if score < best && travel::landing_safe(frame, actor, spot) {
            best = score;
            *cmd = turn;
        }
    }
}

pub(super) fn incoming(frame: &Frame, actor: &Actor, style: Style, cmd: &mut Command) {
    let eye = aim_at(actor);
    let warning = HZ / 6 + HZ * style.utility / 400;
    let mut blast = None;
    let mut flash = None;
    for p in &frame.ordnance {
        let ticks = p.expires.saturating_sub(frame.tick);
        if !matches!(p.weapon, Weapon::Explosive | Weapon::Flash)
            || ticks > warning
            || !within(eye, p.pos, view_range(actor.weapon))
            || !visible(frame, eye, p.pos)
        {
            continue;
        }
        let point = predict_detonation(frame, p);
        let radius = blast_radius(p.weapon);
        match p.weapon {
            Weapon::Explosive => {
                if p.owner != actor.id && frame.player(p.owner).is_some_and(|p| actor.allied(p)) {
                    continue;
                }
                if within(eye, point, radius + 2 * RADIUS)
                    && blast.is_none_or(|(left, _)| ticks < left)
                {
                    blast = Some((ticks, point));
                }
            }
            Weapon::Flash => {
                if eye.distance_squared(point) < i64::from(radius).pow(2)
                    && flash.is_none_or(|(left, _)| ticks < left)
                {
                    flash = Some((ticks, point));
                }
            }
            _ => {}
        }
    }
    if let Some((ticks, point)) = blast {
        let terrain = frame.terrain();
        escape(frame, actor, ticks.max(1), cmd, |player| {
            let target = aim_at(player);
            let risk = blast_damage(terrain, point, Weapon::Explosive, target, player.aim);
            (risk, -point.distance_squared(target))
        });
    } else if frame.destruction.has_falls() && actor.dash_until <= frame.tick {
        let threat = frame
            .destruction
            .overhead(frame.map(), frame.tick, actor.pos, style.reaction)
            .filter(|load| load.ticks <= warning && visible(frame, eye, load.point))
            .min_by_key(|load| load.ticks);
        if let Some(load) = threat {
            escape(frame, actor, load.ticks, cmd, |player| {
                load.exposure(player.pos)
            });
        }
    }
    if let Some((_, point)) = flash {
        cmd.aim = eye + (eye - point);
        cmd.fire = false;
        cmd.scoped = false;
    }
}

#[derive(Clone, Copy)]
pub(super) struct Warning {
    id: u8,
    life: u32,
    facing: u8,
    since: u32,
}

impl Mind {
    pub(super) fn avoid_patrols(
        &mut self,
        frame: &Frame,
        actor: &Actor,
        style: Style,
        cmd: &mut Command,
    ) {
        let previous = self.warning.take();
        if frame.interactions.patrols.is_empty()
            || self.target.is_some()
            || self.alert_until > frame.tick
            || self.retreat.is_some_and(|(_, until)| frame.tick < until)
            || self.lining_up.is_some()
            || self
                .last_known
                .is_some_and(|(_, seen)| frame.tick.saturating_sub(seen) < HZ)
            || actor.flash_until > frame.tick
            || actor.motion.airborne()
            || self.travel.committed(frame.tick)
            || actor.dash_until > frame.tick
            || cmd.interact
            || cmd.fire
            || cmd.jump
            || tactics::urgent(frame, actor)
        {
            return;
        }
        let eye = aim_at(actor);
        let Some(threat) = frame
            .interactions
            .patrols
            .iter()
            .filter(|p| {
                guards::aimed_at(p, eye)
                    && p.opacity(frame.tick) != 0
                    && eye.distance_squared(p.center())
                        <= i64::from(view_range(actor.weapon)).pow(2)
                    && perception::in_cone(actor.aim - eye, p.center() - eye)
                    && visible(frame, eye, p.center())
            })
            .min_by_key(|p| eye.distance_squared(p.center()))
        else {
            return;
        };
        let watch = previous
            .filter(|w| w.id == threat.id && w.life == threat.spawned && w.facing == threat.facing)
            .unwrap_or(Warning {
                id: threat.id,
                life: threat.spawned,
                facing: threat.facing,
                since: frame.tick,
            });
        self.warning = Some(watch);
        if frame.tick - watch.since < style.reaction
            || style.roll(watch.since.wrapping_add(u32::from(watch.id)), 100) >= style.attention
        {
            return;
        }
        let horizontal = threat.facing_vector().x != 0;
        let (offset, lateral, forward) = if horizontal {
            (actor.pos.y - threat.pos.y, cmd.my, cmd.mx)
        } else {
            (actor.pos.x - threat.pos.x, cmd.mx, cmd.my)
        };
        if !cmd.walk
            && i32::from(lateral) * offset >= 0
            && lateral != 0
            && i32::from(lateral).abs() * 3 >= i32::from(forward).abs()
        {
            return;
        }
        step_aside(
            frame,
            actor,
            horizontal,
            RADIUS + offset,
            RADIUS - offset,
            threat.weapon == Weapon::Rocket,
            cmd,
        );
    }
}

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
    step_aside(frame, actor, horizontal, near, far, true, cmd);
}

fn step_aside(
    frame: &Frame,
    actor: &Actor,
    horizontal: bool,
    near: i32,
    far: i32,
    dash: bool,
    cmd: &mut Command,
) {
    let mut options = [(-1, near), (1, far)];
    options.sort_by_key(|&(_, distance)| distance);
    for (sign, distance) in options {
        let (mx, my) = if horizontal { (0, sign) } else { (sign, 0) };
        let travel = distance + RADIUS;
        let edge = frame.terrain().walk(actor.pos, mx * travel, my * travel);
        if within(actor.pos, edge, distance) || !travel::landing_safe(frame, actor, edge) {
            continue;
        }
        cmd.mx = mx as i8;
        cmd.my = my as i8;
        cmd.dash = dash && frame.tick >= actor.dash_ready;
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
        bots::tests::{encounter, patrolled_lane},
        combat::{Combat, SMOKE_TICKS},
        map_id, Event, Projectile, Smoke,
    };

    #[test]
    fn seeing_the_shelf_drop_in_time_saves_a_wounded_bot() {
        use crate::arena::{destruction::State, map::Map, SOLO};

        let map = Map::get(0);
        let shelves: Vec<_> = map
            .parts
            .iter()
            .filter(|p| p.tag == "warehouse shelf")
            .collect();
        assert_eq!(shelves.len(), 2);
        let style = Style {
            skill: 90,
            utility: 90,
            reaction: HZ / 6,
            ..Style::default()
        };
        for shelf in shelves {
            let center = shelf.center();
            let mut bot = Actor {
                connected: true,
                team: SOLO,
                ..Actor::default()
            };
            bot.spawn(Point::new(center.x + 3, center.y, 0), 0);
            bot.hp = 10;
            let supports = shelf.supports().iter().map(|&id| (id, u16::MAX));
            let scene = Frame {
                phase: Phase::Live,
                mode: Mode::Lives,
                players: vec![bot],
                destruction: State::preview_at(map, supports, 0),
                ..Frame::default()
            };
            for (flashed, smoke, cooldown) in [
                (true, false, 0),
                (false, true, 0),
                (false, false, 0),
                (false, false, HZ),
            ] {
                let mut frame = scene.clone();
                frame.players[0].dash_ready = cooldown;
                let mut combat = Combat::default();
                let mut reaction = None;
                let aim = center + Point::new(0, 170, 0);
                if flashed {
                    frame.players[0].flash_until = HZ;
                }
                if smoke {
                    frame.smokes.push(Smoke {
                        pos: aim_at(&frame.players[0]),
                        expires: HZ,
                    });
                }
                while frame.destruction.has_falls() && frame.tick < HZ && frame.players[0].alive() {
                    let mut cmd = Command {
                        aim,
                        ..Command::default()
                    };
                    utility::avoid(&frame, &frame.players[0], style, &mut cmd);
                    assert_eq!(cmd.aim, aim);
                    if cmd.mx != 0 || cmd.my != 0 {
                        reaction.get_or_insert(frame.tick);
                    }
                    frame.tick += 1;
                    frame.events.clear();
                    combat.step(&mut frame, &[cmd]);
                }
                let seen = !flashed && !smoke;
                assert_eq!(reaction, seen.then_some(style.reaction));
                assert_eq!(frame.players[0].hp, if seen { 10 } else { 0 });
                if seen {
                    assert!(frame.terrain().fits(frame.players[0].pos));
                }
            }
        }
    }

    #[test]
    fn a_patrol_telegraph_prompts_a_delayed_sidestep_without_redirecting_fire() {
        let start = patrolled_lane();
        let style = Style {
            reaction: HZ / 4,
            attention: 100,
            ..Style::default()
        };
        let aim = start.interactions.patrols[0].center() + Point::new(0, 40, 0);
        for avoid in [false, true] {
            let mut frame = start.clone();
            let mut brain = Mind::default();
            let mut combat = Combat::default();
            let mut first = None;
            let mut shots = 0;
            for step in 0..HZ + HZ / 4 {
                let mut cmd = Command {
                    aim,
                    ..Command::default()
                };
                if avoid {
                    brain.avoid_patrols(&frame, &frame.players[0], style, &mut cmd);
                    assert_eq!(cmd.aim, aim);
                    assert!(!cmd.fire && !cmd.dash);
                    if cmd.my != 0 {
                        first.get_or_insert(step);
                    }
                }
                frame.tick += 1;
                frame.events.clear();
                combat.step(&mut frame, &[cmd]);
                shots += frame
                    .events
                    .iter()
                    .filter(|e| matches!(e, Event::Shot { .. }))
                    .count();
            }
            assert_eq!(shots, 4);
            assert_eq!(first, avoid.then_some(style.reaction));
            assert_eq!(frame.players[0].hp == start.players[0].hp, avoid);
        }
    }

    #[test]
    fn occlusion_fire_and_a_player_alert_override_patrol_avoidance() {
        let mut frame = patrolled_lane();
        let style = Style {
            reaction: 0,
            attention: 100,
            ..Style::default()
        };
        let dodge = |f: &Frame, mut mind: Mind, mut input: Command| {
            mind.avoid_patrols(f, &f.players[0], style, &mut input);
            input
        };
        let still = Command::default();
        assert_ne!(dodge(&frame, Mind::default(), still), still);
        let fire = Command {
            fire: true,
            ..still
        };
        assert_eq!(dodge(&frame, Mind::default(), fire), fire);
        let alert = Mind {
            alert_until: frame.tick + HZ,
            ..Mind::default()
        };
        assert_eq!(dodge(&frame, alert, still), still);
        let aim = frame.players[0].aim;
        frame.players[0].aim = frame.players[0].pos + Point::new(100, 0, HEIGHT / 2);
        assert_eq!(dodge(&frame, Mind::default(), still), still);
        frame.players[0].aim = aim;
        frame.smokes.push(Smoke {
            pos: Point::new(856, 672, 0),
            expires: frame.tick + HZ,
        });
        assert_eq!(dodge(&frame, Mind::default(), still), still);
    }

    #[test]
    fn a_bot_pinned_against_the_boundary_can_escape_along_it() {
        let mut frame = encounter();
        frame.players[0].pos.x = RADIUS + 1;
        let from = frame.players[0].pos;
        let grenade = Projectile {
            owner: 1,
            weapon: Weapon::Explosive,
            pos: from + Point::new(28, 0, 2),
            expires: HZ / 4,
            ..Projectile::default()
        };
        frame.ordnance.push(grenade);
        let mark = predict_detonation(&frame, &grenade);
        let mut pinned = frame.clone();
        let mut combat = Combat::default();
        let mut stationary = Combat::default();
        let style = Style {
            skill: 95,
            utility: 95,
            ..Style::default()
        };
        while frame.tick < grenade.expires {
            let mut cmd = Command::default();
            utility::avoid(&frame, &frame.players[0], style, &mut cmd);
            if frame.tick == 0 {
                assert!(cmd.dash && cmd.my > 0);
            }
            frame.tick += 1;
            pinned.tick += 1;
            combat.step(&mut frame, &[cmd]);
            stationary.step(&mut pinned, &[]);
        }
        assert!(frame
            .events
            .iter()
            .any(|e| matches!(e, Event::Blast {pos, ..} if *pos == mark)));
        assert!(!pinned.players[0].alive());
        assert!(frame.players[0].alive() && frame.players[0].pos.y > from.y + 80);
    }

    #[test]
    fn a_flash_crossing_overhead_is_countered_at_the_detonation_side() {
        let mut frame = encounter();
        let eye = aim_at(&frame.players[0]);
        let flash = Projectile {
            weapon: Weapon::Flash,
            owner: 1,
            pos: eye + Point::new(80, 0, 48),
            velocity: Point::new(-10 * SUBPIXEL, 0, 0),
            expires: HZ / 4,
            ..Projectile::default()
        };
        frame.ordnance.push(flash);
        let mark = predict_detonation(&frame, &flash);
        assert!(mark.x < eye.x && flash.pos.x > eye.x);
        let mut cmd = Command::default();
        let style = Style {
            skill: 95,
            utility: 95,
            ..Style::default()
        };
        utility::avoid(&frame, &frame.players[0], style, &mut cmd);
        assert!(cmd.aim.x > eye.x);
        let mut blindsided = frame.clone();
        let mut combat = Combat::default();
        let mut other = Combat::default();
        while frame.tick < flash.expires {
            frame.tick += 1;
            blindsided.tick += 1;
            combat.step(&mut frame, &[cmd]);
            other.step(
                &mut blindsided,
                &[Command {
                    aim: mark,
                    ..Command::default()
                }],
            );
        }
        assert!(frame
            .events
            .iter()
            .any(|e| matches!(e, Event::Blast {pos, ..} if *pos == mark)));
        assert!(frame.players[0].flash_until < blindsided.players[0].flash_until);
    }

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
