use super::super::{
    map::Map, rules::Objectives, Actor, Event, Frame, Point, MAX_PLAYERS, NAME_LIMIT,
};
use super::{
    interest::{bit, Access},
    peer::Baseline,
    Feed, Sound,
};
use anyhow::{ensure, Context, Result};
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

const POS: u8 = 1;
const AIM: u8 = 2;
const VELOCITY: u8 = 4;
const REMAINDER: u8 = 8;
const WEAPON: u8 = 16;
const TIMERS: u8 = 32;
const STATS: u8 = 64;
const REPLACE: u8 = 128;
const HIDE: u8 = 129;

const ROUND: u8 = 1;
const OBJECTIVES: u8 = 2;
const ORDNANCE: u8 = 4;
const SMOKE: u8 = 8;
const ZONE: u8 = 16;
const RESTOCKS: u8 = 32;
const RADIO: u8 = 64;
const ENVIRONMENT: u8 = 128;
const ENTIRE_SCENE: u8 = ROUND | OBJECTIVES | ORDNANCE | SMOKE | ENVIRONMENT;

fn objective_delta(prev: &Objectives, next: &Objectives) -> u8 {
    let Objectives {
        flags,
        bomb,
        zone,
        supplies,
        vote,
        next_map,
        winner,
        reason,
        vote_locks,
        radio,
    } = prev;
    if next.flags != *flags
        || next.bomb != *bomb
        || next.vote != *vote
        || next.next_map != *next_map
        || next.winner != *winner
        || next.reason != *reason
        || next.vote_locks != *vote_locks
        || supplies.len() != next.supplies.len()
    {
        return OBJECTIVES;
    }
    let mut mask = if next.zone != *zone { ZONE } else { 0 };
    if next.radio != *radio {
        mask |= RADIO;
    }
    for (a, b) in supplies.iter().zip(&next.supplies) {
        if a.pos != b.pos || a.weapon != b.weapon {
            return OBJECTIVES;
        }
        if a.ready_at != b.ready_at {
            mask |= RESTOCKS;
        }
    }
    mask
}

pub(super) struct Snapshot {
    pub feed: Feed,
    pub state: Frame,
    pub events: Vec<(u32, Event)>,
    pub sounds: Vec<Sound>,
}

#[derive(Serialize, Deserialize, PartialEq, Eq)]
struct Public<'a> {
    name: &'a str,
    team: u8,
    bot: bool,
    connected: bool,
    kicked: bool,
    alive: bool,
    kills: u16,
    assists: u16,
    deaths: u16,
    damage: u32,
    mvps: u16,
    round_mvp: bool,
    score: i32,
    lives: u16,
}

impl<'a> Public<'a> {
    fn of(player: &'a Actor) -> Self {
        Self {
            name: &player.name,
            team: player.team,
            bot: player.bot,
            connected: player.connected,
            kicked: player.kicked,
            alive: player.alive(),
            kills: player.kills,
            assists: player.assists,
            deaths: player.deaths,
            damage: player.damage,
            mvps: player.mvps,
            round_mvp: player.round_mvp,
            score: player.score,
            lives: player.lives,
        }
    }

    fn hide(self, id: u8) -> Actor {
        Actor {
            id,
            name: self.name.to_owned(),
            team: self.team,
            bot: self.bot,
            connected: self.connected,
            kicked: self.kicked,
            hp: i16::from(self.alive),
            kills: self.kills,
            assists: self.assists,
            deaths: self.deaths,
            damage: self.damage,
            mvps: self.mvps,
            round_mvp: self.round_mvp,
            score: self.score,
            lives: self.lives,
            ..Actor::default()
        }
    }
}

pub(super) fn redact(player: &Actor) -> Actor {
    Public::of(player).hide(player.id)
}

pub(super) struct SharedPlayers {
    public_changes: u128,
    updates: Vec<OnceLock<Vec<u8>>>,
}

impl SharedPlayers {
    pub fn new(players: &[Actor], old: &[Actor]) -> Self {
        let mut public_changes = 0;
        for (index, player) in players.iter().enumerate() {
            if usize::from(player.id) != index
                || old
                    .get(index)
                    .is_none_or(|prev| Public::of(prev) != Public::of(player))
            {
                public_changes |= bit(index as u8);
            }
        }
        Self {
            public_changes,
            updates: (0..players.len()).map(|_| OnceLock::new()).collect(),
        }
    }
}

