use super::super::widgets::*;
use super::*;
use crate::gfx::Color;

const BOARD: Color = Color::new(13, 20, 29, 249);
const BAR: Color = Color::new(32, 44, 58, 255);
const SOFT: Color = Color::new(154, 171, 183, 255);
const DARK: Color = Color::new(12, 21, 29, 255);

fn title(f: &Frame) -> String {
    match f.mode {
        Mode::Competitive => format!("Round {}    /    First to {}", f.round, f.limit),
        Mode::Tdm => format!("First to {} kills", f.limit),
        Mode::Ctf => format!("First to {} captures", f.limit),
        Mode::Lives => format!("{} lives each", f.limit),
        Mode::BattleRoyale => format!("Zone {}", f.objectives.zone.stage + 1),
    }
}

fn role(f: &Frame, team: u8) -> &'static str {
    if f.mode != Mode::Competitive {
        ""
    } else if f.objectives.bomb.attackers == team {
        "    Attack"
    } else {
        "    Defend"
    }
}

fn badge(f: &Frame, p: &Actor, private: bool) -> Option<(&'static str, Color)> {
    let bomb = &f.objectives.bomb;
    if private && p.alive() {
        if f.mode == Mode::Competitive {
            if bomb.carrier == Some(p.id) {
                return Some(("BOMB", GOLD));
            }
            if bomb.kit == Some(p.id) {
                return Some(("KIT", AQUA));
            }
        }
        if f.mode == Mode::Ctf
            && f.objectives
                .flags
                .iter()
                .any(|flag| flag.carrier == Some(p.id))
        {
            return Some(("FLAG", GOLD));
        }
    }
    p.bot.then_some(("BOT", SOFT))
}

fn damage(f: &Frame, p: &Actor) -> u32 {
    if f.mode != Mode::Competitive {
        return p.damage;
    }
    let rounds = u64::from(f.round.max(1));
    ((u64::from(p.damage) + rounds / 2) / rounds) as u32
}

