use super::*;
use crate::gfx::Rect;
use std::cmp::Reverse;

const SLATE: Color = Color::new(29, 40, 54, 248);
const DARK: Color = Color::new(10, 17, 26, 252);

fn large(d: &mut Deck, x: i32, y: i32, text: &str, color: Color) {
    let first = d.canvas.quads.len();
    d.font.text(d.canvas, 0, 0, text, color);
    let left = x - d.font.width(text);
    let top = y - d.font.height();
    for q in &mut d.canvas.quads[first..] {
        q.origin = [
            left as f32 + 2. * q.origin[0],
            top as f32 + 2. * q.origin[1],
        ];
        q.across[0] *= 2.;
        q.down[1] *= 2.;
    }
}

fn cup(d: &mut Deck, x: i32, y: i32, color: Color) {
    let shadow = Color::new(color.r / 2, color.g / 2, color.b / 2, 255);
    for sign in [-1, 1] {
        let handle = x + sign * 16;
        d.fill(handle - 5, y - 10, 11, 3, color);
        d.fill(x + sign * 20 - 1, y - 9, 3, 7, color);
        d.fill(handle - 4, y - 3, 9, 3, shadow);
    }
    for (dy, w, h) in [
        (-12, 26, 9),
        (-3, 22, 4),
        (1, 16, 3),
        (4, 6, 6),
        (10, 18, 3),
    ] {
        d.fill(x - w / 2, y + dy, w, h, color);
        d.fill(x + w / 2 - 3, y + dy, 3, h, shadow);
    }
    d.fill(x - 15, y - 14, 30, 3, color);
    d.fill(x - 9, y - 9, 3, 8, WHITE);
}

fn winner(frame: &Frame, p: &Actor) -> bool {
    frame.objectives.winner == Some(if frame.mode.team_play() { p.team } else { p.id })
}

fn title(frame: &Frame, local: Option<&Actor>) -> (&'static str, Color) {
    let Some(side) = frame.objectives.winner else {
        return ("DRAW", PALE);
    };
    if let Some(p) = local {
        if winner(frame, p) {
            ("VICTORY", GOLD)
        } else if frame.mode.team_play() {
            ("DEFEAT", RED)
        } else {
            ("MATCH OVER", PALE)
        }
    } else if !frame.mode.team_play() {
        ("WINNER", GOLD)
    } else if side == 0 {
        ("BLUE WINS", BLUE)
    } else {
        ("RED WINS", RED)
    }
}

fn cause(frame: &Frame) -> &'static str {
    match frame.objectives.reason {
        Some(EndReason::Kills) => "Kill limit reached",
        Some(EndReason::Captures) => "Capture limit reached",
        Some(EndReason::Time) => "Time expired",
        Some(EndReason::Defused) => "Bomb defused",
        Some(EndReason::Detonated) => "Bomb detonated",
        Some(EndReason::Forfeit) => "Forfeit",
        Some(EndReason::Eliminated) if frame.mode.team_play() => "Team eliminated",
        Some(EndReason::Eliminated) => "Last survivor",
        Some(EndReason::Draw) if !frame.mode.team_play() => "All eliminated",
        Some(EndReason::Draw) => "Even scores",
        None => "Match complete",
    }
}

pub(super) fn deciding_event(f: &Frame) -> Option<Event> {
    use EndReason::*;
    let reason = f.objectives.reason?;
    let won = |id| f.player(id).is_some_and(|p| winner(f, p));
    f.events
        .iter()
        .copied()
        .rev()
        .find(|&event| match (reason, event) {
            (Defused, Event::Objective(ObjectiveEvent::Defused { player }))
            | (Captures, Event::Objective(ObjectiveEvent::Captured { player })) => won(player),
            (Detonated, Event::Objective(ObjectiveEvent::Detonated { .. })) => true,
            (Kills | Eliminated, Event::Kill { killer, victim, .. }) => {
                (won(killer) || reason == Eliminated && hazard(f.mode, killer).is_some())
                    && f.player(victim).is_some_and(|p| !winner(f, p))
            }
            _ => false,
        })
}

