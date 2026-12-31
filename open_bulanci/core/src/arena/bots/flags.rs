use super::*;
use crate::arena::combat::view_range;

#[derive(Default)]
pub(super) struct Relay {
    returning: bool,
    exit: Option<Exit>,
    leg: i32,
    screen: Option<(Point, Point, u32)>,
}

#[derive(Clone, Copy)]
struct Exit {
    flank: u32,
    rally: Point,
    until: u32,
}

fn staging_post(
    map: &crate::arena::map::Map,
    flag: Point,
    axis: Point,
    side: i32,
) -> Option<Point> {
    let length = flat_sq(Point::default(), axis).isqrt().max(1) as i32;
    let range = view_range(Weapon::Pistol);
    let station = flag
        + Point::new(
            -side * axis.y * (range * 3 / 4) / length,
            side * axis.x * (range * 3 / 4) / length,
            0,
        );
    map.drops
        .iter()
        .copied()
        .filter(|&p| {
            let v = p - flag;
            let turn = side * (v.y * axis.x - v.x * axis.y);
            turn / length >= range / 3 && within(flag, p, range)
        })
        .min_by_key(|&p| flat_sq(p, station))
}

fn assault_lane(actor: &Actor, style: Style, lanes: i32) -> i32 {
    let width = match style.duty {
        tactics::Duty::Scout => lanes,
        tactics::Duty::Anchor => 0,
        tactics::Duty::Support => style.roll(actor.spawned, lanes as u32 + 1) as i32,
    };
    if style.roll(actor.spawned.wrapping_add(1), 100) < style.teamwork {
        width
    } else {
        -width
    }
}

fn leave_base(frame: &Frame, actor: &Actor, style: Style) -> Option<Exit> {
    let terrain = frame.terrain();
    let team = usize::from(actor.team);
    let enemy = team ^ 1;
    let start = terrain.flags[enemy];
    let home = terrain.flags[team];
    if !within(start, actor.pos, CLOSE_QUARTERS)
        || within(start, home, 2 * view_range(Weapon::Sniper))
    {
        return None;
    }
    let toward = home - start;
    let danger = terrain.spawns[enemy]
        .iter()
        .filter(|&&p| {
            let v = p - start;
            within(p, start, CLOSE_QUARTERS * 2) && v.x * toward.x + v.y * toward.y > 0
        })
        .min_by_key(|&&p| flat_sq(p, actor.pos))?;
    let range = view_range(Weapon::Pistol);
    let preference = style.roll(actor.spawned, 2) + 1;
    let mut best = None;
    for flank in [1, 2] {
        let side = if flank == 1 { -1 } else { 1 };
        let Some(rally) = staging_post(&terrain, start, toward, side) else {
            continue;
        };
        if !terrain.fits(rally) {
            continue;
        }
        let route = terrain.route(actor.pos, rally);
        let Some(next) = route
            .iter()
            .copied()
            .find(|&p| !within(actor.pos, p, WAYPOINT))
        else {
            continue;
        };
        let distance = travel::route_length(actor.pos, route);
        if distance > 2 * i64::from(range) {
            continue;
        }
        let v = next - actor.pos;
        let scale = flat_sq(next, actor.pos).isqrt().max(1) as i32;
        let ahead = actor.pos + Point::new(v.x * RADIUS * 3 / scale, v.y * RADIUS * 3 / scale, 0);
        let opening = flat_sq(*danger, ahead) >= flat_sq(*danger, actor.pos);
        let cover = !terrain.clear(*danger + EYES, rally + EYES);
        let score = (opening, cover, flank == preference, -distance);
        if best.is_none_or(|(old, _)| score > old) {
            let stride = crate::arena::combat::run_speed();
            let ticks = distance * 2 * i64::from(SUBPIXEL) / i64::from(stride);
            let until = frame.tick + ticks as u32;
            best = Some((
                score,
                Exit {
                    flank,
                    rally,
                    until,
                },
            ));
        }
    }
    best.map(|(_, exit)| exit)
}

