use super::*;
use crate::competition::editor::{
    document::{index, list, vector},
    navigation::{at, surface},
    view::dist,
};
use bulanci_core::arena::combat::{MINE_ARM_TICKS, MINE_PROXIMITY};
use serde_json::Value;

fn arrow(c: &mut Canvas, start: Pixel, end: Pixel, color: Color) {
    let x = end[0] - start[0];
    let y = end[1] - start[1];
    let len = x.hypot(y);
    if len < 1. {
        return;
    }
    line(c, start, end, 3.8, SHADE);
    line(c, start, end, 1.8, color);
    let s = (len * 0.25).min(9.) / len;
    for side in [-0.56, 0.56] {
        let p = [end[0] - x * s - y * s * side, end[1] - y * s + x * s * side];
        line(c, p, end, 2.1, color);
    }
}

fn caption(c: &mut Canvas, f: &Font, [x, y]: Pixel, name: &str, color: Color) {
    let label = trim(f, name, 126);
    let w = f.width(&label);
    if !(53..PANEL - w - 8).contains(&(x as i32 - w / 2))
        || !(TOP + 9..BOTTOM - 39).contains(&(y as i32))
    {
        return;
    }
    let x = x as i32;
    let y = y as i32;
    fill(c, [x - w / 2 - 5, y - 9, w + 10, 19], INK);
    f.center(c, x, y - 8, &label, color);
}

fn dot(c: &mut Canvas, pos: Pixel, color: Color, radius: f32) {
    let [x, y] = pos.map(|p| p.round() as i32);
    c.draw_circle(x, y, radius + 1.6, INK);
    c.draw_circle(x, y, radius, color);
}

fn point(v: &Value) -> Vec3 {
    vector(v)
}
fn box_of(v: &Value) -> Bounds {
    let mut b = Bounds::point(point(&v["min"]));
    b.hi = point(&v["max"]);
    b
}

impl Editor {
    pub(super) fn plane_overlay(&self, c: &mut Canvas, f: &Font) {
        if !self.view.planes {
            return;
        }
        let Ok(planes) = self.doc.planes() else {
            return;
        };
        let cam = self.view.camera;
        let mut count = 0;
        for plane in planes {
            let [x, y] = plane.min;
            let [u, v] = plane.max;
            let corners = [[x, y], [u, y], [u, v], [x, v]];
            let height = |x: i32, y: i32| surface(&self.doc.full, plane, x, y);
            let points = corners.map(|[x, y]| height(x, y));
            if self.doc.sliced && points.iter().any(|p| p.z > self.doc.floor) {
                continue;
            }
            let edge = points.map(|p| cam.project(p));
            if edge.iter().all(|p| p[0] < 50.)
                || edge.iter().all(|p| p[0] > PANEL as f32)
                || edge.iter().all(|p| p[1] < TOP as f32)
                || edge.iter().all(|p| p[1] > BOTTOM as f32)
            {
                continue;
            }
            count += 1;
            let color = if plane.solid.is_some() {
                GOLD
            } else {
                Color::new(73, 245, 219, 154)
            };
            for i in 0..4 {
                line(c, edge[i], edge[(i + 1) % 4], 2.5, SHADE);
                line(c, edge[i], edge[(i + 1) % 4], 1., color);
            }
            if plane.solid.is_some() && (u - x).min(v - y) as f32 * cam.zoom > 46. {
                let p = height((x + u) / 2, (y + v) / 2);
                caption(c, f, cam.project(p), &format!("+{}", p.z), color);
            }
        }

        caption(c, f, [137., 67.], &format!("{count} nav areas"), ACCENT);
    }

