use super::super::hud::{radar::Radar, widgets::*};
use super::{Frame, Observer, Panel, View};
use bulanci_core::arena::{Mode, Point};

const LEFT: i32 = 584;
const WIDTH: i32 = 192;
const MID: i32 = LEFT + WIDTH / 2;
const LEVELS: i32 = 122;
const LINES: i32 = 306;
const TARGETS: i32 = 360;
const CLOSE: i32 = 474;

#[derive(Default)]
pub(super) struct Tactics {
    radar: Radar,
    level: Option<usize>,
    hide_sight: bool,
}

impl Observer {
    pub(super) fn toggle_map(&mut self) {
        self.release();
        self.show(Panel::Tactics);
        if self.panel == Panel::Tactics {
            self.tactics.level = self.frame().and_then(|frame| {
                if matches!(self.director.view(), View::Overview | View::Free) {
                    return None;
                }
                let actor = self.director.subject(frame)?;
                Some(self.tactics.radar.level(frame.map(), actor.pos))
            });
        }
    }

    pub(super) fn change_level(&mut self, up: bool) {
        let Some(frame) = self.frame() else { return };
        let count = self.tactics.radar.levels(frame.map()).len();
        let current = self.tactics.level.map_or(0, |i| i + 1);
        let next = if up { current + 1 } else { current + count } % (count + 1);
        self.tactics.level = next.checked_sub(1);
    }

    pub(super) fn tap_map(&mut self, x: i32, y: i32) -> bool {
        let Some(frame) = self.frame() else {
            return true;
        };
        let m = &self.tactics;
        if (LEFT..LEFT + WIDTH).contains(&x) {
            if (LEVELS..LINES - 8).contains(&y) {
                let row = (y - LEVELS) / m.row_height(frame);
                if row as usize <= m.radar.levels(frame.map()).len() {
                    self.tactics.level = (row as usize).checked_sub(1);
                }
            } else if (LINES..TARGETS - 8).contains(&y) {
                self.tactics.hide_sight = !m.hide_sight;
            } else if (TARGETS..TARGETS + 42).contains(&y) {
                if let Some(targets) = objectives(frame) {
                    self.director.relocate(targets[usize::from(x >= MID)].1);
                } else {
                    self.director.select(View::Overview);
                }
                self.panel = Panel::None;
            } else if (CLOSE..520).contains(&y) {
                self.panel = Panel::None;
            }
        } else {
            let chart = m.radar.tactical(frame, m.level);
            if let Some(id) = chart.pick(x, y) {
                self.director.focus(id);
                self.panel = Panel::None;
            } else if let Some(pos) = chart.point(x, y) {
                self.director.relocate(pos);
                self.panel = Panel::None;
            }
        }
        true
    }

    pub(super) fn draw_map(&self, d: &mut Deck, frame: &Frame) {
        let m = &self.tactics;
        let map = frame.map();
        d.panel(12, 54, 776, 482, INK);
        let chart = m.radar.tactical(frame, m.level);
        let focus = self
            .director
            .subject(frame)
            .filter(|_| !matches!(self.director.view(), View::Free | View::Overview));
        chart.draw(d, focus, !m.hide_sight);
        d.fill(576, 72, 1, 448, LINE);
        d.text(LEFT, 82, &d.fit(&map.name, WIDTH), WHITE);
        d.text(LEFT, 105, "Floor", PALE);
        d.center(749, 105, "Alive", PALE);
        let height = m.row_height(frame);
        let levels = m.radar.levels(map);
        for row in 0..=levels.len() {
            let level = row.checked_sub(1);
            let y = LEVELS + row as i32 * height;
            let selected = m.level == level;
            let tint = if selected { AQUA } else { WHITE };
            d.fill(LEFT, y, WIDTH, height - 4, LINE);
            if selected {
                d.fill(LEFT, y, 4, height - 4, AQUA);
            }
            let count = frame
                .players
                .iter()
                .filter(|a| {
                    a.visible && a.alive() && level.is_none_or(|i| m.radar.level(map, a.pos) == i)
                })
                .count();
            let title = match level {
                None => "All levels".to_owned(),
                Some(0) => "L1   Ground".to_owned(),
                Some(i) => format!("L{}   +{}", i + 1, levels[i]),
            };
            let mid = y + (height - 4) / 2;
            d.text(LEFT + 12, mid, &title, tint);
            d.center(749, mid, &count.to_string(), tint);
        }
        d.panel(LEFT, LINES, WIDTH, 44, LINE);
        d.text(LEFT + 12, LINES + 22, "Sight lines", WHITE);
        let (tag, tint) = if m.hide_sight {
            ("Off", PALE)
        } else {
            ("On", AQUA)
        };
        d.center(749, LINES + 22, tag, tint);
        if let Some(targets) = objectives(frame) {
            for (i, (label, pos)) in targets.into_iter().enumerate() {
                let x = LEFT + i as i32 * 100;
                let level = m.radar.level(map, pos) + 1;
                d.panel(x, TARGETS, 92, 42, LINE);
                let title = format!("{label}  L{level}");
                if let Some(zone) = map.callout(pos) {
                    d.center(x + 46, TARGETS + 12, &title, GOLD);
                    d.center(x + 46, TARGETS + 30, &d.fit(zone, 84), WHITE);
                } else {
                    d.center(x + 46, TARGETS + 21, &title, GOLD);
                }
            }
        } else {
            d.panel(LEFT, TARGETS, WIDTH, 42, LINE);
            d.center(MID, TARGETS + 21, "Overview", GOLD);
        }
        d.center(MID, 426, "Tap a player to follow", PALE);
        d.center(MID, 448, "Tap terrain to fly there", PALE);
        d.panel(LEFT, CLOSE, WIDTH, 46, AQUA);
        d.center(MID, CLOSE + 23, "M   Close map", INK);
    }
}

impl Tactics {
    fn row_height(&self, frame: &Frame) -> i32 {
        (LINES - 8 - LEVELS) / (self.radar.levels(frame.map()).len() as i32 + 1)
    }
}

fn objectives(frame: &Frame) -> Option<[(&'static str, Point); 2]> {
    let o = &frame.objectives;
    match frame.mode {
        Mode::Competitive => Some([("A", frame.map().sites[0]), ("B", frame.map().sites[1])]),
        Mode::Ctf => Some([("Blue", o.flags[0].pos), ("Red", o.flags[1].pos)]),
        Mode::BattleRoyale => Some([("Zone", o.zone.center), ("Next", o.zone.next_center)]),
        _ => None,
    }
}
