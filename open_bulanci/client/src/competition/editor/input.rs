use super::browser::{Browser, Target};
use super::project::{
    collection::{Collection, Edit},
    slug,
};
use super::tools::{Drag, Tool};
use super::view::{Pixel, CENTER};
use super::{Action, Cmd, Editor, Leave, Modal};
use crate::input::Input;
use crate::menus::LineEdit;
use anyhow::{Context, Result};
use bulanci_core::arena::Settings;
use winit::keyboard::{KeyCode, KeyCode::*};

const SHIFT: &[KeyCode] = &[ShiftLeft, ShiftRight];
const CONTROL: &[KeyCode] = &[ControlLeft, ControlRight, SuperLeft, SuperRight];
const ALT: &[KeyCode] = &[AltLeft, AltRight];

fn modifier(input: &Input, keys: &[KeyCode]) -> bool {
    keys.iter()
        .any(|&key| input.down(key) || input.just_pressed(key))
}

fn shift(input: &Input) -> bool {
    modifier(input, SHIFT)
}
fn control(input: &Input) -> bool {
    modifier(input, CONTROL)
}
fn alt(input: &Input) -> bool {
    modifier(input, ALT)
}

impl Editor {
    pub(super) fn prompt(&mut self, field: Option<usize>, title: &str, draft: String) {
        let mut line = LineEdit::default();
        line.focus(draft.len(), self.clock.as_millis() as u64, true);
        self.modal = Some(Modal::Edit {
            field,
            title: title.into(),
            draft,
            line,
        });
    }

