use super::super::combat::{armed, MINE_PROXIMITY};
use super::*;

const CLEARANCE: i32 = MINE_PROXIMITY + WAYPOINT;

pub(super) fn trips(from: Point, to: Point, mine: Point) -> bool {
    let v = to - from;
    let d = mine - from;
    let along = i64::from(d.x) * i64::from(v.x)
        + i64::from(d.y) * i64::from(v.y)
        + i64::from(d.z) * i64::from(v.z);
    if along <= 0 {
        return false;
    }
    let length = from.distance_squared(to);
    let at = |step| (i64::from(step) * along.min(length) / length) as i32;
    let nearest = from + Point::new(at(v.x), at(v.y), at(v.z));
    nearest.distance_squared(mine) < i64::from(CLEARANCE).pow(2)
}

fn detour(
    frame: &Frame,
    actor: &Actor,
    goal: Point,
    threat: Point,
    mines: &[Point],
) -> Option<(bool, Point)> {
    let terrain = frame.terrain();
    let mut best = None;
    for radius in [CLEARANCE + RADIUS, 2 * CLEARANCE] {
        for (x, y) in tactics::DIRECTIONS {
            let mark = threat + Point::new(x * radius / 10, y * radius / 10, 0);
            let d = mark - actor.pos;
            let turn = terrain.walk(actor.pos, d.x, d.y);
            if within(turn, actor.pos, RADIUS)
                || !within(mark, turn, WAYPOINT)
                || !travel::landing_safe(frame, actor, turn)
                || mines.iter().any(|&p| trips(actor.pos, turn, p))
            {
                continue;
            }
            let blocked = mines.iter().any(|&p| trips(turn, goal, p));
            let cost =
                actor.pos.distance_squared(turn).isqrt() + turn.distance_squared(goal).isqrt();
            let score = (blocked, cost);
            if best.is_none_or(|(old, _)| score < old) {
                best = Some((score, turn));
            }
        }
    }
    best.map(|((blocked, _), turn)| (blocked, turn))
}

