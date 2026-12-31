use super::document::{Id, Kind};
use super::tools::Drag;
use super::view::{dist, Pixel};
use super::{Editor, Tab};
use anyhow::Result;
use bulanci_core::arena::{
    combat::HEIGHT,
    destruction::{ballistic, preview_shot, ShotTrace},
    map::Map,
    Point, Weapon,
};

const CENTER_HEIGHT: i32 = HEIGHT / 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Action {
    Open,
    Weapon(i32),
    Height(usize, i32),
    Reverse,
    Clear,
    Frame,
    Inspect(usize),
    Fire,
}

pub(super) struct Probe {
    pub ends: Option<[Point; 2]>,
    pub offsets: [i32; 2],
    pub weapon: Weapon,
    pub shot: Option<ShotTrace>,
}

impl Default for Probe {
    fn default() -> Self {
        Self {
            ends: None,
            offsets: [CENTER_HEIGHT; 2],
            weapon: Weapon::Sniper,
            shot: None,
        }
    }
}

impl Probe {
    pub fn path(&self) -> Option<[Point; 2]> {
        self.ends.map(|points| {
            std::array::from_fn(|i| {
                let mut p = points[i];
                p.z = (p.z + self.offsets[i]).min(Map::MAX_ELEVATION);
                p
            })
        })
    }

    pub fn hit(&self, i: usize) -> Option<Id> {
        let impact = self.shot.as_ref()?.impacts.get(i)?;
        impact
            .part
            .map(|id| Id(Kind::Part, usize::from(id)))
            .or_else(|| impact.solid.map(|id| Id(Kind::Solid, usize::from(id))))
    }

    fn next_weapon(&mut self, by: i32) {
        let count = Weapon::ALL.len() as i32;
        let i = Weapon::ALL
            .iter()
            .position(|&w| w == self.weapon)
            .unwrap_or_default() as i32;
        for offset in 1..=count {
            let w = Weapon::ALL[(i + by * offset).rem_euclid(count) as usize];
            if ballistic(w) {
                self.weapon = w;
                break;
            }
        }
    }
}

impl Editor {
    fn trace(&mut self) {
        self.logic.preview = false;
        self.running = false;
        self.timeline = 0.;
        self.probe.shot = self
            .probe
            .path()
            .filter(|[a, b]| a != b)
            .and_then(|[a, b]| preview_shot(&self.doc.full, a, b, self.probe.weapon));
    }

    pub(super) fn probe_action(&mut self, action: Action) -> Result<()> {
        let probe = &mut self.probe;
        match action {
            Action::Open => {
                self.reset();
                self.doc.selected.clear();
                self.tab = Tab::Probe;
                self.view.logic = false;
                if !ballistic(self.probe.weapon) {
                    self.probe.next_weapon(1)
                }
                if let Some(ends) = self.probe.ends {
                    if ends.iter().any(|&p| !self.doc.full.contains_point(p)) {
                        self.probe.ends = None;
                    } else if ends
                        .iter()
                        .any(|&p| !self.over_world(self.view.camera.project(p)))
                    {
                        self.probe_action(Action::Frame)?;
                    }
                }
            }
            Action::Weapon(by) => probe.next_weapon(by),
            Action::Height(i, by) => {
                probe.offsets[i] = if by == 0 {
                    CENTER_HEIGHT
                } else {
                    (probe.offsets[i] + by * 4)
                        .clamp(0, Map::MAX_ELEVATION - probe.ends.map_or(0, |p| p[i].z))
                }
            }
            Action::Reverse => {
                if let Some(ends) = &mut probe.ends {
                    ends.swap(0, 1)
                }
                probe.offsets.swap(0, 1);
            }
            Action::Clear => *probe = Probe::default(),
            Action::Inspect(i) => {
                if let Some(id) = probe.hit(i) {
                    self.reveal(id)?;
                }
                return Ok(());
            }
            Action::Frame => {
                if let Some([a, b]) = probe.path() {
                    let camera = self.view.camera;
                    let [x, y] = camera.project(a);
                    let [u, v] = camera.project(b);
                    let scale = (414. / (x - u).abs().max(1.)).min(348. / (y - v).abs().max(1.));
                    let p = a + b;
                    self.view.focus(
                        [p.x as f32 * 0.5, p.y as f32 * 0.5, p.z as f32 * 0.5],
                        (camera.zoom * scale).min(3.),
                    );
                }
                return Ok(());
            }
            Action::Fire => {
                self.timeline = 0.;
                self.logic.preview = !self.logic.preview;
                self.running = self.logic.preview;
                return Ok(());
            }
        }
        self.trace();
        Ok(())
    }

    pub(super) fn probe_position(&self, p: Pixel, floor_only: bool) -> Point {
        let map = &self.doc.full;
        let z = if floor_only {
            self.doc.floor as f32
        } else {
            self.view.height_at(&self.doc, p)
        };
        let [x, y] = self.view.camera.unproject(p, z);
        Point::new(
            (x.round() as i32).clamp(0, map.width - 1),
            (y.round() as i32).clamp(0, map.height - 1),
            z as i32,
        )
    }

    pub(super) fn start_probe(&mut self, p: Pixel, floor_only: bool) {
        let nearby = self.probe.ends.and_then(|ends| {
            ends.into_iter()
                .enumerate()
                .map(|(i, e)| (i, dist(self.view.camera.project(e), p)))
                .filter(|&(_, d)| d <= 10.)
                .min_by(|a, b| a.1.total_cmp(&b.1))
        });
        let anchor = if let Some((i, _)) = nearby {
            i
        } else {
            self.probe.ends = Some([self.probe_position(p, floor_only); 2]);
            self.trace();
            1
        };
        self.drag = Some(Drag::Probe { anchor, floor_only });
    }

    pub(super) fn drag_probe(&mut self, anchor: usize, floor_only: bool) {
        let p = self.probe_position(self.cursor, floor_only);
        if let Some(points) = &mut self.probe.ends {
            if points[anchor] != p {
                points[anchor] = p;
                self.trace();
            }
        }
    }
}
