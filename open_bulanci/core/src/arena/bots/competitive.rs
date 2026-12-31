use super::super::combat::{fire_interval, smoke_radius, SMOKE_RADIUS, SMOKE_TICKS};
use super::super::rules::BOMB_TIMER;
use super::*;

const ENTRY: usize = 2;
const SECURE: i32 = SITE_RADIUS + 14;
const POST_TIME: u32 = HZ * 4;
const SUPPORT_RANGE: i32 = SITE_RADIUS * 4;
const SEARCH_TIME: u32 = HZ * 13;

#[derive(Default)]
pub(super) struct Sweep {
    visited: [u32; 3],
    target: Option<(usize, u32)>,
    hold: Option<(Point, u32)>,
    post: Option<(Point, Point, u32)>,
}

fn post(frame: &Frame, actor: &Actor, anchor: Point, style: Style) -> Point {
    let map = frame.terrain();
    let turn = style.roll(frame.tick / POST_TIME, 8) as usize;
    for i in 0..8 {
        let (x, y) = tactics::DIRECTIONS[(i + turn) % 8];
        let r = 9 + (i as i32 % 4) * 2;
        let mut p = anchor + Point::new(x * r, y * r, 0);
        p.z = map.support(p);
        if (p.z - anchor.z).abs() > HEIGHT || !map.fits(p) || !map.clear(anchor + EYES, p + EYES) {
            continue;
        }
        let busy = frame
            .players
            .iter()
            .any(|a| actor.allied(a) && a.id != actor.id && a.alive() && at(p, a.pos, 3 * RADIUS));
        if !busy {
            return p;
        }
    }
    anchor
}

impl Sweep {
    pub(super) fn watch(&self, frame: &Frame, actor: &Actor, style: Style) -> Option<Point> {
        let (spot, until) = self.hold?;
        let bomb = frame.objectives.bomb;
        if actor.team == bomb.attackers || bomb.planted() || style.roll(frame.tick / HZ, 100) >= 80
        {
            return None;
        }
        (frame.tick < until && at(actor.pos, spot, RADIUS))
            .then_some(frame.map().spawns[0][0] + EYES)
    }

    fn guard(&mut self, frame: &Frame, actor: &Actor, anchor: Point, style: Style) -> Point {
        if let Some((_, pos, _)) = self
            .post
            .filter(|&(old, _, until)| frame.tick < until && at(anchor, old, 32))
        {
            return pos;
        }
        let pos = post(frame, actor, anchor, style);
        self.post = Some((anchor, pos, frame.tick + POST_TIME));
        pos
    }

    fn search(
        &mut self,
        frame: &Frame,
        actor: &Actor,
        style: Style,
        primary: usize,
        attacking: bool,
    ) -> Point {
        if let Some((pos, _)) = self.hold.filter(|&(_, until)| frame.tick < until) {
            return pos;
        }
        let map = frame.terrain();
        let sites = map.sites;
        let areas = [sites[0], sites[1], map.spawns[usize::from(attacking)][0]];
        let teammates = frame
            .players
            .iter()
            .filter(|p| p.id != actor.id && actor.allied(p) && p.alive());
        let solo = teammates.count() == 0;
        let chase = attacking || solo || style.duty == tactics::Duty::Scout;
        let next = || {
            [primary, primary ^ 1, ENTRY]
                .into_iter()
                .filter(|&i| i != ENTRY || chase)
                .min_by_key(|&i| self.visited[i])
                .unwrap()
        };
        let (area, deadline) = self
            .target
            .unwrap_or_else(|| (next(), frame.tick + SEARCH_TIME));
        let destination = areas[area];
        self.target = Some((area, deadline));
        let cleared =
            at(actor.pos, destination, SECURE) && visible(frame, aim_at(actor), destination + EYES);
        if cleared || frame.tick >= deadline {
            self.visited[area] = frame.tick;
            self.target = None;
            if cleared {
                let seconds = if attacking || solo {
                    1
                } else if chase {
                    3
                } else {
                    4 + style.patience / 20 + style.roll(frame.tick + 1, 3)
                };
                let until = frame.tick + seconds * HZ + style.roll(frame.tick, 2 * HZ);
                let spot = post(frame, actor, destination, style);
                self.hold = Some((spot, until));
                return spot;
            }
        }
        destination
    }
}

