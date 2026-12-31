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
        Some(EndReason::Draw) => "No winner",
        None => "Match complete",
    }
}

pub(super) fn deciding_event(f: &Frame) -> Option<Event> {
    f.events.iter().copied().rev().find(|e|match (f.objectives.reason,*e) {
        (Some(EndReason::Defused),Event::Objective(ObjectiveEvent::Defused {player}))
        | (Some(EndReason::Captures),Event::Objective(ObjectiveEvent::Captured {player}))=>f.player(player).is_some_and(|p|winner(f,p)),
        (Some(EndReason::Detonated),Event::Objective(ObjectiveEvent::Detonated{..}))=>true,
        (Some(EndReason::Kills|EndReason::Eliminated),Event::Kill{killer,victim,..})=> killer!=victim && f.player(killer).zip(f.player(victim)).is_some_and(|(a,b)|winner(f,a)&&!winner(f,b)),
        _=>false,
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
            let killer = f.player(killer).unwrap();
            let victim = f.player(victim).unwrap();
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
                _ if f.mode == Mode::Lives => format!("{} starting lives", f.limit),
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

fn card(d: &mut Deck, i: i32, label: &str, p: Option<&Actor>, line: String) {
    let x = 74 + i * 220;
    let color = p.map_or(PALE, |p| {
        if p.team <= 1 {
            team(p.team)
        } else {
            [GOLD, PALE, Color::new(236, 156, 111, 255)][i as usize]
        }
    });
    d.panel(x, 241, 212, 98, SLATE);
    d.fill(x + 2, 241, 208, 3, color);
    d.center(x + 106, 262, label, color);
    if let Some(p) = p {
        d.center(x + 106, 289, &d.fit(&p.name, 188), WHITE);
        d.center(x + 106, 315, &d.fit(&line, 190), PALE);
    }
}

fn cards(d: &mut Deck, f: &Frame, board: &[&Actor]) -> Option<u8> {
    if !f.mode.team_play() {
        for (i, p) in board.iter().take(3).enumerate() {
            let tag = if winner(f, p) {
                "Winner".to_string()
            } else {
                format!("Rank {}", i + 1)
            };
            card(
                d,
                i as i32,
                &tag,
                Some(*p),
                format!("{} kills    {} points", p.kills, p.score),
            );
        }
        return board.first().map(|p| p.id);
    }
    let top = |value: fn(&Actor) -> i64| {
        board
            .iter()
            .copied()
            .max_by_key(|p| (value(p), p.score, Reverse(p.id)))
    };
    let mvp = board.iter().copied().find(|p| p.round_mvp && winner(f, p));
    let star = mvp.or_else(|| top(|p| p.score.into()));
    let label = if mvp.is_none() {
        "Top score"
    } else if f.mode == Mode::Competitive {
        "Final round MVP"
    } else {
        "Match MVP"
    };
    let kills = top(|p| p.kills.into());
    let damage = top(|p| p.damage.into());
    card(
        d,
        0,
        label,
        star,
        star.map_or(String::new(), |p| format!("{} points", p.score)),
    );
    card(
        d,
        1,
        "Most kills",
        kills,
        kills.map_or(String::new(), |p| {
            format!("{} kills    {} assists", p.kills, p.assists)
        }),
    );
    card(
        d,
        2,
        "Most damage",
        damage,
        damage.map_or(String::new(), |p| format!("{} damage", p.damage)),
    );
    star.map(|p| p.id)
}

fn individual(d: &mut Deck, f: &Frame, board: &[&Actor], p: &Actor, local: bool) {
    let y = 366;
    let rank = board
        .iter()
        .filter(|q| q.team == p.team)
        .position(|q| q.id == p.id);
    let prefix = if local { "Your match" } else { "Player stats" };
    d.text(80, y, prefix, AQUA);
    d.text(186, y, &d.fit(&p.name, 316), WHITE);
    if let Some(i) = rank {
        let label = if f.mode.team_play() {
            format!("Team rank   #{}", i + 1)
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
            cup(d, 230, 141, ink);
            d.center(400, 119, heading, ink);
            let name = f
                .objectives
                .winner
                .and_then(|id| f.player(id))
                .map_or("No winner", |p| p.name.as_str());
            large(d, 400, 155, &d.fit(name, 134), WHITE);
            cup(d, 570, 141, ink);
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