impl Relay {
    pub(super) fn returning(&self) -> bool {
        self.returning
    }

    fn goal(&mut self, frame: &Frame, actor: &Actor, style: Style) -> Point {
        let map = frame.terrain();
        let home = actor.team as usize;
        let enemy = home ^ 1;
        let guard = style.duty == tactics::Duty::Anchor;
        let flags = frame.objectives.flags;
        let carrying = flags[enemy].carrier == Some(actor.id);
        let own = flags[home];
        let recover =
            !own.home() && own.carrier.is_none() && within(actor.pos, own.pos, CLOSE_QUARTERS);
        if recover {
            return own.pos;
        }
        let start = map.flags[if carrying { enemy } else { home }];
        let base = if carrying {
            if !own.home()
                && !frame
                    .players
                    .iter()
                    .any(|p| p.id != actor.id && p.team == actor.team && p.alive())
            {
                return own.pos;
            }
            map.flags[home]
        } else if !own.home() && (guard || flags[enemy].carrier.is_some()) {
            if guard
                || own.carrier.is_none()
                || within(
                    actor.pos,
                    own.pos,
                    crate::arena::combat::view_range(Weapon::Sniper),
                )
            {
                return own.pos;
            }
            own.pos
        } else if !flags[enemy].home() {
            return flags[enemy].pos;
        } else {
            map.flags[enemy]
        };
        let span = base - start;
        let forward = |point: Point| {
            let v = point - start;
            i64::from(v.x) * i64::from(span.x) + i64::from(v.y) * i64::from(span.y)
        };
        if let Some(exit) = self.exit.as_mut() {
            if frame.tick < exit.until && !within(actor.pos, exit.rally, CLOSE_QUARTERS / 2) {
                return exit.rally;
            }
            exit.until = frame.tick;
        }
        let depth = forward(base);
        let progress = forward(actor.pos) * 3;
        let passed = if progress >= 2 * depth {
            2
        } else if progress >= depth {
            1
        } else {
            0
        };
        self.leg = self.leg.max(passed);
        let sight = view_range(Weapon::Pistol);
        let length = depth.isqrt() as i32;
        let lanes = length / (2 * sight);
        let offset = if !carrying && own.home() && flags[enemy].home() && lanes >= 2 {
            let lane = assault_lane(actor, style, lanes);
            if lane == 0 {
                return base;
            }
            if self.leg == 2 {
                let v = actor.pos - base;
                let side = lane.signum();
                let width = side * (span.x * v.y - span.y * v.x) / length;
                if width <= sight + WAYPOINT {
                    return base;
                }
                return staging_post(&map, base, span, side).unwrap_or(base);
            }
            Point::new(
                -span.y * lane * sight / length,
                span.x * lane * sight / length,
                0,
            )
        } else {
            let lane = self.exit.map_or_else(
                || match style.duty {
                    tactics::Duty::Scout => 1 + style.roll(actor.spawned, 2),
                    _ => style.roll(actor.spawned, 3),
                },
                |exit| exit.flank,
            );
            if lane == 0 || self.leg == 2 {
                return base;
            }
            let side = if lane == 1 { -1 } else { 1 };
            Point::new(-side * span.y / 3, side * span.x / 3, 0)
        };
        let leg = self.leg + 1;
        let lane_goal = Point::new(
            start.x + span.x * (leg * 2 + 1) / 6 + offset.x,
            start.y + span.y * (leg * 2 + 1) / 6 + offset.y,
            0,
        );
        map.drops
            .iter()
            .copied()
            .filter(|&p| forward(p) * 3 > depth * i64::from(leg))
            .min_by_key(|&p| flat_sq(p, lane_goal))
            .unwrap_or(base)
    }
}

const CLOSE_ESCORT: usize = 3;

