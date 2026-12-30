use super::super::combat::view_range;
use super::*;

#[derive(Clone, Copy)]
pub(super) struct Contact {
    pub id: u8,
    life: u32,
    pub pos: Point,
    pub velocity: Point,
    pub acquired: u32,
    pub ready: u32,
    pub refreshed: u32,
}

impl Contact {
    fn new(frame: &Frame, actor: &Actor, enemy: &Actor, style: Style) -> Self {
        let distance = actor.pos.distance_squared(enemy.pos).isqrt() as u32;
        let surprise = style.roll(frame.tick, 11);
        let delay = 14 + (100 - style.skill) / 5 + distance / 55 + surprise;
        Self {
            id: enemy.id,
            life: enemy.spawned,
            pos: enemy.pos,
            velocity: enemy.velocity,
            acquired: frame.tick,
            ready: frame.tick + delay,
            refreshed: frame.tick,
        }
    }

    pub fn gap(self, actor: &Actor) -> i32 {
        actor.pos.distance_squared(self.pos).isqrt() as i32
    }
}

fn in_cone(view: Point, delta: Point) -> bool {
    let alignment = i64::from(view.x) * i64::from(delta.x) + i64::from(view.y) * i64::from(delta.y);
    let len2 = |p: Point| i64::from(p.x).pow(2) + i64::from(p.y).pow(2);
    alignment > 0 && 5 * alignment * alignment >= len2(view) * len2(delta)
}

fn perceivable(frame: &Frame, actor: &Actor, opponent: &Actor) -> bool {
    opponent.alive()
        && opponent.visible
        && !actor.allied(opponent)
        && actor.pos.distance_squared(opponent.pos) <= i64::from(view_range(actor.weapon)).pow(2)
        && visible(frame, aim_at(actor), aim_at(opponent))
}

impl Mind {
    fn scan(&self, frame: &Frame, actor: &Actor, style: Style) -> Option<Contact> {
        let alert = self.alert_until > frame.tick;
        let mut nearest = None;
        let mut best = i64::MAX;
        let view = actor.aim - actor.pos;
        let period = frame.tick / LOOK_INTERVAL;
        let sight = view_range(actor.weapon);
        for enemy in &frame.players {
            if !enemy.alive() || !enemy.visible || actor.allied(enemy) {
                continue;
            }
            let d2 = actor.pos.distance_squared(enemy.pos);
            if d2 >= best || d2 > i64::from(sight).pow(2) {
                continue;
            }
            let close = d2 < i64::from(CLOSE_QUARTERS).pow(2);
            if !close && !in_cone(view, enemy.pos - actor.pos) {
                continue;
            }
            let moving = enemy.velocity.x != 0 || enemy.velocity.y != 0;
            let attention = if alert {
                86
            } else if moving {
                66
            } else {
                43
            };
            let distance = d2.isqrt() as i32;
            let probability = attention + style.skill as i32 / 4 - 42 * distance / sight;
            let roll = style.roll(period.wrapping_mul(257) + u32::from(enemy.id), 100);
            if !close && roll >= probability.clamp(6, 100) as u32 {
                continue;
            }
            if !visible(frame, aim_at(actor), aim_at(enemy)) {
                continue;
            }
            nearest = Some(enemy);
            best = d2;
        }
        nearest.map(|enemy| Contact::new(frame, actor, enemy, style))
    }

    pub(super) fn look(&mut self, frame: &Frame, actor: &Actor, style: Style) -> Option<Contact> {
        if self.health > actor.hp {
            self.alert_until = frame.tick + HZ * 2;
            self.steady_since = None;
        }
        self.health = actor.hp;
        if actor.flash_until > frame.tick {
            self.target = None;
            self.steady_since = None;
            return None;
        }
        if let Some(track) = &mut self.target {
            let subject = frame.player(track.id);
            if subject.is_none_or(|e| e.spawned != track.life || actor.allied(e) || !e.alive()) {
                self.last_known = None;
            }
            let enemy = subject.filter(|e| e.spawned == track.life && perceivable(frame, actor, e));
            if let Some(enemy) = enemy {
                let interval = 5 + (100 - style.skill) / 10;
                if frame.tick >= track.refreshed + interval {
                    track.pos = enemy.pos;
                    track.velocity = enemy.velocity;
                    track.refreshed = frame.tick;
                }
            } else {
                self.target = None;
                self.steady_since = None;
            }
        }
        if staggered(frame, actor, LOOK_INTERVAL) {
            let switch = self
                .target
                .is_none_or(|t| t.gap(actor) > CLOSE_QUARTERS * 2);
            if switch {
                if let Some(contact) = self.scan(frame, actor, style) {
                    if self.target.is_none_or(|old| {
                        old.id != contact.id && contact.gap(actor) * 2 < old.gap(actor)
                    }) {
                        self.target = Some(contact);
                        self.steady_since = None;
                    }
                }
            }
        }
        let target = self.target.filter(|t| frame.tick >= t.ready)?;
        self.last_known = Some((target.pos, frame.tick));
        Some(target)
    }
}
