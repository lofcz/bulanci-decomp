use super::*;
use bulanci_core::arena::rules::{Callout, Radio};

pub(super) fn sight_end(frame: &Frame, actor: &Actor) -> Option<Point> {
    if !actor.visible || !actor.alive() || actor.flash_until > frame.tick {
        return None;
    }
    let from = combat::aim_at(actor);
    let direction = actor.aim - from;
    if direction.x == 0 && direction.y == 0 {
        return None;
    }
    let length = (actor.aim.distance_squared(from) as f64).sqrt();
    let scale = f64::from(combat::view_range(actor.weapon)) / length;
    let component = |d| (f64::from(d) * scale).round() as i32;
    let far = from
        + Point::new(
            component(direction.x),
            component(direction.y),
            component(direction.z),
        );
    let end = frame.map().trace(from, far).map_or(far, |hit| hit.pos);
    if !combat::obscured(frame, from, end) {
        return Some(end);
    }
    let mut near = from;
    let mut far = end;
    while near.distance_squared(far) > 3 {
        let middle = Point::new(
            (near.x + far.x) / 2,
            (near.y + far.y) / 2,
            (near.z + far.z) / 2,
        );
        if combat::obscured(frame, from, middle) {
            far = middle;
        } else {
            near = middle;
        }
    }
    Some(near)
}

impl Chart<'_> {
    fn chevron(&self, d: &mut Deck, p: Point, gap: i32) {
        let Some(level) = self.level else { return };
        let other = self.atlas.level(p);
        if other == level {
            return;
        }
        let [x, y] = self.plot.pos(p);
        let side = if other > level { -1 } else { 1 };
        let y = y + side * gap;
        let size = if self.player.is_some() { 3. } else { 5. };
        for dir in [-1., 1.] {
            d.canvas.line(
                x as f32,
                y as f32,
                dir * size,
                -(side as f32) * size,
                2.,
                WHITE,
            );
        }
    }

    pub(super) fn sight(&self, d: &mut Deck, actor: &Actor, selected: bool) {
        let Some(end) = sight_end(self.frame, actor) else {
            return;
        };
        let [x, y] = self.plot.pos(actor.pos);
        let [ex, ey] = self.plot.pos(end);
        let tint = if selected {
            AQUA
        } else {
            Color {
                a: 134,
                ..team(actor.team)
            }
        };
        let width = if selected { 2. } else { 1.5 };
        d.canvas.line(
            x as f32,
            y as f32,
            (ex - x) as f32,
            (ey - y) as f32,
            width,
            tint,
        );
        if selected {
            d.canvas.draw_circle(ex, ey, width, tint);
        }
    }

    pub(super) fn actor(&self, d: &mut Deck, actor: &Actor, selected: bool) {
        let [x, y] = self.plot.pos(actor.pos);
        let large = self.player.is_none();
        let same = self.on_level(actor.pos);
        let radius = if large {
            5.
        } else if selected {
            3.8
        } else {
            2.6
        };
        let tint = if selected && !large {
            WHITE
        } else {
            team(actor.team)
        };
        let allied = self.player.is_none_or(|(local, _)| local.allied(actor));
        if allied && actor.alive() && same {
            let aim = actor.aim - actor.pos;
            let (dx, dy) = (aim.x as f32, aim.y as f32);
            let length = if large {
                12.
            } else if selected {
                9.
            } else {
                5.
            };
            let scale = length / dx.hypot(dy).max(1.);
            d.canvas
                .line(x as f32, y as f32, dx * scale, dy * scale, 2.4, tint);
        }
        if selected && large {
            d.canvas.draw_circle(x, y, radius + 4., WHITE);
        }
        d.canvas.draw_circle(x, y, radius + 1.4, INK);
        d.canvas.draw_circle(
            x,
            y,
            radius,
            if same { tint } else { Color { a: 160, ..tint } },
        );
        self.chevron(d, actor.pos, 8);
    }

    pub(super) fn callout_visible(&self, c: &Callout) -> bool {
        c.expires > self.frame.tick && self.player.is_none_or(|(p, _)| p.team == c.team)
    }

    pub(super) fn callouts(&self, d: &mut Deck) {
        for c in self
            .frame
            .objectives
            .radio
            .iter()
            .filter(|c| self.callout_visible(c))
        {
            let [x, y] = self.plot.pos(c.pos);
            let large = self.player.is_none();
            let color = match c.kind {
                Radio::Mark => AQUA,
                Radio::Danger => RED,
            };
            let radius = if large { 9. } else { 4. };
            for r in [-1., 1.] {
                for s in [-1., 1.] {
                    d.canvas.line(
                        x as f32 + r * radius,
                        y as f32,
                        -r * radius,
                        s * radius,
                        2.,
                        color,
                    );
                }
            }
            if large {
                d.canvas.draw_circle(x, y, 5., INK);
                d.canvas.draw_circle(x, y, 3., team(c.team));
            }
            self.chevron(d, c.pos, radius as i32 + 5);
        }
    }

    pub(super) fn objectives(&self, d: &mut Deck) {
        let large = self.player.is_none();
        if self.frame.mode == Mode::Competitive {
            for (&pos, name) in self.frame.map().sites.iter().zip(["A", "B"]) {
                let [x, y] = self.plot.pos(pos);
                d.canvas
                    .draw_circle(x, y, if large { 12. } else { 7. }, INK);
                d.center(x, y, name, if self.on_level(pos) { GOLD } else { PALE });
                self.chevron(d, pos, if large { 18 } else { 11 });
            }
            if let Some(pos) = self.bomb() {
                let [x, y] = self.plot.pos(pos);
                let r = if large { 9 } else { 5 };
                d.fill(x - r - 1, y - r - 1, 2 * r + 2, 2 * r + 2, INK);
                d.fill(x - r, y - r, 2 * r, 2 * r, GOLD);
                self.chevron(d, pos, r + 5);
            }
        }
        if self.frame.mode == Mode::Ctf {
            for (i, p) in self.frame.objectives.flags.iter().enumerate() {
                let [x, y] = self.plot.pos(p.pos);
                let size = if large { 2 } else { 1 };
                d.fill(x, y - 10 * size, size, 11 * size, WHITE);
                d.fill(x, y - 10 * size, 7 * size, 5 * size, team(i as u8));
                self.chevron(d, p.pos, 10 * size + 4);
            }
        }
    }

    pub(super) fn bomb(&self) -> Option<Point> {
        let bomb = &self.frame.objectives.bomb;
        if let Some(id) = bomb.carrier {
            return self
                .frame
                .player(id)
                .filter(|p| self.contact(p))
                .map(|p| p.pos);
        }
        if bomb.pos == Point::default() {
            return None;
        }
        if let Some((local, camera)) = self.player {
            if !bomb.planted() && local.team != bomb.attackers {
                if !self.spotted(
                    local,
                    camera,
                    bomb.pos + Point::new(0, 0, combat::HEIGHT / 2),
                    false,
                ) {
                    return None;
                }
            }
        }
        Some(bomb.pos)
    }
}
