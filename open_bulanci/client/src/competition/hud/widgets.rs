use super::super::Font;
use crate::gfx::{Canvas, Color};
use bulanci_core::arena::{rules::ObjectiveEvent, Event, Frame, Mode, Phase, HZ};

pub(crate) const INK: Color = Color::new(13, 19, 27, 238);
pub(crate) const GLASS: Color = Color::new(16, 23, 31, 218);
pub(crate) const LINE: Color = Color::new(219, 230, 239, 42);
pub(crate) const PALE: Color = Color::new(190, 204, 211, 255);
pub(crate) const WHITE: Color = Color::new(249, 246, 235, 255);
pub(crate) const GOLD: Color = Color::new(255, 202, 97, 255);
pub(crate) const AQUA: Color = Color::new(101, 223, 195, 255);
pub(crate) const BLUE: Color = Color::new(117, 200, 255, 255);
pub(crate) const RED: Color = Color::new(255, 128, 117, 255);

pub(crate) fn team(id: u8) -> Color {
    match id {
        0 => BLUE,
        1 => RED,
        _ => GOLD,
    }
}

pub(crate) fn stamp(seconds: u32) -> String {
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

pub(crate) fn outcome(frame: &Frame) -> Option<String> {
    use bulanci_core::arena::{map::Map, rules::EndReason};
    if !matches!(frame.phase, Phase::RoundOver | Phase::Finished) {
        return None;
    }
    let result = &frame.objectives;
    if let Some(map) = result.next_map.filter(|id| *id < Map::count()) {
        return Some(format!("Next map   {}", Map::get(map).name));
    }
    let Some(winner) = result.winner else {
        return Some("Draw".into());
    };
    if !frame.mode.team_play() {
        let name = frame.player(winner).map_or("Player", |p| p.name.as_str());
        return Some(format!("{name} wins"));
    }
    let team = if winner == 0 { "Blue" } else { "Red" };
    let prize = if frame.phase == Phase::Finished {
        "match"
    } else {
        "round"
    };
    let reason = match result.reason {
        Some(EndReason::Defused) => "   /   Bomb defused",
        Some(EndReason::Detonated) => "   /   Bomb detonated",
        Some(EndReason::Forfeit) => "   /   Forfeit",
        Some(EndReason::Time) => "   /   Time expired",
        Some(EndReason::Eliminated) => "   /   Elimination",
        Some(EndReason::Kills) => "   /   Kill limit",
        Some(EndReason::Captures) => "   /   Capture limit",
        _ => "",
    };
    Some(format!("{team} wins the {prize}{reason}"))
}

#[derive(Clone, Copy)]
pub(crate) struct Cue {
    pub(crate) tick: u64,
    pub(crate) subject: u8,
    pub(crate) other: Option<u8>,
    pub(crate) event: Event,
}

pub(crate) fn hazard(mode: Mode, killer: u8) -> Option<&'static str> {
    use bulanci_core::arena::{destruction::COLLAPSE, MAX_PLAYERS, SOLO};
    match killer {
        COLLAPSE => Some("was crushed by falling cover"),
        SOLO => Some(match mode {
            Mode::BattleRoyale => "was lost in the zone",
            Mode::Competitive => "was caught in the blast",
            _ => "was eliminated",
        }),
        id if usize::from(id) == MAX_PLAYERS => Some("was killed by a map hazard"),
        _ => None,
    }
}