struct Writer(Vec<u8>);

impl Writer {
    fn push(&mut self, value: &impl Serialize) -> Result<()> {
        self.0 = postcard::to_extend(value, std::mem::take(&mut self.0))?;
        Ok(())
    }

    fn change(
        &mut self,
        player: &Actor,
        baseline: Option<&Actor>,
        mask: u128,
        prev: u128,
        access: Access,
    ) -> Result<()> {
        let id = player.id;
        let known = bit(id) & prev != 0;
        if bit(id) & mask == 0 {
            let public = Public::of(player);
            if known || baseline.is_none_or(|old| Public::of(old) != public) {
                self.push(&(id, HIDE, public))?;
            }
            return Ok(());
        }
        let replace = |writer: &mut Self| {
            if access != Access::Full {
                writer.push(&(id, REPLACE, access.project(player)))
            } else {
                writer.push(&(id, REPLACE, player))
            }
        };
        let Some(old) = baseline.filter(|_| known) else {
            return replace(self);
        };
        if player == old {
            return Ok(());
        }
        let identity = |p: &Actor| (p.team, p.bot, p.connected, p.visible, p.kicked);
        if player.name != old.name || identity(player) != identity(old) {
            return replace(self);
        }
        let weapon = |p: &Actor| access.loadout(p);
        let timers = |p: &Actor| access.timers(p);
        let stats = |p: &Actor| {
            (
                p.hp,
                p.kills,
                p.assists,
                p.deaths,
                p.damage,
                p.mvps,
                p.round_mvp,
                p.score,
                p.lives,
                p.respawn_at,
                p.spawned,
            )
        };
        let changed = |flag, differs| if differs { flag } else { 0 };
        let aim = |p: &Actor| access.aim(p);
        let displacement = aim(player) - aim(old);
        let flags = changed(POS, player.pos != old.pos)
            | changed(AIM, displacement != Point::default())
            | changed(VELOCITY, player.velocity != old.velocity)
            | changed(REMAINDER, player.remainder != old.remainder)
            | changed(WEAPON, weapon(player) != weapon(old))
            | changed(TIMERS, timers(player) != timers(old))
            | changed(STATS, stats(player) != stats(old));
        if flags == 0 {
            return Ok(());
        }
        self.0.extend([id, flags]);
        if flags & POS != 0 {
            self.push(&(player.pos - old.pos))?;
        }
        if flags & AIM != 0 {
            self.push(&displacement)?;
        }
        if flags & VELOCITY != 0 {
            self.push(&player.velocity)?;
        }
        if flags & REMAINDER != 0 {
            self.push(&player.remainder)?;
        }
        if flags & WEAPON != 0 {
            self.push(&weapon(player))?;
        }
        if flags & TIMERS != 0 {
            self.push(&timers(player))?;
        }
        if flags & STATS != 0 {
            self.push(&stats(player))?;
        }
        Ok(())
    }
}

struct Reader<'a>(&'a [u8]);

