use super::super::super::probe::Action;
use super::*;

fn segment(c: &mut Canvas, a: Pixel, b: Pixel, color: Color) {
    line(c, a, b, 5., SHADE);
    line(c, a, b, 2., color);
}

impl Editor {
    pub(super) fn probe_overlay(&self, c: &mut Canvas, f: &Font) {
        let probe = &self.probe;
        let cam = self.view.camera;
        let (Some(ends), Some(path)) = (probe.ends, probe.path()) else {
            return;
        };
        let [a, b] = path.map(|p| cam.project(p));
        if let Some(shot) = &probe.shot {
            if let Some(Cmd::Probe(Action::Inspect(i))) = self.button_at(self.cursor) {
                if let Some(id) = probe.hit(i) {
                    draw_box(c, cam, id.bounds(&self.doc.source), GOLD);
                }
            }
            let mut last = a;
            for hit in &shot.impacts {
                let entry = cam.project(hit.entry);
                segment(c, last, entry, ACCENT);
                if let Some(exit) = hit.exit {
                    last = cam.project(exit);
                    segment(c, entry, last, GOLD);
                } else {
                    segment(c, entry, b, RED);
                }
            }
            if shot.remaining > 0 {
                segment(c, last, b, ACCENT);
            }
            for (i, hit) in shot.impacts.iter().enumerate() {
                let [x, y] = cam.project(hit.entry).map(|p| p.round() as i32);
                let ink = if hit.exit.is_some() { GOLD } else { RED };
                c.draw_circle(x, y, 5., INK);
                c.draw_circle(x, y, 3., ink);
                let offset = if i % 2 == 0 { -18 } else { 18 };
                c.draw_circle(x, y + offset, 10., INK);
                f.center(c, x, y + offset - 8, &(i + 1).to_string(), ink);
            }
        }
        for i in 0..2 {
            let at = cam.project(ends[i]);
            let p = cam.project(path[i]);
            let [x, y] = at.map(|n| n.round() as i32);
            let ink = if i == 0 { BLUE } else { GOLD };
            segment(c, at, p, ink);
            c.draw_circle(p[0] as i32, p[1] as i32, 3., ink);
            c.draw_circle(x, y, 11., INK);
            c.draw_circle(x, y, 9., ink);
            f.center(c, x, y - 8, if i == 0 { "A" } else { "B" }, INK);
        }
    }
}
