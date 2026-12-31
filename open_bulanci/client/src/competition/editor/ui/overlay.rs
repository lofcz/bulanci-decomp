mod gameplay;
mod probe;
mod routes;
use super::*;
use crate::competition::editor::{
    document::{Document, Id},
    tools::Drag,
    view::{Bounds, Vec3},
    world::Camera,
};
use std::f32::consts::TAU;

fn line(c: &mut Canvas, a: Pixel, b: Pixel, t: f32, color: Color) {
    c.line(a[0], a[1], b[0] - a[0], b[1] - a[1], t, color);
}

fn draw_box(c: &mut Canvas, cam: Camera, b: Bounds, color: Color) {
    let pt = b.faces(cam);
    if b.hi == b.lo {
        let [x, y] = pt[0];
        c.draw_rectangle_lines(x as i32 - 9, y as i32 - 9, 18, 18, color);
        c.draw_circle(x as i32, y as i32, 3., color);
        return;
    }
    for i in 0..8 {
        for mask in [1, 2, 4] {
            if i & mask != 0 {
                continue;
            }
            line(c, pt[i], pt[i | mask], 3., SHADE);
            line(c, pt[i], pt[i | mask], 1.3, color);
        }
    }
    for [x, y] in pt {
        fill(c, [x.round() as i32 - 2, y.round() as i32 - 2, 4, 4], color);
    }
}

fn draw_circle(c: &mut Canvas, cam: Camera, [x, y, z]: Vec3, r: f32, color: Color) {
    let at = |i: i32| {
        let (s, q) = (i as f32 * TAU / 48.).sin_cos();
        cam.project_f32([x + r * q, y + r * s, z])
    };
    for i in 0..48 {
        line(c, at(i), at(i + 1), 1., color);
    }
}

fn draw_marker(c: &mut Canvas, f: &Font, point: Pixel, id: Id, doc: &Document) {
    let [x, y] = point.map(|v| v.round() as i32);
    if !contains([2, TOP - 10, PANEL + 10, BOTTOM - TOP + 20], point) {
        return;
    }
    let team = if id.1 == 0 { BLUE } else { RED };
    match id.0 {
        Kind::Light => {
            let rgb = &id.value(&doc.source)[2];
            let channel = |i: usize| rgb[i].as_u64().unwrap_or(255) as u8;
            let col = Color::new(channel(0), channel(1), channel(2), 255);
            c.draw_circle(x, y, 5., INK);
            c.draw_circle(x, y, 3.2, col);
        }
        Kind::Flag => {
            fill(c, [x - 1, y - 12, 3, 14], INK);
            fill(c, [x, y - 12, 10, 7], team);
            fill(c, [x, y - 12, 1, 13], PAPER);
        }
        Kind::Site => {
            c.draw_circle(x, y, 10., INK);
            f.center(c, x, y - 8, if id.1 == 0 { "A" } else { "B" }, GOLD);
        }
        Kind::Blue | Kind::Red => {
            c.draw_circle(x, y, 5., INK);
            c.draw_circle(x, y, 3.8, if id.0 == Kind::Blue { BLUE } else { RED });
        }
        Kind::Drop => {
            c.draw_rectangle_lines(x - 2, y - 2, 5, 5, PAPER);
        }
        Kind::Loot => {
            fill(c, [x - 1, y - 4, 2, 8], ACCENT);
            fill(c, [x - 4, y - 1, 8, 2], ACCENT);
        }
        _ => {}
    }
}

impl Editor {
    fn grid(&self, c: &mut Canvas) {
        let camera = self.view.camera;
        let w = self.doc.map.width;
        let h = self.doc.map.height;
        let z = self.doc.floor as f32;
        let pos = |x: i32, y: i32| camera.project_f32([x as f32, y as f32, z]);
        let mut spacing = self.view.grid;
        while spacing as f32 * camera.zoom < 12. {
            spacing *= 2;
        }
        let fade = |n: i32| Color::new(215, 232, 248, if n % (spacing * 4) == 0 { 95 } else { 44 });
        if self.view.draw_grid {
            for x in (0..w).step_by(spacing as usize) {
                line(c, pos(x, 0), pos(x, h), 1., fade(x));
            }
            for y in (0..h).step_by(spacing as usize) {
                line(c, pos(0, y), pos(w, y), 1., fade(y));
            }
        }
        if self.view.guides {
            let pts = [pos(0, 0), pos(w, 0), pos(w, h), pos(0, h)];
            for i in 0..4 {
                line(
                    c,
                    pts[i],
                    pts[(i + 1) % 4],
                    1.,
                    Color::new(194, 229, 252, 174),
                );
            }
        }
    }

