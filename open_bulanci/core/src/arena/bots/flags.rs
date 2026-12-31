use super::*;

#[derive(Default)]
pub(super) struct Relay {
    returning: bool,
    leg: i32,
    screen: Option<(Point, Point, u32)>,
}

impl Relay {
    fn goal(&mut self, frame: &Frame, actor: &Actor, style: Style) -> Point {
        let map = frame.terrain();
        let home = actor.team as usize;
        let enemy = home ^ 1;
        let guard = style.duty == tactics::Duty::Anchor;
        let flags = frame.objectives.flags;
        let carrying = flags[enemy].carrier == Some(actor.id);
        if self.returning != carrying {
            self.returning = carrying;
            self.leg = 0;
        }
        let own = flags[home];
        if !own.home() {
            let recover = own.carrier.is_none() && within(actor.pos, own.pos, CLOSE_QUARTERS);
            let intercept = if carrying {
                !frame
                    .players
                    .iter()
                    .any(|p| p.id != actor.id && p.team == actor.team && p.alive())
            } else {
                guard || flags[enemy].carrier.is_some()
            };
            if recover || intercept {
                return own.pos;
            }
        }
        if !carrying && !flags[enemy].home() {
            return flags[enemy].pos;
        }
        let start = map.flags[if carrying { enemy } else { home }];
        let base = map.flags[if carrying { home } else { enemy }];
        let span = base - start;
        let forward = |point: Point| {
            let v = point - start;
            i64::from(v.x) * i64::from(span.x) + i64::from(v.y) * i64::from(span.y)
        };
        let lane = match style.duty {
            tactics::Duty::Scout => 1 + style.roll(actor.spawned, 2),
            _ => style.roll(actor.spawned, 3),
        };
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
        if lane == 0 || self.leg == 2 {
            return base;
        }
        let flank = if lane == 1 { -1 } else { 1 };
        let leg = self.leg + 1;
        let lane_goal = Point::new(
            start.x + span.x * (leg * 2 + 1) / 6 - flank * span.y / 3,
            start.y + span.y * (leg * 2 + 1) / 6 + flank * span.x / 3,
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
}