    pub(super) fn logic_overlay(&self, c: &mut Canvas, f: &Font, delta: Vec3) {
        let doc = &self.doc;
        let cam = self.view.camera;
        let project = |p: Vec3| cam.project_f32(p);
        let cursor = self.view.at(self.cursor, doc.floor as f32);
        let source = &doc.source;
        let dim = Color::new(109, 188, 228, 135);
        if self.view.logic && self.inside {
            if let Some(name) = doc.full.callout(at(cursor)) {
                caption(c, f, [447., 67.], name, ACCENT);
            }
        }

        let mut labels: Vec<([f32; 2], f32, String, Color)> = Vec::new();
        for &(id, b) in &doc.marks {
            if !id.0.logic() {
                continue;
            }
            let selected = doc.selected.contains(&id);
            if !self.view.logic && !selected {
                continue;
            }
            let v = id.value(source);
            let ink = if selected {
                GOLD
            } else {
                match id.0 {
                    Kind::Sentry => RED,
                    Kind::Portal | Kind::Pipe => ACCENT,
                    _ => BLUE,
                }
            };
            let move_by = if selected { delta } else { [0.; 3] };
            let pos = |v: &Value| {
                let a = point(v);
                let p: Vec3 = std::array::from_fn(|i| a[i] + move_by[i]);
                p
            };
            let at = |v: &Value| project(pos(v));
            let bound = b.translate(move_by);
            let pulse = |c: &mut Canvas, a: Pixel, b: Pixel, duration: f32| {
                let t = self.timeline as f32 / duration.max(1.) % 1.;
                dot(
                    c,
                    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t],
                    PAPER,
                    4.,
                );
            };
            let facing = |c: &mut Canvas, origin: &Value, axis: &Value| {
                let p = pos(origin);
                let d = point(axis);
                let end = std::array::from_fn(|i| p[i] + d[i] * 56.);
                arrow(c, project(p), project(end), GOLD);
                dot(c, project(p), PAPER, 3.);
            };
            match id.0 {
                Kind::Zone => {
                    if !selected {
                        let corner = bound.faces(cam);
                        for (a, b) in [(0, 1), (1, 3), (3, 2), (2, 0)] {
                            line(c, corner[a], corner[b], 1.3, dim);
                        }
                    }
                    if selected || (bound.hi[0] - bound.lo[0]) * cam.zoom > 69. {
                        let mut center = bound.center();
                        center[2] = bound.lo[2];
                        let point = project(center);
                        let text = trim(f, &id.name(source), 126);
                        let w = f.width(&text) as f32 * 0.5 + 6.;
                        let overlaps = |(p, width, _, _): &([f32; 2], f32, String, Color)| {
                            (p[0] - point[0]).abs() < w + width && (p[1] - point[1]).abs() < 21.
                        };
                        if selected {
                            labels.retain(|label| !overlaps(label));
                        }
                        if !labels.iter().any(overlaps) {
                            labels.push((point, w, text, ink));
                        }
                    }
                }

                Kind::Pipe | Kind::Portal => {
                    if !selected {
                        draw_box(c, cam, b, ink);
                    }
                    let pipe = id.0 == Kind::Pipe;
                    let field = if pipe { "exit" } else { "landing" };
                    let a = project(bound.center());
                    let exit = at(&v[field]);
                    if selected && dist(a, exit) > 8. {
                        line(c, a, exit, 1.3, ink);
                    }
                    let crowded = id.0.list(source).len() > 6;
                    let highlight = selected || dist(self.cursor, a) < 10.;
                    let dest = |i: usize, primary: bool, c: &mut Canvas| {
                        if crowded && !highlight && doc.active() != Some(Id(id.0, i)) {
                            return;
                        }
                        if let Some(target) = id.0.list(source).get(i) {
                            let end = project(point(&target[field]));
                            arrow(c, a, end, if primary { ink } else { dim });
                            if primary {
                                pulse(c, a, end, v["delay"].as_f64().unwrap_or(75.) as f32);
                            }
                        }
                    };
                    if pipe {
                        if let Some(i) = index(&v["outlet"]) {
                            dest(i, selected, c);
                        }
                        facing(c, &v["exit"], &v["facing"]);
                    } else {
                        let exits = list(v, "/exits");
                        for (slot, exit) in exits.iter().enumerate() {
                            if exits.len() > 8 && slot != self.logic.key % exits.len() {
                                continue;
                            }
                            if let Some(i) = index(exit) {
                                dest(i, selected && slot == self.logic.key % exits.len(), c);
                            }
                        }
                        dot(
                            c,
                            exit,
                            if exits.is_empty() && !selected {
                                BLUE
                            } else {
                                ink
                            },
                            4.,
                        );
                    }
                    if crowded && !highlight {
                        continue;
                    }
                    caption(
                        c,
                        f,
                        [a[0], a[1] - 22.],
                        &format!(
                            "{} {}",
                            if !pipe && list(v, "/exits").is_empty() {
                                "Arrival"
                            } else {
                                id.0.label()
                            },
                            id.1 + 1
                        ),
                        ink,
                    );
                }
                Kind::Flow => {
                    let path = list(v, "/path");
                    for pair in path.windows(2) {
                        let (a, b) = (at(&pair[0]), at(&pair[1]));
                        arrow(c, a, b, ink);
                        if selected {
                            pulse(c, a, b, 90.);
                        }
                    }
                    for (n, p) in path.iter().enumerate() {
                        let key = selected && n == self.logic.key % path.len();
                        dot(c, at(p), if key { PAPER } else { ink }, 4.);
                        if key {
                            draw_circle(
                                c,
                                cam,
                                pos(p),
                                v["radius"].as_f64().unwrap_or_default() as f32,
                                GOLD,
                            );
                        }
                    }
                }

                Kind::Sentry => {
                    for (n, zone) in list(v, "/exclusions").iter().enumerate() {
                        let region = box_of(zone).translate(move_by);
                        draw_box(c, cam, region, if selected { ACCENT } else { dim });
                        if selected {
                            dot(c, project(region.lo), ACCENT, 4.);
                            dot(c, project(region.hi), ACCENT, 4.);
                            let name = format!("Hold {}", n + 1);
                            let mut label = project(region.center());
                            let left = region
                                .faces(cam)
                                .iter()
                                .map(|p| p[0])
                                .fold(label[0], f32::min);
                            let width = f.width(&name) as f32;
                            if label[0] - left < width * 0.5 + 12. && left > width + 65. {
                                label[0] = left - width * 0.5 - 12.;
                            }
                            caption(c, f, label, &name, ACCENT);
                        }
                    }
                    let lanes = list(v, "/lanes");
                    for (n, lane) in lanes.iter().enumerate() {
                        let active = selected && n == self.logic.key % lanes.len();
                        let region = box_of(lane).translate(move_by);
                        draw_box(c, cam, region, if active { GOLD } else { RED });
                        facing(c, &lane["muzzle"], &lane["facing"]);
                        let muzzle = at(&lane["muzzle"]);
                        if active {
                            let timing = &doc.full.interactions.sentries[id.1];
                            let tick = self.timeline as u32 % timing.interval.max(1);
                            let text = if !self.logic.preview {
                                "Trigger"
                            } else if tick < timing.windup {
                                "Windup"
                            } else if tick < timing.duration {
                                "Fired"
                            } else {
                                "Cooldown"
                            };
                            caption(c, f, [muzzle[0], muzzle[1] - 22.], text, GOLD);
                        }
                    }
                }
                Kind::Mine => {
                    let [x, y] = project(bound.lo);
                    if selected {
                        let time = self.timeline as u32;
                        let armed = time >= MINE_ARM_TICKS;
                        let state = if armed {
                            "Armed".to_string()
                        } else {
                            format!("Arms in {} t", MINE_ARM_TICKS - time)
                        };
                        let color = if armed { RED } else { GOLD };
                        draw_circle(c, cam, bound.lo, MINE_PROXIMITY as f32, color);
                        if doc.active() == Some(id) {
                            caption(c, f, [x, y - 24.], &state, color);
                        }
                    } else if self.view.markers && cam.zoom < 0.9 {
                        dot(c, [x, y], RED, 2.5);
                    }
                }
                Kind::Vampire => {
                    let [x, y] = project(bound.lo);
                    dot(c, [x, y], if selected { GOLD } else { RED }, 7.);
                    f.center(c, x as i32, y as i32 - 8, "V", INK);
                }
                Kind::Actor => {
                    dot(c, project(bound.lo), ink, 4.);
                    if selected {
                        let clip = &doc.full.interactions.animations[id.1];
                        let mut last = None;
                        for (i, frame) in clip.frames.iter().enumerate() {
                            let p = frame.offset;
                            let [x, y, z] = bound.lo;
                            let end = project([x + p.x as f32, y + p.y as f32, z + p.z as f32]);
                            if let Some(start) = last {
                                line(c, start, end, 1.3, dim);
                            }
                            if i == self.logic.key % clip.frames.len() {
                                dot(c, end, PAPER, 4.);
                            }
                            last = Some(end);
                        }
                    }
                }
                _ => {}
            }
        }
        for (center, _, name, color) in labels {
            caption(c, f, center, &name, color);
        }
        if let Some(Drag::Place { point, .. }) = self.drag {
            if let Tool::Logic(kind) = self.tool {
                if kind == Kind::Mine {
                    for spot in self.mine_row(at(point), at(self.placement(self.cursor, false))) {
                        let p = [spot.x as f32, spot.y as f32, spot.z as f32];
                        draw_circle(c, cam, p, MINE_PROXIMITY as f32, GOLD);
                        dot(c, cam.project(spot), RED, 3.);
                    }
                } else if !kind.marker() && kind != Kind::Zone {
                    arrow(c, project(point), self.cursor, ACCENT);
                }
            }
        }
    }
}