    pub(super) fn overlays(&self, c: &mut Canvas, f: &Font, target: Option<Id>, world: bool) {
        let doc = &self.doc;
        let cam = self.view.camera;
        self.grid(c);
        self.plane_overlay(c, f);
        if self.tab == Tab::Routes {
            self.route_overlay(c, f);
            return;
        }
        if self.tab == Tab::Probe {
            self.probe_overlay(c, f);
            return;
        }
        for &(id, b) in &doc.marks {
            if self.view.marker(id) {
                draw_marker(c, f, cam.project_f32(b.lo), id, doc);
            }
        }
        for issue in &doc.issues {
            if let Some((_, b)) = doc.marks.iter().find(|(id, _)| *id == issue.target) {
                draw_box(c, cam, *b, RED);
            }
        }
        let delta = if let Some(Drag::Shift { start, vertical }) = self.drag {
            self.translation(start, vertical)
        } else {
            [0.; 3]
        };
        self.logic_overlay(c, f, delta);
        for &id in &doc.selected {
            let bounds = id.bounds(&doc.source).translate(delta);
            draw_box(
                c,
                cam,
                bounds,
                if Some(id) == doc.active() { GOLD } else { BLUE },
            );
            if id.0 == Kind::Light {
                let radius = id.value(&doc.source)[1].as_f64().unwrap_or_default() as f32;
                draw_circle(c, cam, bounds.lo, radius, GOLD);
            }
            if let Some(parent) = id.owner(&doc.source) {
                draw_box(c, cam, parent.bounds(&doc.source), BLUE);
            }
        }
        let mut label = None;
        match self.drag {
            Some(Drag::Box { start, .. }) => {
                let [x, y] = start;
                let [a, b] = self.cursor;
                let [x, y, w, h] =
                    [a.min(x), b.min(y), (x - a).abs(), (y - b).abs()].map(|v| v.round() as i32);
                fill(c, [x, y, w, h], Color::new(108, 192, 255, 42));
                c.draw_rectangle_lines(x, y, w, h, BLUE);
            }
            Some(Drag::Handle {
                start,
                vertical,
                handle,
            }) => {
                let delta = self.translation(start, vertical);
                let p = handle.point;
                let [x, y, z] = [
                    p.x as f32 + delta[0],
                    p.y as f32 + delta[1],
                    p.z as f32 + delta[2],
                ];
                let target = cam.project_f32([x, y, z]);
                line(c, cam.project(p), target, 2., GOLD);
                draw_box(c, cam, Bounds::point([x, y, z]), ACCENT);
                label = Some(format!("X {x:.0}   Y {y:.0}   Z {z:.0}"));
            }
            Some(Drag::Shift { .. }) if delta != [0.; 3] => {
                label = Some(format!(
                    "{:+.0}   {:+.0}   {:+.0}",
                    delta[0], delta[1], delta[2]
                ));
            }
            Some(Drag::Place { .. }) | None
                if self.tool.places() && (world || self.drag.is_some()) =>
            {
                let (point, start) = if let Some(Drag::Place { point, start }) = self.drag {
                    (point, start)
                } else {
                    (self.placement(self.cursor, false), self.cursor)
                };
                if let Ok(draft) = self.draft(point, start) {
                    let b = draft.bounds;
                    draw_box(c, cam, b, ACCENT);
                    if draft.kind == Kind::Light {
                        let radius = draft.value[1].as_f64().unwrap_or_default() as f32;
                        draw_circle(c, cam, b.lo, radius, ACCENT);
                        line(c, cam.project_f32(point), cam.project_f32(b.lo), 1., ACCENT);
                        label = Some(format!("Radius {radius:.0}"));
                    } else if b.lo != b.hi {
                        label = Some(format!(
                            "{:.0} x {:.0} x {:.0}",
                            b.hi[0] - b.lo[0],
                            b.hi[1] - b.lo[1],
                            b.hi[2] - b.lo[2]
                        ));
                    }
                }
            }
            None => {
                if let Some(handle) = self.handle_at(self.cursor) {
                    let [x, y] = cam.project(handle.point);
                    c.draw_circle(x.round() as i32, y.round() as i32, 5., ACCENT);
                    label = Some("Drag point   ·   Ctrl for height".to_owned());
                } else if let Some(id) = target {
                    if !doc.selected.contains(&id) {
                        draw_box(c, cam, id.bounds(&doc.source), ACCENT);
                    }
                    label = Some(id.name(&doc.source));
                }
            }
            _ => {}
        }
        if let Some(label) = label {
            let text = trim(f, &label, 224);
            let width = f.width(&text) + 16;
            let x = (self.cursor[0] as i32 + 17).clamp(52, PANEL - width - 4);
            let y = (self.cursor[1] as i32 + 19).clamp(TOP + 3, 490);
            fill(c, [x, y, width, 24], INK);
            f.text(c, x + 8, y + 4, &text, ACCENT);
        }
    }
}