fn nearby(frame: &Frame, actor: &Actor, carrier: &Actor) -> bool {
    let order = |mate: &Actor| (mate.pos.distance_squared(carrier.pos), mate.id);
    let distance = order(actor);
    frame
        .players
        .iter()
        .filter(|mate| {
            mate.id != carrier.id && actor.allied(mate) && mate.alive() && order(mate) < distance
        })
        .nth(CLOSE_ESCORT - 1)
        .is_none()
}

impl Relay {
    fn screen(
        &mut self,
        frame: &Frame,
        actor: &Actor,
        carrier: &Actor,
        home: Point,
        style: Style,
    ) -> Point {
        if let Some((origin, goal, until)) = self.screen {
            if frame.tick < until
                && within(origin, carrier.pos, CLOSE_QUARTERS)
                && !within(goal, carrier.pos, CLOSE_QUARTERS)
                && frame.terrain().fits(goal)
            {
                return goal;
            }
        }
        let start = carrier.pos;
        let delta = actor.pos - start;
        let toward = home - start;
        let axis = flat_sq(home, start).isqrt().max(1) as i32;
        let side = if toward.x * delta.y < toward.y * delta.x {
            -1
        } else {
            1
        };
        let radius = side
            * (CLOSE_QUARTERS + style.roll(carrier.spawned, (CLOSE_QUARTERS * 2) as u32) as i32);
        let advance = style.roll(carrier.spawned + 1, 100) as i32;
        let station = start
            + Point::new(
                toward.x * advance / 100 - toward.y * radius / axis,
                toward.y * advance / 100 + toward.x * radius / axis,
                0,
            );
        let close = within(start, actor.pos, CLOSE_QUARTERS);
        let goal = frame
            .map()
            .drops
            .iter()
            .copied()
            .filter(|&p| !within(start, p, CLOSE_QUARTERS) && !within(home, p, CLOSE_QUARTERS))
            .min_by_key(|&p| {
                let lane = p - start;
                let crossing = delta.x * lane.x + delta.y * lane.y < 0;
                (close && crossing, flat_sq(station, p))
            })
            .unwrap_or(actor.pos);
        self.screen = Some((start, goal, frame.tick + HZ * 2));
        goal
    }
}

fn escort(frame: &Frame, actor: &Actor, carrier: &Actor, base: Point, style: Style) -> Point {
    let terrain = frame.terrain();
    if !within(actor.pos, carrier.pos, CLOSE_QUARTERS * 2) {
        return carrier.pos;
    }
    let toward = base - carrier.pos;
    let length = flat_sq(carrier.pos, base).isqrt().max(1) as i32;
    let delta = actor.pos - carrier.pos;
    let sign = (toward.x * delta.y - toward.y * delta.x).signum();
    let side = if sign != 0 {
        sign
    } else if style.roll(carrier.spawned, 2) == 0 {
        -1
    } else {
        1
    };
    let lead = if style.duty == tactics::Duty::Scout {
        4 * RADIUS
    } else {
        -2 * RADIUS
    };
    for flank in [side, -side] {
        let span = flank * 4 * RADIUS;
        let x = (toward.x * lead - toward.y * span) / length;
        let y = (toward.y * lead + toward.x * span) / length;
        let place = terrain.walk(carrier.pos, x, y);
        if !within(place, carrier.pos, 2 * RADIUS + WAYPOINT)
            && travel::landing_safe(frame, actor, place)
            && terrain.support(place) == place.z
        {
            return place;
        }
    }
    if within(actor.pos, carrier.pos, 4 * RADIUS) {
        actor.pos
    } else {
        carrier.pos
    }
}

