mod search;

use super::{widgets::*, Radar};
use crate::gfx::{Color, Rect};
use crate::input::Input;
use bulanci_core::arena::{
    map::Map,
    rules::{Cooldown, Vote},
    Frame, Phase, VoteCommand, HZ,
};
use winit::keyboard::KeyCode::*;

const ITEMS: usize = 7;
pub(super) const START: i32 = 180;
const LINE_HEIGHT: i32 = 32;

pub(super) fn label(frame: &Frame, issue: VoteCommand) -> String {
    match issue {
        VoteCommand::Map(map) if map < Map::count() => format!("Change to {}", Map::get(map).name),
        VoteCommand::Kick(id) => frame
            .player(id)
            .map_or_else(|| "Remove player".into(), |p| format!("Kick {}", p.name)),
        _ => "Vote".to_string(),
    }
}

pub(crate) fn choice(click: Option<(i32, i32)>) -> Option<bool> {
    match click {
        Some((250..=394, 136..=168)) => Some(true),
        Some((406..=550, 136..=168)) => Some(false),
        _ => None,
    }
}

pub(crate) fn prompt(d: &mut Deck, f: &Frame, local: u8, v: Vote) {
    d.panel(238, 76, 324, 103, INK);
    d.center(400, 94, &d.fit(&label(f, v.issue), 300), WHITE);
    let secs = v.expires_at.saturating_sub(f.tick).div_ceil(HZ);
    let count = format!(
        "{} of {} yes     {} needed     {secs}s",
        v.yes(),
        v.count(),
        v.required
    );
    d.center(400, 116, &count, PALE);
    d.fill(250, 128, 300, 3, LINE);
    d.fill(
        250,
        128,
        300 * i32::from(v.yes()) / i32::from(v.count().max(1)),
        3,
        AQUA,
    );
    let no = 300 * i32::from(v.no()) / i32::from(v.count().max(1));
    d.fill(550 - no, 128, no, 3, RED);
    if v.eligible(local) && !v.voted(local) && f.tick < v.expires_at {
        for (x, color, key) in [(250, AQUA, "Y   Yes"), (406, RED, "N   No")] {
            d.fill(x, 136, 144, 32, LINE);
            d.center(x + 72, 152, key, color);
        }
    } else {
        d.center(
            400,
            152,
            if v.voted(local) {
                "Vote recorded"
            } else {
                "Team vote in progress"
            },
            PALE,
        );
    }
}

#[derive(Default)]
pub(super) struct Ballot {
    search: search::Search,
    kick: bool,
    selected: Option<VoteCommand>,
}

fn cooldown(f: &Frame, local: u8, proposal: VoteCommand) -> u32 {
    f.objectives
        .vote_locks
        .iter()
        .filter_map(|lock| match *lock {
            Cooldown::Player { id, until } if id == local => Some(until),
            Cooldown::Issue { issue, until } if issue == proposal => Some(until),
            _ => None,
        })
        .max()
        .unwrap_or_default()
        .saturating_sub(f.tick)
        .div_ceil(HZ)
}

impl Ballot {
    pub(super) fn row_height(&self, choices: usize) -> i32 {
        if self.kick {
            LINE_HEIGHT
        } else {
            (ITEMS as i32 * LINE_HEIGHT / choices.clamp(1, ITEMS) as i32).min(112)
        }
    }

    pub fn open(&mut self, frame: &Frame, local: u8) {
        self.tab(frame, local, false);
    }

    fn tab(&mut self, frame: &Frame, local: u8, kick: bool) {
        self.kick = kick;
        self.search = search::Search::default();
        self.set_filter(frame, local);
    }

    fn index(&self, choices: &[VoteCommand]) -> Option<usize> {
        choices
            .iter()
            .position(|choice| Some(*choice) == self.selected)
    }

    pub fn update(
        &mut self,
        f: &Frame,
        local: u8,
        input: &Input,
        click: Option<(i32, i32)>,
    ) -> Option<VoteCommand> {
        if self.filter_input(f, local, input, click) {
            return None;
        }
        let editing = self.query().is_some();
        let key = |key| input.just_pressed(key);
        if (!editing && key(Backspace))
            || matches!(click, Some((580..=640, 85..=127)))
            || click.is_some_and(|(x, y)| !(154..646).contains(&x) || !(80..512).contains(&y))
        {
            return Some(VoteCommand::None);
        }
        if (!editing && (key(ArrowLeft) || key(KeyM)))
            || matches!(click, Some((170..=398, 132..=168)))
        {
            self.tab(f, local, false);
            return None;
        }
        if (!editing && (key(ArrowRight) || key(KeyK)))
            || matches!(click, Some((402..=630, 132..=168)))
        {
            self.tab(f, local, true);
            return None;
        }
        let choices = self.options(f, local);
        let index = self.index(&choices);
        if choices.is_empty() {
            self.selected = None;
            return None;
        }
        let current = index.unwrap_or(0);
        let page = current / ITEMS;
        let count = choices.len().div_ceil(ITEMS);
        let shift = if key(ArrowDown) || input.wheel < 0. {
            Some((current + 1) % choices.len())
        } else if key(ArrowUp) || input.wheel > 0. {
            Some((current + choices.len() - 1) % choices.len())
        } else if key(PageDown) || matches!(click, Some((564..=630, 413..=444))) {
            Some((page + 1) % count * ITEMS)
        } else if key(PageUp) || matches!(click, Some((170..=236, 413..=444))) {
            Some((page + count - 1) % count * ITEMS)
        } else if let Some((170..=630, y)) = click {
            let row_height = self.row_height(choices.len());
            (START..START + LINE_HEIGHT * ITEMS as i32)
                .contains(&y)
                .then(|| page * ITEMS + ((y - START) / row_height) as usize)
        } else {
            None
        };
        if let Some(&next) = shift.and_then(|i| choices.get(i)) {
            self.selected = Some(next);
        } else if key(Enter) || key(NumpadEnter) || matches!(click, Some((442..=630, 454..=494))) {
            let cmd = choices[index?];
            Vote::proposal(f, local, cmd)?;
            return Some(cmd);
        }
        None
    }

