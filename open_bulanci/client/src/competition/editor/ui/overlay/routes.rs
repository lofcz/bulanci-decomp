use super::*;
use crate::competition::editor::view::dist;
use bulanci_core::arena::Point;

impl Editor {
    pub(super) fn route_overlay(&self, c: &mut Canvas, f: &Font) {
        let Some([a, b]) = self.routes.points(&self.doc) else {
            return;
        };
        let cam = self.view.camera;
        let points = [a, b].map(|p| cam.project(p));
        if let Some(Drag::Route { start, anchor, .. }) = self.drag {
            let [from, to] = match anchor {
                Some(0) => [self.cursor, points[1]],
                Some(_) => [points[0], self.cursor],
                None => [start, self.cursor],
            };
            line(c, from, to, 5., SHADE);
            line(c, from, to, 2., PAPER);
            return;
        }
        let trace = |c: &mut Canvas, path: &[Point], color: Color, width: f32| {
            for pair in path.windows(2) {
                let a = cam.project(pair[0]);
                let b = cam.project(pair[1]);
                if dist(a, b) < 0.2 {
                    continue;
                }
                line(c, a, b, width + 2., SHADE);
                line(c, a, b, width, color);
            }
        };
        if let Some(team) = self.routes.team {
            let tint = if team == 0 { BLUE } else { RED };
            for path in &self.routes.teams[team].lines {
                trace(c, path, tint, 1.3);
                let [x, y] = cam.project(path[0]);
                c.draw_circle(x as i32, y as i32, 4., tint);
            }
        }
        trace(c, &self.routes.plan, BLUE, 2.);
        for &p in &self.routes.plan {
            let [x, y] = cam.project(p);
            c.draw_circle(x as i32, y as i32, 3., BLUE);
        }
        if let Some(replay) = &self.routes.replay {
            let tick = (self.timeline as usize).min(self.routes.ticks() as usize);
            let mut last = 0;
            for i in 1..replay.actors.len() {
                let a = &replay.actors[last];
                let b = &replay.actors[i];
                let start = cam.project(a.pos);
                let end = cam.project(b.pos);
                if let Some(point) = replay.portal_entry(i as u32) {
                    let entrance = cam.project(point);
                    line(c, start, entrance, 2., ACCENT);
                    for [x, y] in [entrance, end] {
                        c.draw_circle(x as i32, y as i32, 4., GOLD);
                    }
                    last = i;
                    continue;
                }
                if i + 1 < replay.actors.len()
                    && dist(start, end) < 2.
                    && b.motion.airborne() == a.motion.airborne()
                {
                    continue;
                }
                let ink = if b.motion.airborne() { GOLD } else { ACCENT };
                line(c, start, end, if i <= tick { 2.8 } else { 1. }, ink);
                last = i;
            }
            if let Some(actor) = self.routes.actor(tick as u32) {
                let [x, y] = cam.project(actor.pos);
                let col = if !actor.alive() {
                    RED
                } else if actor.motion.airborne() {
                    GOLD
                } else {
                    ACCENT
                };
                let radius = (15. * cam.zoom).max(5.);
                c.draw_circle(x as i32, y as i32, 3.8, col);
                for i in 0..4 {
                    let a = (i as f32) * TAU / 4.;
                    let (sn, cs) = a.sin_cos();
                    let p = [x + cs * radius, y + sn * radius];
                    let q = [p[0] + cs * 5., p[1] + sn * 5.];
                    line(c, p, q, 2., col);
                }
            }
        }
        for (i, at) in points.into_iter().enumerate() {
            let color = if i == 0 { BLUE } else { GOLD };
            let [x, y] = self.route_label(at);
            if self.routes.replay.is_some() {
                line(c, at, [x, y], 3.5, SHADE);
                line(c, at, [x, y], 1.5, color);
            }
            let [x, y] = [x as i32, y as i32];
            c.draw_circle(x, y, 11., INK);
            c.draw_circle(x, y, 9., color);
            f.center(c, x, y - 8, if i == 0 { "A" } else { "B" }, INK);
        }
    }
}