impl Mind {
    pub(super) fn flag_goal(&mut self, frame: &Frame, actor: &Actor, style: Style) -> Point {
        let team = usize::from(actor.team);
        let flags = frame.objectives.flags;
        let own = flags[team];
        let carrying = flags[team ^ 1].carrier == Some(actor.id);
        if self.relay.returning != carrying {
            self.relay = Relay {
                returning: carrying,
                exit: if carrying {
                    leave_base(frame, actor, style)
                } else {
                    None
                },
                ..Relay::default()
            };
            self.stuck = 0;
            self.let_pass = None;
            self.path.clear();
            self.destination = None;
            self.next_route = frame.tick;
        }
        if let Some(carrier) = flags[team ^ 1].carrier.and_then(|id| frame.player(id)) {
            let home = frame.map().flags[team];
            if carrier.id == actor.id {
                if !own.home()
                    && own.carrier.is_some()
                    && within(actor.pos, home, CLOSE_QUARTERS * 2)
                    && frame
                        .players
                        .iter()
                        .any(|a| a.id != actor.id && actor.allied(a) && a.alive())
                {
                    return self.sweep.guard(frame, actor, home, style);
                }
            } else if own.home() {
                if style.duty == tactics::Duty::Anchor {
                    return self.sweep.guard(frame, actor, home, style);
                }
                if style.duty != tactics::Duty::Scout && !nearby(frame, actor, carrier) {
                    return self.relay.screen(frame, actor, carrier, home, style);
                }
                return escort(frame, actor, carrier, home, style);
            }
        }
        self.relay.goal(frame, actor, style)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::bots::tests::encounter;

    #[test]
    fn escorts_leave_the_flag_carriers_path_clear() {
        let mut frame = encounter();
        frame.mode = Mode::Ctf;
        frame.players[0].spawn(Point::new(230, 85, 0), 0);
        frame.players[1].team = 0;
        frame.players[1].spawn(Point::new(190, 85, 0), 0);
        let carrier = &frame.players[1];
        let base = Point::new(80, 85, 0);
        for duty in [tactics::Duty::Scout, tactics::Duty::Support] {
            let style = Style {
                duty,
                ..Style::default()
            };
            let goal = escort(&frame, &frame.players[0], carrier, base, style);
            assert!(frame.terrain().fits(goal));
            assert!((goal.y - carrier.pos.y).abs() >= 2 * RADIUS);
            assert_eq!(goal.x < carrier.pos.x, duty == tactics::Duty::Scout);
        }
    }

    #[test]
    fn a_running_carrier_holsters_the_rifle_instead_of_waiting_for_a_scope() {
        let mut frame = encounter();
        frame.mode = Mode::Ctf;
        frame.map = crate::arena::map_id("grove").unwrap();
        let stand = frame.map().flags[0];
        let runner = stand + Point::new(480, 0, 0);
        frame.players[0].team = 1;
        frame.players[0].spawn(runner, 0);
        frame.players[0].weapon = Weapon::Sniper;
        frame.players[0].velocity.x = crate::arena::combat::run_speed();
        frame.players[0].aim = runner + Point::new(700, 0, HEIGHT / 2);
        frame.players[1].team = 0;
        frame.players[1].spawn(runner + Point::new(700, 0, 0), 0);
        frame.objectives.flags[0].carrier = Some(0);
        frame.objectives.flags[0].pos = runner;
        frame.objectives.flags[1].pos = frame.map().flags[1];
        let mut squad = Squad::default();
        squad.configure(&frame, 0, "sharpshooter", 500).unwrap();
        let mut commands = [Command::default(); 2];
        for _ in 0..2 * HZ {
            squad.command(&frame, &mut commands);
            if squad.minds[0].target.is_some_and(|t| frame.tick >= t.ready) {
                let cmd = commands[0];
                assert!(!cmd.scoped);
                assert!(cmd.weapon.is_some_and(|w| w != Weapon::Sniper));
                assert!(cmd.dash);
                return;
            }
            frame.tick += 1;
        }
        panic!("no shot opportunity");
    }

    #[test]
    fn attackers_spread_beyond_the_rifle_lane_and_stage_on_the_flank() {
        let mut frame = encounter();
        frame.mode = Mode::Ctf;
        frame.map = crate::arena::map_id("grove").unwrap();
        let map = frame.level();
        let sight = crate::arena::combat::view_range(Weapon::Pistol);
        for (flag, point) in frame.objectives.flags.iter_mut().zip(map.flags) {
            flag.pos = point;
        }
        for team in 0..2 {
            let home = map.flags[team];
            let enemy = map.flags[team ^ 1];
            let span = enemy - home;
            let width = |p: Point| {
                let delta = p - home;
                (span.x * delta.y - span.y * delta.x) / flat_sq(home, enemy).isqrt() as i32
            };
            let mut runner = frame.players[team].clone();
            runner.team = team as u8;
            runner.spawn(home, 0);
            let mut routes = std::collections::HashSet::new();
            for seed in 0..32 {
                let support = Style {
                    seed,
                    duty: tactics::Duty::Support,
                    teamwork: 100,
                    ..Style::default()
                };
                let goal = Relay::default().goal(&frame, &runner, support);
                assert!(goal == enemy || width(goal) > 0);
                routes.insert(goal);
            }
            assert!(routes.len() > 3, "{routes:?}");
            let scout = Style {
                duty: tactics::Duty::Scout,
                teamwork: 100,
                ..Style::default()
            };
            let mut relay = Relay::default();
            let crossing = relay.goal(&frame, &runner, scout);
            assert!(width(crossing) >= 2 * sight);
            runner.pos = crossing;
            runner.pos = relay.goal(&frame, &runner, scout);
            let approach = relay.goal(&frame, &runner, scout);
            assert!(within(approach, enemy, sight));
            assert!(width(approach) > sight / 3);
            runner.pos = approach;
            assert_eq!(relay.goal(&frame, &runner, scout), enemy);
        }
    }

    #[test]
    fn distant_recovery_splits_runners_from_the_direct_interceptor() {
        let mut frame = encounter();
        frame.mode = Mode::Ctf;
        frame.map = crate::arena::map_id("grove").unwrap();
        let [home, base] = frame.map().flags;
        frame.players[0].spawn(home, 0);
        frame.players[1].spawn(base, 0);
        frame.players.push(Actor {
            id: 2,
            ..frame.players[0].clone()
        });
        frame.objectives.flags[0].pos = base;
        frame.objectives.flags[0].carrier = Some(1);
        frame.objectives.flags[1].pos = home;
        frame.objectives.flags[1].carrier = Some(2);
        let scout = Style {
            duty: tactics::Duty::Scout,
            ..Style::default()
        };
        let anchor = Style {
            duty: tactics::Duty::Anchor,
            ..Style::default()
        };
        let mut relay = Relay::default();
        let flank = relay.goal(&frame, &frame.players[0], scout);
        assert!(frame.map().drops.contains(&flank));
        assert!((flank.y - home.y).abs() > crate::arena::combat::view_range(Weapon::Pistol));
        assert_eq!(
            Relay::default().goal(&frame, &frame.players[0], anchor),
            base
        );
        frame.players[0].pos = base - Point::new(CLOSE_QUARTERS, 0, 0);
        assert_eq!(relay.goal(&frame, &frame.players[0], scout), base);
    }

    #[test]
    fn a_standoff_carrier_holds_a_sightline_until_the_flag_is_returned() {
        let mut frame = encounter();
        frame.mode = Mode::Ctf;
        frame.players[1].team = 0;
        let home = frame.map().flags[0];
        let other = frame.map().flags[1];
        frame.players[0].spawn(home, 0);
        let mut opponent = Actor {
            id: 2,
            team: 1,
            connected: true,
            ..Actor::default()
        };
        opponent.spawn(other, 0);
        frame.players.push(opponent);
        frame.objectives.flags[0].carrier = Some(2);
        frame.objectives.flags[0].pos = other;
        frame.objectives.flags[1].carrier = Some(0);
        frame.objectives.flags[1].pos = home;
        let style = Style {
            patience: 100,
            ..Style::default()
        };
        let mut mind = Mind::default();
        let post = mind.flag_goal(&frame, &frame.players[0], style);
        assert!(!within(home, post, 2 * RADIUS));
        assert!(frame.terrain().clear(home + EYES, post + EYES));
        assert!(frame.terrain().fits(post));
        frame.players[0].pos = post;
        let mut watched = false;
        for _ in 0..3 {
            frame.tick += HZ;
            assert_eq!(mind.flag_goal(&frame, &frame.players[0], style), post);
            if let Some(lane) = mind.sweep.watch(&frame, &frame.players[0], style) {
                watched = true;
                assert!(frame.terrain().clear(post + EYES, lane));
            }
        }
        assert!(watched);
        frame.objectives.flags[0].carrier = None;
        frame.objectives.flags[0].pos = home;
        assert_eq!(mind.flag_goal(&frame, &frame.players[0], style), home);
    }

    #[test]
    fn the_return_lane_remains_open_when_the_whole_team_comes_to_help() {
        use crate::arena::{combat::Combat, map_id};
        let mut frame = Frame {
            phase: Phase::Live,
            seed: 5,
            mode: Mode::Ctf,
            map: map_id("mill").unwrap(),
            tick: 1642,
            ..Frame::default()
        };
        let group = [
            (1567, 941),
            (1625, 967),
            (1593, 941),
            (1610, 891),
            (1571, 1004),
            (1581, 907),
            (1547, 994),
            (1525, 947),
            (1605, 917),
            (1523, 921),
            (1539, 969),
            (1592, 967),
            (1608, 988),
            (1523, 895),
        ];
        for (i, &(x, y)) in group.iter().enumerate() {
            let mut mate = Actor {
                id: i as u8,
                team: 1,
                connected: true,
                bot: true,
                ..Actor::default()
            };
            mate.spawn(Point::new(x, y, 0), 0);
            assert!(frame.terrain().fits(mate.pos));
            frame.players.push(mate);
        }
        let home = frame.map().flags[1];
        frame.objectives.flags[1].pos = home;
        frame.objectives.flags[0].carrier = Some(0);
        let mut commands = vec![Command::default(); group.len()];
        let mut combat = Combat::default();
        let mut squad = Squad::default();
        for _ in 0..HZ * 10 {
            let carrier = frame.players[0].pos;
            if at(carrier, home, 2 * RADIUS) {
                return;
            }
            frame.objectives.flags[0].pos = carrier;
            squad.command(&frame, &mut commands);
            frame.tick += 1;
            combat.step(&mut frame, &commands);
        }
        panic!("blocked by escorts at {:?}", frame.players[0].pos);
    }

    #[test]
    fn grove_carriers_leave_the_enemy_spawn_line_on_both_sides() {
        use crate::arena::{combat::Combat, map_id};
        for team in 0..2 {
            let enemy = team ^ 1;
            let mut frame = Frame {
                phase: Phase::Live,
                seed: 2,
                mode: Mode::Ctf,
                map: map_id("grove").unwrap(),
                tick: 125,
                ..Frame::default()
            };
            let mut runner = Actor {
                id: 0,
                team: team as u8,
                connected: true,
                bot: true,
                ..Actor::default()
            };
            let map = frame.level();
            let start = map.flags[enemy];
            runner.spawn(start, 0);
            frame.players.push(runner);
            frame.objectives.flags[team].pos = map.flags[team];
            frame.objectives.flags[enemy].carrier = Some(0);
            let mut commands = [Command::default()];
            let mut combat = Combat::default();
            let mut squad = Squad::default();
            for _ in 0..3 * HZ {
                let pos = frame.players[0].pos;
                assert!(
                    !map.spawns[enemy].iter().any(|&p| at(pos, p, 2 * RADIUS)),
                    "team {team} passed through enemy spawn at {pos:?}"
                );
                frame.objectives.flags[enemy].pos = pos;
                squad.command(&frame, &mut commands);
                frame.tick += 1;
                combat.step(&mut frame, &commands);
            }
            assert!(!within(start, frame.players[0].pos, CLOSE_QUARTERS * 2));
        }
    }
}
