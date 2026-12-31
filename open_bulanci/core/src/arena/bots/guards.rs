use super::super::combat::view_range;
use super::super::interactions::patrol::{Action, Patrol};
use super::*;

pub(super) fn aimed_at(guard: &Patrol, point: Point) -> bool {
    let facing = guard.facing_vector();
    let delta = point - guard.center();
    matches!(guard.action, Action::Aim | Action::Burst)
        && delta.z.abs() <= HEIGHT / 2
        && delta.x * facing.x + delta.y * facing.y > 0
        && (delta.y * facing.x - delta.x * facing.y).abs() <= RADIUS
        && guard.center().distance_squared(point) <= i64::from(view_range(guard.weapon)).pow(2)
}

fn threatens_squad(frame: &Frame, actor: &Actor, guard: &Patrol) -> bool {
    frame.mode.team_play()
        && frame.players.iter().any(|mate| {
            mate.id != actor.id
                && mate.alive()
                && actor.allied(mate)
                && within(actor.pos, mate.pos, CLOSE_QUARTERS)
                && aimed_at(guard, aim_at(mate))
                && visible(frame, aim_at(actor), aim_at(mate))
                && visible(frame, guard.center(), aim_at(mate))
        })
}

impl Mind {
    pub(super) fn watch_guard(
        &mut self,
        frame: &Frame,
        actor: &Actor,
        style: Style,
    ) -> Option<Contact> {
        let guards = &frame.interactions.patrols;
        let previous = self.guard.take();
        if guards.is_empty()
            || self.target.is_some()
            || actor.flash_until > frame.tick
            || self.lining_up.is_some()
            || self
                .last_known
                .is_some_and(|(_, seen)| frame.tick.saturating_sub(seen) < HZ)
            || tactics::urgent(frame, actor)
        {
            return None;
        }
        let eye = aim_at(actor);
        let sight = i64::from(view_range(actor.weapon)).pow(2);
        let exposed = |p: &Patrol| {
            matches!(p.action, Action::Aim | Action::Burst)
                && p.opacity(frame.tick) != 0
                && eye.distance_squared(p.center()) <= sight
                && visible(frame, eye, p.center())
        };
        if let Some(track) = previous {
            if guards
                .iter()
                .any(|p| p.id == track.subject.id && p.spawned == track.subject.life && exposed(p))
            {
                self.guard = Some(track);
                return (frame.tick >= track.ready).then_some(track);
            }
        }
        if !staggered(frame, actor, LOOK_INTERVAL) {
            return None;
        }
        let period = frame.tick / LOOK_INTERVAL;
        let guard = guards
            .iter()
            .filter_map(|p| {
                if !perception::in_cone(actor.aim - eye, p.center() - eye) || !exposed(p) {
                    return None;
                }
                let direct = aimed_at(p, eye);
                let attention = if direct {
                    style.attention
                } else {
                    style.attention * style.teamwork / 100
                };
                if style.roll(period.wrapping_mul(257) + u32::from(p.id), 100) >= attention
                    || !direct && !threatens_squad(frame, actor, p)
                {
                    return None;
                }
                Some((!direct, eye.distance_squared(p.center()), p))
            })
            .min_by_key(|&(ally, gap, _)| (ally, gap))?
            .2;
        let subject = perception::Subject {
            id: guard.id,
            life: guard.spawned,
            guard: true,
        };
        self.guard = Some(Contact::acquire(frame, actor, guard.pos, subject, style));
        self.steady_since = None;
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::{bots::tests::patrolled_lane, combat::Combat, Event, Smoke};

    fn alert() -> Style {
        Style {
            reaction: HZ / 5,
            attention: 100,
            teamwork: 100,
            ..Style::default()
        }
    }

    #[test]
    fn squads_answer_a_visible_burst_with_normal_reaction_aim_and_fire() {
        let mut answered = 0;
        let mut stopped = 0;
        for seed in 1..=12 {
            let mut frame = patrolled_lane();
            frame.seed = seed;
            frame.bot_skill = 500;
            frame.players[0].ammo.fill(0);
            frame.players[0].ammo[Weapon::MachineGun as usize] = 50;
            frame.players[0].weapon = Weapon::MachineGun;
            let mut squad = Squad::default();
            let mut combat = Combat::default();
            let mut cmd = [Command::default()];
            let mut ready = None;
            let mut fired = false;
            for step in 0..HZ {
                squad.command(&frame, &mut cmd);
                let mind = &squad.minds[0];
                if step == 0 {
                    let track = mind.guard.unwrap();
                    assert!(track.subject.guard);
                    let actor = &frame.players[0];
                    let style = mind.agent.as_ref().unwrap().style;
                    let guard = frame.interactions.patrols[0];
                    let target = perception::Subject {
                        id: guard.id,
                        life: guard.spawned,
                        guard: false,
                    };
                    let timing = Contact::acquire(&frame, actor, guard.pos, target, style);
                    assert_eq!(track.ready, timing.ready);
                    assert!(track.ready >= frame.tick + style.reaction);
                    ready = Some(track.ready);
                }
                assert!(mind.target.is_none() && mind.last_known.is_none());
                if cmd[0].fire {
                    assert!(frame.tick >= ready.unwrap());
                    assert!(mind.guard.is_some());
                }
                frame.tick += 1;
                frame.events.clear();
                combat.step(&mut frame, &cmd);
                fired |= frame.events.iter().any(|e| {
                    matches!(
                        e,
                        Event::Shot {
                            player: 0,
                            weapon: Weapon::MachineGun,
                            ..
                        }
                    )
                });
                if !frame.interactions.patrols[0].alive() {
                    stopped += 1;
                    squad.command(&frame, &mut cmd);
                    assert!(squad.minds[0].guard.is_none());
                    assert!(!cmd[0].fire);
                    break;
                }
            }
            answered += u32::from(fired);
        }
        assert!(answered >= 9, "{answered} of 12 answered");
        assert!(stopped >= 3, "{stopped} of 12 eliminated");
    }

    #[test]
    fn a_guard_cannot_be_tracked_after_cover_or_across_a_new_life() {
        let mut frame = patrolled_lane();
        let style = alert();
        let mut mind = Mind::default();
        let observe =
            |mind: &mut Mind, frame: &Frame| mind.watch_guard(frame, &frame.players[0], style);
        assert!(observe(&mut mind, &frame).is_none());
        let tick = mind.guard.unwrap().ready;
        frame.tick = tick;
        assert!(observe(&mut mind, &frame).is_some());
        frame.smokes.push(Smoke {
            pos: Point::new(856, 672, 0),
            expires: tick + HZ,
        });
        assert!(observe(&mut mind, &frame).is_none());
        assert!(mind.guard.is_none());
        frame.smokes.clear();
        frame.tick = 2 * HZ;
        assert!(observe(&mut mind, &frame).is_none());
        let old = mind.guard.unwrap();
        frame.interactions.patrols[0].spawned = frame.tick;
        frame.tick = 3 * HZ;
        assert!(observe(&mut mind, &frame).is_none());
        let new = mind.guard.unwrap();
        assert_ne!(old.subject, new.subject);
        assert!(new.ready > frame.tick);
        frame.players[0].flash_until = frame.tick + HZ;
        assert!(observe(&mut mind, &frame).is_none());
        assert!(mind.guard.is_none());
        frame.tick += HZ;
        mind.relocate(&frame, &frame.players[0]);
        assert!(observe(&mut mind, &frame).is_none());
        assert!(mind.guard.is_some());
        frame.players[0].pos.x += CLOSE_QUARTERS;
        mind.relocate(&frame, &frame.players[0]);
        assert!(mind.guard.is_none());
    }

    #[test]
    fn guard_fire_requires_a_threat_to_the_bot_or_its_visible_team() {
        let mut frame = patrolled_lane();
        frame.mode = Mode::Tdm;
        let mut teammate = frame.players[0].clone();
        teammate.id = 1;
        frame.players[0].pos.y += 48;
        let watching = |frame: &Frame| {
            let mut mind = Mind::default();
            mind.watch_guard(frame, &frame.players[0], alert());
            mind.guard.is_some()
        };
        assert!(!watching(&frame));
        frame.players.push(teammate);
        assert!(watching(&frame));
        frame.players[1].team = 1;
        assert!(!watching(&frame));
        frame.players[1].team = 0;
        frame.interactions.patrols[0].action = Action::Patrol;
        assert!(!watching(&frame));
        frame.interactions.patrols[0].action = Action::Aim;
        frame.mode = Mode::Ctf;
        frame.objectives.flags[1].carrier = Some(0);
        assert!(!watching(&frame));
    }

    #[test]
    fn players_take_priority_and_teammates_are_never_shot_through() {
        let mut frame = patrolled_lane();
        frame.mode = Mode::Tdm;
        frame.bot_skill = 500;
        let mut mate = frame.players[0].clone();
        mate.id = 1;
        mate.bot = false;
        mate.pos.x -= 90;
        frame.players.push(mate);
        let mut squad = Squad::default();
        let mut commands = [Command::default(); 2];
        for _ in 0..HZ {
            squad.command(&frame, &mut commands);
            assert!(!commands[0].fire);
            frame.tick += 1;
        }
        let brain = &squad.minds[0];
        let contact = brain.guard.unwrap();
        assert!(contact.ready < frame.tick && contact.subject.guard);
        frame.players[1].team = 1;
        squad.command(&frame, &mut commands);
        let brain = &squad.minds[0];
        assert!(brain.guard.is_none());
        let target = brain.target.unwrap();
        assert!(!target.subject.guard);
        assert_eq!(target.subject.id, 1);
        assert!(target.ready > frame.tick && !commands[0].fire);
    }
}
