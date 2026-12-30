use super::{
    Canvas, Cue, Drag, Event, Font, Frame, KeyCode, ObjectiveEvent, Observer, Panel, View,
};
use crate::gfx::Color;
use bulanci_core::arena::{Actor, Mode, Phase, Point, HZ, MAX_HEALTH};
use std::cmp::Reverse;

const INK: Color = Color::new(13, 19, 27, 238);
const GLASS: Color = Color::new(16, 23, 31, 218);
const LINE: Color = Color::new(219, 230, 239, 42);
const PALE: Color = Color::new(190, 204, 211, 255);
const WHITE: Color = Color::new(249, 246, 235, 255);
const GOLD: Color = Color::new(255, 202, 97, 255);
const AQUA: Color = Color::new(101, 223, 195, 255);
const BLUE: Color = Color::new(117, 200, 255, 255);
const RED: Color = Color::new(255, 128, 117, 255);
const BAR: i32 = 566;
const LEFT: i32 = 184;
const RIGHT: i32 = 560;
const TRACK: i32 = RIGHT - LEFT;
const ROWS: usize = 12;
const FIRST_ROW: i32 = 144;
const ROW: i32 = 27;

fn team(id: u8) -> Color {
    match id {
        0 => BLUE,
        1 => RED,
        _ => GOLD,
    }
}

fn stamp(seconds: u32) -> String {
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

fn ranking(frame: &Frame) -> Vec<&Actor> {
    let mut ranked: Vec<_> = frame.players.iter().filter(|p| p.connected).collect();
    ranked.sort_unstable_by_key(|p| {
        (
            Reverse(frame.mode == Mode::BattleRoyale && p.alive()),
            Reverse(if frame.mode == Mode::Lives {
                p.lives
            } else {
                0
            }),
            Reverse(p.score),
            Reverse(p.kills),
            p.deaths,
            p.id,
        )
    });
    ranked
}

fn pages(frame: &Frame) -> usize {
    frame
        .players
        .iter()
        .filter(|p| p.connected)
        .count()
        .div_ceil(ROWS)
        .max(1)
}

impl Observer {
    pub(super) fn turn_page(&mut self, previous: bool) {
        self.hidden = false;
        self.panel = Panel::Scores;
        let count = self.frame().map_or(1, pages);
        self.page = if previous {
            self.page + count - 1
        } else {
            self.page + 1
        } % count;
    }

    pub(super) fn scrub(&mut self, x: i32) {
        self.timeline.scrub(f64::from(x - LEFT) / f64::from(TRACK));
    }

    pub(super) fn controls(&mut self, x: i32, y: i32) -> bool {
        use KeyCode::*;
        if (12..46).contains(&y) {
            match x {
                12..=224 => {
                    let key = match self.director.view() {
                        View::Auto => Digit2,
                        View::Follow => Digit3,
                        View::Overview => Digit4,
                        View::Free => Digit5,
                        View::Macro => Digit1,
                    };
                    return self.key(key, true);
                }
                576..=706 => return self.key(Tab, true),
                712..=788 => return self.key(KeyH, true),
                _ => (),
            }
        }
        if (544..588).contains(&y) && (12..788).contains(&x) {
            match x {
                12..=53 => return self.key(Space, true),
                54..=85 => return self.key(Comma, true),
                86..=118 => return self.key(Period, true),
                170..=573 => {
                    self.scrub(x);
                    self.drag = Some(Drag::Timeline);
                }
                574..=608 => return self.key(BracketLeft, true),
                609..=638 => return self.key(BracketRight, true),
                639..=715 => return self.key(KeyR, true),
                716..=788 => return self.key(KeyL, true),
                _ => (),
            }
            return true;
        }
        if self.panel == Panel::Scores {
            if let Some(frame) = self.frame() {
                if (148..652).contains(&x)
                    && (FIRST_ROW..FIRST_ROW + ROW * ROWS as i32).contains(&y)
                {
                    let offset =
                        self.page.min(pages(frame) - 1) * ROWS + ((y - FIRST_ROW) / ROW) as usize;
                    if let Some(actor) = ranking(frame)
                        .get(offset)
                        .filter(|p| p.visible && p.alive())
                    {
                        self.director.focus(actor.id);
                        self.panel = Panel::None;
                    }
                    return true;
                }
            }
            if (475..516).contains(&y) {
                self.turn_page(x < 400);
                return true;
            }
        }
        if self.panel != Panel::None {
            self.panel = Panel::None;
            return true;
        }
        if (482..536).contains(&y) && (12..368).contains(&x) {
            return self.key(if x < 190 { KeyQ } else { KeyE }, true);
        }
        false
    }

    pub(super) fn dashboard(&self, canvas: &mut Canvas, font: &Font) {
        let Some(frame) = self.frame() else {
            return;
        };
        let mut d = Deck { canvas, font };
        d.header(self, frame);
        d.transport(self, frame);
        match self.panel {
            Panel::Scores => d.scores(self, frame),
            Panel::Help => d.help(),
            Panel::None => {
                if self.director.view() == View::Overview {
                    d.markers(self, frame);
                }
                d.lower_third(self, frame);
            }
        }
    }
}

struct Deck<'a> {
    canvas: &'a mut Canvas,
    font: &'a Font,
}

