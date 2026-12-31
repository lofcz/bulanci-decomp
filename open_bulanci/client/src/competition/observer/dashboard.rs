use super::super::hud::{scores, widgets::*};
use super::{Canvas, Drag, Font, Frame, KeyCode, Observer, Panel, View};
use bulanci_core::arena::{Event, Point, HZ, MAX_HEALTH};

const BAR: i32 = 566;
const LEFT: i32 = 184;
const RIGHT: i32 = 560;
pub(super) const TRACK: i32 = RIGHT - LEFT;
impl Observer {
    pub fn exit_hit(&self, x: i32, y: i32) -> bool {
        !self.hidden && (748..788).contains(&x) && (12..46).contains(&y)
    }

    pub(super) fn turn_page(&mut self, previous: bool) {
        self.hidden = false;
        self.panel = Panel::Scores;
        let count = self.frame().map_or(1, scores::pages);
        self.page = scores::turn(self.page, count, previous);
    }

    pub(super) fn scrub(&mut self, x: i32) {
        let fraction = ((f64::from(x) - f64::from(LEFT)) / f64::from(TRACK)).clamp(0., 1.);
        if let Some(tape) = self.recording {
            self.request_seek((fraction * f64::from(tape.total)).round() as u32);
        } else {
            self.timeline.scrub(fraction);
        }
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
                576..=669 => return self.key(Tab, true),
                676..=741 => return self.key(KeyH, true),
                748..=787 => return self.dismiss(),
                _ => (),
            }
        }
        if (544..588).contains(&y) && (12..788).contains(&x) {
            match x {
                12..=53 => return self.key(Space, true),
                54..=85 => return self.key(Comma, true),
                86..=118 => return self.key(Period, true),
                170..=573 => {
                    if self.recording.is_some() && y < BAR - 3 {
                        if let Some(cue) = self.highlights.nearest(x - LEFT) {
                            self.highlight(cue);
                            return true;
                        }
                    }
                    self.scrub(x);
                    self.drag = Some(Drag::Timeline);
                }
                574..=608 => return self.key(BracketLeft, true),
                609..=638 => return self.key(BracketRight, true),
                639..=715 => return self.key(KeyR, true),
                716..=788 if self.recording.is_some() && !self.reviewing() => {
                    return self.key(Home, true)
                }
                716..=788 => return self.key(KeyL, true),
                _ => (),
            }
            return true;
        }
        if self.browsing() {
            self.event_press(x, y);
            return true;
        }
        if self.panel == Panel::Tactics {
            return self.tap_map(x, y);
        }
        if self.panel == Panel::Scores {
            if let Some(frame) = self.frame() {
                let viewer = scores::Viewer::Broadcast(self.director.subject(frame).map(|p| p.id));
                match scores::click(frame, self.page, viewer, (x, y)) {
                    scores::Action::Page(page) => self.page = page,
                    scores::Action::Close => self.panel = Panel::None,
                    scores::Action::Follow(id) => {
                        self.director.focus(id);
                        self.panel = Panel::None;
                    }
                    scores::Action::None => (),
                }
                return true;
            }
        }
        if self.panel != Panel::None {
            self.panel = Panel::None;
            return true;
        }
        if (52..90).contains(&y) {
            match x {
                12..=134 => return self.key(KeyM, true),
                135..=180 => return self.key(Minus, true),
                181..=223 => return self.key(Equal, true),
                230..=323 => return self.key(KeyB, true),
                _ => (),
            }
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
        d.observer_header(self, frame);
        d.transport(self, frame);
        match self.panel {
            Panel::Scores => d.scores(
                frame,
                self.page,
                scores::Viewer::Broadcast(self.director.subject(frame).map(|p| p.id)),
            ),
            Panel::Help => d.help(self.recording.is_some()),
            Panel::Tactics => self.draw_map(&mut d, frame),
            Panel::Events => self.draw_events(&mut d),
            Panel::None => {
                if self.director.view() == View::Overview {
                    d.markers(self, frame);
                }
                super::super::hud::callouts(&mut d, frame, self.camera(), None);
                d.lower_third(self, frame);
                d.panel(12, 52, 120, 38, GLASS);
                d.center(72, 71, "M   Map", AQUA);
                for left in [138, 184] {
                    d.panel(left, 52, 40, 38, GLASS);
                    d.fill(left + 13, 70, 14, 2, WHITE);
                }
                d.fill(203, 64, 2, 14, WHITE);
                d.panel(230, 52, 94, 38, GLASS);
                d.center(277, 71, "B   Events", AQUA);
            }
        }
    }
}