    fn perform(&mut self, cmd: Cmd, append: bool) -> Result<Action> {
        self.notice = None;
        match cmd {
            Cmd::Exit => return self.leave(Leave::Exit, false),
            Cmd::New => return self.leave(Leave::New, false),
            Cmd::Open => {
                self.modal = Some(Modal::Open(Browser::new(
                    self.project.entries(),
                    self.clock.as_millis() as u64,
                )))
            }
            Cmd::Find => {
                self.modal = Some(Modal::Open(Browser::find(self)));
            }
            Cmd::CycleSearch => {
                if let Some(Modal::Open(browser)) = &mut self.modal {
                    browser.cycle();
                }
            }
            Cmd::Save => {
                self.project.save(&mut self.doc)?;
                self.announce(format!("Saved {}", self.project.path.display()), false);
            }
            Cmd::SaveAs => {
                let name = self.project.next_name(slug(&self.doc.source));
                self.prompt(None, "Save a copy", name);
            }
            Cmd::Pack => {
                self.notice = None;
                self.modal = Some(Modal::Pack(Collection::open(&self.project, &self.doc)?));
            }
            Cmd::PackEdit(edit) => {
                if let Some(Modal::Pack(pack)) = &mut self.modal {
                    if edit == Edit::Export {
                        self.job = pack.start(&self.project, &self.doc)?;
                    } else {
                        pack.apply(edit, self.clock.as_millis() as u64);
                    }
                }
            }
            Cmd::Play | Cmd::Compile => {
                let settings = (cmd == Cmd::Play).then(|| Settings::new(self.mode));
                self.job = Some(self.project.start(&self.doc, settings)?);
            }
            Cmd::Help => self.modal = Some(Modal::Help),
            Cmd::Cancel => self.modal = None,
            Cmd::Confirm => {
                if let Some(Modal::Confirm(next)) = self.modal.take() {
                    return self.leave(next, true);
                }
            }
            Cmd::Accept => {
                if let Some(Modal::Edit { field, draft, .. }) = &self.modal {
                    let text = draft.clone();
                    if let Some(index) = *field {
                        self.modify(index, 0, Some(&text))?;
                    } else {
                        self.project.save_as(&mut self.doc, text.trim())?;
                        self.announce(format!("Saved {}", self.project.path.display()), false);
                    }
                    self.modal = None;
                }
            }
            Cmd::Load(i) => {
                if let Some(Modal::Open(browser)) = &self.modal {
                    let target = browser.target(i).context("No such result")?.clone();
                    match target {
                        Target::Map(location) => return self.leave(Leave::Load(location), false),
                        Target::Object(id) => {
                            self.reveal(id)?;
                            self.modal = None;
                        }
                        Target::Image(i) | Target::Mesh(i) => {
                            let image = matches!(target, Target::Image(_));
                            self.modal = None;
                            self.tab = super::Tab::Assets;
                            self.scroll = i.saturating_sub(6);
                            self.browse_images = image;
                            self.stamp = None;
                            self.tool = Tool::Select;
                            self.view.logic = false;
                            self.view.pins = None;
                            return self
                                .perform(if image { Cmd::Image(i) } else { Cmd::Asset(i) }, false);
                        }
                    }
                }
            }
            Cmd::Undo | Cmd::Redo => {
                let redo = cmd == Cmd::Redo;
                if self.doc.can_step(redo) {
                    let label = self.doc.undo(redo)?;
                    self.reset();
                    self.announce(
                        format!("{}  ·  {label}", if redo { "Redo" } else { "Undo" }),
                        false,
                    );
                }
            }
            Cmd::Clone => {
                if !self.doc.selected.is_empty() {
                    self.doc.duplicate(self.view.grid)?;
                    self.reset();
                }
            }
            Cmd::Delete => {
                self.doc.delete()?;
                self.reset();
            }
            Cmd::Probe(action) => self.probe_action(action)?,
            Cmd::Route(action) => self.route_action(action)?,
            Cmd::Focus if self.tab == super::Tab::Routes => {
                self.route_action(super::routes::Action::Frame)?
            }
            Cmd::Focus if self.tab == super::Tab::Probe => {
                self.probe_action(super::probe::Action::Frame)?
            }
            Cmd::Focus => self.view.frame_selection(&self.doc),
            Cmd::Fit => self.view.fit(&self.doc),
            Cmd::Top => self.view.top(),
            Cmd::Zoom(step) => self.view.zoom(CENTER, step as f32),
            Cmd::Grid => self.view.draw_grid = !self.view.draw_grid,
            Cmd::Snap => {
                self.view.grid = if self.view.grid >= 128 {
                    1
                } else {
                    self.view.grid * 2
                }
            }
            Cmd::Markers => self.view.markers = !self.view.markers,
            Cmd::Animate => {
                if self.tab == super::Tab::Routes && self.timeline >= f64::from(self.routes.ticks())
                {
                    self.timeline = 0.;
                }
                self.running = !self.running;
                if self.running
                    && matches!(
                        self.doc.active(),
                        Some(super::document::Id(super::document::Kind::Actor, _))
                    )
                {
                    self.logic.damage = u16::MAX;
                }
            }
            Cmd::Step(by) if append && self.tab == super::Tab::Routes => {
                self.running = false;
                self.timeline = f64::from(self.routes.seek_event(self.timeline as u32, by > 0));
            }
            Cmd::Step(by) => {
                self.running = false;
                self.timeline = (self.timeline.floor() + f64::from(by)).max(0.);
                if self.tab == super::Tab::Routes {
                    self.timeline = self.timeline.min(f64::from(self.routes.ticks()))
                }
                self.sync_actor();
            }
            Cmd::Rewind => {
                self.running = false;
                self.timeline = 0.;
                self.sync_actor();
            }
            Cmd::Slice | Cmd::Floor(_) => {
                let step = if let Cmd::Floor(n) = cmd { n } else { 0 };
                let old = self.doc.floor;
                self.doc.change_layer(step, cmd == Cmd::Slice)?;
                self.view.camera.center[2] += (self.doc.floor - old) as f32;
            }
            Cmd::Tab(tab) => {
                if matches!(self.tab, super::Tab::Probe | super::Tab::Routes) {
                    self.reset()
                }
                self.scroll = 0;
                self.tab = tab;
                self.view.logic = tab == super::Tab::Logic;
                self.view.pins = None;
                self.tool = Tool::Select;
            }
            Cmd::Tool(Tool::Logic(kind)) => self.logic_tool(kind)?,
            Cmd::Tool(tool) => self.choose_tool(tool),
            Cmd::Opponents => self.open_roster(),
            Cmd::Planes => {
                if !self.view.planes {
                    self.doc.planes()?;
                }
                self.view.planes = !self.view.planes;
            }
            Cmd::FitPins => {
                let n = self.doc.fit_pins()?;
                let unit = if n == 1 { "marker" } else { "markers" };
                self.announce(format!("Refitted {n} {unit}"), false);
            }
            Cmd::LogicList(kind) => {
                self.scroll = 0;
                self.filter = Some(kind);
                self.tab = super::Tab::Scene;
                self.tool = Tool::Select;
                self.view.logic = true;
                self.view.pins = Some(kind);
            }
            Cmd::Select(id) => self.select(id, append),
            Cmd::Asset(i) => {
                self.asset = i;
                self.tool = Tool::Mesh;
            }
            Cmd::BrowseImages(images) => {
                self.browse_images = images;
                self.scroll = 0;
                self.stamp = None;
                self.tool = Tool::Select;
            }
            Cmd::Image(i) => {
                let path = self.images.get(i).context("No such image")?;
                self.modal = Some(Modal::Image(super::ui::images::Sheet::open(path)?));
            }
            Cmd::FullImage => {
                if let Some(Modal::Image(sheet)) = &mut self.modal {
                    sheet.clear();
                }
            }
            Cmd::FloorArt | Cmd::Atlas | Cmd::Sprite | Cmd::AnimateImage => {
                if let Some(Modal::Image(sheet)) = &self.modal {
                    let stamp = sheet.stamp();
                    if matches!(cmd, Cmd::Sprite | Cmd::AnimateImage) {
                        self.stamp = Some(stamp);
                        self.tool = if cmd == Cmd::AnimateImage {
                            Tool::Logic(super::document::Kind::Actor)
                        } else {
                            Tool::Sprite
                        };
                    } else {
                        let field = if cmd == Cmd::FloorArt {
                            "ground_texture"
                        } else {
                            "atlas"
                        };
                        self.doc.edit("Change artwork", |s, _| {
                            s[field] = serde_json::json!(stamp.atlas);
                            Ok(())
                        })?;
                        self.doc.selected.clear();
                        self.reset();
                    }
                    self.modal = None;
                }
            }
            Cmd::Property(i, d) => self.modify(i, d, None)?,
            Cmd::Locate => {
                let issues = &self.doc.issues;
                let index = if matches!(self.modal, Some(Modal::Pack(_))) {
                    self.modal = None;
                    0
                } else {
                    issues
                        .iter()
                        .position(|issue| Some(issue.target) == self.doc.active())
                        .map_or(0, |i| (i + 1) % issues.len())
                };
                if let Some(issue) = issues.get(index).cloned() {
                    if self.doc.sliced {
                        self.doc.change_layer(0, true)?;
                    }
                    self.select(issue.target, false);
                    self.announce(issue.message, true);
                }
            }
            Cmd::Scroll(d) => self.scroll_panel(d),
            Cmd::Map => {
                self.doc.selected.clear();
                self.reset();
            }
            Cmd::Filter(d) => {
                let kinds = super::document::Kind::ALL;
                let current = self
                    .filter
                    .and_then(|k| kinds.iter().position(|v| *v == k))
                    .map_or(0, |i| i + 1);
                let index = (current as i32 + d).rem_euclid(kinds.len() as i32 + 1);
                self.filter = (index > 0).then(|| kinds[index as usize - 1]);
                self.scroll = 0;
            }
            Cmd::Attach => self.bind(true)?,
            Cmd::Collider(kind) => self.collider(kind)?,
            Cmd::Unlink => self.bind(false)?,
            Cmd::Owner => {
                if let Some(owner) = self.doc.active().and_then(|id| id.owner(&self.doc.source)) {
                    self.reveal(owner)?;
                }
            }
        }
        Ok(Action::None)
    }

