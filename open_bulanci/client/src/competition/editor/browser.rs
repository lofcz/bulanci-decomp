use super::project::Location;
use crate::competition::search::{find_maps, fold_map_name};
use crate::input::Input;
use crate::menus::LineEdit;
use winit::keyboard::KeyCode::*;

pub(super) const ROWS: usize = 11;

pub(super) struct Browser {
    entries: Vec<(Location, String)>,
    matches: Vec<usize>,
    pub query: String,
    pub line: LineEdit,
    pub start: usize,
    pub selected: usize,
}

impl Browser {
    pub fn new(entries: Vec<(Location, String)>, now: u64) -> Self {
        let mut line = LineEdit::default();
        line.focus(0, now, false);
        Self {
            matches: (0..entries.len()).collect(),
            entries,
            line,
            query: String::new(),
            selected: 0,
            start: 0,
        }
    }

    pub fn len(&self) -> usize {
        self.matches.len()
    }

    pub fn location(&self, index: usize) -> Option<&Location> {
        self.matches.get(index).map(|&i| &self.entries[i].0)
    }

    pub fn visible(&self) -> impl Iterator<Item = (usize, &Location, &str)> {
        self.matches
            .iter()
            .enumerate()
            .skip(self.start)
            .take(ROWS)
            .map(|(i, &n)| {
                let entry = &self.entries[n];
                (i, &entry.0, entry.1.as_str())
            })
    }

    pub fn scroll(&mut self, by: i32) {
        self.start = self
            .start
            .saturating_add_signed(by as isize)
            .min(self.len().saturating_sub(ROWS));
        self.selected = self.selected.clamp(self.start, self.start + ROWS - 1);
    }

    fn move_by(&mut self, by: isize) {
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
            let words = fold_map_name(&self.query);
            let packed = find_maps(&self.query);
            self.matches.clear();
            let mut templates = [None; u8::MAX as usize + 1];
            for (i, (loc, name)) in self.entries.iter().enumerate() {
                match loc {
                    Location::Template(id) => templates[usize::from(*id)] = Some(i),
                    Location::File(_) => {
                        let filename = fold_map_name(name);
                        if words.split_whitespace().all(|word| filename.contains(word)) {
                            self.matches.push(i);
                        }
                    }
                }
            }
            self.matches.extend(
                packed
                    .into_iter()
                    .filter_map(|id| templates[usize::from(id)]),
            );
            self.selected = 0;
            self.start = 0;
        }
        for key in &input.pressed {
            match key {
                ArrowUp => self.move_by(-1),
                ArrowDown => self.move_by(1),
                PageUp => self.move_by(-(ROWS as isize)),
                PageDown => self.move_by(ROWS as isize),
                _ => {}
            }
        }
    }
}
