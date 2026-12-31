use super::{layout::Area, Action, Lobby, Target};
use crate::{gpu::ColorDepth, input::Input, options::Options};
use anyhow::{ensure, Context, Result};
use bulanci_core::arena::content;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::mpsc::{self, Receiver, TryRecvError};
use winit::keyboard::KeyCode::*;

#[cfg(test)]
mod tests;

pub(super) const ROWS: usize = 7;

pub(crate) struct Switch {
    path: Option<PathBuf>,
    name: String,
    bot_skill: u16,
}

impl Switch {
    pub(crate) fn command(&self, options: &Options) -> Result<Command> {
        let mut command = Command::new(std::env::current_exe()?);
        command.arg("--arenas");
        if let Some(scale) = options.arena_scale {
            command.arg("--arena-scale").arg(scale.to_string());
        }
        command.arg("--bot-skill").arg(self.bot_skill.to_string());
        for (flag, path) in [
            ("--data", &options.data),
            ("--maps", &options.maps),
            ("--pack", &self.path),
        ] {
            if let Some(path) = path {
                command.arg(flag).arg(
                    path.to_str()
                        .context("Arena packs require a Unicode path")?,
                );
            }
        }
        if !self.name.is_empty() {
            command.arg("--name").arg(&self.name);
        }
        if options.muted {
            command.arg("--mute");
        }
        if options.no_music {
            command.arg("--no-main-menu-bg");
        }
        if options.color_depth == ColorDepth::Rgb565 {
            command.arg("--rgb565");
        }
        if let Some(full) = options.fullscreen {
            command.arg(if full { "--fullscreen" } else { "--windowed" });
        }
        if let Some(seed) = options.seed {
            command.arg("--seed").arg(seed.to_string());
        }
        Ok(command)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Button {
    Back,
    Open,
    Earlier,
    Later,
    Row(usize),
}

impl Button {
    pub(super) fn area(self) -> Area {
        match self {
            Self::Back => Area::new(108, 485, 132, 42),
            Self::Open => Area::new(492, 485, 200, 42),
            Self::Earlier => Area::new(588, 72, 48, 38),
            Self::Later => Area::new(644, 72, 48, 38),
            Self::Row(i) => Area::new(108, 136 + i as i32 * 40, 584, 37),
        }
    }
}

pub(super) struct Entry {
    pub path: Option<PathBuf>,
    pub bytes: Option<u64>,
}

pub(super) fn title(path: Option<&Path>) -> String {
    path.and_then(|path| path.file_stem()).map_or_else(
        || "Built-in arenas".to_string(),
        |name| name.to_string_lossy().into_owned(),
    )
}

fn location(path: &Path) -> PathBuf {
    path.canonicalize().unwrap_or_else(|_| path.to_owned())
}

fn entries(
    folders: impl IntoIterator<Item = PathBuf>,
    extra: impl IntoIterator<Item = PathBuf>,
) -> Vec<Entry> {
    let mut files = BTreeSet::new();
    for dir in folders
        .into_iter()
        .map(|directory| location(&directory))
        .collect::<BTreeSet<_>>()
    {
        let Ok(found) = std::fs::read_dir(dir) else {
            continue;
        };
        for file in found.flatten() {
            let path = file.path();
            if path
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("pack"))
                && path.is_file()
            {
                files.insert(location(&path));
            }
        }
    }
    files.extend(extra);
    let mut list = Vec::from_iter(files);
    list.sort_by_cached_key(|f| title(Some(f)).to_lowercase());
    std::iter::once(Entry {
        path: None,
        bytes: None,
    })
    .chain(list.into_iter().map(|path| Entry {
        bytes: path.metadata().ok().map(|m| m.len()),
        path: Some(path),
    }))
    .collect()
}

pub(super) struct Browser {
    pub files: Vec<Entry>,
    pub selected: usize,
    pub current: usize,
    pub hover: Option<Button>,
    pub error: Option<String>,
    pressed: Option<Button>,
    checking: Option<Receiver<Result<content::PackInfo>>>,
}

enum Outcome {
    Stay,
    Close,
    Load(Option<PathBuf>),
}

impl Browser {
    fn new(drop: Option<PathBuf>) -> Self {
        let active = content::mounted_path().map(location);
        let dropped = drop.as_deref().map(location);
        let mut roots = vec![PathBuf::new()];
        if let Ok(path) = std::env::current_exe() {
            if let Some(dir) = path.parent() {
                roots.push(dir.to_owned());
            }
        }
        if let Some(user) = crate::settings::data_dir() {
            roots.push(user);
        }
        let folders = roots
            .into_iter()
            .flat_map(|p| [p.join("Maps"), p.join("Packs"), p.join(".")])
            .chain(
                active
                    .iter()
                    .chain(&dropped)
                    .filter_map(|path| path.parent().map(Path::to_owned)),
            );
        let files = entries(folders, active.iter().chain(&dropped).cloned());
        let index =
            |p: &Option<PathBuf>| files.iter().position(|f| &f.path == p).unwrap_or_default();
        let current = index(&active);
        Self {
            current,
            selected: if dropped.is_some() {
                index(&dropped)
            } else {
                current
            },
            files,
            hover: None,
            pressed: None,
            error: None,
            checking: None,
        }
    }