impl Deck<'_> {
    fn observer_header(&mut self, o: &Observer, f: &Frame) {
        let playing = o.timeline.rate().is_some();
        let delay;
        let (status, color) = if o.timeline.paused() {
            ("PAUSED", GOLD)
        } else if playing {
            ("REPLAY", GOLD)
        } else if o.at_end() {
            ("END", BLUE)
        } else if o.recording.is_some_and(|r| r.paused) {
            ("PAUSED", GOLD)
        } else if o.recording.is_some() {
            ("TAPE", BLUE)
        } else if o.delay > 0 {
            delay = format!("{}s delay", o.delay);
            (delay.as_str(), BLUE)
        } else {
            ("LIVE", AQUA)
        };
        self.panel(12, 12, 212, 34, INK);
        self.canvas.draw_circle(29, 29, 4., color);
        self.text(42, 29, status, color);
        self.fill(101, 20, 1, 18, LINE);
        self.center(162, 29, o.director.label(), WHITE);
        let result = outcome(f).filter(|_| o.panel == Panel::None);
        self.header(f, o.panel == Panel::None && result.is_none());
        if let Some(label) = result {
            self.banner(&self.fit(&label, 286), 68, GOLD);
            if f.objectives.vote.is_none() {
                if let Some(player) = f.players.iter().find(|p| p.round_mvp && p.visible) {
                    let name = self.fit(&player.name, 194);
                    let w = self.font.width(&name) + 72;
                    let x = 400 - w / 2;
                    self.panel(x, 90, w, 30, INK);
                    self.text(x + 12, 105, "MVP", GOLD);
                    self.text(x + 56, 105, &name, team(player.team));
                }
            }
        }
        self.panel(576, 12, 94, 34, INK);
        self.center(
            623,
            29,
            "TAB   Scores",
            if o.panel == Panel::Scores {
                GOLD
            } else {
                WHITE
            },
        );
        self.panel(676, 12, 66, 34, INK);
        self.center(
            709,
            29,
            "H   Help",
            if o.panel == Panel::Help { GOLD } else { WHITE },
        );
        self.panel(748, 12, 40, 34, INK);
        for dir in [-1., 1.] {
            self.canvas
                .line(763., 29. - dir * 5., 10., dir * 10., 2., PALE);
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
        if log.paused() || (rate.is_none() && o.playback_speed() == 0) {
            self.triangle(34, BAR, 1);
        } else {
            self.fill(29, BAR - 6, 3, 12, WHITE);
            self.fill(36, BAR - 6, 3, 12, WHITE);
        }
        for (x, dir) in [(70, -1), (101, 1)] {
            self.triangle(x, BAR, dir);
            self.fill(x + dir * 6, BAR - 6, 2, 13, PALE);
        }
        let (first, last) = if let Some(tape) = o.recording {
            let total = tape.total;
            self.center(143, BAR - 9, &stamp(f.tick / HZ), WHITE);
            self.center(143, BAR + 10, &stamp(total / HZ), BLUE);
            (0, u64::from(total))
        } else {
            self.center(143, BAR, &stamp(f.tick / HZ), WHITE);
            log.bounds()
        };
        let place = |tick: u64| {
            LEFT + (tick.min(last).saturating_sub(first) * TRACK as u64 / (last - first).max(1))
                as i32
        };
        let head = place(o.recording.and_then(|t| t.seek).unwrap_or(f.tick).into());
        let accent = if rate.is_some() {
            GOLD
        } else if o.recording.is_some() {
            BLUE
        } else {
            AQUA
        };
        self.fill(LEFT, BAR - 2, TRACK, 4, LINE);
        self.fill(LEFT, BAR - 2, head - LEFT, 4, accent);
        let span = (5 * u64::from(HZ)).max((last - first).div_ceil(20));
        for mark in first.div_ceil(span)..=last / span {
            self.fill(place(mark * span), BAR - 5, 1, 10, PALE);
        }
        let mut mark = |x, event| {
            let color = if matches!(event, Event::Kill { .. }) {
                RED
            } else {
                GOLD
            };
            self.fill(x - 1, BAR - 10, 3, 5, color);
        };
        if o.recording.is_some() {
            for (&pos, cue) in &o.highlights.bar {
                mark(LEFT + pos, cue.event);
            }
        } else {
            for cue in log.cues() {
                mark(place(cue.tick), cue.event);
            }
        }
        self.canvas.draw_circle(head, BAR, 5., WHITE);
        let speed = rate.unwrap_or_else(|| o.recording.map_or(1., |t| f64::from(t.quarters) / 4.));
        self.center(605, BAR, &format!("{speed}x"), PALE);
        self.center(
            675,
            BAR,
            "Replay",
            if rate.is_some() { GOLD } else { WHITE },
        );
        let restart = match (o.recording, rate) {
            (Some(_), None) => "Rewind",
            (Some(_), Some(_)) => "Tape",
            _ if o.delay > 0 => "Feed",
            _ => "Live",
        };
        self.center(
            751,
            BAR,
            restart,
            if rate.is_none() { accent } else { WHITE },
        );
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

    fn lower_third(&mut self, o: &Observer, f: &Frame) {
        let subject = o
            .director
            .subject(f)
            .filter(|_| matches!(o.director.view(), View::Follow | View::Macro | View::Auto));
        self.panel(12, 482, 356, 54, GLASS);
        if let Some(p) = subject {
            let ink = team(p.team);
            if p.alive() && o.director.view() != View::Macro {
                let camera = o.camera();
                let [x, y] = camera.project(p.pos);
                let tip = y + 6. * camera.zoom + 4.;
                if (20.0..780.).contains(&x) && (84.0..472.).contains(&tip) {
                    for (weight, color) in [(5., INK), (2., ink)] {
                        for side in [-1., 1.] {
                            self.canvas.line(x, tip, side * 7., 5., weight, color);
                        }
                    }
                }
            }
            self.fill(12, 484, 4, 50, ink);
            let kills = format!("{} K   {} D", p.kills, p.deaths);
            let edge = 352 - self.font.width(&kills);
            self.text(edge, 496, &kills, WHITE);
            let limit = if let Some(zone) = f.map().callout(p.pos) {
                let area = self.fit(zone, 112);
                let left = edge - self.font.width(&area) - 18;
                self.text(left, 496, &area, AQUA);
                left - 38
            } else {
                edge - 38
            };
            self.text(26, 496, &self.fit(&p.name, limit), ink);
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
            self.text(26, 496, &self.fit(&f.map().name, 241), WHITE);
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

    fn help(&mut self, tape: bool) {
        self.panel(158, 82, 484, 432, INK);
        self.text(182, 108, "Observer controls", GOLD);
        self.fill(182, 126, 436, 1, LINE);
        for (i, (keys, action)) in [
            ("1   2   3", "Director, follow, overview"),
            ("4   5", "Free camera, macro shot"),
            ("Q / E   or click", "Previous or next player"),
            ("G", "Track grenade or return"),
            ("B   /   P", "Browse events, filter by player"),
            ("M   or tap Map", "Tactical map, wheel for floors"),
            ("W A S D   or drag", "Pan the camera"),
            ("Z / X", "Rotate"),
            ("Wheel   or   - / +", "Zoom"),
            ("R   J / K", "Replay, previous or next event"),
            ("Space   or drag", "Pause, play or scrub"),
            (", / .   or arrows", "Step a frame or skip 3 seconds"),
            ("[ / ]", "Change playback speed"),
            if tape {
                ("Home   End   L", "Start, end or resume the tape")
            } else {
                ("L   or End", "Return to the latest feed")
            },
            ("Tab   PgUp / PgDn", "Scores and pages, tap a row to follow"),
            ("V   H", "Clean feed, toggle this guide"),
        ]
        .into_iter()
        .enumerate()
        {
            let y = 146 + i as i32 * 23;
            self.text(182, y, keys, AQUA);
            self.text(353, y, action, WHITE);
        }
    }
}
