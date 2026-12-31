use super::super::routes::{length, Action, End};
use super::*;
use bulanci_core::arena::HZ;

const PROFILE: [i32; 4] = [596, 393, 193, 78];

impl Editor {
    pub(super) fn route_buttons(&self, b: &mut Vec<Button>) {
        let Some(ends) = self.routes.ends else { return };
        let button =
            |rect, label: &str, action, tip| Button::new(rect, label, Cmd::Route(action), tip);
        for (i, end) in ends.iter().enumerate() {
            let y = 124 + i as i32 * 30;
            let marker = matches!(end, End::Marker(_));
            b.push(
                button(
                    [596, y, 24, 26],
                    if i == 0 { "A" } else { "B" },
                    Action::Inspect(i),
                    "Inspect this marker    R returns to routes",
                )
                .on(marker),
            );
            b.push(button(
                [623, y, 20, 26],
                "<",
                Action::Cycle(i, -1),
                "Previous point in this group",
            ));
            b.push(button(
                [645, y, 122, 26],
                &end.label(&self.doc),
                Action::Kind(i),
                "Cycle spawns, flags, sites, landings and supplies",
            ));
            b.push(button(
                [769, y, 20, 26],
                ">",
                Action::Cycle(i, 1),
                "Next point in this group",
            ));
        }
        let routes = &self.routes;
        let ready = !routes.plan.is_empty();
        b.push(button(
            [596, 185, 59, 25],
            "Swap",
            Action::Swap,
            "Reverse the path",
        ));
        b.push(
            button(
                [658, 185, 58, 25],
                "Frame",
                Action::Frame,
                "Fit the path in view    F",
            )
            .on(ready),
        );
        b.push(
            Button::new(
                [719, 185, 70, 25],
                "Floors",
                Cmd::Planes,
                "Show navigation regions    V",
            )
            .active(self.view.planes),
        );
        if !self.doc.issues.is_empty() {
            b.push(Button::new(
                [596, 288, 193, 27],
                "Locate issue",
                Cmd::Locate,
                "Inspect the first draft issue",
            ));
            return;
        }
        for i in 0..2 {
            b.push(
                button(
                    [596, 278 + i as i32 * 28, 52, 25],
                    if i == 0 { "Blue" } else { "Red" },
                    Action::Team(i),
                    "Show all routes from this team to B",
                )
                .active(routes.team == Some(i))
                .on(ready),
            );
        }
        let tracked = routes.replay.is_some();
        b.push(
            button(
                [596, 341, 106, 26],
                if tracked { "Replay" } else { "Run bot" },
                Action::Run,
                "Test the path with one live bot for up to 60 seconds",
            )
            .on(ready && routes.status().is_none()),
        );
        b.push(
            button(
                [705, 341, 84, 26],
                "Follow",
                Action::Follow,
                "Keep the runner in view",
            )
            .on(tracked)
            .active(routes.follow),
        );
        if tracked {
            b.push(button(
                PROFILE,
                "",
                Action::Seek,
                "Drag the elevation profile to scrub time",
            ));
            b.push(Button::new(
                [596, 541, 66, 26],
                "Reset",
                Cmd::Rewind,
                "Rewind   J",
            ));
            b.push(Button::new(
                [665, 541, 69, 26],
                if self.running { "Pause" } else { "Play" },
                Cmd::Animate,
                "Play or pause   K",
            ));
            b.push(Button::new(
                [737, 541, 24, 26],
                "<",
                Cmd::Step(-1),
                "Previous tick   [      Shift for previous event",
            ));
            b.push(Button::new(
                [764, 541, 25, 26],
                ">",
                Cmd::Step(1),
                "Next tick   ]      Shift for next event",
            ));
        }
    }

