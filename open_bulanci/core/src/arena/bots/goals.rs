use super::super::combat::view_range;
use super::super::rules::Supply;
use super::*;

const SHORTLIST: usize = 4;
const RECONSIDER: u32 = HZ;
const AVOID_TICKS: u32 = 8 * HZ;

pub(super) struct Weights {
    pub item: [u16; Weapon::ALL.len()],
    pub range: i32,
    pub unseen: u16,
}

#[derive(Default)]
pub(super) struct Forage {
    goal: Option<(Point, u32)>,
    avoid: VecDeque<(Point, u32)>,
    next: u32,
}

fn spotted(frame: &Frame, actor: &Actor, point: Point) -> bool {
    actor.flash_until <= frame.tick
        && within(actor.pos, point, view_range(actor.weapon))
        && visible(frame, aim_at(actor), point + EYES)
}

impl Forage {
    fn postpone(&mut self, pos: Point, tick: u32) {
        if self.avoid.len() == 8 {
            self.avoid.pop_front();
        }
        self.avoid.push_back((pos, tick + AVOID_TICKS));
    }

    fn rank(
        &self,
        frame: &Frame,
        actor: &Actor,
        safe: impl Fn(Point) -> bool,
        weights: &Weights,
    ) -> [Option<Supply>; SHORTLIST] {
        let mut nearest = [(i64::MAX, None); SHORTLIST];
        for supply in &frame.objectives.supplies {
            let distance = actor.pos.distance_squared(supply.pos);
            if distance >= nearest[SHORTLIST - 1].0
                || distance > i64::from(weights.range).pow(2)
                || !safe(supply.pos)
                || self.avoid.iter().any(|&(point, _)| point == supply.pos)
            {
                continue;
            }
            let at = nearest.partition_point(|(d, _)| *d <= distance);
            nearest[at..].rotate_right(1);
            nearest[at] = (distance, Some(*supply));
        }
        nearest.map(|(_, item)| item)
    }

    fn choose(
        &mut self,
        frame: &Frame,
        actor: &Actor,
        agent: &Agent,
        safe: impl Fn(Point) -> bool,
    ) -> mlua::Result<Option<Point>> {
        if let Some((pos, until)) = self.goal {
            let reached = at(actor.pos, pos, 2 * RADIUS);
            let reconsider = staggered(frame, actor, LOOK_INTERVAL);
            let taken = reconsider
                && spotted(frame, actor, pos)
                && frame
                    .objectives
                    .supplies
                    .iter()
                    .any(|s| s.pos == pos && s.ready_at > frame.tick);
            if safe(pos) && !reached && !taken && frame.tick < until {
                return Ok(Some(pos));
            }
            self.postpone(pos, frame.tick);
            self.goal = None;
            self.next = frame.tick;
        }
        if frame.tick < self.next || actor.flash_until > frame.tick {
            return Ok(None);
        }
        self.next = frame.tick + RECONSIDER + u32::from(actor.id) % LOOK_INTERVAL;
        self.avoid.retain(|&(_, until)| frame.tick < until);
        let weights = agent.item_weights(actor, frame.objectives.zone.stage)?;
        let mut best = None;
        let mut merit = i64::MAX;
        for supply in self
            .rank(frame, actor, safe, &weights)
            .into_iter()
            .flatten()
        {
            let priority = if spotted(frame, actor, supply.pos) {
                if supply.ready_at > frame.tick {
                    self.postpone(supply.pos, frame.tick);
                    continue;
                }
                weights.item[supply.weapon as usize]
            } else {
                weights.unseen
            };
            if priority == 0 {
                continue;
            }
            let route = frame.map().route(actor.pos, supply.pos);
            if route.is_empty() {
                continue;
            }
            let distance = travel::route_length(actor.pos, route);
            if distance > i64::from(weights.range) * 3 / 2 {
                continue;
            }
            let jitter = agent.style.roll(
                (frame.tick / (HZ * 4)).wrapping_add(supply.pos.x as u32),
                24,
            );
            let cost = distance * (100 + i64::from(jitter)) / i64::from(priority);
            if cost < merit {
                merit = cost;
                let timeout = frame.tick + HZ + distance as u32 / 2;
                best = Some((supply.pos, timeout));
            }
        }
        self.goal = best;
        Ok(best.map(|(point, _)| point))
    }
}