    fn hotkey(&mut self, code: KeyCode, control: bool, shift: bool) -> Result<Option<Cmd>> {
        let cmd = if control {
            match code {
                KeyF => Cmd::Find,
                KeyS if shift => Cmd::SaveAs,
                KeyS => Cmd::Save,
                KeyO => Cmd::Open,
                KeyN => Cmd::New,
                KeyB if shift => Cmd::Pack,
                KeyB => Cmd::Compile,
                KeyD => Cmd::Clone,
                KeyZ if shift => Cmd::Redo,
                KeyY => Cmd::Redo,
                KeyZ => Cmd::Undo,
                _ => return Ok(None),
            }
        } else {
            match code {
                KeyH | F1 => Cmd::Help,
                F5 => Cmd::Play,
                KeyF => Cmd::Focus,
                Home => Cmd::Fit,
                KeyG => Cmd::Grid,
                KeyN => Cmd::Snap,
                KeyM => Cmd::Markers,
                KeyI => Cmd::Tab(super::Tab::Logic),
                KeyV => Cmd::Planes,
                KeyT => Cmd::Probe(super::probe::Action::Open),
                KeyR => Cmd::Route(super::routes::Action::Open),
                KeyK => Cmd::Animate,
                KeyJ => Cmd::Rewind,
                BracketLeft => Cmd::Step(-1),
                BracketRight => Cmd::Step(1),
                KeyP => Cmd::Top,
                PageUp => Cmd::Floor(1),
                PageDown => Cmd::Floor(-1),
                KeyL => Cmd::Slice,
                Delete | Backspace => Cmd::Delete,
                Minus => Cmd::Zoom(-1),
                Equal => Cmd::Zoom(1),
                ArrowRight | ArrowLeft | ArrowDown | ArrowUp => {
                    let x = i32::from(code == ArrowRight) - i32::from(code == ArrowLeft);
                    let y = i32::from(code == ArrowDown) - i32::from(code == ArrowUp);
                    if self.doc.selected.is_empty() {
                        self.view.pan([0., 0.], [-32. * x as f32, -32. * y as f32]);
                    } else if shift {
                        self.doc
                            .translate([0., 0., ((x - y) * self.view.grid) as f32])?;
                    } else {
                        let step = self.horizontal_grid() as f32;
                        self.doc.translate([x as f32 * step, y as f32 * step, 0.])?;
                    }
                    return Ok(None);
                }
                _ => {
                    let digits = [
                        Digit1, Digit2, Digit3, Digit4, Digit5, Digit6, Digit7, Digit8, Digit9,
                        Digit0,
                    ];
                    return Ok(digits
                        .iter()
                        .position(|&digit| code == digit)
                        .map(|i| Cmd::Tool(Tool::ALL[i])));
                }
            }
        };
        Ok(Some(cmd))
    }