    pub(super) fn draw_route_panel(&self, c: &mut Canvas, f: &Font) {
        let routes = &self.routes;
        let Some([a, b]) = routes.points(&self.doc) else {
            return;
        };
        let pair = |c: &mut Canvas, y: i32, l: &str, r: &str, color| {
            f.text(c, 596, y, l, color);
            f.text(c, 789 - f.width(r), y, r, PAPER);
        };
        let message = |c: &mut Canvas, text: &str, y: i32| {
            let mut line = String::new();
            let mut row = y;
            for word in text.split_whitespace() {
                if !line.is_empty() && f.width(&format!("{line} {word}")) > 192 {
                    f.text(c, 596, row, &trim(f, &line, 192), RED);
                    line.clear();
                    row += 18;
                }
                if row > y + 54 {
                    break;
                }
                if !line.is_empty() {
                    line.push(' ')
                }
                line.push_str(word);
            }
            if row <= y + 54 {
                f.text(c, 596, row, &trim(f, &line, 192), RED);
            }
        };
        if let Some(issue) = self.doc.issues.first() {
            message(c, &issue.message, 214);
            return;
        }
        let plan = &routes.plan;
        if plan.is_empty() {
            if let Some(error) = &routes.error {
                message(c, error, 216)
            } else {
                f.center(
                    c,
                    692,
                    232,
                    routes.status().unwrap_or("No route found"),
                    GOLD,
                );
            }
            return;
        }
        if let Some(replay) = &routes.replay {
            pair(
                c,
                216,
                &format!("Nav  {}", length(plan)),
                &format!("Bot  {}", replay.distance()),
                BLUE,
            );
        } else {
            pair(c, 216, "Nav path", &format!("{} units", length(plan)), BLUE);
        }
        pair(c, 236, "Elevation", &format!("{}  to  {}", a.z, b.z), MUTED);
        fill(c, [596, 257, 193, 1], RIM);
        f.text(c, 596, 260, "Spawn distance", MUTED);
        f.text(c, 736, 260, "See B", MUTED);
        for i in 0..2 {
            let flow = &routes.teams[i];
            let y = 282 + i as i32 * 28;
            let span = format!("{} - {}", flow.shortest, flow.longest);
            f.center(c, 692, y, &trim(f, &span, 84), PAPER);
            let visible = format!("{}/{}", flow.exposed, flow.lines.len());
            f.text(
                c,
                789 - f.width(&visible),
                y,
                &visible,
                if flow.exposed > 0 { GOLD } else { MUTED },
            );
        }
        if let Some(error) = &routes.error {
            message(c, error, 376);
            return;
        }
        let Some(trace) = routes.replay.as_ref() else {
            if let Some(status) = routes.status() {
                f.center(c, 692, 392, status, ACCENT);
            } else {
                for (i, text) in [
                    "Drag a custom route",
                    "or move either endpoint.",
                    "Click a team to compare",
                    "all starts to the target.",
                    "Run a bot to see jumps,",
                    "climbs and obstacles.",
                ]
                .iter()
                .enumerate()
                {
                    f.text(c, 596, 392 + i as i32 * 22, text, MUTED);
                }
            }
            return;
        };

        let tick = (self.timeline as u32).min(routes.ticks());
        let Some(actor) = routes.actor(tick) else {
            return;
        };
        let samples = &trace.actors;
        let (result, ink) = if trace.arrived {
            ("Arrived", ACCENT)
        } else if samples.last().is_some_and(|a| !a.alive()) {
            ("Eliminated", RED)
        } else {
            ("Timed out", GOLD)
        };
        pair(
            c,
            372,
            result,
            &format!("{:.2} s", routes.ticks() as f32 / HZ as f32),
            ink,
        );
        fill(c, PROFILE, INK);
        let low = samples.iter().map(|a| a.pos.z).min().unwrap_or_default();
        let high = samples.iter().map(|a| a.pos.z).max().unwrap_or_default();
        let count = routes.ticks().max(1) as usize;
        let x = |i: usize| 596. + 192. * i as f32 / count as f32;
        let y = |z: i32| 462. - (z - low) as f32 * 46. / (high - low).max(16) as f32;
        let mut last = 0;
        for i in 1..samples.len() {
            let px = x(i);
            if trace.portal_entry(i as u32).is_some() {
                c.draw_circle(px as i32, y(samples[i].pos.z) as i32, 3., BLUE);
                last = i;
                continue;
            }
            let jump = samples[i].motion.airborne();
            if i < count && px - x(last) < 1. && jump == samples[last].motion.airborne() {
                continue;
            }
            let py = y(samples[last].pos.z);
            let color = if jump { GOLD } else { ACCENT };
            c.line(
                x(last),
                py,
                px - x(last),
                y(samples[i].pos.z) - py,
                1.8,
                color,
            );
            last = i;
        }
        let cursor = x(tick as usize);
        fill(c, [cursor as i32, 414, 1, 55], PAPER);
        c.draw_circle(cursor as i32, y(actor.pos.z) as i32, 3.8, PAPER);
        f.text(c, 601, 396, &format!("Z    {low} - {high}"), MUTED);
        let elapsed = format!("{:.2} s", tick as f32 / HZ as f32);
        f.text(c, 783 - f.width(&elapsed), 396, &elapsed, PAPER);
        let (pose, color) = if !actor.alive() {
            ("Down", RED)
        } else if let Some(event) = routes.event(tick) {
            (event, if actor.motion.airborne() { GOLD } else { BLUE })
        } else if actor.motion.airborne() {
            ("Airborne", GOLD)
        } else if actor.motion.landing(tick) {
            ("Landing", ACCENT)
        } else if actor.dash_until > tick {
            ("Dashing", BLUE)
        } else {
            ("Grounded", PAPER)
        };
        pair(c, 475, pose, &format!("Z  {}", actor.pos.z), color);
        pair(
            c,
            496,
            &format!("{} HP", actor.hp),
            &format!("Tick  {tick}"),
            MUTED,
        );
        let callout = self
            .doc
            .full
            .callout(actor.pos)
            .unwrap_or("Drag profile to scrub");
        f.center(c, 692, 517, &trim(f, callout, 192), ACCENT);
    }
}
