use super::document::{Document, Id, Kind};
use super::tools::Drag;
use super::view::{dist, Pixel, CENTER};
use super::{Editor, Tab};
use anyhow::{Context, Result};
use bulanci_core::arena::{
    bots::{trace_route, RouteTrace},
    combat::HEIGHT,
    content::{self, Playtest},
    destruction::{State, Terrain},
    map::Map,
    Actor, Frame, Phase, Point, HZ,
};
use std::sync::{
    mpsc::{self, Receiver, TryRecvError},
    Arc, Weak,
};

const LIMIT: u32 = 60 * HZ;
const SOURCES: [Kind; 6] = [
    Kind::Blue,
    Kind::Red,
    Kind::Flag,
    Kind::Site,
    Kind::Drop,
    Kind::Loot,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Action {
    Open,
    Kind(usize),
    Cycle(usize, i32),
    Inspect(usize),
    Swap,
    Frame,
    Team(usize),
    Run,
    Follow,
    Seek,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum End {
    Marker(Id),
    Floor(Point),
}

impl End {
    pub fn point(self, doc: &Document) -> Point {
        match self {
            End::Floor(p) => p,
            End::Marker(id) => super::navigation::at(id.position(&doc.source)),
        }
    }

    pub fn label(self, doc: &Document) -> String {
        match self {
            End::Floor(p) => doc
                .full
                .callout(p)
                .map(str::to_string)
                .unwrap_or_else(|| format!("{}, {}", p.x, p.y)),
            End::Marker(id) => id.name(&doc.source),
        }
    }

    fn cycle(&mut self, doc: &Document, by: i32) {
        let count = |kind: Kind| kind.list(&doc.source).len();
        let k = match self {
            Self::Marker(Id(kind, index)) => {
                let len = count(*kind);
                if by != 0 && len != 0 {
                    *index = (*index as i32 + by).rem_euclid(len as i32) as usize;
                    return;
                }
                SOURCES.iter().position(|k| k == kind).map_or(0, |i| i + 1)
            }
            Self::Floor(_) => 0,
        };
        if let Some(kind) = SOURCES
            .into_iter()
            .cycle()
            .skip(k)
            .take(SOURCES.len())
            .find(|&v| count(v) > 0)
        {
            *self = Self::Marker(Id(kind, 0));
        }
    }

    fn validate(&mut self, doc: &Document) {
        let valid = match *self {
            Self::Marker(Id(kind, i)) => i < kind.list(&doc.source).len(),
            Self::Floor(p) => doc.full.contains_point(p),
        };
        if !valid {
            self.cycle(doc, 0);
        }
    }
}

#[derive(Default)]
pub(super) struct Flow {
    pub lines: Vec<Vec<Point>>,
    pub shortest: i64,
    pub longest: i64,
    pub exposed: usize,
}

pub(super) fn length(points: &[Point]) -> i64 {
    points
        .windows(2)
        .map(|p| (p[0].distance_squared(p[1]) as f64).sqrt())
        .sum::<f64>()
        .round() as i64
}

fn path(map: &Map, start: Point, end: Point) -> Vec<Point> {
    let mut points = map.route(start, end);
    if !points.is_empty() {
        points.insert(0, start)
    }
    points.dedup();
    points
}

fn flow(map: &Map, team: usize, end: Point) -> Flow {
    let intact = State::default();
    let terrain = Terrain::new(map, &intact);
    let eye = Point::new(0, 0, HEIGHT / 2);
    let mut flow = Flow::default();
    for &spawn in &map.spawns[team] {
        let points = path(map, spawn, end);
        if points.is_empty() {
            continue;
        }
        let distance = length(&points);
        if flow.lines.is_empty() || distance < flow.shortest {
            flow.shortest = distance
        }
        flow.longest = flow.longest.max(distance);
        flow.exposed += usize::from(terrain.clear(spawn + eye, end + eye));
        flow.lines.push(points);
    }
    flow
}

#[derive(Default)]
pub(super) struct Routes {
    source: Weak<Map>,
    baked: Option<Playtest>,
    baking: Option<Receiver<Result<Playtest>>>,
    run: Option<Receiver<Result<RouteTrace>>>,
    pub ends: Option<[End; 2]>,
    pub plan: Vec<Point>,
    pub teams: [Flow; 2],
    pub team: Option<usize>,
    pub replay: Option<RouteTrace>,
    pub follow: bool,
    pub error: Option<String>,
}

impl Routes {
    pub fn points(&self, doc: &Document) -> Option<[Point; 2]> {
        self.ends.map(|ends| ends.map(|e| e.point(doc)))
    }

    pub fn status(&self) -> Option<&'static str> {
        if self.baking.is_some() {
            Some("Building navigation...")
        } else if self.run.is_some() {
            Some("Running bot...")
        } else {
            None
        }
    }

    pub fn actor(&self, tick: u32) -> Option<&Actor> {
        let samples = &self.replay.as_ref()?.actors;
        samples.get((tick as usize).min(samples.len().saturating_sub(1)))
    }

    pub fn ticks(&self) -> u32 {
        self.replay
            .as_ref()
            .map_or(0, |r| r.actors.len().saturating_sub(1) as u32)
    }

    pub fn event(&self, tick: u32) -> Option<&'static str> {
        let trace = self.replay.as_ref()?;
        let prev = self.actor(tick.checked_sub(1)?)?;
        let actor = self.actor(tick)?;
        if !actor.alive() && prev.alive() {
            Some("Down")
        } else if trace.portal_entry(tick).is_some() {
            Some("Portal")
        } else if actor.hp < prev.hp {
            Some("Hit")
        } else if trace.impacts.binary_search_by_key(&tick, |p| p.0).is_ok() {
            Some("Impact")
        } else if actor.motion.airborne() != prev.motion.airborne() {
            Some(if actor.motion.airborne() {
                "Jump"
            } else {
                "Landing"
            })
        } else if actor.dash_until > tick && prev.dash_until < tick {
            Some("Dash")
        } else {
            None
        }
    }

    pub fn seek_event(&self, tick: u32, forward: bool) -> u32 {
        if forward {
            (tick.saturating_add(1)..=self.ticks())
                .find(|&at| self.event(at).is_some())
                .unwrap_or_else(|| self.ticks())
        } else {
            (1..tick)
                .rev()
                .find(|&at| self.event(at).is_some())
                .unwrap_or_default()
        }
    }

    pub fn frame(&self, tick: u32) -> Option<Frame> {
        fn snapshot<T: Clone + Default>(updates: &[(u32, T)], tick: u32) -> T {
            updates
                .partition_point(|(at, _)| *at <= tick)
                .checked_sub(1)
                .map(|i| updates[i].1.clone())
                .unwrap_or_default()
        }
        let test = self.baked.as_ref()?;
        let replay = self.replay.as_ref()?;
        let tick = tick.min(self.ticks());
        Some(Frame {
            playtest: Some(test.clone()),
            map: test.map().id,
            tick,
            phase: Phase::Live,
            destruction: snapshot(&replay.impacts, tick),
            interactions: snapshot(&replay.interactions, tick),
            players: vec![self.actor(tick)?.clone()],
            ..Frame::default()
        })
    }

    fn refresh(&mut self, doc: &Document) {
        self.plan.clear();
        self.teams = Default::default();
        self.replay = None;
        self.follow = false;
        if let (Some(test), Some([start, end])) = (&self.baked, self.points(doc)) {
            self.error = None;
            let map = test.map();
            self.plan = path(map, start, end);
            self.teams = std::array::from_fn(|i| flow(map, i, end));
        }
    }

    fn open(&mut self, doc: &Document) -> Result<()> {
        let source = Arc::downgrade(&doc.full);
        let same = Weak::ptr_eq(&self.source, &source);
        let mut ends = self.ends.unwrap_or([
            End::Marker(Id(Kind::Blue, 0)),
            End::Marker(Id(Kind::Flag, 1)),
        ]);
        if let Some(id) = doc.active().filter(|id| SOURCES.contains(&id.0)) {
            ends[0] = End::Marker(id);
        }
        for end in &mut ends {
            end.validate(doc)
        }
        if !same {
            self.source = source;
            self.baked = None;
            self.baking = None;
            self.error = None;
        }
        if !same || self.ends != Some(ends) {
            self.ends = Some(ends);
            self.run = None;
            self.refresh(doc);
        }
        if self.baked.is_none() && self.baking.is_none() {
            if let Some(issue) = doc.issues.first() {
                self.error = Some(issue.message.clone());
                return Ok(());
            }
            let source = doc.source.clone();
            let (send, recv) = mpsc::channel();
            std::thread::Builder::new()
                .name("arena-route-map".into())
                .spawn(move || {
                    let _ = send.send(content::playtest(&source));
                })?;
            self.baking = Some(recv);
        }
        Ok(())
    }

    fn simulate(&mut self, doc: &Document) -> Result<()> {
        let test = self.baked.clone().context("Waiting for navigation")?;
        let [start, end] = self.points(doc).context("Choose two endpoints")?;
        let (send, recv) = mpsc::channel();
        std::thread::Builder::new()
            .name("arena-route-bot".into())
            .spawn(move || {
                let _ = send.send(trace_route(&test, start, end, LIMIT));
            })?;
        self.error = None;
        self.replay = None;
        self.run = Some(recv);
        Ok(())
    }

    fn poll(&mut self, doc: &Document) -> Result<bool> {
        if let Some(rx) = &self.baking {
            let result = rx.try_recv();
            if matches!(result, Err(TryRecvError::Empty)) {
                return Ok(false);
            }
            self.baking = None;
            self.baked = Some(result.context("Route compiler stopped")??);
            self.refresh(doc);
        }
        if let Some(rx) = &self.run {
            let result = rx.try_recv();
            if matches!(result, Err(TryRecvError::Empty)) {
                return Ok(false);
            }
            self.run = None;
            self.replay = Some(result.context("Route simulation stopped")??);
            return Ok(true);
        }
        Ok(false)
    }
}

