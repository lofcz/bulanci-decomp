use super::super::combat::{
    blast_radius, predict_throw, predict_throw_moving, FLASH_RADIUS, SMOKE_RADIUS,
};
use super::*;

const LINE_UP: u32 = HZ / 6;
const RECOVER: u32 = HZ * 4;
const MAX_TOSS: i32 = 440;
const SHORT_TOSS: i32 = 180;

pub(super) fn flag_screen(frame: &Frame, actor: &Actor) -> Option<Point> {
    if frame.mode != Mode::Ctf || actor.ammo[Weapon::Smoke as usize] == 0 {
        return None;
    }
    let enemy = usize::from(actor.team) ^ 1;
    let flag = frame.objectives.flags[enemy];
    if !flag.home() || !within(flag.pos, actor.pos, MAX_TOSS + SMOKE_RADIUS) {
        return None;
    }
    let map = frame.map();
    let spawn = *map.spawns[enemy]
        .iter()
        .min_by_key(|&&p| flat_sq(p, flag.pos))?;
    if !within(flag.pos, spawn, 2 * SMOKE_RADIUS) {
        return None;
    }
    let delta = spawn - flag.pos;
    let mark = flag.pos + Point::new(delta.x / 2, delta.y / 2, 0);
    (within(actor.pos, mark, MAX_TOSS) && !within(actor.pos, mark, SHORT_TOSS)).then_some(mark)
}

pub(super) fn approach(frame: &Frame, actor: &Actor, cmd: &mut Command) {
    let flag = frame.objectives.flags[usize::from(actor.team) ^ 1];
    if !flag.home() || !within(actor.pos, flag.pos, MAX_TOSS + SMOKE_RADIUS) || cmd.jump {
        return;
    }
    let Some(smoke) = frame
        .ordnance
        .iter()
        .find(|p| p.owner == actor.id && p.weapon == Weapon::Smoke)
    else {
        return;
    };
    let ticks = smoke.expires.saturating_sub(frame.tick) + LOOK_INTERVAL;
    let distance = flat_sq(actor.pos, flag.pos).isqrt() as i32;
    let speed = crate::arena::combat::run_speed();
    cmd.dash = false;
    if (distance - SMOKE_RADIUS) * SUBPIXEL < speed * ticks as i32 {
        cmd.walk = true;
    }
}

#[derive(Clone, Copy)]
pub(super) struct Throw {
    weapon: Weapon,
    mark: Point,
    release: u32,
}

impl Throw {
    fn plan(frame: &Frame, actor: &Actor, seen: Option<Point>, style: Style) -> Option<Self> {
        let map = frame.terrain();
        let bomb = frame.objectives.bomb;
        let attacking = actor.team == bomb.attackers;
        let role = usize::from(actor.id) / 2;
        let nearest = *map.sites.iter().min_by_key(|&&s| flat_sq(actor.pos, s))?;
        let (weapon, mark) = if frame.mode == Mode::Ctf {
            (Weapon::Smoke, flag_screen(frame, actor)?)
        } else if !attacking && bomb.planted() {
            if bomb.user.is_some()
                || bomb.kit == Some(actor.id)
                || bomb.explodes_at.saturating_sub(frame.tick) < 14 * HZ
            {
                return None;
            }
            (Weapon::Smoke, bomb.pos)
        } else if let Some(enemy) = seen {
            if actor.hp < 55 {
                (
                    Weapon::Smoke,
                    actor.pos
                        + Point::new((enemy.x - actor.pos.x) / 2, (enemy.y - actor.pos.y) / 2, 0),
                )
            } else if style.aggression > 45 {
                (Weapon::Flash, enemy)
            } else {
                return None;
            }
        } else if attacking && !bomb.planted() && bomb.carrier.is_some() {
            if role.is_multiple_of(2) {
                let approach = map.spawns[1][0] - nearest;
                (
                    Weapon::Smoke,
                    nearest + Point::new(approach.x.signum() * 72, approach.y.signum() * 72, 0),
                )
            } else {
                (Weapon::Flash, nearest)
            }
        } else {
            return None;
        };
        if actor.ammo[weapon as usize] == 0
            || !within(actor.pos, mark, MAX_TOSS)
            || within(actor.pos, mark, SHORT_TOSS)
        {
            return None;
        }
        let eye = aim_at(actor);
        if frame
            .smokes
            .iter()
            .any(|cloud| within(cloud.pos, mark, SMOKE_RADIUS) && map.clear(eye, cloud.pos))
            || frame.ordnance.iter().any(|p| {
                p.weapon == weapon && within(p.pos, mark, MAX_TOSS) && visible(frame, eye, p.pos)
            })
        {
            return None;
        }
        Some(Self {
            weapon,
            mark,
            release: frame.tick + LINE_UP + (100 - style.utility) / 8,
        })
    }