    pub fn page(&self) -> usize {
        self.selected / ROWS
    }

    pub fn page_count(&self) -> usize {
        self.files.len().div_ceil(ROWS)
    }

    pub fn busy(&self) -> bool {
        self.checking.is_some()
    }

    pub fn enabled(&self, button: Button) -> bool {
        if button == Button::Back {
            return true;
        }
        if self.busy() {
            return false;
        }
        match button {
            Button::Earlier => self.page() > 0,
            Button::Later => self.page() + 1 < self.page_count(),
            Button::Row(i) => self.page() * ROWS + i < self.files.len(),
            _ => true,
        }
    }

    fn hit(&self, p: (f32, f32)) -> Option<Button> {
        [Button::Back, Button::Open, Button::Earlier, Button::Later]
            .into_iter()
            .chain((0..ROWS).map(Button::Row))
            .find(|&b| self.enabled(b) && b.area().contains(p))
    }

    fn select(&mut self, n: usize) {
        self.selected = n.min(self.files.len() - 1);
        self.error = None;
    }

    fn open(&mut self) -> Result<Outcome> {
        self.error = None;
        let Some(path) = self.files[self.selected].path.clone() else {
            return Ok(if self.current == 0 {
                Outcome::Close
            } else {
                Outcome::Load(None)
            });
        };
        ensure!(
            path.to_str().is_some(),
            "Arena packs require a Unicode path"
        );
        let (sender, receiver) = mpsc::channel();
        std::thread::Builder::new()
            .name("arena pack".into())
            .spawn(move || {
                let _ = sender.send(content::describe(&path));
            })?;
        self.checking = Some(receiver);
        self.hover = None;
        Ok(Outcome::Stay)
    }

    fn update(&mut self, input: &Input) -> Result<Outcome> {
        let key = |k| input.just_pressed(k);
        if key(Escape) {
            return Ok(Outcome::Close);
        }
        let mut clicked = None;
        if input.pointer_cancelled || input.focus_lost {
            self.pressed = None;
            self.hover = None;
        } else {
            if input.left_pressed || input.left_released || input.pointer_moved {
                self.hover = self.hit(input.mouse);
            }
            if input.left_pressed {
                self.pressed = self.hit(input.pressed_at.unwrap_or(input.mouse));
            }
            if input.left_released {
                clicked = self.pressed.take().filter(|&b| self.hover == Some(b));
            }
        }
        if clicked == Some(Button::Back) {
            return Ok(Outcome::Close);
        }
        if let Some(rx) = &self.checking {
            let result = match rx.try_recv() {
                Ok(result) => result,
                Err(TryRecvError::Empty) => return Ok(Outcome::Stay),
                Err(TryRecvError::Disconnected) => Err(anyhow::anyhow!("Could not check the pack")),
            };
            self.checking = None;
            let info = result?;
            if self.current == self.selected && info.id == content::id() {
                return Ok(Outcome::Close);
            }
            return Ok(Outcome::Load(self.files[self.selected].path.clone()));
        }
        match clicked {
            Some(Button::Open) => return self.open(),
            Some(Button::Row(i)) => self.select(self.page() * ROWS + i),
            Some(Button::Earlier) => self.select(self.selected.saturating_sub(ROWS)),
            Some(Button::Later) => self.select(self.selected + ROWS),
            _ if input.wheel > 0. => self.select(self.selected.saturating_sub(1)),
            _ if input.wheel < 0. => self.select(self.selected + 1),
            _ => {}
        }
        for &press in &input.pressed {
            match press {
                Enter | NumpadEnter => return self.open(),
                Home => self.select(0),
                End => self.select(self.files.len() - 1),
                PageUp | ArrowLeft => self.select(self.selected.saturating_sub(ROWS)),
                PageDown | ArrowRight => self.select(self.selected + ROWS),
                ArrowUp => self.select(self.selected.saturating_sub(1)),
                ArrowDown => self.select(self.selected + 1),
                _ => continue,
            }
            self.hover = None;
        }
        Ok(Outcome::Stay)
    }
}

impl Lobby {
    pub(in crate::competition) fn show_packs(&mut self, drop: Option<PathBuf>) {
        self.hover = None;
        self.pressed = None;
        self.editing = None;
        self.focus = Target::Packs;
        self.error = None;
        self.packs = Some(Browser::new(drop));
    }

    pub(super) fn pack_input(&mut self, input: &Input) -> Option<Action> {
        let browser = self.packs.as_mut()?;
        match browser.update(input) {
            Ok(Outcome::Stay) => {}
            Ok(Outcome::Close) => self.packs = None,
            Ok(Outcome::Load(path)) => {
                self.switch = Some(Switch {
                    path,
                    name: self.name.clone(),
                    bot_skill: self.presets[self.selected].bot_skill,
                });
                return Some(Action::Back);
            }
            Err(error) => browser.error = Some(error.root_cause().to_string()),
        }
        None
    }
}
