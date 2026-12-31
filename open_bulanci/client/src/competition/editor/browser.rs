use super::document::{Id, Kind};
use super::project::Location;
use super::{Editor, Tab as Panel};
use crate::competition::search::{find_maps, fold_map_name};
use crate::input::Input;
use crate::menus::LineEdit;
use bulanci_core::arena::{content, map::Map};
use std::collections::BTreeMap;
use winit::keyboard::KeyCode::*;

pub(super) const ROWS: usize = 11;

#[derive(Clone)]
pub(super) enum Target {
    Map(Location),
    Object(Id),
    Mesh(usize),
    Image(usize),
}

struct Entry {
    target: Target,
    name: String,
    terms: String,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Filter {
    Maps,
    All,
    Objects,
    Meshes,
    Images,
}

impl Filter {
    pub fn label(self) -> &'static str {
        match self {
            Self::Maps => "Maps",
            Self::All => "All",
            Self::Objects => "Objects",
            Self::Meshes => "Models",
            Self::Images => "Images",
        }
    }

    fn accepts(self, target: &Target) -> bool {
        match self {
            Self::Maps => matches!(target, Target::Map(_)),
            Self::All => true,
            Self::Objects => matches!(target, Target::Object(_)),
            Self::Meshes => matches!(target, Target::Mesh(_)),
            Self::Images => matches!(target, Target::Image(_)),
        }
    }
}

pub(super) struct Browser {
    entries: Vec<Entry>,
    matches: Vec<usize>,
    pub filter: Filter,
    pub query: String,
    pub line: LineEdit,
    pub start: usize,
    pub selected: usize,
}

impl Browser {
    pub fn new(entries: Vec<(Location, String)>, now: u64) -> Self {
        let entries = entries
            .into_iter()
            .map(|(loc, name)| Entry {
                target: Target::Map(loc),
                terms: fold_map_name(&name),
                name,
            })
            .collect();
        Self::open(entries, Filter::Maps, now)
    }

    pub fn find(editor: &Editor) -> Self {
        let mut entries = Vec::new();
        let source = &editor.doc.source;
        for kind in Kind::ALL {
            for (i, item) in kind.list(source).iter().enumerate() {
                let id = Id(kind, i);
                let mut name = id.name(source);
                let material = if kind == Kind::Solid {
                    item[3].as_str()
                } else {
                    item["material"].as_str()
                };
                if kind == Kind::Part {
                    if let Some(mat) = material {
                        name.push_str(&format!("  /  {mat}"));
                    }
                }
                let surface = material
                    .and_then(|m| {
                        source["surfaces"]
                            .as_array()?
                            .iter()
                            .find(|s| s["material"] == m)
                    })
                    .and_then(|s| s["tag"].as_str())
                    .unwrap_or_default();
                let mesh = item["mesh"].as_str().unwrap_or_default();
                let terms = fold_map_name(&format!("{} {name} {mesh} {surface}", kind.label()));
                entries.push(Entry {
                    target: Target::Object(id),
                    name,
                    terms,
                });
            }
        }
        for (i, &mesh) in editor.meshes.iter().enumerate() {
            entries.push(Entry {
                target: Target::Mesh(i),
                name: mesh.to_owned(),
                terms: fold_map_name(&format!("model {mesh}")),
            });
        }
        let names: BTreeMap<_, _> = (0..Map::count())
            .map(content::info)
            .map(|m| (m.slug.as_str(), m.name.as_str()))
            .collect();
        for (i, &path) in editor.images.iter().enumerate() {
            let name = path
                .strip_prefix("maps/")
                .and_then(|path| path.split_once('/'))
                .and_then(|(slug, file)| names.get(slug).map(|title| format!("{title} / {file}")))
                .unwrap_or_else(|| path.to_owned());
            entries.push(Entry {
                target: Target::Image(i),
                terms: fold_map_name(&format!("image {name} {path}")),
                name,
            });
        }
        let filter = match editor.tab {
            Panel::Assets if editor.browse_images => Filter::Images,
            Panel::Assets => Filter::Meshes,
            Panel::Scene => Filter::Objects,
            _ => Filter::All,
        };
        Self::open(entries, filter, editor.clock.as_millis() as u64)
    }