    fn solution(self, frame: &Frame, actor: &Actor) -> Option<Point> {
        let from = aim_at(actor);
        let target = self.mark - from;
        let mut correction = Point::default();
        for (reach, lift) in [(8, 0), (8, 0), (6, 0), (10, 0), (8, 40)] {
            let aim = from
                + correction
                + Point::new(
                    target.x * reach / 10,
                    target.y * reach / 10,
                    target.z + lift,
                );
            let lands = if actor.velocity == Point::default() {
                predict_throw(frame.terrain(), self.weapon, from, aim)
            } else {
                predict_throw_moving(frame.terrain(), self.weapon, from, aim, actor.velocity)
            };
            let error = self.mark - lands;
            correction = correction + Point::new(error.x / 2, error.y / 2, 0);
            if !within(lands, self.mark, SMOKE_RADIUS * 2 / 3)
                || !frame.terrain().clear(lands, self.mark + EYES)
            {
                continue;
            }
            if self.weapon == Weapon::Flash && within(lands, from, FLASH_RADIUS / 3)
                || self.weapon == Weapon::Explosive
                    && within(lands, from, blast_radius(Weapon::Explosive))
                || shooting::ally_at_risk(frame, actor, lands + EYES, self.weapon)
            {
                continue;
            }
            return Some(aim);
        }
        None
    }
}

pub(super) fn throwing_solution(
    frame: &Frame,
    actor: &Actor,
    cmd: &Command,
    weapon: Weapon,
) -> Option<Point> {
    use crate::arena::combat::Combat;
    if actor.motion.airborne() || cmd.jump || cmd.dash || actor.dash_until > frame.tick {
        return None;
    }
    let world = Frame {
        seed: frame.seed,
        tick: frame.tick + 1,
        map: frame.map,
        playtest: frame.playtest.clone(),
        destruction: frame.destruction.clone(),
        ..Frame::default()
    };
    let mut launch = actor.clone();
    Combat::predict(
        &world,
        &mut launch,
        Command {
            fire: false,
            ..*cmd
        },
    );
    if !within(launch.pos, actor.pos, 2 * RADIUS) || launch.motion.airborne() {
        return None;
    }
    let mark = if weapon == Weapon::Smoke {
        cmd.aim
    } else {
        cmd.aim - EYES
    };
    Throw {
        weapon,
        mark,
        release: world.tick,
    }
    .solution(frame, &launch)
}

impl Mind {
    pub(super) fn throw_grenade(
        &mut self,
        frame: &Frame,
        actor: &Actor,
        target: Option<Contact>,
        style: Style,
    ) -> Option<Command> {
        if actor.flash_until > frame.tick
            || actor.dash_until > frame.tick
            || actor.velocity.z != 0
            || frame.objectives.bomb.carrier == Some(actor.id)
            || target.is_some_and(|t| t.gap(actor) < SHORT_TOSS)
        {
            self.lining_up = None;
            return None;
        }
        if self.lining_up.is_none()
            && frame.tick >= self.next_throw.max(actor.fire_ready)
            && staggered(frame, actor, LOOK_INTERVAL)
        {
            let seen = self
                .last_known
                .filter(|&(_, at)| frame.tick - at < HZ)
                .map(|p| p.0);
            self.lining_up = Throw::plan(frame, actor, seen, style);
        }
        let toss = self.lining_up?;
        let mut cmd = Command {
            weapon: Some(toss.weapon),
            aim: toss.mark + EYES,
            ..Command::default()
        };
        if frame.tick >= toss.release {
            self.lining_up = None;
            self.next_throw = frame.tick + HZ;
            if actor.velocity != Point::default() {
                return None;
            }
            cmd.aim = toss.solution(frame, actor)?;
            cmd.fire = true;
            self.next_throw = frame.tick + RECOVER;
            self.steady_since = None;
        }
        Some(cmd)
    }
}