impl Editor {
    pub(super) fn poll_route(&mut self) {
        if self.tab != Tab::Routes {
            return;
        }
        match self.routes.poll(&self.doc) {
            Ok(true) => {
                self.timeline = 0.;
                self.running = true;
            }
            Err(error) => self.routes.error = Some(format!("{error:#}")),
            _ => {}
        }
        if self.routes.replay.is_some() {
            let end = f64::from(self.routes.ticks());
            if self.timeline >= end {
                self.timeline = end;
                self.running = false;
            }
            if self.routes.follow {
                if let Some(actor) = self.routes.actor(self.timeline as u32) {
                    self.view.pan(self.view.camera.project(actor.pos), CENTER);
                }
            }
        }
    }

    fn frame_route(&mut self) {
        let camera = self.view.camera;
        let mut low = [f32::INFINITY; 2];
        let mut high = [f32::NEG_INFINITY; 2];
        let mut include = |point| {
            let projected = camera.project(point);
            for i in 0..2 {
                low[i] = low[i].min(projected[i]);
                high[i] = high[i].max(projected[i]);
            }
        };
        if let Some(team) = self.routes.team {
            for &p in self.routes.teams[team].lines.iter().flatten() {
                include(p)
            }
        }
        if let Some(trace) = &self.routes.replay {
            for actor in &trace.actors {
                include(actor.pos);
                include(actor.pos + Point::new(0, 0, HEIGHT));
            }
        } else {
            for &p in &self.routes.plan {
                include(p)
            }
            if let Some([a, b]) = self.routes.points(&self.doc) {
                include(a);
                include(b)
            }
        }
        if low[0].is_finite() {
            let center = std::array::from_fn(|i| (low[i] + high[i]) * 0.5);
            let z = self.doc.floor as f32;
            let [x, y] = camera.unproject(center, z);
            let scale = (422. / (high[0] - low[0]).max(1.)).min(334. / (high[1] - low[1]).max(1.));
            self.view.focus([x, y, z], (camera.zoom * scale).min(2.5));
        }
    }