impl Mind {
    pub(super) fn avoid_mines(
        &mut self,
        frame: &Frame,
        actor: &Actor,
        style: Style,
        cmd: &mut Command,
    ) {
        if style.skill < 50
            || actor.flash_until > frame.tick
            || self.travel.committed(frame.tick)
            || cmd.interact
            || cmd.jump
            || actor.motion.airborne()
            || cmd.mx == 0 && cmd.my == 0
        {
            return;
        }
        let movement = &crate::arena::content::tuning().movement;
        let reach = if cmd.dash {
            movement.dash_speed * movement.dash_ticks as i32 / SUBPIXEL
        } else {
            CLEARANCE * 2
        };
        let range = reach + CLEARANCE;
        let mut mines = Vec::new();
        for p in frame
            .ordnance
            .iter()
            .filter(|p| p.weapon == Weapon::Mine)
            .copied()
            .chain(frame.mines_near(actor.pos, range))
        {
            if armed(&p, frame.tick + HZ / 3)
                && actor.pos.distance_squared(p.pos) <= i64::from(range).pow(2)
                && !mines.contains(&p.pos)
                && visible(frame, aim_at(actor), p.pos)
            {
                mines.push(p.pos);
            }
        }
        if mines.is_empty() {
            self.mine_turn = None;
            return;
        }
        let steer = |cmd: &mut Command, turn: Point| {
            let d = turn - actor.pos;
            (cmd.mx, cmd.my) = Command::direction(d.x as i16, d.y as i16);
            cmd.dash = false;
        };
        if let Some((turn, until)) = self.mine_turn {
            if frame.tick < until
                && !at(actor.pos, turn, WAYPOINT)
                && !mines.iter().any(|&p| trips(actor.pos, turn, p))
            {
                steer(cmd, turn);
                return;
            }
            self.mine_turn = None;
        }
        let (x, y) = (i32::from(cmd.mx), i32::from(cmd.my));
        let len = (x * x + y * y).isqrt();
        let ahead = actor.pos + Point::new(x * reach / len, y * reach / len, 0);
        let Some(threat) = mines
            .iter()
            .copied()
            .filter(|&p| trips(actor.pos, ahead, p))
            .min_by_key(|&p| actor.pos.distance_squared(p))
        else {
            return;
        };
        cmd.dash = false;
        while self.path.len() > 1 && mines.iter().any(|&p| at(self.path[0], p, CLEARANCE)) {
            self.path.pop_front();
        }
        let goal = self.path.front().copied().unwrap_or(ahead);
        if !mines.iter().any(|&p| trips(actor.pos, goal, p)) {
            steer(cmd, goal);
            return;
        }
        let around = detour(frame, actor, goal, threat, &mines);
        if around.is_none_or(|(blocked, _)| blocked)
            && self.target.is_none()
            && style.jump > 0
            && (style.jump >= 55 || self.stuck >= 2 || style.skill >= 90)
            && self.travel.clear_mines(frame, actor, goal, &mines, cmd)
        {
            return;
        }
        if let Some((_, turn)) = around {
            self.mine_turn = Some((turn, frame.tick + HZ / 2));
            steer(cmd, turn);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::{
        bots::tests::encounter,
        combat::{Combat, MINE_ARM_TICKS},
        content::Playtest,
        map::Map,
        Projectile, Smoke, MAX_HEALTH,
    };

    fn mine(pos: Point) -> Projectile {
        Projectile {
            owner: 1,
            ..Projectile::map_mine(0, pos, 0)
        }
    }

    #[test]
    fn deployed_and_authored_mines_are_passed_without_freezing_or_detonating() {
        for authored in [false, true] {
            let mut world = encounter();
            world.mode = Mode::Tdm;
            world.players.truncate(1);
            let start = world.players[0].pos;
            let goal = start + Point::new(280, 0, 0);
            let trap = start + Point::new(118, 0, 0);
            let mut combat = Combat::default();
            if authored {
                let mut source = Map::source(world.map);
                source["interactions"] = serde_json::json!({"mines":[trap]});
                world.playtest = Some(Playtest(Map::preview(&source).unwrap().into()));
                world.tick = 1;
                combat.step(&mut world, &[]);
            } else {
                world.ordnance.push(mine(trap));
            }
            world.tick = MINE_ARM_TICKS;
            let mut squad = Squad::default();
            squad.configure(&world, 0, "", 500).unwrap();
            squad.minds[0].scout = Some((goal, world.tick + HZ * 5));
            let mut commands = [Command::default()];
            for _ in 0..HZ * 4 {
                squad.command(&world, &mut commands);
                world.tick += 1;
                combat.step(&mut world, &commands);
                assert_eq!(
                    world.players[0].hp, MAX_HEALTH,
                    "authored={authored} {:?}",
                    world.players[0].pos
                );
                if at(world.players[0].pos, goal, RADIUS) {
                    break;
                }
            }
            assert!(
                at(world.players[0].pos, goal, RADIUS),
                "authored={authored} {:?}",
                world.players[0].pos
            );
            assert_eq!(world.mines().count() + world.ordnance.len(), 1);
        }
    }

    #[test]
    fn a_scout_clears_the_mined_market_passage_in_one_timed_jump() {
        let mut world = encounter();
        world.map = crate::arena::map_id("fair").unwrap();
        world.mode = Mode::Ctf;
        world.players.truncate(1);
        world.tick = MINE_ARM_TICKS;
        let start = Point::new(369, 1014, 0);
        let trap = Point::new(417, 1012, 0);
        let goal = Point::new(528, 1040, 0);
        world.players[0].spawn(start, 0);
        world.objectives.flags[0].pos = world.map().flags[0];
        world.objectives.flags[1].pos = goal;
        world.objectives.flags[1].return_at = world.tick + HZ * 5;
        world.ordnance.push(mine(trap));
        let mut squad = Squad::default();
        squad.configure(&world, 0, "scout", 500).unwrap();
        let mut commands = [Command::default()];
        let mut combat = Combat::default();
        let mut leaps = 0;
        for _ in 0..HZ * 3 {
            squad.command(&world, &mut commands);
            leaps += u32::from(commands[0].jump);
            world.tick += 1;
            combat.step(&mut world, &commands);
            assert_eq!(world.players[0].hp, MAX_HEALTH);
            if at(world.players[0].pos, goal, RADIUS) {
                break;
            }
        }
        assert!(
            at(world.players[0].pos, goal, RADIUS),
            "{:?}",
            world.players[0].pos
        );
        assert_eq!(leaps, 1);
    }

    #[test]
    fn safe_lanes_and_hidden_mines_do_not_deflect_a_runner() {
        let mut world = encounter();
        world.tick = MINE_ARM_TICKS;
        let actor = &world.players[0];
        let danger = actor.pos + Point::new(42, 0, 0);
        let style = Style {
            skill: 100,
            ..Style::default()
        };
        let run = Command {
            mx: 1,
            dash: true,
            ..Command::default()
        };
        let steer = |frame: &Frame| {
            let mut input = run;
            Mind::default().avoid_mines(frame, actor, style, &mut input);
            input
        };
        world
            .ordnance
            .push(mine(danger + Point::new(0, CLEARANCE + WAYPOINT, 0)));
        assert_eq!(steer(&world), run);
        world.ordnance.push(mine(danger));
        assert_ne!(steer(&world), run);
        world.smokes.push(Smoke {
            pos: danger,
            expires: world.tick + HZ,
        });
        assert_eq!(steer(&world), run);
    }
}