    fn handle_collection(&mut self, input: &Input, press: Option<Pixel>) -> Result<Action> {
        if let Some(cmd) = press.and_then(|at| self.button_at(at)) {
            let action = self.perform(cmd, false)?;
            if input.text.is_empty() || cmd != Cmd::PackEdit(Edit::Name) {
                return Ok(action);
            }
        }
        let Some(Modal::Pack(pack)) = &mut self.modal else {
            return Ok(Action::None);
        };
        let now = self.clock.as_millis() as u64;
        if pack.typing {
            pack.line.edit(
                &mut pack.stem,
                input,
                now,
                |ch| !ch.is_control(),
                |s| s.len() <= 80,
            );
        }
        for (i, key) in input.pressed.iter().copied().enumerate() {
            if key == KeyB && input.modifier_at_press(i, CONTROL) {
                return self.perform(Cmd::PackEdit(Edit::Export), false);
            }
            if pack.typing {
                if matches!(key, Tab | Enter | NumpadEnter) {
                    pack.typing = false;
                }
                continue;
            }
            match key {
                Tab => pack.apply(Edit::Name, now),
                Space | Enter | NumpadEnter => pack.apply(Edit::Toggle(pack.cursor), now),
                ArrowUp | ArrowDown => {
                    let by = if key == ArrowUp { -1 } else { 1 };
                    if input.modifier_at_press(i, SHIFT) {
                        pack.apply(Edit::Move(by), now);
                    } else {
                        pack.navigate(by);
                    }
                }
                PageUp => pack.apply(Edit::Page(-1), now),
                PageDown => pack.apply(Edit::Page(1), now),
                Home => pack.navigate(i32::MIN),
                End => pack.navigate(i32::MAX),
                KeyA if input.modifier_at_press(i, CONTROL) && !pack.loading() => {
                    pack.apply(Edit::All(true), now)
                }
                _ => {}
            }
        }
        if input.wheel != 0. {
            pack.scroll(-input.wheel.round() as i32 * 2);
        }
        Ok(Action::None)
    }

