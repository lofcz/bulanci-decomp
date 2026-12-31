use super::super::combat::{body_target, view_range};
use super::super::{
    net::{Sound, SoundKind},
    steps::Step,
    Event,
};
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Subject {
    pub id: u8,
    pub life: u32,
    pub guard: bool,
}

#[derive(Clone, Copy)]
pub(super) struct Contact {
    pub subject: Subject,
    pub pos: Point,
    pub velocity: Point,
    pub airborne: bool,
    pub acquired: u32,
    pub ready: u32,
    pub refreshed: u32,
}

impl Contact {
    fn new(frame: &Frame, actor: &Actor, enemy: &Actor, style: Style) -> Self {
        Self {
            velocity: enemy.velocity,
            airborne: enemy.motion.airborne(),
            ..Self::acquire(
                frame,
                actor,
                enemy.pos,
                Subject {
                    id: enemy.id,
                    life: enemy.spawned,
                    guard: false,
                },
                style,
            )
        }
    }

    pub(super) fn acquire(
        frame: &Frame,
        actor: &Actor,
        pos: Point,
        subject: Subject,
        style: Style,
    ) -> Self {
        let distance = actor.pos.distance_squared(pos).isqrt() as u32;
        let surprise = style.roll(frame.tick, 11);
        let delay = style.reaction + distance / 55 + surprise;
        Self {
            subject,
            pos,
            velocity: Point::default(),
            airborne: false,
            acquired: frame.tick,
            ready: frame.tick + delay,
            refreshed: frame.tick,
        }
    }

    pub fn gap(self, actor: &Actor) -> i32 {
        actor.pos.distance_squared(self.pos).isqrt() as i32
    }
}

pub(super) fn in_cone(view: Point, delta: Point) -> bool {
    let alignment = i64::from(view.x) * i64::from(delta.x) + i64::from(view.y) * i64::from(delta.y);
    let len2 = |p: Point| i64::from(p.x).pow(2) + i64::from(p.y).pow(2);
    alignment > 0 && 5 * alignment * alignment >= len2(view) * len2(delta)
}

fn perceivable(frame: &Frame, actor: &Actor, opponent: &Actor) -> bool {
    opponent.alive()
        && opponent.visible
        && !actor.allied(opponent)
        && actor.pos.distance_squared(opponent.pos) <= i64::from(view_range(actor.weapon)).pow(2)
        && body_target(frame, aim_at(actor), aim_at(opponent)).is_some()
}

fn cue(frame: &Frame, actor: &Actor, event: Event) -> Option<Sound> {
    let (id, kind, source, range) = match event {
        Event::Step { player, step } => (
            Some(player),
            SoundKind::Step,
            Step::origin(frame.player(player)?),
            step.range(),
        ),
        Event::Portal { pos } => (
            None,
            SoundKind::Portal,
            pos + Point::new(0, 0, crate::arena::combat::HEIGHT / 2),
            SoundKind::Portal.range(),
        ),
        Event::Dash { player } => (
            Some(player),
            SoundKind::Dash,
            aim_at(frame.player(player)?),
            SoundKind::Dash.range(),
        ),
        Event::Shot {
            player,
            from,
            weapon,
            ..
        } => {
            let kind = SoundKind::Shot(weapon);
            (frame.player(player).map(|p| p.id), kind, from, kind.range())
        }
        Event::Impact(hit) if hit.broken => {
            let kind = SoundKind::Break(hit.material);
            (None, kind, hit.pos, kind.range())
        }
        Event::Blast { pos, weapon } => {
            let kind = SoundKind::Blast(weapon);
            (None, kind, pos, kind.range())
        }
        Event::Light { index } => {
            let pos = frame.map().lights.get(usize::from(index))?.pos;
            (None, SoundKind::Light, pos, SoundKind::Light.range())
        }
        _ => return None,
    };
    if id.is_some_and(|id| frame.player(id).is_none_or(|source| actor.allied(source))) {
        return None;
    }
    let eye = aim_at(actor);
    let path = frame.terrain().acoustics(eye, source, range)?;
    let cue = Sound::from_path(frame.tick, kind, source - eye, path);
    (cue.bearing != Sound::CENTER).then_some(cue)
}

impl Mind {
    pub(super) fn listen(&mut self, frame: &Frame, actor: &Actor, style: Style, cmd: &mut Command) {
        if self.target.is_some()
            || actor.flash_until > frame.tick
            || self
                .last_known
                .is_some_and(|(_, seen)| frame.tick - seen < HZ)
        {
            self.noise = None;
            return;
        }
        if self.noise.is_none_or(|cue| frame.tick >= cue.tick + HZ) {
            self.noise = frame
                .events
                .iter()
                .filter_map(|&event| cue(frame, actor, event))
                .filter(|cue| {
                    style.roll(cue.tick.wrapping_add(u32::from(cue.bearing)), 100)
                        < style.hearing / 2 + u32::from(cue.strength) / 3
                })
                .max_by_key(|cue| (cue.strength, cue.bearing));
        }
        let Some(cue) = self.noise else { return };
        let delay = HZ / 6 + (100 - style.hearing) / 6;
        if frame.tick < cue.tick + delay {
            return;
        }
        let (x, y) = tactics::DIRECTIONS[usize::from(cue.bearing)];
        cmd.aim = aim_at(actor) + Point::new(x * 20, y * 20, 0);
        if frame.mode == Mode::Competitive
            && !tactics::urgent(frame, actor)
            && !frame.objectives.bomb.planted()
            && style.aggression < 60
            && frame.phase_end > frame.tick + 15 * HZ
        {
            cmd.dash = false;
            cmd.walk = true;
        }
    }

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
            let probability = attention + style.attention as i32 / 4 - 42 * distance / sight;
            let roll = style.roll(period.wrapping_mul(257) + u32::from(enemy.id), 100);
            if !close && roll >= probability.clamp(6, 100) as u32 {
                continue;
            }
            if body_target(frame, aim_at(actor), aim_at(enemy)).is_none() {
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
            let subject = frame.player(track.subject.id);
            if subject
                .is_none_or(|e| e.spawned != track.subject.life || actor.allied(e) || !e.alive())
            {
                self.last_known = None;
            }
            let enemy =
                subject.filter(|e| e.spawned == track.subject.life && perceivable(frame, actor, e));
            if let Some(enemy) = enemy {
                let interval = style.tracking;
                if frame.tick >= track.refreshed + interval {
                    track.pos = enemy.pos;
                    track.velocity = enemy.velocity;
                    track.airborne = enemy.motion.airborne();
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
                        old.subject != contact.subject && contact.gap(actor) * 2 < old.gap(actor)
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