impl Mind {
    pub(super) fn guard_charge(
        &mut self,
        frame: &Frame,
        actor: &Actor,
        style: Style,
        cmd: &mut Command,
    ) {
        let bomb = frame.objectives.bomb;
        if !bomb.planted()
            || bomb.attackers != actor.team
            || self.target.is_some()
            || actor.flash_until > frame.tick
            || !within(actor.pos, bomb.pos, 3 * CLOSE_QUARTERS)
        {
            return;
        }
        let eye = aim_at(actor);
        let center = bomb.pos + EYES;
        let map = frame.terrain();
        if !map.clear(eye, center) {
            return;
        }
        cmd.aim = center;
        cmd.dash = false;
        let planted = bomb.explodes_at.saturating_sub(BOMB_TIMER);
        if frame.tick < planted + HZ + style.roll(bomb.explodes_at, HZ)
            || style.roll(frame.tick / HZ, 100) >= 15 + style.aggression / 3
        {
            return;
        }
        let covered = frame.smokes.iter().any(|cloud| {
            let radius = smoke_radius(cloud, frame.tick);
            frame.tick >= cloud.expires.saturating_sub(SMOKE_TICKS) + HZ / 2
                && cloud.pos.distance_squared(bomb.pos) < i64::from(radius).pow(2)
                && map.clear(cloud.pos, center)
                && (map.clear(eye, cloud.pos + EYES)
                    || eye.distance_squared(cloud.pos) < i64::from(SMOKE_RADIUS).pow(2))
        });
        if !covered {
            return;
        }
        let phase = frame.tick / (HZ / 4);
        let (x, y) = tactics::DIRECTIONS[style.roll(phase, 8) as usize];
        let r = style.roll(phase + 1, 5) as i32;
        cmd.aim = center + Point::new(x * r, y * r, 0);
        let weapon = if actor.ammo[Weapon::MachineGun as usize] > 0 {
            Weapon::MachineGun
        } else {
            Weapon::Pistol
        };
        if frame.tick >= self.trigger_at
            && frame.tick + 1 >= actor.fire_ready
            && actor.ammo[weapon as usize] > 0
            && map.clear(eye, cmd.aim)
            && !shooting::ally_at_risk(frame, actor, cmd.aim, weapon)
        {
            cmd.weapon = Some(weapon);
            cmd.fire = true;
            self.trigger_at = frame.tick + fire_interval(weapon) + HZ / 10;
        }
    }

    pub(super) fn competitive_goal(&mut self, frame: &Frame, actor: &Actor, style: Style) -> Point {
        let bomb = frame.objectives.bomb;
        let attacking = actor.team == bomb.attackers;
        let role = usize::from(actor.id) / 2;
        let sites = frame.map().sites;
        if bomb.planted() {
            if !attacking && bomb.user.is_none_or(|id| id == actor.id) {
                return bomb.pos;
            }
            return self.sweep.guard(frame, actor, bomb.pos, style);
        }
        let primary = if attacking {
            let Some(carrier) = bomb.carrier else {
                return bomb.pos;
            };
            let plan = (usize::from(frame.round) + (frame.seed as usize & 1)) % 2;
            if carrier == actor.id {
                return sites[plan];
            }
            if let Some(&site) = sites
                .iter()
                .find(|&&site| at(bomb.pos, site, SUPPORT_RANGE))
            {
                return self.sweep.guard(frame, actor, site, style);
            }
            plan ^ usize::from(style.duty == tactics::Duty::Scout)
        } else {
            let spawns = &frame.map().spawns[1];
            let offset = spawns[role % spawns.len()] - spawns[0];
            let axis = sites[1] - sites[0];
            let lane = offset.x * axis.x + offset.y * axis.y;
            usize::from(lane > 0 || lane == 0 && style.roll(0, 2) != 0)
        };
        if let Some((seen, _)) = self.last_known.filter(|&(p, t)| {
            frame.tick - t < 2 * HZ && within(p, actor.pos, 400) && !at(p, actor.pos, 64)
        }) {
            return seen;
        }
        self.sweep.search(frame, actor, style, primary, attacking)
    }
}