impl<'a> Reader<'a> {
    fn take<T: Deserialize<'a>>(&mut self) -> Result<T> {
        let (value, rest) = postcard::take_from_bytes(self.0)?;
        self.0 = rest;
        Ok(value)
    }

    fn displace(&mut self, pos: Point) -> Result<Point> {
        let d: Point = self.take()?;
        Ok(Point::new(
            pos.x.checked_add(d.x).context("invalid X offset")?,
            pos.y.checked_add(d.y).context("invalid Y offset")?,
            pos.z.checked_add(d.z).context("invalid Z offset")?,
        ))
    }

    fn apply(&mut self, id: u8, flags: u8, p: &mut Actor) -> Result<()> {
        match flags {
            HIDE => *p = self.take::<Public>()?.hide(id),
            REPLACE => *p = self.take()?,
            _ => {
                ensure!(flags > 0 && flags < REPLACE, "invalid actor delta");
                if flags & POS != 0 {
                    p.pos = self.displace(p.pos)?;
                }
                if flags & AIM != 0 {
                    p.aim = self.displace(p.aim)?;
                }
                if flags & VELOCITY != 0 {
                    p.velocity = self.take()?;
                }
                if flags & REMAINDER != 0 {
                    p.remainder = self.take()?;
                }
                if flags & WEAPON != 0 {
                    (p.weapon, p.ammo, p.cash) = self.take()?;
                }
                if flags & TIMERS != 0 {
                    (
                        p.dash_until,
                        p.dash_ready,
                        p.fire_ready,
                        p.reload_ready,
                        p.flash_until,
                        p.motion,
                    ) = self.take()?;
                }
                if flags & STATS != 0 {
                    (
                        p.hp,
                        p.kills,
                        p.assists,
                        p.deaths,
                        p.damage,
                        p.mvps,
                        p.round_mvp,
                        p.score,
                        p.lives,
                        p.respawn_at,
                        p.spawned,
                    ) = self.take()?;
                }
            }
        }
        ensure!(
            p.id == id && p.name.len() <= NAME_LIMIT,
            "invalid actor identity"
        );
        Ok(())
    }
}

impl Snapshot {
    pub fn encode(
        &self,
        players: &[Actor],
        seat: Option<u8>,
        mask: u128,
        base: Option<(&[Actor], &Baseline)>,
        shared: Option<&SharedPlayers>,
    ) -> Result<Vec<u8>> {
        ensure!(players.len() <= MAX_PLAYERS, "roster over capacity");
        let mut writer = Writer(Vec::with_capacity(256));
        let frame = &self.state;
        let round = |f: &Frame| {
            (
                f.seed,
                f.bot_skill,
                f.mode,
                f.economy,
                f.map,
                f.phase,
                f.phase_end,
                f.round,
                f.scores,
                f.limit,
                f.broken_lights,
            )
        };
        let (old, old_mask, fields) = if let Some((players, saved)) = base {
            let prev = &saved.state;
            let mut fields = 0;
            if round(prev) != round(frame) {
                fields |= ROUND;
            }
            fields |= objective_delta(&prev.objectives, &frame.objectives);
            if prev.ordnance != frame.ordnance {
                fields |= ORDNANCE;
            }
            if prev.smokes != frame.smokes {
                fields |= SMOKE;
            }
            if prev.destruction != frame.destruction || prev.interactions != frame.interactions {
                fields |= ENVIRONMENT;
            }
            (players, saved.mask, fields)
        } else {
            (&[][..], 0, ENTIRE_SCENE)
        };
        writer.push(&(frame.tick, fields, self.feed, &self.events, &self.sounds))?;
        if fields & ROUND != 0 {
            writer.push(&round(frame))?;
        }
        if fields & OBJECTIVES != 0 {
            writer.push(&frame.objectives)?;
        }
        if fields & ZONE != 0 {
            writer.push(&frame.objectives.zone)?;
        }
        if fields & RADIO != 0 {
            writer.push(&frame.objectives.radio)?;
        }
        if fields & ENVIRONMENT != 0 {
            writer.push(&frame.destruction)?;
            writer.push(&frame.interactions)?;
        }
        if fields & RESTOCKS != 0 {
            let prior = &base
                .context("missing supply baseline")?
                .1
                .state
                .objectives
                .supplies;
            let changes = prior
                .iter()
                .zip(&frame.objectives.supplies)
                .enumerate()
                .filter(|(_, (a, b))| a.ready_at != b.ready_at)
                .map(|(index, (_, b))| (index, b.ready_at))
                .collect::<Vec<_>>();
            writer.push(&changes)?;
        }
        if fields & ORDNANCE != 0 {
            writer.push(&frame.ordnance)?;
        }
        if fields & SMOKE != 0 {
            writer.push(&frame.smokes)?;
        }
        writer.0.push(players.len() as u8);
        let viewer = seat.and_then(|id| players.get(usize::from(id)));
        let all = (1u128 << players.len()) - 1;
        let mut changes =
            shared.map_or(all, |cache| (cache.public_changes | mask | old_mask) & all);
        while changes != 0 {
            let index = changes.trailing_zeros() as usize;
            changes &= changes - 1;
            let player = &players[index];
            ensure!(usize::from(player.id) == index, "non-contiguous slot");
            let access = Access::to(viewer, player);
            let reuse = shared
                .filter(|_| access == Access::Opponent && mask & old_mask & bit(player.id) != 0);
            let cache = reuse.map(|cache| &cache.updates[index]);
            if let Some(bytes) = cache.and_then(OnceLock::get) {
                writer.0.extend_from_slice(bytes);
                continue;
            }
            let start = writer.0.len();
            writer.change(player, old.get(index), mask, old_mask, access)?;
            if let Some(slot) = cache {
                let _ = slot.set(writer.0[start..].to_vec());
            }
        }
        Ok(writer.0)
    }