pub(super) fn avoid(frame: &Frame, actor: &Actor, style: Style, cmd: &mut Command) {
    if style.skill < 50 || actor.flash_until > frame.tick {
        return;
    }
    if cmd.interact {
        hazards::grenades(frame, actor, style, cmd);
        return;
    }
    hazards::sentries(frame, actor, style, cmd);
    hazards::grenades(frame, actor, style, cmd);
}

pub(super) fn mine_target(frame: &Frame, actor: &Actor, target: Contact) -> bool {
    if actor.ammo[Weapon::Detonator as usize] == 0 || actor.flash_until > frame.tick {
        return false;
    }
    let radius = blast_radius(Weapon::Mine);
    let mut in_range = false;
    for mine in frame.ordnance.iter().filter(|mine| {
        mine.owner == actor.id
            && mine.weapon == Weapon::Mine
            && crate::arena::combat::armed(mine, frame.tick)
    }) {
        if frame.players.iter().any(|other| {
            other.alive() && actor.allied(other) && within(other.pos, mine.pos, radius + RADIUS)
        }) {
            return false;
        }
        in_range |= within(mine.pos, target.pos, radius - RADIUS * 2)
            && frame.terrain().clear(mine.pos, target.pos + EYES);
    }
    in_range
}

impl Mind {
    pub(super) fn trap(&mut self, frame: &Frame, actor: &Actor, cmd: &mut Command) {
        if cmd.fire
            || cmd.jump
            || cmd.walk
            || actor.motion.airborne()
            || actor.ammo[Weapon::Mine as usize] == 0
            || actor.flash_until > frame.tick
            || frame.tick < self.next_trap.max(actor.fire_ready)
            || frame.tick < actor.dash_until
        {
            return;
        }
        let radius = blast_radius(Weapon::Mine);
        let danger = radius + RADIUS * 2;
        if frame.players.iter().any(|ally| {
            ally.id != actor.id
                && actor.allied(ally)
                && ally.alive()
                && within(ally.pos, actor.pos, danger)
        }) || frame.ordnance.iter().any(|p| {
            p.weapon == Weapon::Mine && p.owner == actor.id && within(p.pos, actor.pos, danger)
        }) {
            return;
        }
        let Some((source, _)) = self.last_known else {
            return;
        };
        let stride = danger + RADIUS;
        let escape = actor.pos - source;
        let (mx, my) = (escape.x.signum(), escape.y.signum());
        let exit = frame.terrain().walk(actor.pos, mx * stride, my * stride);
        if within(exit, actor.pos, danger)
            || frame.mode == Mode::BattleRoyale && !frame.objectives.zone.contains(exit)
        {
            return;
        }
        self.retreat = Some((exit, frame.tick + crate::arena::combat::MINE_ARM_TICKS));
        cmd.mx = mx as i8;
        cmd.my = my as i8;
        cmd.weapon = Some(Weapon::Mine);
        cmd.fire = true;
        self.next_trap = frame.tick + HZ * 8;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::bots::tests::encounter;
    use crate::arena::{
        combat::{Combat, MINE_ARM_TICKS},
        Projectile,
    };

    #[test]
    fn a_grenadier_screens_the_spawn_lane_before_crossing_to_the_flag() {
        let mut frame = encounter();
        frame.mode = Mode::Ctf;
        frame.map = crate::arena::map_id("grove").unwrap();
        frame.players.truncate(1);
        frame.players[0].team = 1;
        let target = frame.map().flags[0];
        let start = target + Point::new(380, 0, 0);
        frame.players[0].spawn(start, frame.tick);
        frame.objectives.flags[0].pos = target;
        frame.objectives.flags[1].pos = frame.map().flags[1];
        let mut combat = Combat::default();
        let mut squad = Squad::default();
        squad.configure(&frame, 0, "grenadier", 500).unwrap();
        let mut commands = [Command::default()];
        let mut throws = 0;
        let mut walked = false;
        let mut screened = false;
        assert!(visible(&frame, start + EYES, target + EYES));
        for _ in 0..8 * HZ {
            squad.command(&frame, &mut commands);
            walked |= commands[0].walk;
            frame.tick += 1;
            frame.events.clear();
            combat.step(&mut frame, &commands);
            for event in &frame.events {
                if matches!(
                    event,
                    crate::arena::Event::Shot {
                        weapon: Weapon::Smoke,
                        ..
                    }
                ) {
                    throws += 1;
                }
            }
            screened |= !visible(&frame, start + EYES, target + EYES);
            if at(frame.players[0].pos, target, 2 * RADIUS) {
                assert_eq!(throws, 1);
                assert!(walked && screened);
                return;
            }
        }
        panic!("no crossing at {:?}", frame.players[0].pos);
    }

    #[test]
    fn running_throws_compensate_for_the_players_momentum_and_reach_the_mark() {
        for weapon in [Weapon::Flash, Weapon::Smoke, Weapon::Explosive] {
            let mut frame = encounter();
            let mark = frame.players.pop().unwrap().pos;
            let player = &mut frame.players[0];
            player.velocity = Point::new(4 * SUBPIXEL, 0, 0);
            let mut cmd = Command {
                aim: if weapon == Weapon::Smoke {
                    mark
                } else {
                    mark + EYES
                },
                mx: 1,
                weapon: Some(weapon),
                fire: true,
                ..Command::default()
            };
            let target = throwing_solution(&frame, &frame.players[0], &cmd, weapon).unwrap();
            let mut combat = Combat::default();
            let mut runner = frame.players[0].clone();
            cmd.aim = target;
            frame.tick += 1;
            Combat::predict(&frame, &mut runner, cmd);
            let from = aim_at(&runner);
            let forecast =
                predict_throw_moving(frame.terrain(), weapon, from, target, runner.velocity);
            let still = predict_throw(frame.terrain(), weapon, from, target);
            assert!(!within(forecast, still, RADIUS));
            combat.step(&mut frame, &[cmd]);
            assert_eq!(frame.players[0].velocity, runner.velocity);
            assert!(!frame.ordnance.is_empty());
            while !frame.ordnance.is_empty() && frame.tick <= HZ * 4 {
                frame.events.clear();
                frame.tick += 1;
                combat.step(&mut frame, &[]);
            }
            let blast = frame
                .events
                .iter()
                .find_map(|e| match *e {
                    crate::arena::Event::Blast { weapon: gun, pos } if gun == weapon => Some(pos),
                    _ => None,
                })
                .unwrap();
            assert_eq!(forecast, blast);
            assert!(within(blast, mark, SMOKE_RADIUS * 2 / 3));
            assert!(frame.players[0].alive());
        }
    }

    #[test]
    fn detonates_only_armed_mines_with_a_clear_blast_on_a_known_target() {
        let mut frame = encounter();
        frame.tick = MINE_ARM_TICKS;
        frame.ordnance.push(Projectile {
            owner: 0,
            weapon: Weapon::Mine,
            pos: frame.players[1].pos + Point::new(-48, 0, 1),
            expires: frame.tick + HZ * 30,
            ..Projectile::default()
        });
        let mut squad = Squad::default();
        let mut commands = [Command::default(); 2];
        for _ in 0..4 * HZ {
            squad.command(&frame, &mut commands);
            if commands[0].fire {
                break;
            }
            frame.tick += 1;
        }
        let target = squad.minds[0].target.unwrap();
        assert_eq!(commands[0].weapon, Some(Weapon::Detonator));
        assert!(commands[0].fire);
        let mut risk = frame.clone();
        let mut teammate = risk.players[0].clone();
        teammate.id = 2;
        teammate.pos = frame.ordnance[0].pos + Point::new(0, 40, 0);
        risk.players.push(teammate);
        assert!(!mine_target(&risk, &risk.players[0], target));
        frame.tick += 1;
        Combat::default().step(&mut frame, &commands);
        assert!(frame.players[1].hp < crate::arena::MAX_HEALTH);
        assert_eq!(frame.players[0].hp, crate::arena::MAX_HEALTH);
        assert!(!frame.ordnance.iter().any(|p| p.weapon == Weapon::Mine));
    }
}