fn deciding_play(d: &mut Deck, f: &Frame, cast: &Cast) {
    let y = 207;
    d.fill(74, 188, 652, 38, SLATE);
    d.text(91, y, cause(f), GOLD);
    d.fill(243, 197, 1, 20, LINE);
    match deciding_event(f) {
        Some(Event::Kill {
            killer,
            victim,
            weapon,
        }) => {
            let victim = f.player(victim).unwrap();
            if let Some(cause) = hazard(f.mode, killer) {
                let name = d.fit(&victim.name, 414 - d.font.width(cause));
                d.center(482, y, &format!("{name} {cause}"), WHITE);
                return;
            }
            let killer = f.player(killer).unwrap();
            let (texture, src) = cast.weapon_icon(weapon);
            let scale = (54. / src.width).min(26. / src.height);
            let (w, h) = (scale * src.width, scale * src.height);
            d.canvas.sprite(
                texture,
                Some(src),
                Rect::new(482. - w / 2., y as f32 - h / 2., w, h),
                WHITE,
            );
            let name = d.fit(&killer.name, 174);
            d.text(444 - d.font.width(&name), y, &name, team(killer.team));
            d.text(520, y, &d.fit(&victim.name, 186), team(victim.team));
        }
        other => {
            let line = match other {
                Some(Event::Objective(ObjectiveEvent::Captured { player })) => {
                    format!("{} captured the flag", f.player(player).unwrap().name)
                }
                Some(Event::Objective(ObjectiveEvent::Defused { player })) => {
                    format!("{} defused the bomb", f.player(player).unwrap().name)
                }
                Some(Event::Objective(ObjectiveEvent::Detonated { site })) => {
                    format!("Blast at site {}", if site == 0 { "A" } else { "B" })
                }
                _ if f.mode == Mode::Competitive => {
                    format!("Round {}    /    First to {}", f.round, f.limit)
                }
                _ if f.mode == Mode::Lives && f.limit == 1 => "One life per player".to_string(),
                _ if f.mode == Mode::Lives => format!("{} lives per player", f.limit),
                _ if f.mode == Mode::BattleRoyale => format!(
                    "{} survivors",
                    f.players.iter().filter(|p| p.alive()).count()
                ),
                _ => format!(
                    "First to {} {}",
                    f.limit,
                    if f.mode == Mode::Ctf {
                        "captures"
                    } else {
                        "kills"
                    }
                ),
            };
            d.center(482, y, &d.fit(&line, 438), WHITE);
        }
    }
}

fn count(n: i64, word: &str) -> String {
    format!("{n} {word}{}", if n == 1 { "" } else { "s" })
}
fn card(d: &mut Deck, col: usize, columns: usize, ink: Color, label: &str, name: &str, stat: &str) {
    let pitch = 660 / columns as i32;
    let x = 74 + col as i32 * pitch;
    let w = pitch - 8;
    let center = x + w / 2;
    d.panel(x, 241, w, 98, SLATE);
    d.fill(x + 2, 241, w - 4, 3, ink);
    d.center(center, 262, label, ink);
    d.center(center, 289, &d.fit(name, w - 22), WHITE);
    d.center(center, 315, &d.fit(stat, w - 22), PALE);
}

fn cards(d: &mut Deck, f: &Frame, board: &[&Actor]) -> Option<u8> {
    if !f.mode.team_play() {
        let podium = &board[..board.len().min(3)];
        for (i, p) in podium.iter().enumerate() {
            let tag = if winner(f, p) {
                "Winner".to_string()
            } else if f.objectives.winner.is_none() {
                let rank = 1 + board.iter().filter(|q| q.score > p.score).count();
                format!("Score rank {rank}")
            } else {
                format!("Rank {}", i + 1)
            };
            let ink = if f.objectives.winner.is_none() {
                PALE
            } else {
                [GOLD, PALE, Color::new(236, 156, 111, 255)][i]
            };
            let stats = format!(
                "{}    {}",
                count(p.kills.into(), "kill"),
                count(p.score.into(), "point")
            );
            card(d, i, podium.len(), ink, &tag, &p.name, &stats);
        }
        return board.first().map(|p| p.id);
    }
    for side in [0, 1] {
        let mut kills = 0i64;
        let mut assists = 0i64;
        let mut damage = 0u64;
        for p in board.iter().filter(|p| p.team == side) {
            kills += i64::from(p.kills);
            assists += i64::from(p.assists);
            damage += u64::from(p.damage);
        }
        let name = if side == 0 {
            "Blue totals"
        } else {
            "Red totals"
        };
        let tally = format!("{}    {}", count(kills, "kill"), count(assists, "assist"));
        card(
            d,
            usize::from(side) * 2,
            3,
            team(side),
            name,
            &tally,
            &format!("{damage} damage"),
        );
    }
    let mvp = board.iter().copied().find(|p| p.round_mvp && winner(f, p));
    let star = mvp.or_else(|| {
        board
            .iter()
            .copied()
            .filter(|p| p.score > 0)
            .max_by_key(|p| (p.score, p.kills, Reverse(p.id)))
    });
    let label = if mvp.is_none() {
        "Top score"
    } else if f.mode == Mode::Competitive {
        "Final round MVP"
    } else {
        "Match MVP"
    };
    if let Some(p) = star {
        card(
            d,
            1,
            3,
            GOLD,
            label,
            &p.name,
            &count(p.score.into(), "point"),
        );
    } else {
        card(
            d,
            1,
            3,
            PALE,
            "Match complete",
            "No MVP",
            "No points scored",
        );
    }
    star.or_else(|| board.first().copied()).map(|p| p.id)
}

