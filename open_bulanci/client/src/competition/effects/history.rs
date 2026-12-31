use bulanci_core::arena::{
    combat,
    destruction::{Debris, Fragment, Impact},
    rules::ObjectiveEvent,
    Event, Frame, Mode, Point, Weapon, HZ,
};
use std::collections::VecDeque;

const KEEP: u32 = 40 * HZ;
const RECORD_LIMIT: usize = 32768;
const LONGEST: u32 = 2 * HZ;

#[derive(Clone, Copy, Debug)]
pub(super) enum Cue {
    Fired(Weapon, Point, Point, u8),
    Dash(Point),
    Portal,
    Shatter(u8, [u8; 3]),
    Blast(Weapon, bool),
    Impact(Impact),
    Hurt(u8, u8, Point),
    Death { victim: u8, sniper: Option<u8> },
}

impl Cue {
    fn lifetime(self) -> u32 {
        match self {
            Self::Fired(Weapon::Sniper, ..) => super::TRACER_TICKS,
            Self::Fired(..) => 11,
            Self::Dash(_) => 13,
            Self::Portal => super::portal::TICKS,
            Self::Shatter(..) => 35,
            Self::Blast(Weapon::Flash, _) => 16,
            Self::Blast(Weapon::Smoke, _) => 0,
            Self::Impact(_) => 28,
            Self::Blast(..) => LONGEST,
            Self::Hurt(..) => 36,
            Self::Death { .. } => 78,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Mark {
    pub tick: u32,
    pub round: u16,
    pub pos: Point,
    pub cue: Cue,
}

struct Sample {
    tick: u32,
    round: u16,
    pieces: Box<[Fragment]>,
}

#[derive(Default)]
pub(super) struct History {
    last: Option<(u32, u16)>,
    game: Option<(Mode, u8, u64)>,
    marks: VecDeque<Mark>,
    pub residue: super::residue::Residue,
    debris: Debris,
    samples: VecDeque<Sample>,
}

impl History {
    pub fn observe(&mut self, frame: &Frame) {
        let now = frame.tick;
        let game = Some((frame.mode, frame.map, frame.seed));
        let stamp = Some((now, frame.round));
        if game != self.game || self.last.is_some_and(|(tick, _)| tick > now) {
            self.last = None;
            self.marks.clear();
            self.samples.clear();
            self.residue = Default::default();
            self.debris = Debris::default();
            self.game = game;
        }
        if self.last == stamp {
            return;
        }
        let since = now.saturating_sub(KEEP);
        while self.marks.front().is_some_and(|m| m.tick < since) {
            self.marks.pop_front();
        }
        while self.samples.front().is_some_and(|s| s.tick < since) {
            self.samples.pop_front();
        }
        self.residue.prune(since);
        self.debris.observe(frame);
        let pieces = self.debris.fragments().collect::<Box<[_]>>();
        if !pieces.is_empty() {
            self.samples.push_back(Sample {
                tick: now,
                round: frame.round,
                pieces,
            });
        }
        let previous = self
            .last
            .filter(|(_, round)| *round == frame.round)
            .map_or(now.saturating_sub(1), |(tick, _)| tick);
        let mut add = |pos, cue| {
            if self.marks.len() == RECORD_LIMIT {
                self.marks.pop_front();
            }
            let mark = Mark {
                tick: now,
                round: frame.round,
                pos,
                cue,
            };
            self.residue.observe(frame, mark);
            self.marks.push_back(mark);
        };
        let charge = frame
            .events
            .iter()
            .any(|e| matches!(e, Event::Objective(ObjectiveEvent::Detonated { .. })));
        for &event in &frame.events {
            match event {
                Event::Shot {
                    player,
                    weapon,
                    from,
                    to,
                } if from != to => {
                    if !matches!(
                        weapon,
                        Weapon::Pistol
                            | Weapon::MachineGun
                            | Weapon::Shotgun
                            | Weapon::Rocket
                            | Weapon::Sniper
                    ) {
                        continue;
                    }
                    let length = from.distance_squared(to).isqrt() as f32;
                    let tip = from + super::scaled(to - from, length.min(super::ACTOR_SIDE));
                    let stop = frame
                        .terrain()
                        .trace(from, tip)
                        .map_or(tip, |hit| hit.pos + super::scaled(hit.normal, 1.));
                    add(from, Cue::Fired(weapon, to, stop, player));
                }
                Event::Impact(hit) => {
                    add(hit.pos + super::scaled(hit.normal, 1.), Cue::Impact(hit))
                }
                Event::Portal { pos } => add(pos, Cue::Portal),
                Event::Light { index } => {
                    if let Some(lamp) = frame.map().lights.get(usize::from(index)) {
                        add(lamp.pos, Cue::Shatter(index, lamp.color));
                    }
                }
                Event::Blast { pos, weapon } => {
                    let planted = charge
                        && weapon == Weapon::Explosive
                        && pos.distance_squared(frame.objectives.bomb.pos) <= 32 * 32;
                    add(pos, Cue::Blast(weapon, planted));
                }
                Event::Hit {
                    player,
                    victim,
                    damage,
                } => {
                    if let Some(p) = frame.player(victim).filter(|p| p.visible) {
                        let pos = combat::aim_at(p);
                        let incoming = frame
                            .player(player)
                            .filter(|source| source.visible && source.id != victim)
                            .map_or_else(Point::default, |source| pos - combat::aim_at(source));
                        add(pos, Cue::Hurt(victim, damage, incoming));
                    }
                }
                Event::Kill {
                    victim,
                    killer,
                    weapon,
                } => {
                    if let Some(p) = frame.player(victim).filter(|p| p.visible) {
                        let sniper =
                            (weapon == Weapon::Sniper && killer != victim).then_some(killer);
                        add(p.pos, Cue::Death { victim, sniper });
                    }
                }
                _ => {}
            }
        }
        for patrol in &frame.interactions.patrols {
            if patrol.is_vampire() || patrol.hurt_at <= previous || patrol.hurt_at > now {
                continue;
            }
            let subject = bulanci_core::arena::MAX_PLAYERS as u8 + patrol.id;
            let strength = if patrol.alive() { 30 } else { 100 };
            add(
                patrol.center(),
                Cue::Hurt(subject, strength, patrol.impact()),
            );
            if !patrol.alive() {
                add(
                    patrol.pos,
                    Cue::Death {
                        victim: subject,
                        sniper: None,
                    },
                );
            }
        }
        for player in &frame.players {
            if player.visible && player.alive() && player.dash_until > frame.tick {
                add(player.pos, Cue::Dash(player.aim - player.pos));
            }
        }
        self.last = stamp;
    }

    pub fn fragments(&self, frame: &Frame) -> &[Fragment] {
        let i = self.samples.partition_point(|s| s.tick < frame.tick);
        self.samples
            .get(i)
            .filter(|s| s.tick == frame.tick && s.round == frame.round)
            .map_or(&[], |s| &s.pieces)
    }

    pub fn active<'a>(&'a self, frame: &Frame) -> impl Iterator<Item = (Mark, u32)> + 'a {
        let now = frame.tick;
        let round = frame.round;
        let start = now.saturating_sub(LONGEST);
        let first = self.marks.partition_point(|m| m.tick < start);
        self.marks
            .range(first..)
            .take_while(move |m| m.tick <= now)
            .filter(move |m| m.round == round && now - m.tick < m.cue.lifetime())
            .map(move |m| (*m, now - m.tick))
    }
}
