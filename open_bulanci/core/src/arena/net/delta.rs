use super::super::{map::MAP_COUNT, Actor, Event, Frame, Point, MAX_PLAYERS, NAME_LIMIT};
use super::{interest::bit, Sound};
use anyhow::{ensure, Context, Result};
use serde::{Deserialize, Serialize};

const POS: u8 = 1;
const AIM: u8 = 2;
const VELOCITY: u8 = 4;
const REMAINDER: u8 = 8;
const WEAPON: u8 = 16;
const TIMERS: u8 = 32;
const STATS: u8 = 64;
const REPLACE: u8 = 128;
const HIDE: u8 = 129;

#[derive(Serialize, Deserialize)]
pub(super) struct Snapshot {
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
    deaths: u16,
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
            deaths: player.deaths,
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
            deaths: self.deaths,
            score: self.score,
            lives: self.lives,
            ..Actor::default()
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
        let Some(old) = baseline.filter(|_| known) else {
            return self.push(&(id, REPLACE, player));
        };
        if player == old {
            return Ok(());
        }
        let identity = |p: &Actor| (p.team, p.bot, p.connected, p.visible, p.kicked);
        if player.name != old.name || identity(player) != identity(old) {
            return self.push(&(id, REPLACE, player));
        }
        let weapon = |p: &Actor| (p.weapon, p.ammo);
        let timers = |p: &Actor| {
            (
                p.dash_until,
                p.dash_ready,
                p.fire_ready,
                p.reload_ready,
                p.flash_until,
            )
        };
        let stats = |p: &Actor| {
            (
                p.hp,
                p.kills,
                p.deaths,
                p.score,
                p.lives,
                p.respawn_at,
                p.spawned,
            )
        };
        let flags = u8::from(player.pos != old.pos) * POS
            | u8::from(player.aim != old.aim) * AIM
            | u8::from(player.velocity != old.velocity) * VELOCITY
            | u8::from(player.remainder != old.remainder) * REMAINDER
            | u8::from(weapon(player) != weapon(old)) * WEAPON
            | u8::from(timers(player) != timers(old)) * TIMERS
            | u8::from(stats(player) != stats(old)) * STATS;
        self.0.extend([id, flags]);
        if flags & POS != 0 {
            self.push(&(player.pos - old.pos))?;
        }
        if flags & AIM != 0 {
            self.push(&(player.aim - old.aim))?;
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
                    (p.weapon, p.ammo) = self.take()?;
                }
                if flags & TIMERS != 0 {
                    (
                        p.dash_until,
                        p.dash_ready,
                        p.fire_ready,
                        p.reload_ready,
                        p.flash_until,
                    ) = self.take()?;
                }
                if flags & STATS != 0 {
                    (
                        p.hp,
                        p.kills,
                        p.deaths,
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
        mask: u128,
        old: &[Actor],
        old_mask: u128,
    ) -> Result<Vec<u8>> {
        ensure!(players.len() <= MAX_PLAYERS, "roster over capacity");
        let mut writer = Writer(Vec::with_capacity(512));
        writer.push(self)?;
        writer.0.push(players.len() as u8);
        for (index, player) in players.iter().enumerate() {
            ensure!(usize::from(player.id) == index, "non-contiguous slot");
            writer.change(player, old.get(index), mask, old_mask)?;
        }
        Ok(writer.0)
    }

    pub fn decode(data: &[u8], old: &[Actor]) -> Result<Self> {
        let mut reader = Reader(data);
        let mut snap: Snapshot = reader.take()?;
        let n = usize::from(reader.take::<u8>()?);
        ensure!(snap.state.map < MAP_COUNT, "invalid map number");
        ensure!(
            snap.state.players.is_empty() && n <= MAX_PLAYERS,
            "invalid roster"
        );
        let players = &mut snap.state.players;
        players.extend_from_slice(&old[..n.min(old.len())]);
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
        Ok(snap)
    }
}
