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
    let map = frame.map();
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
        let map = frame.map();
        let sites = map.sites;
        let areas = [sites[0], sites[1], map.spawns[usize::from(attacking)][0]];
        let mut teammates = frame
            .players
            .iter()
            .filter(|p| p.id != actor.id && actor.allied(p) && p.alive());
        let solo = teammates.clone().next().is_none();
        let chase = attacking || !teammates.any(|p| p.bot && p.id > actor.id);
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
                let seconds = if attacking || solo { 1 } else { 3 };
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
        let mut primary = role % 2;
        if attacking {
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
            primary = plan ^ usize::from(role % 4 == 1);
        }
        if let Some((seen, _)) = self.last_known.filter(|&(p, t)| {
            frame.tick - t < 2 * HZ && within(p, actor.pos, 400) && !at(p, actor.pos, 64)
        }) {
            return seen;
        }
        self.sweep.search(frame, actor, style, primary, attacking)
    }
}
