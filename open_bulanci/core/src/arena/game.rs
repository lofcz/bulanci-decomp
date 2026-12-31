use super::combat::Combat;
use super::map::Map;
use super::rules::Rules;
use super::{Actor, Command, Frame, Mode, Phase, MAX_PLAYERS, NAME_LIMIT};
use anyhow::{bail, ensure, Result};
use serde::{Deserialize, Serialize};
use std::str::FromStr;

pub const MAX_LIMIT: u16 = 9999;
pub const COMPETITIVE_SEATS: u8 = 10;
pub const DEFAULT_PORT: u16 = 34571;

impl FromStr for Mode {
    type Err = anyhow::Error;
    fn from_str(name: &str) -> Result<Self> {
        match name.to_ascii_lowercase().as_str() {
            "br" | "royale" | "battle-royale" => Ok(Self::BattleRoyale),
            "5v5" | "competitive" => Ok(Self::Competitive),
            "ctf" | "cft" => Ok(Self::Ctf),
            "tdm" => Ok(Self::Tdm),
            "lives" => Ok(Self::Lives),
            _ => bail!("choose tdm, ctf, competitive, lives or royale"),
        }
    }
}

pub fn map_id(label: &str) -> Result<u8> {
    super::content::find(label).ok_or_else(|| anyhow::anyhow!("unknown arena map {label}"))
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Settings {
    pub mode: Mode,
    pub bot_skill: u16,
    pub economy: bool,
    pub map: u8,
    pub seats: u8,
    pub limit: u16,
    pub seed: u64,
}

impl Settings {
    pub fn new(mode: Mode) -> Self {
        Self {
            mode,
            bot_skill: 0,
            economy: false,
            map: mode.default_map(),
            seats: mode.seats(),
            limit: 0,
            seed: 1,
        }
    }

    pub fn validate(self) -> Result<()> {
        ensure!(
            self.bot_skill == 0 || (100..=500).contains(&self.bot_skill),
            "bot skill must be 100 to 500, or 0 for mixed skill"
        );
        ensure!(self.map < Map::count(), "no such arena");
        ensure!(
            !self.economy || self.mode == Mode::Competitive,
            "round economy requires competitive play"
        );
        ensure!(
            (2..=MAX_PLAYERS).contains(&(self.seats as usize)),
            "choose 2 to {MAX_PLAYERS} seats"
        );
        ensure!(
            self.mode != Mode::Competitive || self.seats == COMPETITIVE_SEATS,
            "competitive play requires 5 per team"
        );
        ensure!(self.limit <= MAX_LIMIT, "limit cannot exceed {MAX_LIMIT}");
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pilot {
    pub id: u8,
    pub name: String,
    pub bot: bool,
}

impl Pilot {
    pub fn human(id: u8, name: &str) -> Self {
        let mut clean = String::new();
        for ch in name.trim().chars().filter(|ch| !ch.is_control()) {
            if clean.len() + ch.len_utf8() > NAME_LIMIT {
                break;
            }
            clean.push(ch);
        }
        if clean.is_empty() {
            clean = format!("Player {}", usize::from(id) + 1);
        }
        Self {
            id,
            name: clean,
            bot: false,
        }
    }

    pub fn bot(id: u8) -> Self {
        const NAMES: [&str; 20] = [
            "Quilt", "Feather", "Duvet", "Button", "Cotton", "Patch", "Puff", "Velvet", "Zipper",
            "Thread", "Snooze", "Dream", "Linen", "Tassel", "Nap", "Denim", "Down", "Dot", "Fluff",
            "Satin",
        ];
        let i = usize::from(id);
        let tag = NAMES[i % NAMES.len()];
        let name = if i < NAMES.len() {
            tag.to_owned()
        } else {
            format!("{} {}", tag, i / NAMES.len() + 1)
        };
        Self {
            id,
            name,
            bot: true,
        }
    }
}

#[derive(Clone)]
pub struct Arena {
    pub frame: Frame,
    rules: Rules,
    combat: Combat,
}

impl Arena {
    pub fn new(settings: Settings) -> Result<Self> {
        Self::create(settings, None)
    }

    pub(super) fn create(
        mut settings: Settings,
        playtest: Option<super::content::Playtest>,
    ) -> Result<Self> {
        if playtest.is_some() {
            settings.map = 0;
        }
        settings.validate()?;
        let mut frame = Frame {
            seed: settings.seed,
            bot_skill: settings.bot_skill,
            mode: settings.mode,
            economy: settings.economy,
            map: playtest.as_ref().map_or(settings.map, |test| test.0.id),
            playtest,
            limit: settings.limit,
            players: (0..settings.seats)
                .map(|id| Actor {
                    id,
                    name: Pilot::bot(id).name,
                    connected: true,
                    visible: true,
                    bot: true,
                    ..Actor::default()
                })
                .collect(),
            ..Frame::default()
        };
        let mut rules = Rules::default();
        rules.init(&mut frame);
        Ok(Self {
            frame,
            rules,
            combat: Combat::default(),
        })
    }

    pub fn assign(&mut self, pilot: &Pilot) -> Result<()> {
        ensure!(
            !pilot.name.trim().is_empty()
                && pilot.name.len() <= NAME_LIMIT
                && !pilot.name.chars().any(char::is_control),
            "invalid player name"
        );
        let Some(actor) = self.frame.players.get_mut(usize::from(pilot.id)) else {
            bail!("no such seat");
        };
        ensure!(actor.connected && !actor.kicked, "seat is unavailable");
        self.frame.objectives.handoff(pilot.id);
        actor.name.clone_from(&pilot.name);
        actor.bot = pilot.bot;
        Ok(())
    }

    pub fn step(&mut self, commands: &[Command]) {
        let frame = &mut self.frame;
        assert_eq!(frame.players.len(), commands.len());
        frame.tick += 1;
        frame.events.clear();
        if frame.phase == Phase::Finished {
            super::destruction::settle(frame, None);
            return;
        }
        let was = (frame.map, frame.round);
        self.rules.before(frame, commands);
        if was != (frame.map, frame.round) {
            self.combat = Combat::default();
            frame.destruction = Default::default();
            frame.interactions = Default::default();
        }
        match frame.phase {
            Phase::Warmup => {
                super::interactions::mines::freeze(frame);
                Combat::ready(frame, commands);
            }
            Phase::Live => self.combat.step(frame, commands),
            Phase::RoundOver | Phase::Finished => super::destruction::settle(frame, None),
        }
        self.rules.after(frame);
    }
}
