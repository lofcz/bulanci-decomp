use super::super::combat::{blast_radius, predict_throw, FLASH_RADIUS, SMOKE_RADIUS};
use super::*;

const LINE_UP: u32 = HZ / 6;
const RECOVER: u32 = HZ * 4;
const MAX_TOSS: i32 = 440;
const SHORT_TOSS: i32 = 180;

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
        let (weapon, mark) = if !attacking && bomb.planted() {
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
        for (reach, lift) in [(8, 0), (6, 0), (10, 0), (8, 40)] {
            let aim = from
                + Point::new(
                    target.x * reach / 10,
                    target.y * reach / 10,
                    target.z + lift,
                );
            let lands = predict_throw(frame.terrain(), self.weapon, from, aim);
            if !within(lands, self.mark, SMOKE_RADIUS * 2 / 3)
                || !frame.terrain().clear(lands, self.mark + EYES)
            {
                continue;
            }
            if self.weapon == Weapon::Flash && within(lands, from, FLASH_RADIUS / 3)
                || shooting::ally_at_risk(frame, actor, lands + EYES, self.weapon)
            {
                continue;
            }
            return Some(aim);
        }
        None
    }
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
    let eye = aim_at(actor);
    for p in &frame.ordnance {
        if !matches!(p.weapon, Weapon::Flash | Weapon::Explosive)
            || p.expires > frame.tick + HZ / 4
            || !within(p.pos, actor.pos, blast_radius(p.weapon))
            || !visible(frame, eye, p.pos)
        {
            continue;
        }
        let away = eye - p.pos;
        match p.weapon {
            Weapon::Flash => {
                cmd.aim = eye + Point::new(away.x, away.y, 0);
                cmd.fire = false;
                return;
            }
            Weapon::Explosive => {
                cmd.mx = away.x.signum() as i8;
                cmd.my = away.y.signum() as i8;
                cmd.dash = frame.tick >= actor.dash_ready;
            }
            _ => {}
        }
    }
}