impl Mind {
    pub(super) fn royale_goal(
        &mut self,
        frame: &Frame,
        actor: &Actor,
        style: Style,
    ) -> mlua::Result<Point> {
        let zone = frame.objectives.zone;
        let center = zone.next_center;
        let gap = flat_sq(actor.pos, center).isqrt() as i32;
        let remaining = zone.closes_at.saturating_sub(frame.tick);
        let danger = !zone.contains(actor.pos)
            || (gap > zone.next_radius
                && remaining < ((gap - zone.next_radius) / 2) as u32 + HZ * 8);
        let safe = |p| {
            if danger {
                within(p, center, zone.next_radius)
            } else {
                zone.contains(p)
            }
        };
        if !danger {
            if let Some(point) =
                self.forage
                    .choose(frame, actor, self.agent.as_ref().unwrap(), safe)?
            {
                return Ok(point);
            }
        }
        if let Some((pos, _)) = self
            .scout
            .filter(|&(p, until)| until > frame.tick && safe(p) && !at(p, actor.pos, 32))
        {
            return Ok(pos);
        }
        let epoch = frame.tick / (HZ * 4);
        let mut patrol = center;
        let mut merit = i64::MAX;
        let radius = if danger {
            zone.next_radius * 4 / 5
        } else {
            zone.radius
        };
        let origin = if danger { center } else { zone.center };
        for (i, &p) in frame.map().drops.iter().enumerate() {
            if !within(p, origin, radius) || within(actor.pos, p, 140) {
                continue;
            }
            let weight = 24 + style.roll(i as u32 + epoch, 160);
            let score = flat_sq(actor.pos, p) * i64::from(weight);
            if score < merit {
                merit = score;
                patrol = p;
            }
        }
        self.scout = Some((patrol, frame.tick + HZ * (4 + style.roll(epoch, 6))));
        Ok(patrol)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::bots::tests::encounter;
    use crate::arena::{combat::SMOKE_TICKS, Smoke};

    #[test]
    fn search_commits_to_known_locations_and_only_values_visible_stock() {
        let mut frame = encounter();
        frame.tick = HZ;
        frame.mode = Mode::BattleRoyale;
        frame.players[0].ammo.fill(0);
        let first = Point::new(330, 48, 0);
        let next = Point::new(480, 48, 0);
        frame.objectives.supplies = vec![
            Supply {
                pos: first,
                weapon: Weapon::Mine,
                ready_at: frame.tick,
            },
            Supply {
                pos: next,
                weapon: Weapon::MachineGun,
                ready_at: frame.tick,
            },
        ];
        let policy = Rc::new(Program::load().unwrap());
        let agent = policy
            .spawn(
                &frame,
                &frame.players[0],
                &Character {
                    name: "support".into(),
                    skill: 500,
                },
            )
            .unwrap();
        let choose = |state: &mut Forage, world: &Frame| {
            state
                .choose(world, &world.players[0], &agent, |_| true)
                .unwrap()
        };
        assert_eq!(choose(&mut Forage::default(), &frame), Some(next));
        frame.smokes.push(Smoke {
            pos: Point::new(210, 48, 1),
            expires: frame.tick + SMOKE_TICKS,
        });
        let mut plan = Forage::default();
        assert_eq!(choose(&mut plan, &frame), Some(first));
        frame.objectives.supplies[0].ready_at = frame.tick + HZ * 30;
        frame.objectives.supplies[1].weapon = Weapon::Shotgun;
        assert_eq!(choose(&mut Forage::default(), &frame), Some(first));
        frame.tick += LOOK_INTERVAL;
        assert_eq!(choose(&mut plan, &frame), Some(first));
        frame.smokes.clear();
        frame.tick += LOOK_INTERVAL;
        assert_eq!(choose(&mut plan, &frame), Some(next));
        assert!(plan.avoid.iter().any(|&(point, _)| point == first));
    }
}