    pub(super) fn route_action(&mut self, action: Action) -> Result<()> {
        if action == Action::Open {
            self.routes.open(&self.doc)?;
            self.reset();
            self.doc.selected.clear();
            self.view.logic = false;
            self.tab = Tab::Routes;
            self.running = false;
            self.timeline = 0.;
            if self.routes.points(&self.doc).is_some_and(|ends| {
                ends.iter()
                    .any(|&p| !self.over_world(self.view.camera.project(p)))
            }) {
                self.routes.follow = false;
                self.frame_route()
            }
            return Ok(());
        }
        let routes = &mut self.routes;
        let Some(ends) = routes.ends.as_mut() else {
            return Ok(());
        };
        match action {
            Action::Open => unreachable!(),
            Action::Kind(i) => ends[i].cycle(&self.doc, 0),
            Action::Cycle(i, by) => ends[i].cycle(&self.doc, by),
            Action::Swap => ends.swap(0, 1),
            Action::Inspect(i) => {
                if let End::Marker(id) = ends[i] {
                    self.reveal(id)?;
                }
                return Ok(());
            }
            Action::Frame => {
                routes.follow = false;
                self.frame_route();
                return Ok(());
            }
            Action::Team(i) => {
                routes.team = if routes.team == Some(i) {
                    None
                } else {
                    Some(i)
                };
                return Ok(());
            }
            Action::Run => {
                if self.doc.sliced {
                    self.doc.change_layer(0, true)?;
                }
                routes.team = None;
                self.timeline = 0.;
                self.running = routes.replay.is_some();
                if !self.running && routes.run.is_none() {
                    routes.simulate(&self.doc)?;
                }
                return Ok(());
            }
            Action::Follow => {
                routes.follow = !routes.follow;
                if routes.follow {
                    if let Some(actor) = routes.actor(self.timeline as u32) {
                        let p = actor.pos;
                        self.view.focus(
                            [p.x as f32, p.y as f32, p.z as f32],
                            self.view.camera.zoom.max(1.),
                        )
                    }
                } else {
                    self.frame_route()
                }
                return Ok(());
            }
            Action::Seek => {
                self.running = false;
                self.drag = Some(Drag::Seek);
                self.seek_route();
                return Ok(());
            }
        }
        routes.run = None;
        routes.refresh(&self.doc);
        self.timeline = 0.;
        self.running = false;
        Ok(())
    }

