use super::super::combat::Combat;
use super::*;

const APPROACH: i32 = 6 * RADIUS;
const PROBE_PERIOD: u32 = HZ / 15;
const MAX_FLIGHT: u32 = HZ / 2;

#[derive(Clone, Copy)]
struct Jump {
    launch: u32,
    arrival: u32,
    landing: Point,
    mx: i8,
    my: i8,
}

#[derive(Default)]
pub(super) struct Travel {
    jump: Option<Jump>,
    avoid: Option<(Point, u32)>,
    breach: Option<usize>,
    next_probe: u32,
}

fn approach(actor: &Actor, goal: Point) -> (i8, i8) {
    let v = goal - actor.pos;
    let limit = v.x.abs().max(v.y.abs()) * 2 / 5;
    let axis = |n: i32| if n.abs() > limit { n.signum() as i8 } else { 0 };
    (axis(v.x), axis(v.y))
}

fn landing_safe(frame: &Frame, actor: &Actor, pos: Point) -> bool {
    if frame.mode == Mode::BattleRoyale
        && frame.objectives.zone.contains(actor.pos)
        && !frame.objectives.zone.contains(pos)
    {
        return false;
    }
    !frame.players.iter().any(|other| {
        other.id != actor.id
            && actor.allied(other)
            && other.alive()
            && at(pos, other.pos, 2 * RADIUS)
    })
}

impl Jump {
    fn apply(self, tick: u32, cmd: &mut Command) {
        cmd.mx = self.mx;
        cmd.my = self.my;
        cmd.walk = false;
        cmd.dash = false;
        cmd.jump = tick == self.launch;
    }

    fn predict(frame: &Frame, actor: &Actor, goal: Point, delay: u32) -> Option<Self> {
        let (mx, my) = approach(actor, goal);
        let mut world = Frame {
            map: frame.map,
            playtest: frame.playtest.clone(),
            tick: frame.tick,
            destruction: frame.destruction.clone(),
            ..Frame::default()
        };
        let mut traveler = actor.clone();
        let launch = frame.tick + delay;
        let mut jump = Self {
            launch,
            arrival: 0,
            landing: Point::default(),
            mx,
            my,
        };
        for tick in frame.tick..launch + MAX_FLIGHT {
            let mut input = Command::default();
            jump.apply(tick, &mut input);
            world.tick += 1;
            Combat::predict(&world, &mut traveler, input);
            let in_air = traveler.motion.airborne();
            if tick < launch {
                if in_air {
                    return None;
                }
            } else if !in_air {
                if tick == launch {
                    return None;
                }
                jump.landing = traveler.pos;
                jump.arrival = world.tick;
                let closing =
                    flat_sq(goal, actor.pos).isqrt() - flat_sq(goal, traveler.pos).isqrt();
                let safe = closing >= i64::from(2 * RADIUS)
                    && world.terrain().fits(traveler.pos)
                    && landing_safe(frame, actor, traveler.pos);
                return safe.then_some(jump);
            }
        }
        None
    }
}

pub(super) fn route_length(from: Point, route: impl IntoIterator<Item = Point>) -> i64 {
    let mut previous = from;
    let mut cost = 0;
    for point in route {
        cost += previous.distance_squared(point).isqrt();
        previous = point;
    }
    cost
}

impl Travel {
    fn find_jump(
        &mut self,
        frame: &Frame,
        actor: &Actor,
        goal: Point,
        style: Style,
    ) -> Option<Jump> {
        if within(actor.pos, goal, 3 * RADIUS)
            || actor.velocity.z != 0
            || frame.tick < actor.dash_until
        {
            return None;
        }
        let terrain = frame.terrain();
        let (mx, my) = approach(actor, goal);
        let eye = aim_at(actor);
        let look = eye + Point::new(i32::from(mx) * APPROACH, i32::from(my) * APPROACH, 0);
        let contact = terrain.contact_box::<RADIUS>(eye, look)?;
        let solid = contact.solid?;
        let height = solid.top(contact.hit.pos.x, contact.hit.pos.y) - actor.pos.z;
        if !(1..=HEIGHT + 2).contains(&height)
            || !matches!(solid.ramp, crate::arena::map::Ramp::Flat)
        {
            return None;
        }
        let edge = contact.hit.pos;
        let distance = flat_sq(edge, actor.pos).isqrt();
        if !(i64::from(RADIUS)..=i64::from(APPROACH)).contains(&distance)
            || self
                .avoid
                .is_some_and(|(point, until)| frame.tick < until && within(edge, point, RADIUS * 2))
        {
            return None;
        }
        if style.roll(frame.tick / HZ, 100) >= style.jump {
            self.avoid = Some((edge, frame.tick + HZ));
            return None;
        }
        let delay = ((distance - i64::from(RADIUS * 3)).max(0) / 4) as u32;
        let jump = Jump::predict(frame, actor, goal, delay);
        if let Some(plan) = jump {
            let reaches_top = plan.landing.z >= actor.pos.z + height;
            let crossed =
                flat_sq(plan.landing, actor.pos) > (distance + i64::from(RADIUS * 2)).pow(2);
            if reaches_top || crossed {
                return Some(plan);
            }
        }
        self.avoid = Some((edge, frame.tick + HZ));
        None
    }

