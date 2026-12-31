use egui::{CursorIcon, Event, ImeEvent, Modifiers, OutputCommand, PlatformOutput, Pos2, RawInput};
use std::mem;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Instant;
use winit::{
    dpi::{PhysicalPosition, PhysicalSize},
    event::{Ime, WindowEvent},
    window::{CursorIcon as Cursor, Window},
};

mod keyboard;
mod pointer;
#[cfg(test)]
mod tests;

#[derive(Default)]
pub(super) struct Bridge {
    events: Vec<Event>,
    modifiers: Modifiers,
    pointer: Option<Pos2>,
    buttons: Vec<egui::PointerButton>,
    touch: Option<(egui::TouchDeviceId, egui::TouchId)>,
    scrolling: Option<Instant>,
    clipboard: Option<arboard::Clipboard>,
    local_text: Option<String>,
    hovered: Vec<egui::HoveredFile>,
    dropped: Vec<egui::DroppedFileHandle>,
    cursor: Option<CursorIcon>,
    writing: bool,
    start: Option<Instant>,
}

#[derive(Debug)]
struct File(PathBuf);

impl egui::DroppedFile for File {
    fn path(&self) -> &Path {
        &self.0
    }

    fn bytes(&self) -> Result<Vec<u8>, String> {
        std::fs::read(&self.0).map_err(|error| error.to_string())
    }
}

impl Bridge {
    pub(super) fn event(&mut self, window: &Window, event: &WindowEvent, pixels_per_point: f32) {
        let scale = if pixels_per_point.is_finite() && pixels_per_point > 0. {
            pixels_per_point
        } else {
            window.scale_factor() as f32
        };
        self.receive(event, scale);
    }

    fn receive(&mut self, event: &WindowEvent, scale: f32) {
        match event {
            WindowEvent::Focused(focused) => {
                if !focused {
                    self.modify(Modifiers::NONE);
                    self.cancel_pointer();
                    self.hovered.clear();
                }
                self.events.push(Event::WindowFocused(*focused));
            }
            WindowEvent::ModifiersChanged(modifiers) => self.modifiers(modifiers.state()),
            WindowEvent::KeyboardInput {
                event,
                is_synthetic,
                ..
            } => self.key(event, *is_synthetic),
            WindowEvent::Ime(Ime::Preedit(text, selection)) => {
                self.events.push(Event::Ime(preedit(text, *selection)))
            }
            WindowEvent::Ime(Ime::Commit(text)) => {
                self.events.push(Event::Ime(ImeEvent::Commit(text.clone())))
            }
            WindowEvent::HoveredFile(path) => {
                if !self
                    .hovered
                    .iter()
                    .any(|file| file.path.as_ref() == Some(path))
                {
                    self.hovered.push(egui::HoveredFile {
                        path: Some(path.clone()),
                        ..Default::default()
                    });
                }
            }
            WindowEvent::HoveredFileCancelled => self.hovered.clear(),
            WindowEvent::DroppedFile(path) => {
                self.hovered.clear();
                self.dropped.push(Arc::new(File(path.clone())));
            }
            _ => self.pointer_event(event, scale),
        }
    }

    pub(super) fn take(&mut self, window: &Window) -> RawInput {
        let scale = window.scale_factor();
        let size = window.inner_size().to_logical::<f32>(scale);
        let screen = egui::Rect::from_min_size(Pos2::ZERO, egui::vec2(size.width, size.height));
        let now = Instant::now();
        let mut input = RawInput {
            screen_rect: Some(screen),
            time: Some(
                now.duration_since(*self.start.get_or_insert(now))
                    .as_secs_f64(),
            ),
            focused: window.has_focus(),
            events: self.take_events(),
            hovered_files: self.hovered.clone(),
            dropped_files: mem::take(&mut self.dropped),
            ..Default::default()
        };
        if let Some(viewport) = input.viewports.get_mut(&input.viewport_id) {
            viewport.native_pixels_per_point = Some(scale as f32);
            viewport.inner_rect = Some(screen);
            viewport.focused = Some(input.focused);
        }
        input
    }

    fn clipboard(&mut self) -> Option<&mut arboard::Clipboard> {
        if self.clipboard.is_none() {
            self.clipboard = arboard::Clipboard::new().ok();
        }
        self.clipboard.as_mut()
    }

