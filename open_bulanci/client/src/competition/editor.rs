mod audit;
mod browser;
mod cutout;
mod document;
mod handles;
mod input;
mod interactions;
mod logic;
mod navigation;
mod probe;
mod project;
mod properties;
mod routes;
mod tools;
mod ui;
mod view;

#[cfg(test)]
mod tests;

use super::{world, Font};
use crate::gfx::Canvas;
use crate::input::Input;
use crate::menus::LineEdit;
use anyhow::{Context, Result};
use bulanci_core::arena::{scenery, Mode, Settings};
use document::{Document, Id};
use project::{Location, Project, Worker};
use std::path::Path;
use std::sync::mpsc::TryRecvError;
use std::time::Duration;
use tools::{Drag, Tool};
use view::{Pixel, View};

pub(super) enum Action {
    Play(Settings, bulanci_core::arena::content::Playtest),
    Exit,
    None,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tab {
    Inspect,
    Scene,
    Logic,
    Assets,
    Probe,
    Routes,
}

#[derive(Clone)]
enum Leave {
    New,
    Load(Location),
    Exit,
}

enum Modal {
    Image(ui::images::Sheet),
    Help,
    Open(browser::Browser),
    Pack(project::collection::Collection),
    Confirm(Leave),
    Edit {
        field: Option<usize>,
        title: String,
        draft: String,
        line: LineEdit,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Cmd {
    New,
    Open,
    Save,
    SaveAs,
    Compile,
    Pack,
    PackEdit(project::collection::Edit),
    Play,
    Exit,
    Help,
    Cancel,
    Confirm,
    Accept,
    Load(usize),
    Find,
    CycleSearch,
    Undo,
    Redo,
    Clone,
    Delete,
    Focus,
    Fit,
    Zoom(i32),
    Top,
    Grid,
    Snap,
    Markers,
    Animate,
    Step(i32),
    Rewind,
    Slice,
    Floor(i32),
    Tab(Tab),
    Tool(Tool),
    Select(Id),
    Asset(usize),
    BrowseImages(bool),
    Image(usize),
    FullImage,
    Atlas,
    FloorArt,
    Sprite,
    AnimateImage,
    LogicList(document::Kind),
    Planes,
    Probe(probe::Action),
    Route(routes::Action),
    FitPins,
    Opponents,
    Property(usize, i32),
    Scroll(i32),
    Unlink,
    Attach,
    Collider(document::Kind),
    Owner,
    Filter(i32),
    Map,
    Locate,
}

pub(super) struct Editor {
    project: Project,
    doc: Document,
    view: View,
    meshes: Vec<&'static str>,
    images: Vec<&'static str>,
    lighting: Vec<&'static str>,
    browse_images: bool,
    stamp: Option<ui::images::Stamp>,
    asset: usize,
    mode: Mode,
    tool: Tool,
    tab: Tab,
    scroll: usize,
    filter: Option<document::Kind>,
    logic: logic::Controls,
    probe: probe::Probe,
    routes: routes::Routes,
    cursor: Pixel,
    drag: Option<Drag>,
    modal: Option<Modal>,
    job: Option<Worker>,
    clock: Duration,
    timeline: f64,
    running: bool,
    notice: Option<(String, bool, Duration)>,
    clean_view: bool,
    inside: bool,
}

impl Editor {
    pub(super) fn open(path: &Path, map: u8) -> Result<Self> {
        let (project, doc) = Project::open(path, map)?;
        let view = View::new(&doc);
        Ok(Self {
            project,
            doc,
            view,
            meshes: scenery::meshes(),
            images: bulanci_core::arena::content::files("")
                .into_iter()
                .filter(|name| name.ends_with(".png"))
                .collect(),
            lighting: bulanci_core::arena::content::files("lighting/")
                .into_iter()
                .filter_map(|path| path.strip_prefix("lighting/")?.strip_suffix(".json"))
                .filter(|name| !name.is_empty())
                .collect(),
            browse_images: false,
            stamp: None,
            asset: 0,
            mode: Mode::default(),
            tool: Tool::Select,
            tab: Tab::Inspect,
            scroll: 0,
            filter: None,
            logic: logic::Controls::default(),
            probe: probe::Probe::default(),
            routes: routes::Routes::default(),
            cursor: view::CENTER,
            drag: None,
            modal: None,
            job: None,
            clock: Duration::ZERO,
            timeline: 0.,
            running: false,
            notice: None,
            clean_view: false,
            inside: false,
        })
    }

    fn announce(&mut self, text: impl Into<String>, error: bool) {
        self.notice = Some((
            text.into(),
            error,
            self.clock + Duration::from_secs(if error { 8 } else { 4 }),
        ));
    }

    fn leave(&mut self, where_to: Leave, confirmed: bool) -> Result<Action> {
        if self.doc.dirty && !confirmed {
            self.modal = Some(Modal::Confirm(where_to));
            return Ok(Action::None);
        }
        let (project, doc) = match where_to {
            Leave::Exit => return Ok(Action::Exit),
            Leave::Load(location) => self.project.load(&location)?,
            Leave::New => self.project.blank(&self.doc)?,
        };
        self.doc = doc;
        self.project = project;
        self.view = View::new(&self.doc);
        self.probe = probe::Probe::default();
        self.routes = routes::Routes::default();
        self.timeline = 0.;
        self.running = false;
        self.reset();
        self.modal = None;
        self.notice = None;
        Ok(Action::None)
    }

    fn reset(&mut self) {
        self.stamp = None;
        if self.logic.preview || self.tab == Tab::Routes {
            self.running = false;
        }
        self.logic = logic::Controls::default();
        self.view.pins = None;
        self.view.logic = self.doc.active().is_some_and(|id| id.0.logic());
        self.tab = Tab::Inspect;
        self.scroll = 0;
        self.tool = Tool::Select;
        self.drag = None;
    }

    fn refresh(&mut self, input: &Input, dt: Duration) -> Result<Action> {
        self.clock += dt;
        if self.running && input.focused() && self.modal.is_none() && self.job.is_none() {
            self.timeline += dt.as_secs_f64() * f64::from(bulanci_core::arena::HZ);
            self.sync_actor();
        }
        self.poll_route();
        if self
            .notice
            .as_ref()
            .is_some_and(|(_, _, end)| *end <= self.clock)
        {
            self.notice = None;
        }
        self.cursor = input.mouse.into();
        self.inside = input.inside;
        if let Some(Modal::Pack(pack)) = &mut self.modal {
            pack.poll();
        }
        if let Some(worker) = &self.job {
            let msg = worker.receiver.try_recv();
            if let Err(TryRecvError::Empty) = msg {
                return Ok(Action::None);
            }
            let output = worker.output.clone();
            self.job = None;
            if let Some((settings, playtest)) = msg.context("Map compiler stopped")?? {
                return Ok(Action::Play(settings, playtest));
            }
            self.modal = None;
            let file = output.context("Missing pack filename")?;
            self.announce(format!("Built {}", file.display()), false);
            return Ok(Action::None);
        }
        self.handle(input, dt.as_secs_f32())
    }

    pub(super) fn update(&mut self, input: &Input, dt: Duration) -> Action {
        match self.refresh(input, dt) {
            Ok(action) => action,
            Err(e) => {
                self.drag = None;
                if let Some(Modal::Pack(pack)) = &mut self.modal {
                    pack.failure = Some(format!("{e:#}"));
                } else {
                    self.announce(format!("{e:#}"), true);
                }
                Action::None
            }
        }
    }

    pub(super) fn draw(&self, canvas: &mut Canvas, font: &Font, cast: &super::studio::Cast) {
        let runner = if self.tab == Tab::Routes && !self.doc.sliced {
            self.routes.frame(self.timeline as u32)
        } else {
            None
        };
        canvas.world = Some(if let Some(frame) = runner {
            let camera = self.view.camera;
            let mut scene = world::Scene::preview_state(
                camera,
                self.doc.map.clone(),
                self.doc.revision,
                frame.tick,
                &frame.interactions,
                &frame.destruction,
            );
            scene.focus(frame.players[0].pos);
            cast.scene(&mut scene, camera, &frame, None);
            scene
        } else {
            self.preview_scene()
        });
        if !self.clean_view || self.modal.is_some() || self.job.is_some() {
            self.paint(canvas, font);
        }
    }
}
