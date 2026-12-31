use super::super::search::find_maps;
use super::*;
use winit::keyboard::KeyCode::*;

pub(super) const ROWS: usize = 7;

#[derive(Default)]
pub(super) struct Picker {
    text: String,
    matches: Vec<u8>,
    selected: usize,
}

impl Picker {
    pub fn reset(&mut self, selected: u8) {
        self.text.clear();
        self.matches = (0..Level::count()).collect();
        self.selected = usize::from(selected);
    }

    fn filter(&mut self, input: &str) {
        if self.text != input {
            self.text.clear();
            self.text.push_str(input);
            self.matches = find_maps(input);
            self.selected = 0;
        }
    }

    pub fn len(&self) -> usize {
        self.matches.len()
    }

    pub fn selected(&self) -> Option<u8> {
        self.matches.get(self.selected).copied()
    }

    pub fn page(&self) -> usize {
        self.selected / ROWS
    }

    pub fn rows(&self) -> &[u8] {
        let start = self.page() * ROWS;
        &self.matches[start..self.len().min(start + ROWS)]
    }

    fn step(&mut self, n: isize) {
        if self.len() > 0 {
            self.selected = (self.selected as isize + n).rem_euclid(self.len() as isize) as usize;
        }
    }

    fn turn(&mut self, direction: i8) {
        if self.len() > ROWS {
            let pages = self.len().div_ceil(ROWS);
            let page = (self.page() as isize + isize::from(direction)).rem_euclid(pages as isize);
            self.selected = page as usize * ROWS;
        }
    }
}

impl Lobby {
    pub(super) fn searching(&self) -> bool {
        self.editing
            .as_ref()
            .is_some_and(|e| e.field == Field::Search)
    }

    pub(super) fn pick(&mut self, target: Target) {
        let map = match target {
            Target::Result(row) => self.picker.rows().get(row).copied(),
            Target::SearchPage(dir) => {
                self.picker.turn(dir);
                return;
            }
            Target::CloseSearch => Some(self.settings().map),
            _ => None,
        };
        if let Some(id) = map {
            self.presets[self.selected].map = id;
            self.focus = Target::Map(id);
            self.editing = None;
            self.hover = None;
            self.pressed = None;
        }
    }

    pub(super) fn search_keys(&mut self, input: &Input) {
        if let Some(edit) = &self.editing {
            self.picker.filter(&edit.draft);
        }
        let key = |k| input.just_pressed(k);
        if key(Enter) || key(NumpadEnter) {
            self.pick(Target::Result(self.picker.selected % ROWS));
        } else if key(PageUp) || key(PageDown) {
            self.picker.turn(if key(PageUp) { -1 } else { 1 });
        } else if key(ArrowUp) || key(ArrowDown) || key(Tab) || input.wheel != 0. {
            let previous = key(ArrowUp)
                || input.wheel > 0.
                || (key(Tab) && (input.down(ShiftLeft) || input.down(ShiftRight)));
            self.picker.step(if previous { -1 } else { 1 });
        }
    }
}