    fn handle_modal(&mut self, input: &Input, press: Option<Pixel>) -> Result<Action> {
        if input.just_pressed(Escape) || input.right_pressed_at.is_some() {
            return self.perform(Cmd::Cancel, false);
        }
        if matches!(self.modal, Some(Modal::Pack(_))) {
            return self.handle_collection(input, press);
        }
        if let Some(Modal::Open(browser)) = &mut self.modal {
            browser.type_search(input, self.clock.as_millis() as u64);
        }
        if let Some(Modal::Edit { line, draft, .. }) = &mut self.modal {
            line.edit(
                draft,
                input,
                self.clock.as_millis() as u64,
                |c| !c.is_control(),
                |s| s.len() <= 160,
            );
        }
        if let Some(cmd) = press.and_then(|at| self.button_at(at)) {
            return self.perform(cmd, false);
        }
        if let Some(Modal::Image(sheet)) = &mut self.modal {
            sheet.select(press, self.cursor, input.left_down);
            return Ok(Action::None);
        }
        if input.just_pressed(Enter) || input.just_pressed(NumpadEnter) {
            match self.modal {
                Some(Modal::Open(ref browser)) if browser.len() > 0 => {
                    return self.perform(Cmd::Load(browser.selected), false)
                }
                Some(Modal::Edit { .. }) => return self.perform(Cmd::Accept, false),
                Some(Modal::Help) => self.modal = None,
                _ => {}
            }
        }
        if input.wheel != 0. {
            self.scroll_panel(-input.wheel.round() as i32 * 2);
        }
        Ok(Action::None)
    }