pub(crate) fn objective_text(mode: Mode, event: ObjectiveEvent) -> String {
    use bulanci_core::arena::rules::EndReason;
    use ObjectiveEvent::*;
    let site = |id: u8| if id == 0 { "A" } else { "B" };
    match event {
        FlagTaken { .. } => "took the flag".into(),
        FlagDropped { .. } => "dropped the flag".into(),
        FlagReturned { team } => {
            format!("{} flag returned", if team == 0 { "Blue" } else { "Red" })
        }
        Captured { .. } => "captured the flag".into(),
        BombTaken { .. } => "picked up the bomb".into(),
        BombDropped { .. } => "dropped the bomb".into(),
        Planted { site: id, .. } => format!("planted at {}", site(id)),
        Defused { .. } => "defused the bomb".into(),
        Detonated { site: id } => format!("Bomb exploded at {}", site(id)),
        ZoneClosed { stage } => format!("Zone {stage} closed"),
        RoundStarted { round } => format!("Round {round} started"),
        RoundEnded { winner, .. } if !mode.team_play() => {
            if winner.is_some() {
                "wins the match".into()
            } else {
                "Draw".into()
            }
        }
        RoundEnded { winner, reason } => {
            let result = match winner {
                Some(0) => "Blue wins",
                Some(1) => "Red wins",
                _ => "Round over",
            };
            let how = match reason {
                EndReason::Eliminated => "Elimination",
                EndReason::Time => "Time expired",
                EndReason::Captures => "Capture limit",
                EndReason::Kills => "Score limit",
                EndReason::Detonated => "Detonation",
                EndReason::Defused => "Defusal",
                EndReason::Forfeit => "Forfeit",
                EndReason::Draw => "Draw",
            };
            format!("{result}   /   {how}")
        }
        _ => String::new(),
    }
}

pub(crate) fn cues(frame: &Frame) -> impl Iterator<Item = Cue> + '_ {
    use ObjectiveEvent::*;
    frame.events.iter().filter_map(|&event| {
        let (subject, other) = match event {
            Event::Kill { killer, victim, .. } => (killer, Some(victim)),
            Event::Objective(
                FlagTaken { player }
                | Captured { player }
                | BombTaken { player }
                | Planted { player, .. }
                | Defused { player },
            ) => (player, None),
            _ => return None,
        };
        Some(Cue {
            tick: frame.tick.into(),
            subject,
            other,
            event,
        })
    })
}

pub(crate) struct Deck<'a> {
    pub(crate) canvas: &'a mut Canvas,
    pub(crate) font: &'a Font<'a>,
}