    fn copy(&mut self, text: &str) {
        let sent = self
            .clipboard()
            .is_some_and(|clipboard| clipboard.set_text(text).is_ok());
        self.local_text = (!sent).then(|| text.to_owned());
    }

    fn paste(&mut self) -> Option<String> {
        let text = self
            .local_text
            .clone()
            .or_else(|| self.clipboard()?.get_text().ok())?;
        (!text.is_empty()).then(|| text.replace("\r\n", "\n"))
    }

    pub(super) fn finish(
        &mut self,
        window: &Window,
        output: &PlatformOutput,
        pixels_per_point: f32,
    ) {
        for command in &output.commands {
            if let OutputCommand::CopyText(text) = command {
                self.copy(text);
            }
        }
        if self.cursor != Some(output.cursor_icon) {
            self.cursor = Some(output.cursor_icon);
            let cursor = shape(output.cursor_icon);
            window.set_cursor_visible(cursor.is_some());
            if let Some(cursor) = cursor {
                window.set_cursor(cursor);
            }
        }
        if self.writing != output.ime.is_some() {
            self.writing = output.ime.is_some();
            window.set_ime_allowed(self.writing);
        }
        if let Some(ime) = &output.ime {
            let rect = ime.cursor_rect;
            let position = |v: f32| (v * pixels_per_point).round() as i32;
            let extent = |v: f32| (v * pixels_per_point).ceil().max(1.) as u32;
            window.set_ime_cursor_area(
                PhysicalPosition::new(position(rect.left()), position(rect.top())),
                PhysicalSize::new(extent(rect.width()), extent(rect.height())),
            );
        }
    }
}

fn preedit(text: &str, selection: Option<(usize, usize)>) -> ImeEvent {
    let chars = |offset| text.get(..offset).map(|s| s.chars().count());
    let active_range_chars = selection.and_then(|(a, b)| Some(chars(a)?..chars(b)?));
    ImeEvent::Preedit {
        text: text.to_owned(),
        active_range_chars,
    }
}

fn shape(icon: CursorIcon) -> Option<Cursor> {
    Some(match icon {
        CursorIcon::None => return None,
        CursorIcon::Default => Cursor::Default,
        CursorIcon::ContextMenu => Cursor::ContextMenu,
        CursorIcon::Help => Cursor::Help,
        CursorIcon::PointingHand => Cursor::Pointer,
        CursorIcon::Progress => Cursor::Progress,
        CursorIcon::Wait => Cursor::Wait,
        CursorIcon::Cell => Cursor::Cell,
        CursorIcon::Crosshair => Cursor::Crosshair,
        CursorIcon::Text => Cursor::Text,
        CursorIcon::VerticalText => Cursor::VerticalText,
        CursorIcon::Alias => Cursor::Alias,
        CursorIcon::Copy => Cursor::Copy,
        CursorIcon::Move => Cursor::Move,
        CursorIcon::NoDrop => Cursor::NoDrop,
        CursorIcon::NotAllowed => Cursor::NotAllowed,
        CursorIcon::Grab => Cursor::Grab,
        CursorIcon::Grabbing => Cursor::Grabbing,
        CursorIcon::AllScroll => Cursor::AllScroll,
        CursorIcon::ResizeHorizontal => Cursor::EwResize,
        CursorIcon::ResizeNeSw => Cursor::NeswResize,
        CursorIcon::ResizeNwSe => Cursor::NwseResize,
        CursorIcon::ResizeVertical => Cursor::NsResize,
        CursorIcon::ResizeEast => Cursor::EResize,
        CursorIcon::ResizeSouthEast => Cursor::SeResize,
        CursorIcon::ResizeSouth => Cursor::SResize,
        CursorIcon::ResizeSouthWest => Cursor::SwResize,
        CursorIcon::ResizeWest => Cursor::WResize,
        CursorIcon::ResizeNorthWest => Cursor::NwResize,
        CursorIcon::ResizeNorth => Cursor::NResize,
        CursorIcon::ResizeNorthEast => Cursor::NeResize,
        CursorIcon::ResizeColumn => Cursor::ColResize,
        CursorIcon::ResizeRow => Cursor::RowResize,
        CursorIcon::ZoomIn => Cursor::ZoomIn,
        CursorIcon::ZoomOut => Cursor::ZoomOut,
    })
}