    pub(super) fn handle(&mut self, input: &Input, dt: f32) -> Result<Action> {
        if self.drag.is_none() {
            self.view.advance(dt);
        }
        if input.focus_lost || input.pointer_cancelled || !input.focused() {
            self.drag = None;
            return Ok(Action::None);
        }
        let press = input
            .pressed_at
            .map(Pixel::from)
            .or_else(|| (input.left_pressed && input.inside).then_some(self.cursor));
        if self.modal.is_some() {
            return self.handle_modal(input, press);
        }
        if input.just_pressed(Tab) || self.clean_view && input.just_pressed(Escape) {
            self.clean_view = !self.clean_view;
            self.drag = None;
            return Ok(Action::None);
        }
        if self.clean_view {
            return Ok(Action::None);
        }
        if input.just_pressed(Escape) || input.right_pressed_at.is_some() {
            if self.drag.take().is_some() {
                return Ok(Action::None);
            }
            if matches!(self.tab, super::Tab::Probe | super::Tab::Routes)
                || self.tool != Tool::Select
                || !self.doc.selected.is_empty()
            {
                self.reset();
                self.doc.selected.clear();
                return Ok(Action::None);
            }
            if input.just_pressed(Escape) {
                return self.perform(Cmd::Exit, false);
            }
        }
        if self.drag.is_some() && !input.left_down {
            self.track_drag(input)?;
        }
        if self.drag.is_none() {
            if !control(input) {
                let turn = i32::from(input.down(KeyE)) - i32::from(input.down(KeyQ));
                if turn != 0 {
                    self.view.orbit(turn as f32 * dt * 1.6, 0.);
                }
            }
            if !input.text.is_empty() {
                if let Some(cmd) = press.and_then(|at| self.button_at(at)) {
                    let editing = match cmd {
                        Cmd::Property(row, 0) => {
                            self.rows().get(row).is_some_and(|field| field.editable())
                        }
                        Cmd::SaveAs | Cmd::Open | Cmd::Find => true,
                        _ => false,
                    };
                    if editing {
                        self.perform(cmd, false)?;
                        return self.handle_modal(input, None);
                    }
                }
            }
            for (at, &code) in input.pressed.iter().enumerate() {
                if CONTROL.contains(&code) || SHIFT.contains(&code) || ALT.contains(&code) {
                    continue;
                }
                let ctrl = input.modifier_at_press(at, CONTROL);
                let shift = input.modifier_at_press(at, SHIFT);
                if let Some(cmd) = self.hotkey(code, ctrl, shift)? {
                    let action = self.perform(cmd, shift)?;
                    if !input.text.is_empty()
                        && matches!(self.modal, Some(Modal::Open(_) | Modal::Edit { .. }))
                    {
                        return self.handle_modal(input, None);
                    }
                    if self.modal.is_some() || self.job.is_some() || !matches!(action, Action::None)
                    {
                        return Ok(action);
                    }
                }
            }
            if self.inside && input.wheel != 0. {
                if self.cursor[0] >= super::ui::PANEL as f32 {
                    self.scroll_panel(
                        -(input.wheel.abs().ceil() * input.wheel.signum()) as i32 * 2,
                    );
                } else if self.over_world(self.cursor) {
                    self.view.zoom(self.cursor, input.wheel.clamp(-5., 5.));
                }
            }
            if let Some(at) = press {
                if let Some(cmd) = self.button_at(at) {
                    return self.perform(cmd, shift(input));
                }
                if !self.over_world(at) {
                    return Ok(Action::None);
                }
                if input.down(Space) || self.tool == Tool::Pan {
                    self.routes.follow = false;
                    self.drag = Some(Drag::Pan(at));
                } else if alt(input) || self.tool == Tool::Orbit {
                    self.drag = Some(Drag::Orbit(at));
                } else if self.tab == super::Tab::Routes {
                    self.start_route(at, control(input));
                } else if self.tab == super::Tab::Probe {
                    self.start_probe(at, control(input));
                } else if self.tool.places() {
                    let point = self.placement(at, control(input));
                    self.drag = Some(Drag::Place { point, start: at });
                } else {
                    self.pick(at, shift(input), control(input));
                }
            }
        }
        self.track_drag(input)?;
        Ok(Action::None)
    }

    fn track_drag(&mut self, input: &Input) -> Result<()> {
        if let Some(drag) = self.drag {
            match drag {
                Drag::Seek => self.seek_route(),
                Drag::Probe { anchor, floor_only } => self.drag_probe(anchor, floor_only),
                Drag::Orbit(at) => {
                    self.view.orbit(
                        (self.cursor[0] - at[0]) * 0.011,
                        (self.cursor[1] - at[1]) * 0.008,
                    );
                    self.drag = Some(Drag::Orbit(self.cursor));
                }
                Drag::Pan(at) => {
                    self.view.pan(at, self.cursor);
                    self.drag = Some(Drag::Pan(self.cursor));
                }
                _ => {}
            }
            if input.left_released || !input.left_down {
                self.drag = None;
                if self.inside || matches!(drag, Drag::Box { .. }) {
                    self.end_drag(drag, shift(input))?;
                }
            }
        }
        Ok(())
    }
}