    fn steer_jump(
        &mut self,
        frame: &Frame,
        actor: &Actor,
        goal: Point,
        route: &VecDeque<Point>,
        style: Style,
        cmd: &mut Command,
    ) -> bool {
        if let Some(jump) = self.jump {
            if frame.tick < jump.arrival {
                jump.apply(frame.tick, cmd);
                return true;
            }
            if !at(actor.pos, jump.landing, WAYPOINT) {
                self.avoid = Some((jump.landing, frame.tick + HZ * 2));
            }
            self.next_probe = frame.tick + HZ / 3;
            self.jump = None;
        }
        if frame.tick < self.next_probe
            || !staggered(frame, actor, PROBE_PERIOD)
            || actor.flash_until > frame.tick
        {
            return false;
        }
        let mut candidate = goal;
        if let Some(&next) = route.get(1) {
            let detour = route_length(actor.pos, route.iter().take(2).copied())
                - actor.pos.distance_squared(next).isqrt();
            if detour > i64::from(RADIUS) && !within(actor.pos, next, APPROACH) {
                candidate = next;
            }
        }
        if let Some(jump) = self.find_jump(frame, actor, candidate, style) {
            jump.apply(frame.tick, cmd);
            self.jump = Some(jump);
            true
        } else {
            false
        }
    }

    fn obstacle(&mut self, frame: &Frame, actor: &Actor, waypoint: Point) -> Option<usize> {
        if actor.velocity.z != 0 || frame.tick < actor.dash_until {
            return None;
        }
        let eye = aim_at(actor);
        let direction = waypoint - actor.pos;
        let scale = direction.x.abs().max(direction.y.abs()).max(APPROACH);
        let ahead = Point::new(
            direction.x * APPROACH / scale,
            direction.y * APPROACH / scale,
            0,
        );
        let hit = frame.terrain().contact_box::<RADIUS>(eye, eye + ahead)?;
        let part = usize::from(hit.part?);
        let center = frame.map().parts[part].center();
        (frame.terrain().breach(eye, center) == Some(part)).then_some(part)
    }
}

fn bypass(frame: &Frame, actor: &Actor, id: usize, waypoint: Point) -> Option<Point> {
    let terrain = frame.terrain();
    let part = &terrain.parts[id];
    let border = RADIUS + WAYPOINT;
    let low = part.min - Point::new(border, border, 0);
    let high = part.max + Point::new(border, border, 0);
    let mut best = None;
    let mut shortest = i64::MAX;
    let from = actor.pos;
    for x in [low.x, high.x] {
        for y in [low.y, high.y] {
            let mut spot = Point::new(x, y, from.z);
            spot.z = terrain.support(spot);
            if !terrain.fits(spot)
                || at(spot, from, WAYPOINT)
                || (spot.z - from.z).abs() > HEIGHT / 2
                || terrain.walk(from, x - from.x, y - from.y) != spot
                || !landing_safe(frame, actor, spot)
            {
                continue;
            }
            let cost = route_length(from, [spot, waypoint]);
            if cost < shortest
                && !terrain
                    .contact_box::<RADIUS>(spot + EYES, waypoint + EYES)
                    .is_some_and(|hit| hit.part == Some(id as u16))
            {
                best = Some(spot);
                shortest = cost;
            }
        }
    }
    best
}

