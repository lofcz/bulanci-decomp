use super::*;
use crate::competition::search::{find_maps, fold_map_name};
use crate::menus::LineEdit;

#[derive(Default)]
pub(super) struct Search {
    text: String,
    matches: Vec<u8>,
    phrase: String,
    editor: Option<LineEdit>,
}

fn clock(frame: &Frame) -> u64 {
    u64::from(frame.tick) * 1000 / u64::from(HZ)
}

impl Ballot {
    pub fn query(&self) -> Option<&str> {
        self.search
            .editor
            .as_ref()
            .map(|_| self.search.text.as_str())
    }

    pub fn blur(&mut self) -> bool {
        self.search.editor.take().is_some()
    }

    pub(super) fn set_filter(&mut self, f: &Frame, local: u8) {
        if self.kick {
            self.search.phrase = fold_map_name(self.search.text.trim());
        } else {
            self.search.matches = find_maps(&self.search.text);
        }
        self.selected = self.options(f, local).first().copied();
    }

    pub(super) fn options(&self, frame: &Frame, local: u8) -> Vec<VoteCommand> {
        if !self.kick {
            return self
                .search
                .matches
                .iter()
                .copied()
                .filter(|&id| id != frame.map)
                .map(VoteCommand::Map)
                .collect();
        }
        let Some(caller) = frame.player(local) else {
            return Vec::new();
        };
        let query = &self.search.phrase;
        frame
            .players
            .iter()
            .filter(|p| {
                p.id != local && p.connected && !p.bot && !p.kicked && p.team == caller.team
            })
            .filter(|p| query.is_empty() || fold_map_name(&p.name).contains(query))
            .map(|p| VoteCommand::Kick(p.id))
            .collect()
    }

    fn edit(&mut self, f: &Frame, local: u8, input: &Input) -> bool {
        let Some(line) = &mut self.search.editor else {
            return false;
        };
        let text = &mut self.search.text;
        if !input.edit_keys.is_empty() || !input.text.is_empty() {
            let previous = text.clone();
            line.edit(
                text,
                input,
                clock(f),
                |ch| !ch.is_control(),
                |s| s.len() <= 128,
            );
            if previous != *text {
                self.set_filter(f, local);
            }
        }
        if [Escape, Enter, NumpadEnter, Tab]
            .iter()
            .any(|&key| input.just_pressed(key))
        {
            self.blur();
            return true;
        }
        false
    }

    pub(super) fn filter_input(
        &mut self,
        f: &Frame,
        local: u8,
        input: &Input,
        click: Option<(i32, i32)>,
    ) -> bool {
        #[cfg(any(test, target_arch = "wasm32"))]
        if self.search.editor.is_some() {
            while let Some(edit) = crate::input::keyboard::next_edit() {
                if self.edit(f, local, &edit) {
                    crate::input::keyboard::clear();
                    return true;
                }
            }
        }
        let enter = input.just_pressed(Slash) || input.just_pressed(KeyF);
        if matches!(click, Some((523..=563, 85..=125))) && !self.search.text.is_empty() {
            self.search.text.clear();
            self.set_filter(f, local);
            self.search.editor = None;
            return true;
        }
        if (enter && self.search.editor.is_none()) || matches!(click, Some((290..=563, 85..=125))) {
            let line = self.search.editor.get_or_insert_default();
            line.focus(
                self.search.text.len(),
                clock(f),
                !self.search.text.is_empty(),
            );
            return true;
        }
        let done = self.edit(f, local, input);
        if click.is_some() {
            self.blur();
        }
        done
    }

    pub(super) fn draw_filter(&self, d: &mut Deck, f: &Frame) {
        d.fill(290, 88, 274, 34, LINE);
        let text = self.search.text.as_str();
        let hot = self.search.editor.is_some();
        let tint = if hot { GOLD } else { PALE };
        if let Some(line) = &self.search.editor {
            d.edit_line(text, line, clock(f), [302, 105, 212], false);
            d.fill(290, 120, 274, 2, GOLD);
        } else if text.is_empty() {
            d.text(
                302,
                105,
                if self.kick {
                    "F   Find player"
                } else {
                    "F   Find map or #ID"
                },
                tint,
            );
        } else {
            d.text(302, 105, &d.fit(text, 212), WHITE);
        }
        if !text.is_empty() {
            d.fill(522, 94, 1, 22, LINE);
            d.center(543, 105, "x", tint);
        }
    }

    pub(super) fn filtered(&self) -> bool {
        !self.search.text.trim().is_empty()
    }
}