impl Deck<'_> {
    pub(crate) fn scores(&mut self, f: &Frame, page: usize, viewer: Viewer) {
        let board = Standings::new(f);
        let page = page.min(board.pages - 1);
        self.panel(LEFT, TOP, WIDTH, END - TOP, BOARD);
        self.fill(LEFT + 2, TOP, WIDTH - 4, 2, GOLD);
        let y = (TABLE + TOP) / 2;
        self.text(LEFT + 15, y, f.mode.name(), GOLD);
        self.fill(LEFT + 153, TOP + 12, 1, 18, LINE);
        self.text(LEFT + 169, y, &self.fit(&f.map().name, 155), WHITE);
        self.text(LEFT + 348, y, &self.fit(&title(f), 166), PALE);
        if let Some((actor, rank, mine)) = board.locate(viewer) {
            let label = match viewer {
                Viewer::Player(_) => "You",
                Viewer::Broadcast(_) => "Watching",
            };
            let ink = if mine == page { AQUA } else { GOLD };
            self.panel(
                JUMP.start,
                TOP + 5,
                JUMP.end - JUMP.start,
                TABLE - TOP - 10,
                BAR,
            );
            self.text(JUMP.start + 9, y, &format!("{label}  #{rank}"), ink);
            let line = if page != mine {
                format!("Page {}  >", mine + 1)
            } else {
                format!("{} K    {} D", actor.kills, actor.deaths)
            };
            self.text(JUMP.end - 10 - self.font.width(&line), y, &line, WHITE);
        }
        for section in board.sections(page) {
            self.headers(f, section);
            for (i, p) in section.players.iter().enumerate() {
                self.score_row(f, section, i, p, viewer);
            }
        }
        self.fill(LEFT + 8, FOOTER, WIDTH - 16, 1, LINE);
        if board.pages > 1 {
            self.score_button(PREV, "<  Prev", false);
            self.score_button(NEXT, "Next  >", false);
            for (i, rect) in tabs(page, board.pages) {
                self.score_button(rect, &(i + 1).to_string(), i == page);
            }
        } else {
            let hint = match viewer {
                Viewer::Broadcast(_) => "Select a live player to follow",
                _ if f.mode == Mode::Competitive => "K   Kills       A   Assists       D   Deaths       ADR   Damage per round       MVP   Round awards",
                _ if f.mode.team_play() => "K   Kills       A   Assists       D   Deaths       DMG   Damage dealt",
                _ => "K   Kills       D   Deaths       DMG   Damage dealt",
            };
            self.text(
                LEFT + 15,
                (FOOTER + END) / 2,
                &self.fit(hint, CLOSE.start - LEFT - 24),
                PALE,
            );
        }
        self.score_button(CLOSE, "Close", false);
    }

    fn score_button(&mut self, bounds: Range<i32>, label: &str, active: bool) {
        self.panel(
            bounds.start + 2,
            FOOTER + 5,
            bounds.end - bounds.start - 4,
            END - FOOTER - 10,
            if active { GOLD } else { BAR },
        );
        self.center(
            (bounds.start + bounds.end) / 2,
            (FOOTER + END) / 2,
            label,
            if active { DARK } else { WHITE },
        );
    }

    fn headers(&mut self, f: &Frame, s: Section<'_>) {
        let x = s.x;
        let y = s.y + HEADER / 2;
        if let Some(id) = s.team {
            let tint = team(id);
            let name = if id == 0 { "Blue" } else { "Red" };
            let alive = f
                .players
                .iter()
                .filter(|p| p.team == id && p.alive())
                .count();
            self.fill(x, s.y, s.w, HEADER, Color::new(tint.r, tint.g, tint.b, 45));
            self.fill(x, s.y, 48, HEADER, tint);
            self.center(x + 24, y, &f.scores[usize::from(id)].to_string(), DARK);
            self.text(x + 59, y, &format!("{name}{}", role(f, id)), tint);
            self.text(x + 178, y, &format!("{alive} alive"), WHITE);
        } else {
            self.fill(x, s.y, s.w, HEADER, BAR);
            self.center(x + 23, y, "#", PALE);
            self.text(x + 54, y, "Player", WHITE);
        }
        if s.w < WIDTH {
            for (column, label) in [(203, "K"), (242, "D"), (292, "DMG"), (337, "Score")] {
                self.center(x + column, y, label, PALE);
            }
            return;
        }
        self.center(
            318,
            y,
            if f.mode == Mode::Lives { "Lives" } else { "HP" },
            PALE,
        );
        if f.economy {
            self.center(379, y, "Cash", PALE);
        }
        self.center(447, y, "K", PALE);
        if f.mode.team_play() {
            self.center(497, y, "A", PALE);
        }
        self.center(547, y, "D", PALE);
        let round = f.mode == Mode::Competitive;
        self.center(606, y, if round { "ADR" } else { "DMG" }, PALE);
        if round {
            self.center(670, y, "MVP", PALE);
        }
        self.center(732, y, "Score", WHITE);
    }

    fn score_row(&mut self, f: &Frame, s: Section<'_>, i: usize, p: &Actor, viewer: Viewer) {
        let x = s.x;
        let top = s.y + HEADER + i as i32 * s.row;
        let y = top + s.row / 2;
        let compact = s.w < WIDTH;
        let current = viewer.current() == Some(p.id);
        let detail = viewer.detail(f, p);
        let ink = if p.alive() { WHITE } else { SOFT };
        let highlight = if s.team.is_some() { team(p.team) } else { AQUA };
        if current {
            self.fill(
                x,
                top,
                s.w,
                s.row,
                Color::new(highlight.r, highlight.g, highlight.b, 48),
            );
            self.fill(x, top, 4, s.row, highlight);
        } else if i % 2 == 1 {
            self.fill(x, top, s.w, s.row, Color::new(217, 231, 246, 11));
        }
        self.center(
            x + 23,
            y,
            &(s.offset + i + 1).to_string(),
            if current { highlight } else { PALE },
        );
        if p.alive() {
            self.canvas.draw_circle(
                x + 44,
                y,
                3.2,
                if s.team.is_some() { highlight } else { AQUA },
            );
        } else {
            for d in [-1., 1.] {
                self.canvas
                    .line((x + 41) as f32, y as f32 - 3. * d, 6., 6. * d, 1.5, RED);
            }
        }
        let mut start = x + 54;
        if current {
            let label = if matches!(viewer, Viewer::Player(_)) {
                "YOU"
            } else {
                "CAM"
            };
            self.fill(start, y - 9, 34, 18, highlight);
            self.center(start + 17, y, label, DARK);
            start += 40;
        }
        let mut right = if compact { x + 182 } else { 281 };
        if !compact {
            if let Some((label, tint)) = badge(f, p, detail) {
                let left = right - self.font.width(label);
                self.text(left, y, label, tint);
                right = left - 10;
            }
        }
        self.text(
            start,
            y,
            &self.fit(&p.name, right - start),
            if current { highlight } else { ink },
        );
        if compact {
            self.center(x + 203, y, &p.kills.to_string(), ink);
            self.center(x + 242, y, &p.deaths.to_string(), ink);
            self.number(x + 292, y, p.damage.into(), 57, ink);
            self.number(
                x + 337,
                y,
                p.score.into(),
                43,
                if current { AQUA } else { ink },
            );
            return;
        }
        let health = if f.mode == Mode::Lives {
            p.lives.to_string()
        } else if !p.alive() {
            "Out".into()
        } else if detail {
            p.hp.to_string()
        } else {
            "Up".into()
        };
        self.center(
            318,
            y,
            &health,
            if p.alive() && detail { AQUA } else { PALE },
        );
        if f.economy {
            if detail {
                self.center(379, y, &format!("${}", p.cash), GOLD);
            } else {
                self.center(379, y, "-", SOFT);
            }
        }
        self.center(447, y, &p.kills.to_string(), ink);
        if f.mode.team_play() {
            self.center(497, y, &p.assists.to_string(), ink);
        }
        self.center(547, y, &p.deaths.to_string(), ink);
        self.number(606, y, damage(f, p).into(), 64, ink);
        if f.mode == Mode::Competitive {
            self.center(
                670,
                y,
                &p.mvps.to_string(),
                if p.round_mvp { GOLD } else { ink },
            );
        }
        self.number(
            732,
            y,
            p.score.into(),
            60,
            if p.score > 0 { GOLD } else { ink },
        );
    }

    fn number(&mut self, x: i32, y: i32, n: i64, width: i32, color: Color) {
        let mut value = n.to_string();
        for (limit, unit) in [(1_000, "k"), (1_000_000, "M"), (1_000_000_000, "B")] {
            if self.font.width(&value) <= width {
                break;
            }
            value = format!("{}{unit}", n / limit);
        }
        self.center(x, y, &value, color);
    }
}