    pub(super) fn seek_route(&mut self) {
        let t = ((self.cursor[0] - 596.) / 192.).clamp(0., 1.);
        self.timeline = f64::from((t * self.routes.ticks() as f32).round());
    }

    pub(super) fn route_label(&self, point: Pixel) -> Pixel {
        if self.routes.replay.is_none() {
            return point;
        }
        let [x, y] = point;
        let gap = (self.view.camera.zoom * 16. + 13.).max(23.);
        if y + gap < 510. {
            [x, y + gap]
        } else {
            [x + if x > CENTER[0] { -gap } else { gap }, y]
        }
    }

    pub(super) fn start_route(&mut self, start: Pixel, floor_only: bool) {
        let camera = self.view.camera;
        let anchor = self.routes.points(&self.doc).and_then(|points| {
            points
                .into_iter()
                .enumerate()
                .map(|(i, p)| {
                    let at = camera.project(p);
                    (i, dist(start, at).min(dist(start, self.route_label(at))))
                })
                .filter(|&(_, d)| d <= 10.)
                .min_by(|a, b| a.1.total_cmp(&b.1))
                .map(|(i, _)| i)
        });
        self.routes.follow = false;
        self.running = false;
        self.drag = Some(Drag::Route {
            start,
            anchor,
            floor_only,
        });
    }

    pub(super) fn end_route(
        &mut self,
        start: Pixel,
        anchor: Option<usize>,
        floor_only: bool,
    ) -> Result<()> {
        if anchor.is_some() && dist(start, self.cursor) <= 3. {
            return Ok(());
        }
        let map = &self.doc.full;
        let damage = State::default();
        let terrain = Terrain::new(map, &damage);
        let point = |p| -> Result<End> {
            let raw = self.probe_position(p, floor_only);
            if terrain.fits(raw) && terrain.support(raw) == raw.z {
                return Ok(End::Floor(raw));
            }
            let nearest =
                self.doc
                    .landing([raw.x as f32, raw.y as f32, raw.z as f32], None, false)?;
            Ok(End::Floor(nearest))
        };
        let mut ends = self.routes.ends.context("Choose two endpoints")?;
        if let Some(i) = anchor {
            ends[i] = point(self.cursor)?;
        } else if dist(start, self.cursor) > 3. {
            ends = [point(start)?, point(self.cursor)?];
        } else {
            ends[1] = point(self.cursor)?;
        }
        self.routes.ends = Some(ends);
        self.routes.run = None;
        self.routes.refresh(&self.doc);
        self.timeline = 0.;
        Ok(())
    }
}