fn individual(d: &mut Deck, f: &Frame, board: &[&Actor], p: &Actor, local: bool, inspecting: bool) {
    let y = 366;
    let rank = board
        .iter()
        .filter(|q| q.team == p.team)
        .position(|q| q.id == p.id);
    if inspecting {
        d.panel(
            RETURN_X.start,
            RETURN_Y.start,
            RETURN_X.end - RETURN_X.start,
            RETURN_Y.end - RETURN_Y.start,
            SLATE,
        );
        d.center((RETURN_X.start + RETURN_X.end) / 2, y, "<  Back", AQUA);
    } else {
        d.text(
            80,
            y,
            if local { "Your match" } else { "Player stats" },
            AQUA,
        );
    }
    d.text(186, y, &d.fit(&p.name, 316), WHITE);
    if let Some(i) = rank {
        let label = if f.mode.team_play() {
            format!("Team rank   #{}", i + 1)
        } else if f.objectives.winner.is_none() {
            let rank = 1 + board.iter().filter(|q| q.score > p.score).count();
            format!("Score rank   #{rank} of {}", board.len())
        } else {
            format!("Rank   #{} of {}", i + 1, board.len())
        };
        d.text(720 - d.font.width(&label), y, &label, PALE);
    }
    d.fill(74, 385, 652, 1, LINE);
    let competitive = f.mode == Mode::Competitive;
    let stats = [
        ("Kills", i64::from(p.kills)),
        ("Assists", p.assists.into()),
        ("Deaths", p.deaths.into()),
        (
            if competitive { "ADR" } else { "Damage" },
            scores::damage(f, p).into(),
        ),
        (
            if f.mode == Mode::Lives {
                "Lives"
            } else {
                "MVP"
            },
            if f.mode == Mode::Lives {
                p.lives.into()
            } else {
                p.mvps.into()
            },
        ),
        ("Score", p.score.into()),
    ];
    for (i, (caption, n)) in stats.into_iter().enumerate() {
        let x = 130 + i as i32 * 108;
        if i > 0 {
            d.fill(x - 54, 396, 1, 52, LINE);
        }
        let text = n.to_string();
        if d.font.width(&text) > 46 {
            d.center(x, 411, &text, WHITE);
        } else {
            large(d, x, 411, &text, WHITE);
        }
        d.center(x, 440, caption, PALE);
    }
}

impl Summary {
    pub(super) fn draw(
        &self,
        d: &mut Deck,
        f: &Frame,
        local: Option<u8>,
        recorded: bool,
        cast: &Cast,
    ) {
        let board = scores::leaders(f);
        let local = local.and_then(|id| f.player(id));
        let (heading, ink) = title(f, local);
        d.panel(54, 48, 692, 500, DARK);
        d.fill(56, 48, 688, 3, ink);
        d.text(76, 75, f.mode.name(), GOLD);
        d.center(400, 75, &d.fit(&f.map().name, 286), WHITE);
        let time = format!(
            "{} players    /    {}",
            board.len(),
            stamp(end_tick(f) / HZ)
        );
        d.text(724 - d.font.width(&time), 75, &time, PALE);
        d.fill(74, 96, 652, 1, LINE);
        if f.mode.team_play() {
            cup(d, 400, 123, ink);
            large(d, 400, 161, heading, ink);
            for (i, x) in [180, 620].into_iter().enumerate() {
                let tint = team(i as u8);
                large(d, x, 130, &f.scores[i].to_string(), tint);
                d.center(x, 161, if i == 0 { "Blue team" } else { "Red team" }, WHITE);
            }
        } else {
            if f.objectives.winner.is_some() {
                cup(d, 230, 141, GOLD);
            }
            d.center(400, 119, heading, ink);
            let name = f
                .objectives
                .winner
                .and_then(|id| f.player(id))
                .map_or("No winner", |p| p.name.as_str());
            large(d, 400, 155, &d.fit(name, 134), WHITE);
            if f.objectives.winner.is_some() {
                cup(d, 570, 141, GOLD);
            }
        }
        deciding_play(d, f, cast);
        let leader = cards(d, f, &board).and_then(|id| f.player(id));
        if let Some(p) = self
            .inspect
            .and_then(|id| f.player(id))
            .or(local)
            .or(leader)
        {
            individual(
                d,
                f,
                &board,
                p,
                local.is_some_and(|viewer| viewer.id == p.id),
                self.inspect.is_some(),
            );
        }
        for b in buttons(recorded) {
            let label = match b.action {
                Action::Scores => "Scores    Tab",
                Action::Replay => "Full replay    R",
                Action::Last => "Last play    F",
                Action::Events => "Events    B",
                Action::Leave if f.playtest.is_some() => "Back to editor    Esc",
                Action::Leave => "Leave    Esc",
            };
            let active = self.hover == Some(b.action);
            let main = b.action
                == if recorded {
                    Action::Last
                } else {
                    Action::Scores
                };
            let bg = if active {
                WHITE
            } else if main {
                GOLD
            } else {
                SLATE
            };
            d.panel(b.x, BUTTON_Y, b.w, BUTTON_HEIGHT, bg);
            d.center(
                b.x + b.w / 2,
                BUTTON_Y + BUTTON_HEIGHT / 2,
                label,
                if active || main { DARK } else { WHITE },
            );
        }
    }
}