    pub fn draw(&self, d: &mut Deck, f: &Frame, local: u8, radar: &Radar) {
        d.panel(154, 80, 492, 432, INK);
        d.text(170, 105, "Call a vote", WHITE);
        self.draw_filter(d, f);
        d.center(606, 105, "Close", PALE);
        for (kick, x, label) in [
            (false, 170, "M   Change map"),
            (true, 402, "K   Kick player"),
        ] {
            let selected = self.kick == kick;
            if selected {
                d.fill(x, 132, 228, 36, LINE);
                d.fill(x, 165, 228, 3, GOLD);
            }
            d.center(x + 114, 150, label, if selected { GOLD } else { PALE });
        }
        let choices = self.options(f, local);
        let index = self.index(&choices);
        let page = index.unwrap_or(0) / ITEMS;
        let count = choices.len().div_ceil(ITEMS);
        if choices.is_empty() {
            let (title, hint) = if self.filtered() {
                ("No matches", "Try another name or clear the search.")
            } else if self.kick {
                ("No eligible teammates", "Bots cannot vote or be kicked.")
            } else {
                ("No other maps", "This pack contains one map.")
            };
            d.center(400, 278, title, WHITE);
            d.center(400, 304, hint, PALE);
        }
        let row_height = self.row_height(choices.len());
        for (i, &item) in choices.iter().skip(page * ITEMS).take(ITEMS).enumerate() {
            let y = START + i as i32 * row_height;
            let selected = Some(item) == self.selected;
            let color = if selected { WHITE } else { PALE };
            if selected {
                d.fill(170, y, 460, row_height - 2, LINE);
                d.fill(170, y, 3, row_height - 2, GOLD);
            }
            match item {
                VoteCommand::Map(id) => {
                    let map = Map::get(id);
                    let h = (row_height - 7) as f32;
                    let thumbnail = radar.chart(map);
                    let ratio = thumbnail.width() as f32 / thumbnail.height() as f32;
                    let w = (h * ratio).min(71.);
                    let h = w / ratio;
                    let area =
                        Rect::new(253. - w * 0.5, (y + row_height / 2) as f32 - h * 0.5, w, h);
                    d.canvas.sprite(thumbnail, None, area, Color::WHITE);
                    let center = y + row_height / 2;
                    d.text(
                        179,
                        center,
                        &format!("#{id}"),
                        if selected { GOLD } else { PALE },
                    );
                    let details = format!(
                        "{} x {}    /    {} lights",
                        map.width,
                        map.height,
                        map.lights.len()
                    );
                    if row_height >= 64 {
                        d.text(321, center - 13, &d.fit(&map.name, 269), color);
                        d.text(321, center + 12, &details, PALE);
                    } else {
                        let start = 592 - d.font.width(&details);
                        d.text(302, center, &d.fit(&map.name, start - 316), color);
                        d.text(start, center, &details, PALE);
                    }
                    if selected {
                        d.canvas.draw_circle(608, center, 4., GOLD);
                    }
                }
                VoteCommand::Kick(id) => {
                    if let Some(player) = f.player(id) {
                        let hint = format!("{} kills", player.kills);
                        d.text(186, y + 15, &d.fit(&player.name, 324), color);
                        d.text(612 - d.font.width(&hint), y + 15, &hint, PALE);
                    }
                }
                _ => (),
            }
        }
        d.fill(170, 410, 460, 1, LINE);
        if count > 1 {
            d.text(176, 429, "< Prev", GOLD);
            d.text(573, 429, "Next >", GOLD);
            d.center(400, 429, &format!("Page {} / {count}", page + 1), WHITE);
        } else if !self.kick {
            d.center(
                400,
                429,
                &d.fit(&format!("Current map    /    {}", f.map().name), 442),
                PALE,
            );
        } else if !choices.is_empty() {
            d.center(400, 429, "Only teammates can vote", PALE);
        }
        let proposal = index.and_then(|i| Vote::proposal(f, local, choices[i]));
        let wait = self.selected.map_or(0, |issue| cooldown(f, local, issue));
        let hint = if let Some(vote) = proposal {
            if vote.count() == 1 {
                "Your vote decides".into()
            } else {
                format!("Needs {} of {} votes", vote.required, vote.count())
            }
        } else if f.phase != Phase::Live {
            "Only during play".to_owned()
        } else if wait > 0 {
            format!("Try again in {wait}s")
        } else if index.is_none() {
            "No selection".to_owned()
        } else {
            "Not enough eligible voters".to_owned()
        };
        d.text(174, 474, &d.fit(&hint, 251), PALE);
        d.fill(
            442,
            454,
            188,
            40,
            if proposal.is_some() { GOLD } else { LINE },
        );
        d.center(
            536,
            474,
            if self.query().is_some() {
                "Call vote"
            } else {
                "Enter   Call vote"
            },
            if proposal.is_some() { INK } else { PALE },
        );
    }
}