    pub fn decode(data: &[u8], old: Option<&Frame>) -> Result<Self> {
        let mut reader = Reader(data);
        let (tick, fields, feed, events, sounds) = reader.take::<(u32, u8, Feed, _, _)>()?;
        ensure!(
            (fields & OBJECTIVES == 0 || fields & (RESTOCKS | ZONE | RADIO) == 0)
                && (old.is_some() || fields == ENTIRE_SCENE),
            "missing scene baseline"
        );
        let mut state = old.cloned().unwrap_or_default();
        state.events.clear();
        state.tick = tick;
        if fields & ROUND != 0 {
            (
                state.seed,
                state.bot_skill,
                state.mode,
                state.economy,
                state.map,
                state.phase,
                state.phase_end,
                state.round,
                state.scores,
                state.limit,
                state.broken_lights,
            ) = reader.take()?;
        }
        if fields & OBJECTIVES != 0 {
            state.objectives = reader.take()?;
        }
        if fields & ZONE != 0 {
            state.objectives.zone = reader.take()?;
        }
        if fields & RADIO != 0 {
            state.objectives.radio = reader.take()?;
        }
        if fields & ENVIRONMENT != 0 {
            state.destruction = reader.take()?;
            state.interactions = reader.take()?;
        }
        if fields & RESTOCKS != 0 {
            let count = reader.take::<usize>()?;
            let supplies = &mut state.objectives.supplies;
            ensure!(count > 0 && count <= supplies.len(), "invalid supply count");
            let mut first = 0;
            for _ in 0..count {
                let (index, ready_at) = reader.take::<(usize, u32)>()?;
                ensure!(
                    index >= first && index < supplies.len(),
                    "invalid restock index"
                );
                supplies[index].ready_at = ready_at;
                first = index + 1;
            }
        }
        if fields & ORDNANCE != 0 {
            state.ordnance = reader.take()?;
        }
        if fields & SMOKE != 0 {
            state.smokes = reader.take()?;
        }
        let mut snap = Self {
            feed,
            state,
            events,
            sounds,
        };
        let n = usize::from(reader.take::<u8>()?);
        ensure!(snap.state.map < Map::count(), "invalid map number");
        ensure!(
            snap.state.interactions.valid(snap.state.map(), n, tick),
            "invalid map interaction"
        );
        ensure!(
            snap.state.destruction.valid(snap.state.map()),
            "invalid damage table"
        );
        ensure!(
            snap.sounds
                .iter()
                .all(|sound| sound.bearing <= Sound::CENTER
                    && matches!(sound.strength, 255 | 191 | 127 | 63)
                    && sound.tick <= tick),
            "invalid sound cue"
        );
        ensure!(n <= MAX_PLAYERS, "invalid roster");
        let players = &mut snap.state.players;
        players.truncate(n);
        let mut next = 0;
        while !reader.0.is_empty() {
            let (id, flags): (u8, u8) = reader.take()?;
            let i = usize::from(id);
            ensure!(
                i >= next && i < n && i <= players.len(),
                "invalid player index"
            );
            if i == players.len() {
                ensure!(flags == REPLACE || flags == HIDE, "missing actor baseline");
                players.push(Actor::default());
            }
            reader.apply(id, flags, &mut players[i])?;
            next = i + 1;
        }
        ensure!(players.len() == n, "truncated roster");
        ensure!(
            super::super::rules::valid_radio(&snap.state, feed.target()),
            "invalid team callout"
        );
        Ok(snap)
    }
}