impl Deck<'_> {
    pub(crate) fn fill(&mut self, x: i32, y: i32, w: i32, h: i32, color: Color) {
        self.canvas.draw_rectangle(x, y, w, h, color);
    }

    pub(crate) fn panel(&mut self, x: i32, y: i32, w: i32, h: i32, color: Color) {
        self.fill(x + 2, y + h, w - 4, 2, Color::new(0, 0, 0, 80));
        self.fill(x + 2, y, w - 4, 2, color);
        self.fill(x, y + 2, w, h - 4, color);
        self.fill(x + 2, y + h - 2, w - 4, 2, color);
    }

    pub(crate) fn text(&mut self, x: i32, y: i32, label: &str, color: Color) {
        self.font
            .text(self.canvas, x, y - self.font.height() / 2, label, color);
    }

    pub(crate) fn center(&mut self, x: i32, y: i32, label: &str, color: Color) {
        self.text(x - self.font.width(label) / 2, y, label, color);
    }

    pub(crate) fn edit_line(
        &mut self,
        draft: &str,
        line: &crate::menus::LineEdit,
        now_ms: u64,
        [x, y, width]: [i32; 3],
        centered: bool,
    ) {
        let mut start = 0;
        let mut end = draft.len();
        while start < line.cursor && self.font.width(&draft[start..line.cursor]) > width {
            start += draft[start..].chars().next().unwrap().len_utf8();
        }
        while end > line.cursor && self.font.width(&draft[start..end]) > width {
            end = draft[..end].char_indices().next_back().unwrap().0;
        }
        let display = &draft[start..end];
        let tx = if centered {
            x - self.font.width(display) / 2
        } else {
            x
        };
        if line.selected {
            self.fill(
                tx - 2,
                y - 11,
                self.font.width(display) + 4,
                22,
                Color::new(30, 100, 137, 255),
            );
        } else if let Some((caret, over)) = line.caret(now_ms) {
            let cx = tx + self.font.width(&draft[start..caret]);
            self.fill(cx, y - 9, if over { 6 } else { 1 }, 18, GOLD);
        }
        self.text(tx, y, display, WHITE);
    }

    pub(crate) fn fit(&self, label: &str, width: i32) -> String {
        if self.font.width(label) <= width {
            return label.to_owned();
        }
        let mut shorter = label.to_owned();
        let limit = width - self.font.width("..");
        while self.font.width(&shorter) > limit && shorter.pop().is_some() {}
        shorter.push_str("..");
        shorter
    }

    pub(crate) fn header(&mut self, f: &Frame, details: bool) {
        self.panel(236, 12, 328, 34, INK);
        let alive = f.players.iter().filter(|p| p.alive()).count();
        let remaining = f.phase_end.saturating_sub(f.tick).div_ceil(HZ);
        let clock = match f.phase {
            Phase::Finished => "Final".to_string(),
            Phase::RoundOver => "Break".to_string(),
            Phase::Warmup if bulanci_core::arena::rules::economy::buy_time(f) => {
                format!("Buy {remaining}s")
            }
            Phase::Warmup => format!("Ready {}", remaining),
            _ if f.phase_end == 0 => stamp(f.tick / HZ),
            _ => stamp(remaining),
        };
        self.center(400, 29, &clock, WHITE);
        if f.mode.team_play() {
            for (id, x) in [(0, 236), (1, 452)] {
                let score = f.scores[id as usize];
                let count = f
                    .players
                    .iter()
                    .filter(|p| p.team == id && p.alive())
                    .count();
                let color = team(id);
                self.fill(x + 2, 43, 108, 3, color);
                let (score_x, alive_x) = if id == 0 {
                    (x + 83, x + 35)
                } else {
                    (x + 29, x + 77)
                };
                self.center(score_x, 29, &score.to_string(), color);
                self.center(alive_x, 29, &format!("{count} up"), PALE);
            }
        } else {
            self.center(296, 29, &format!("{alive} alive"), AQUA);
            let mode = if f.mode == Mode::BattleRoyale {
                format!("Zone {}", f.objectives.zone.stage + 1)
            } else {
                format!("{} each", f.limit)
            };
            self.center(504, 29, &mode, GOLD);
        }
        if details {
            let bomb = &f.objectives.bomb;
            let info = if f.mode == Mode::Competitive && bomb.planted() {
                let seconds = bomb.explodes_at.saturating_sub(f.tick).div_ceil(HZ);
                let site = if bomb.site == Some(0) { "A" } else { "B" };
                format!("Bomb at {site}   {seconds}s")
            } else if f.mode == Mode::Competitive {
                format!("Round {}", f.round)
            } else if f.mode == Mode::Ctf {
                if f.objectives.flags.iter().any(|flag| flag.carrier.is_some()) {
                    "Flag in play".into()
                } else {
                    f.mode.name().into()
                }
            } else {
                f.mode.name().into()
            };
            let w = self.font.width(&info) + 24;
            self.panel(400 - w / 2, 46, w, 23, GLASS);
            self.center(400, 57, &info, if bomb.planted() { RED } else { PALE });
            if bomb.user.is_some() && bomb.duration > 0 {
                let progress = w * i32::from(bomb.progress) / i32::from(bomb.duration);
                self.fill(400 - w / 2, 67, progress.min(w), 2, GOLD);
            }
        }
    }

    pub(crate) fn message(&self, cue: &Cue, frame: &Frame) -> String {
        let name = |id| {
            frame
                .player(id)
                .map_or_else(|| "Zone".to_string(), |p| self.fit(&p.name, 93))
        };
        match cue.event {
            Event::Kill {
                killer,
                victim,
                weapon,
            } => {
                if let Some(cause) = hazard(frame.mode, killer) {
                    return format!("{} {cause}", name(victim));
                }
                format!(
                    "{}   /   {}   /   {}",
                    name(killer),
                    weapon.name(),
                    name(victim)
                )
            }
            Event::Objective(event) => {
                let label = objective_text(frame.mode, event);
                if cue.subject == bulanci_core::arena::SOLO {
                    label
                } else {
                    format!("{}   {label}", name(cue.subject))
                }
            }
            _ => String::new(),
        }
    }
}