impl Deck<'_> {
    fn fill(&mut self, x: i32, y: i32, w: i32, h: i32, color: Color) {
        self.canvas.draw_rectangle(x, y, w, h, color);
    }

    fn panel(&mut self, x: i32, y: i32, w: i32, h: i32, color: Color) {
        self.fill(x + 2, y + h, w - 4, 2, Color::new(0, 0, 0, 80));
        self.fill(x + 2, y, w - 4, 2, color);
        self.fill(x, y + 2, w, h - 4, color);
        self.fill(x + 2, y + h - 2, w - 4, 2, color);
    }

    fn text(&mut self, x: i32, y: i32, label: &str, color: Color) {
        self.font
            .text(self.canvas, x, y - self.font.height() / 2, label, color);
    }

    fn center(&mut self, x: i32, y: i32, label: &str, color: Color) {
        self.text(x - self.font.width(label) / 2, y, label, color);
    }

    fn fit(&self, label: &str, width: i32) -> String {
        if self.font.width(label) <= width {
            return label.to_owned();
        }
        let mut shorter = label.to_owned();
        let limit = width - self.font.width("..");
        while self.font.width(&shorter) > limit && shorter.pop().is_some() {}
        shorter.push_str("..");
        shorter
    }

    fn header(&mut self, o: &Observer, f: &Frame) {
        let playing = o.timeline.rate().is_some();
        let (status, color) = if o.timeline.paused() {
            ("PAUSED", GOLD)
        } else if playing {
            ("REPLAY", GOLD)
        } else {
            ("LIVE", AQUA)
        };
        self.panel(12, 12, 212, 34, INK);
        self.canvas.draw_circle(29, 29, 4., color);
        self.text(42, 29, status, color);
        self.fill(101, 20, 1, 18, LINE);
        self.center(162, 29, o.director.label(), WHITE);
        self.panel(236, 12, 328, 34, INK);
        let alive = f.players.iter().filter(|p| p.alive()).count();
        let remaining = f.phase_end.saturating_sub(f.tick).div_ceil(HZ);
        let clock = match f.phase {
            Phase::Finished => "Final".to_string(),
            Phase::RoundOver => "Break".to_string(),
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
                "Lives".into()
            };
            self.center(504, 29, &mode, GOLD);
        }
        self.panel(576, 12, 130, 34, INK);
        self.center(
            641,
            29,
            "TAB   Scores",
            if o.panel == Panel::Scores {
                GOLD
            } else {
                WHITE
            },
        );
        self.panel(712, 12, 76, 34, INK);
        self.center(
            750,
            29,
            "H   Help",
            if o.panel == Panel::Help { GOLD } else { WHITE },
        );
        if o.panel == Panel::None {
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

    fn triangle(&mut self, x: i32, y: i32, direction: i32) {
        for i in 0..7 {
            self.fill(x + direction * (i - 3), y - 6 + i, 1, 13 - 2 * i, WHITE);
        }
    }

    fn transport(&mut self, o: &Observer, f: &Frame) {
        let log = &o.timeline;
        let rate = log.rate();
        self.panel(12, 544, 776, 44, INK);
        if log.paused() {
            self.triangle(34, BAR, 1);
        } else {
            self.fill(29, BAR - 6, 3, 12, WHITE);
            self.fill(36, BAR - 6, 3, 12, WHITE);
        }
        for (x, dir) in [(70, -1), (101, 1)] {
            self.triangle(x, BAR, dir);
            self.fill(x + dir * 6, BAR - 6, 2, 13, PALE);
        }
        self.center(143, BAR, &stamp(f.tick / HZ), WHITE);
        let (first, last) = log.bounds();
        let place = |tick: u64| {
            LEFT + (tick.saturating_sub(first) * TRACK as u64 / (last - first).max(1)) as i32
        };
        let head = place(f.tick.into());
        let accent = if rate.is_some() { GOLD } else { AQUA };
        self.fill(LEFT, BAR - 2, TRACK, 4, LINE);
        self.fill(LEFT, BAR - 2, head - LEFT, 4, accent);
        let span = 5 * u64::from(HZ);
        for mark in first.div_ceil(span)..=last / span {
            self.fill(place(mark * span), BAR - 5, 1, 10, PALE);
        }
        for cue in log.cues() {
            let color = if matches!(cue.event, Event::Kill { .. }) {
                RED
            } else {
                GOLD
            };
            self.fill(place(cue.tick) - 1, BAR - 10, 3, 5, color);
        }
        self.canvas.draw_circle(head, BAR, 5., WHITE);
        self.center(605, BAR, &format!("{}x", rate.unwrap_or(1.)), PALE);
        self.center(
            675,
            BAR,
            "Replay",
            if rate.is_some() { GOLD } else { WHITE },
        );
        self.center(751, BAR, "Live", if rate.is_none() { AQUA } else { WHITE });
        for x in [638, 715] {
            self.fill(x, 555, 1, 22, LINE);
        }
    }

    fn markers(&mut self, o: &Observer, f: &Frame) {
        let camera = o.camera();
        let subject = o.director.subject(f).map(|p| p.id);
        for p in f.players.iter().filter(|p| p.visible && p.alive()) {
            let [x, y] = camera.project(p.pos + Point::new(0, 0, 16));
            let (x, y) = (x.round() as i32, y.round() as i32);
            if !(12..788).contains(&x) || !(70..536).contains(&y) {
                continue;
            }
            if subject == Some(p.id) {
                self.canvas.draw_circle(x, y, 7., WHITE);
            }
            self.canvas.draw_circle(x, y, 5., INK);
            self.canvas.draw_circle(x, y, 3.5, team(p.team));
        }
    }

    fn message(&self, cue: &Cue, frame: &Frame) -> String {
        use ObjectiveEvent::*;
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
                if killer == bulanci_core::arena::SOLO {
                    return format!("{} was lost in the zone", name(victim));
                }
                format!(
                    "{}   /   {}   /   {}",
                    name(killer),
                    weapon.name(),
                    name(victim)
                )
            }
            Event::Objective(event) => {
                let verb = match event {
                    Captured { .. } => "captured a flag",
                    FlagTaken { .. } => "took a flag",
                    BombTaken { .. } => "picked up the bomb",
                    Planted { .. } => "planted the bomb",
                    Defused { .. } => "defused the bomb",
                    _ => "",
                };
                format!("{}   {verb}", name(cue.subject))
            }
            _ => String::new(),
        }
    }

    fn lower_third(&mut self, o: &Observer, f: &Frame) {
        let subject = o
            .director
            .subject(f)
            .filter(|_| matches!(o.director.view(), View::Follow | View::Macro | View::Auto));
        self.panel(12, 482, 356, 54, GLASS);
        if let Some(p) = subject {
            let ink = team(p.team);
            self.fill(12, 484, 4, 50, ink);
            let name = self.fit(&p.name, 154);
            self.text(26, 496, &name, ink);
            let kills = format!("{} K   {} D", p.kills, p.deaths);
            self.center(269, 496, &kills, WHITE);
            let hp = p.hp.clamp(0, MAX_HEALTH);
            self.fill(26, 516, 76, 5, LINE);
            self.fill(
                26,
                516,
                i32::from(hp) * 76 / i32::from(MAX_HEALTH),
                5,
                if hp < 30 { RED } else { AQUA },
            );
            self.text(112, 518, &format!("{hp} HP"), WHITE);
            self.text(190, 518, p.weapon.name(), PALE);
            let ammo = p.ammo[p.weapon as usize];
            self.center(330, 518, &ammo.to_string(), WHITE);
        } else {
            self.text(26, 496, &self.fit(f.map().name, 241), WHITE);
            self.text(26, 518, "Q / E   Follow players", PALE);
            self.center(306, 507, &format!("{:.2}x", o.camera().zoom), GOLD);
        }
        let now = u64::from(f.tick);
        for (i, cue) in o
            .timeline
            .cues()
            .iter()
            .rev()
            .filter(|cue| cue.tick <= now && now - cue.tick < 5 * u64::from(HZ))
            .take(2)
            .enumerate()
        {
            let text = self.fit(&self.message(cue, f), 356);
            let w = self.font.width(&text) + 28;
            let y = 510 - 29 * i as i32;
            self.panel(788 - w, y, w, 26, GLASS);
            self.fill(
                785,
                y + 2,
                3,
                22,
                if cue.other.is_some() { RED } else { GOLD },
            );
            self.text(800 - w, y + 13, &text, WHITE);
        }
    }

    fn scores(&mut self, o: &Observer, f: &Frame) {
        let count = pages(f);
        let page = o.page.min(count - 1);
        let start = page * ROWS;
        self.panel(144, 80, 512, 436, INK);
        self.text(164, 102, f.mode.name(), GOLD);
        let mark = format!("Page {} / {count}", page + 1);
        self.text(634 - self.font.width(&mark), 102, &mark, PALE);
        self.fill(160, 118, 480, 1, LINE);
        let lives = f.mode == Mode::Lives;
        self.text(194, 132, "Player", PALE);
        for (x, label) in [
            (407, if lives { "Lives" } else { "HP" }),
            (477, "K"),
            (534, "D"),
            (606, "Score"),
        ] {
            self.center(x, 132, label, PALE);
        }
        let current = o.director.subject(f).map(|p| p.id);
        for (i, p) in ranking(f).into_iter().skip(start).take(ROWS).enumerate() {
            let y = FIRST_ROW + i as i32 * ROW;
            let color = team(p.team);
            if Some(p.id) == current {
                self.fill(
                    157,
                    y,
                    486,
                    ROW - 1,
                    Color::new(color.r, color.g, color.b, 36),
                );
                self.fill(157, y, 3, ROW - 1, color);
            } else if i % 2 == 0 {
                self.fill(157, y, 486, ROW - 1, Color::new(214, 221, 227, 10));
            }
            let ink = if p.alive() { WHITE } else { PALE };
            let y = y + ROW / 2;
            self.center(174, y, &(start + i + 1).to_string(), PALE);
            self.text(
                194,
                y,
                &self.fit(&p.name, 168),
                if p.alive() { color } else { PALE },
            );
            let hp = if lives {
                p.lives.to_string()
            } else if !p.alive() {
                "Out".into()
            } else if p.visible {
                p.hp.to_string()
            } else {
                "-".into()
            };
            self.center(407, y, &hp, if p.alive() { AQUA } else { PALE });
            self.center(477, y, &p.kills.to_string(), ink);
            self.center(534, y, &p.deaths.to_string(), ink);
            self.center(606, y, &p.score.to_string(), ink);
        }
        self.fill(160, 475, 480, 1, LINE);
        self.center(400, 495, "Click a live player to follow", PALE);
        if count > 1 {
            self.text(164, 495, "< Prev", GOLD);
            self.text(576, 495, "Next >", GOLD);
        }
    }

    fn help(&mut self) {
        self.panel(158, 82, 484, 432, INK);
        self.text(182, 108, "Observer controls", GOLD);
        self.fill(182, 126, 436, 1, LINE);
        for (i, (keys, action)) in [
            ("1   2   3", "Director, follow, overview"),
            ("4   5", "Free camera, macro shot"),
            ("Q / E   or click", "Previous or next player"),
            ("G", "Track grenade or return"),
            ("W A S D   or drag", "Pan the camera"),
            ("Z / X", "Rotate"),
            ("Wheel   or   - / +", "Zoom"),
            ("R   J / K", "Replay, previous or next event"),
            ("Space   or drag", "Pause, play or scrub"),
            (", / .   or arrows", "Step a frame or skip 3 seconds"),
            ("[ / ]", "Change playback speed"),
            ("L   or End", "Resume live coverage"),
            ("Tab   PgUp / PgDn", "Scores and pages"),
            ("V   H", "Clean feed, toggle this guide"),
        ]
        .into_iter()
        .enumerate()
        {
            let y = 146 + i as i32 * 26;
            self.text(182, y, keys, AQUA);
            self.text(353, y, action, WHITE);
        }
    }
}