impl Mind {
    pub(super) fn travel(
        &mut self,
        frame: &Frame,
        actor: &Actor,
        goal: Point,
        cmd: &mut Command,
    ) -> bool {
        let Some(agent) = self.agent.as_ref() else {
            return false;
        };
        let style = agent.style;
        let waypoint = self.path.front().copied().unwrap_or(goal);
        if self.target.is_some() && self.travel.jump.is_none() {
            return false;
        }
        if self
            .travel
            .steer_jump(frame, actor, goal, &self.path, style, cmd)
        {
            self.destination = None;
            self.path.clear();
            self.next_route = frame.tick;
            self.stuck = 0;
            cmd.aim = goal + EYES;
            return true;
        }
        if frame.tick < actor.flash_until
            || self.travel.breach.is_none() && !staggered(frame, actor, LOOK_INTERVAL)
        {
            return false;
        }
        let Some(id) = self.travel.obstacle(frame, actor, waypoint) else {
            self.travel.breach = None;
            return false;
        };
        let terrain = frame.terrain();
        let part = &terrain.parts[id];
        let health = frame.destruction.remaining(frame.map(), id);
        let surface = terrain.surface(part.material);
        let fragile = health <= crate::arena::MAX_HEALTH as u16 / 4;
        if self.travel.breach != Some(id) {
            if fragile && frame.tick >= actor.dash_ready && self.target.is_none() {
                let (mx, my) = approach(actor, part.center());
                cmd.mx = mx;
                cmd.my = my;
                cmd.dash = true;
                cmd.aim = part.center();
                return true;
            }
            let quiet = surface.penetration < 100
                || health > crate::arena::MAX_HEALTH as u16 / 2
                || style.patience > style.aggression;
            if quiet && self.stuck < 2 {
                if let Some(around) = bypass(frame, actor, id, waypoint) {
                    self.path.push_front(around);
                    return false;
                }
            }
        }
        let gun = [Weapon::MachineGun, Weapon::Pistol, Weapon::Shotgun]
            .into_iter()
            .find(|&w| actor.ammo[w as usize] != 0);
        let Some(gun) = gun else {
            return false;
        };
        cmd.aim = part.center();
        if shooting::ally_at_risk(frame, actor, cmd.aim, gun) {
            self.travel.breach = None;
            return false;
        }
        self.travel.breach = Some(id);
        cmd.weapon = Some(gun);
        cmd.fire = frame.tick + 1 >= actor.fire_ready;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::bots::tests::encounter;

    #[test]
    fn run_up_reaches_a_perch_above_the_standing_jump() {
        let mut frame = encounter();
        frame.players.truncate(1);
        frame.map = crate::arena::map_id("castle").unwrap();
        frame.tick = HZ;
        let mut runner = frame.players[0].clone();
        runner.pos = Point::new(537, 144, 0);
        let goal = Point::new(624, 144, 29);
        let terrain = frame.terrain();
        assert!(terrain.fits(runner.pos) && terrain.fits(goal));
        assert_eq!(terrain.support(goal), goal.z);
        assert!(terrain.walk(runner.pos, goal.x - runner.pos.x, 0).x < goal.x);
        let mut travel = Travel::default();
        let style = Style {
            jump: 100,
            ..Style::default()
        };
        let jump = travel.find_jump(&frame, &runner, goal, style).unwrap();
        assert!(jump.launch > frame.tick);
        let mut standing = runner.clone();
        let mut peak = 0;
        let mut combat = Combat::default();
        frame.players[0] = runner.clone();
        while frame.tick < jump.arrival {
            let mut cmd = Command::default();
            jump.apply(frame.tick, &mut cmd);
            let still = Command {
                jump: frame.tick == HZ,
                ..Command::default()
            };
            frame.tick += 1;
            Combat::predict(&frame, &mut standing, still);
            peak = peak.max(standing.pos.z);
            combat.step(&mut frame, &[cmd]);
        }
        let reached = &frame.players[0];
        assert_eq!(reached.pos, jump.landing);
        assert_eq!(reached.pos.z, goal.z);
        assert!(peak < goal.z);
        assert_eq!(reached.velocity.z, 0);
        frame.tick = HZ;
        let mut friend = runner.clone();
        friend.pos = jump.landing;
        friend.id = 1;
        frame.players.push(friend);
        assert!(travel.find_jump(&frame, &runner, goal, style).is_none());
    }

    #[test]
    fn navigation_leaves_dynamic_cover_without_seeking_the_floor_inside_it() {
        let mut frame = encounter();
        frame.players.truncate(1);
        frame.map = crate::arena::map_id("retail_exitus").unwrap();
        frame.tick = HZ;
        let mut actor = frame.players[0].clone();
        let cover = frame
            .map()
            .parts
            .iter()
            .find(|part| part.tag == "urn" && part.min.x == 1472 && part.min.y == 800)
            .unwrap();
        actor.pos = cover.center();
        actor.pos.z = cover.max.z;
        actor.dash_ready = frame.tick + HZ;
        let floor = Point::new(actor.pos.x, actor.pos.y, 0);
        let goal = floor + Point::new(0, 128, 0);
        assert!(frame.terrain().fits(actor.pos));
        assert!(frame.map().fits(floor) && !frame.terrain().fits(floor));
        let mut mind = Mind::default();
        for _ in 0..HZ {
            let mut cmd = Command::default();
            mind.navigate(&frame, &actor, goal, &mut cmd);
            frame.tick += 1;
            Combat::predict(&frame, &mut actor, cmd);
            if at(actor.pos, goal, WAYPOINT) {
                return;
            }
        }
        panic!("failed to dismount at {:?}", actor.pos);
    }
}
