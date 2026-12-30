use bulanci_core::arena::{
    combat, rules::ObjectiveEvent, Event, Frame, Mode, Point, Projectile, Weapon, HZ,
};
use std::collections::VecDeque;

const KEEP: u32 = 40 * HZ;
const RECORD_LIMIT: usize = 32768;
const LONGEST: u32 = 2 * HZ;
const MAX_STEP: u32 = HZ / 8;

#[derive(Clone, Copy, Debug)]
pub(super) enum Cue {
    Fired(Weapon, Point),
    Dash(Point),
    Shatter([u8; 3]),
    Blast(Weapon, bool),
    Impact(Weapon),
    Hurt(u8, u8),
    Death(u8),
}

impl Cue {
    fn lifetime(self) -> u32 {
        match self {
            Self::Fired(Weapon::Sniper, _) => HZ / 4,
            Self::Fired(..) => 5,
            Self::Dash(_) => 13,
            Self::Shatter(_) => 35,
            Self::Blast(Weapon::Flash, _) => 16,
            Self::Blast(Weapon::Smoke, _) => 0,
            Self::Blast(..) => LONGEST,
            Self::Impact(_) => 18,
            Self::Hurt(..) => 36,
            Self::Death(_) => 78,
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

#[derive(Default)]
pub(super) struct History {
    last: Option<(u32, u16)>,
    game: Option<(Mode, u8, u64)>,
    marks: VecDeque<Mark>,
    rounds: Vec<Projectile>,
}

impl History {
    pub fn observe(&mut self, frame: &Frame) {
        let now = frame.tick;
        let game = Some((frame.mode, frame.map, frame.seed));
        let stamp = Some((now, frame.round));
        if game != self.game || self.last.is_some_and(|(tick, _)| tick > now) {
            self.last = None;
            self.marks.clear();
            self.rounds.clear();
            self.game = game;
        }
        if self.last == stamp {
            return;
        }
        let since = now.saturating_sub(KEEP);
        while self.marks.front().is_some_and(|m| m.tick < since) {
            self.marks.pop_front();
        }
        let mut add = |pos, cue| {
            if self.marks.len() == RECORD_LIMIT {
                self.marks.pop_front();
            }
            self.marks.push_back(Mark {
                tick: now,
                round: frame.round,
                pos,
                cue,
            });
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
                    let reach: f32 = match weapon {
                        Weapon::Pistol | Weapon::MachineGun | Weapon::Shotgun | Weapon::Rocket => {
                            22.
                        }
                        Weapon::Sniper => 37.,
                        _ => continue,
                    };
                    let length = from.distance_squared(to).isqrt();
                    let tip = from + super::scaled(to - from, reach.min(length as f32));
                    let muzzle = if let Some(hit) = frame.terrain().trace(from, tip) {
                        let offset = hit.pos + hit.normal;
                        if !matches!(weapon, Weapon::Sniper | Weapon::Rocket)
                            && !frame.ordnance.iter().any(|p| {
                                p.owner == player
                                    && p.weapon == weapon
                                    && p.pos.distance_squared(from) <= tip.distance_squared(from)
                            })
                        {
                            add(offset, Cue::Impact(weapon));
                        }
                        offset
                    } else {
                        tip
                    };
                    if weapon == Weapon::Sniper && length < i64::from(combat::SNIPER_RANGE - 2) {
                        add(to, Cue::Impact(weapon));
                    }
                    add(muzzle, Cue::Fired(weapon, to));
                }
                Event::Light { index } => {
                    if let Some(lamp) = frame.map().lights.get(usize::from(index)) {
                        add(lamp.pos, Cue::Shatter(lamp.color));
                    }
                }
                Event::Blast { pos, weapon } => {
                    let planted = charge
                        && weapon == Weapon::Explosive
                        && pos.distance_squared(frame.objectives.bomb.pos) <= 32 * 32;
                    add(pos, Cue::Blast(weapon, planted));
                }
                Event::Hit { victim, damage, .. } => {
                    if let Some(p) = frame.player(victim).filter(|p| p.visible) {
                        add(combat::aim_at(p), Cue::Hurt(victim, damage));
                    }
                }
                Event::Kill { victim, .. } => {
                    if let Some(p) = frame.player(victim).filter(|p| p.visible) {
                        add(p.pos, Cue::Death(victim));
                    }
                }
                _ => {}
            }
        }
        for player in &frame.players {
            if player.visible && player.alive() && player.dash_until > frame.tick {
                add(player.pos, Cue::Dash(player.aim - player.pos));
            }
        }
        if let Some((before, round)) = self.last {
            let ticks = now - before;
            if ticks <= MAX_STEP && round == frame.round {
                let mut live = frame.ordnance.iter().peekable();
                for p in &self.rounds {
                    while live
                        .next_if(|next| (p.id.wrapping_sub(next.id) as i32) > 0)
                        .is_some()
                    {}
                    if live.next_if(|next| next.id == p.id).is_some() || p.expires < now {
                        continue;
                    }
                    let advance = |v: i32, e: i32| (v * ticks as i32 + e) / combat::SUBPIXEL;
                    let delta = Point::new(
                        advance(p.velocity.x, p.remainder.x),
                        advance(p.velocity.y, p.remainder.y),
                        advance(p.velocity.z, p.remainder.z),
                    );
                    if let Some(hit) = frame.terrain().trace(p.pos, p.pos + delta) {
                        add(hit.pos + hit.normal, Cue::Impact(p.weapon));
                    }
                }
            }
        }
        self.rounds.clear();
        self.rounds.extend(
            frame
                .ordnance
                .iter()
                .filter(|p| {
                    matches!(
                        p.weapon,
                        Weapon::Pistol | Weapon::MachineGun | Weapon::Shotgun
                    )
                })
                .copied(),
        );
        self.last = stamp;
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