    fn open(entries: Vec<Entry>, filter: Filter, now: u64) -> Self {
        let mut line = LineEdit::default();
        line.focus(0, now, false);
        let mut browser = Self {
            matches: Vec::new(),
            entries,
            filter,
            line,
            query: String::new(),
            selected: 0,
            start: 0,
        };
        browser.refresh();
        browser
    }

    pub fn cycle(&mut self) {
        self.filter = match self.filter {
            Filter::Maps => return,
            Filter::All => Filter::Objects,
            Filter::Objects => Filter::Meshes,
            Filter::Meshes => Filter::Images,
            Filter::Images => Filter::All,
        };
        self.refresh();
    }

    pub fn len(&self) -> usize {
        self.matches.len()
    }
    pub fn target(&self, index: usize) -> Option<&Target> {
        self.matches.get(index).map(|&i| &self.entries[i].target)
    }

    pub fn visible(&self) -> impl Iterator<Item = (usize, &Target, &str)> {
        self.matches
            .iter()
            .enumerate()
            .skip(self.start)
            .take(ROWS)
            .map(|(i, &n)| {
                let entry = &self.entries[n];
                (i, &entry.target, entry.name.as_str())
            })
    }

    fn refresh(&mut self) {
        let words = fold_map_name(&self.query);
        self.matches.clear();
        let mut templates = [None; u8::MAX as usize + 1];
        for (i, entry) in self.entries.iter().enumerate() {
            if !self.filter.accepts(&entry.target) {
                continue;
            }
            if let Target::Map(Location::Template(id)) = &entry.target {
                templates[usize::from(*id)] = Some(i);
                continue;
            }
            if words.split_whitespace().all(|word| {
                if let (Target::Object(id), Some(index)) = (
                    &entry.target,
                    word.strip_prefix('#').and_then(|n| n.parse::<usize>().ok()),
                ) {
                    id.1 + 1 == index
                } else {
                    entry.terms.contains(word)
                }
            }) {
                self.matches.push(i);
            }
        }
        if self.filter == Filter::Maps {
            self.matches.extend(
                find_maps(&self.query)
                    .into_iter()
                    .filter_map(|id| templates[usize::from(id)]),
            );
        }
        self.selected = 0;
        self.start = 0;
    }

    pub fn scroll(&mut self, by: i32) {
        self.start = self
            .start
            .saturating_add_signed(by as isize)
            .min(self.len().saturating_sub(ROWS));
        self.selected = self.selected.clamp(self.start, self.start + ROWS - 1);
    }

    fn move_by(&mut self, by: isize) {
        if by.unsigned_abs() >= ROWS {
            self.start = self
                .start
                .saturating_add_signed(by)
                .min(self.len().saturating_sub(ROWS));
        }
        self.selected = self
            .selected
            .saturating_add_signed(by)
            .min(self.len().saturating_sub(1));
        self.start = self
            .start
            .clamp(self.selected.saturating_sub(ROWS - 1), self.selected);
    }

    pub fn type_search(&mut self, input: &Input, now: u64) {
        let before = self.query.clone();
        self.line.edit(
            &mut self.query,
            input,
            now,
            |ch| !ch.is_control(),
            |s| s.len() <= 96,
        );
        if self.query != before {
            self.refresh();
        }
        for key in &input.pressed {
            match key {
                Tab => self.cycle(),
                ArrowUp => self.move_by(-1),
                ArrowDown => self.move_by(1),
                PageUp => self.move_by(-(ROWS as isize)),
                PageDown => self.move_by(ROWS as isize),
                _ => {}
            }
        }
    }
}
