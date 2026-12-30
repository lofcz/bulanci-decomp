use super::{
    Field, Lobby, MatchSetup, Menus, Mode, Network, Page, PlayerEntry, Target, STOCK_LEVELS,
};
use crate::network::{LocalPlayer, NetworkClient};
use bulanci_core::transport::lobby::{GameChoice, RoomStatus};
use bulanci_core::transport::{valid_text, MAX_NAME};
use bulanci_core::RoundMode;
use std::io;
use std::ops::Range;

impl From<RoundMode> for Mode {
    fn from(mode: RoundMode) -> Self {
        match mode {
            RoundMode::ScoreLimit => Self::Kills,
            RoundMode::DeathLimit => Self::Lives,
            RoundMode::TimeLimit => Self::Time,
        }
    }
}

pub(super) struct Room {
    pub seats: Range<usize>,
    pub status: RoomStatus,
    shared: Option<Vec<u32>>,
    sent: Vec<LocalPlayer>,
    choice: GameChoice,
    pending: bool,
    prompt_since: u64,
}

struct RoomUpdate<'a> {
    seats: Range<usize>,
    status: RoomStatus,
    roster: &'a [LocalPlayer],
    shared: Option<&'a [u32]>,
    pending: bool,
}

impl Room {
    pub fn available(&self, key: u32) -> bool {
        STOCK_LEVELS.contains(&key)
            || self
                .shared
                .as_ref()
                .map_or(key == self.status.choice.map_key, |shared| {
                    shared.binary_search(&key).is_ok()
                })
    }

    pub fn ready(&self) -> bool {
        self.status.can_start && self.shared.is_some() && !self.pending
    }
}

impl Menus {
    pub(crate) fn installed_maps(&self) -> impl Iterator<Item = u32> + '_ {
        self.levels.iter().map(|map| map.key)
    }

    pub(crate) fn sync_room(&mut self, net: &NetworkClient, network: Network, now_ms: u64) {
        let Some(status) = net.room_status() else {
            return;
        };
        let Some(&first) = net.local_slots().first() else {
            return;
        };
        let local = net.local_slots().len();
        let seats = first as usize..first as usize + local;
        let roster = net.roster();
        if seats.end > roster.len() {
            return;
        }
        let lobby = Lobby {
            join: first != 0,
            total: net.config().unwrap().capacity,
            local,
            network,
            browser: cfg!(target_arch = "wasm32"),
        };
        let update = RoomUpdate {
            seats,
            status,
            roster,
            shared: net.shared_maps(),
            pending: net.room_pending(),
        };
        self.update_room(lobby, update, now_ms);
    }

    fn compact_guest_seats(&mut self, previous: Range<usize>, first: usize) {
        let removed = previous.start - first;
        self.entries.drain(first..previous.start);
        let shift = |slot: &mut usize| {
            if previous.contains(slot) {
                *slot -= removed;
            }
        };
        for target in self
            .focus
            .iter_mut()
            .chain(self.parent_focus.iter_mut().flatten())
        {
            match target {
                Target::Field(Field::Name(slot)) | Target::Color(slot) => shift(slot),
                _ => {}
            }
        }
        if let Some(Field::Name(slot)) = &mut self.editing {
            shift(slot);
        }
        if let Some(Page::InvalidName(slot)) = self.pages.last_mut() {
            shift(slot);
        }
        if matches!(self.press, Some(Target::Controls(_))) {
            self.press = None;
        }
        if matches!(self.hovered, Some((Page::Lobby(_), _))) {
            self.hovered = None;
        }
    }

    fn update_room(&mut self, lobby: Lobby, update: RoomUpdate<'_>, now_ms: u64) {
        let RoomUpdate {
            seats,
            status,
            roster,
            shared,
            pending,
        } = update;
        if let Some(previous) = self.room.as_ref().map(|room| room.seats.clone()) {
            if lobby.join && previous.len() == seats.len() && previous.start > seats.start {
                self.compact_guest_seats(previous, seats.start);
                self.room.as_mut().unwrap().seats = seats.clone();
            }
        }
        let opening = self.room.as_ref().is_none_or(|room| room.seats != seats);
        if opening {
            self.close();
            self.room = Some(Room {
                seats: seats.clone(),
                status,
                shared: None,
                sent: roster[seats.clone()].to_owned(),
                choice: status.choice,
                pending,
                prompt_since: now_ms,
            });
            self.push(Page::Lobby(lobby));
            self.focus = Some(Target::Color(seats.start));
        }
        let room = self.room.as_mut().unwrap();
        let catalog_changed = opening
            || room.status.catalog != status.catalog
            || (room.shared.is_none() && shared.is_some());
        if catalog_changed {
            room.shared = shared.map(<[u32]>::to_vec);
        }
        let roster_changed = opening || room.status.revision != status.revision;
        if roster_changed {
            self.entries.truncate(roster.len());
            for (slot, player) in roster.iter().enumerate() {
                if !opening && seats.contains(&slot) && !status.started {
                    continue;
                }
                let entry = PlayerEntry {
                    name: player.name.clone(),
                    color: player.color,
                };
                if slot < self.entries.len() {
                    self.entries[slot] = entry;
                } else {
                    self.entries.push(entry);
                }
            }
        }
        let starting = status.started && (opening || !room.status.started);
        let choice_changed = opening || starting || (room.choice != status.choice && !pending);
        if choice_changed {
            let round = &mut self.lobby_round;
            round.set_rules(status.choice.rules.mode.into(), status.choice.rules.limit);
            round.weapon_mode = status.choice.rules.weapon_mode;
            round.level = status.choice.map_key;
            room.choice = status.choice;
        }
        room.pending = pending;
        room.status = status;
        if starting {
            room.prompt_since = now_ms;
            room.sent.clone_from_slice(&roster[seats]);
            self.chat.blur();
            if matches!(self.page(), Some(Page::InvalidName(_) | Page::Rules)) {
                self.pop();
            }
            if self.page().is_some_and(|p| matches!(p, Page::Lobby(_))) {
                self.editing = None;
                self.press = None;
                self.scroll_hold = None;
                self.focus = Some(Target::Start);
            } else if let Some(parent) = self.parent_focus.get_mut(1) {
                *parent = Some(Target::Start);
            }
        } else if roster_changed && matches!(self.page(), Some(Page::InvalidName(_))) {
            if let Some((slot, message)) = self.invalid_player() {
                *self.pages.last_mut().unwrap() = Page::InvalidName(slot);
                self.message = message;
            } else {
                let _ = self.back();
            }
        }
        if choice_changed || catalog_changed {
            if choice_changed {
                self.search.clear();
                if self.editing == Some(Field::Search) {
                    self.editing = None;
                }
            }
            self.filter_levels();
        }
    }

    pub(crate) fn send_room_edits(&mut self, net: &mut NetworkClient) -> io::Result<()> {
        let Some(room) = &mut self.room else {
            return Ok(());
        };
        if room.status.started || net.start_pending() {
            return Ok(());
        }
        let entries = &self.entries[room.seats.clone()];
        let mut choice = room.choice;
        let owner = room.seats.start == 0;
        if owner {
            let round = self.lobby_round;
            if room.available(round.level) {
                choice.map_key = round.level;
            }
            choice.rules.limit = round.limit();
            choice.rules.weapon_mode = round.weapon_mode;
            choice.rules.mode = match round.mode {
                Mode::Kills => RoundMode::ScoreLimit,
                Mode::Lives => RoundMode::DeathLimit,
                Mode::Time => RoundMode::TimeLimit,
            };
        }
        let changed = entries
            .iter()
            .zip(&room.sent)
            .any(|(entry, player)| entry.name.trim() != player.name || entry.color != player.color);
        if !changed && choice == room.choice {
            return Ok(());
        }
        if entries.iter().any(|p| !valid_text(p.name.trim(), MAX_NAME)) {
            return Ok(());
        }
        let players: Vec<_> = entries
            .iter()
            .map(|p| LocalPlayer {
                name: p.name.trim().to_owned(),
                color: p.color,
            })
            .collect();
        net.edit_room(players.clone(), owner.then_some(choice))?;
        room.sent = players;
        room.choice = choice;
        room.pending = true;
        Ok(())
    }

    pub(crate) fn accept_room(&mut self, net: &NetworkClient, setup: &mut MatchSetup) {
        let Some(config) = net.config() else {
            return;
        };
        self.cancel_dialog();
        let profiles = self.settings.players_mut(setup.players.len());
        for (profile, &slot) in profiles.iter_mut().zip(net.local_slots()) {
            let player = &net.roster()[slot as usize];
            profile.name.clone_from(&player.name);
            profile.color = player.color;
        }
        setup.players.clone_from_slice(profiles);
        setup.level = config.map_key;
        setup.total = config.capacity;
        setup.mode = config.rules.mode.into();
        setup.weapon_mode = config.rules.weapon_mode;
        setup.limit = config.rules.limit;
        self.remember_round(setup);
    }

    pub(super) fn room_notice(&self, now: u64) -> String {
        let room = self.room.as_ref().unwrap();
        let seats = self.lobby().unwrap().total as usize;
        if self.entries.len() < seats {
            return format!("Připojeno {} / {seats}", self.entries.len());
        }
        if let Some((_, message)) = self.invalid_player() {
            return message;
        }
        if room.shared.is_none() {
            return "Porovnávám levely...".into();
        }
        const PROMPT_BLINK_MS: u64 = 500;
        if room.status.confirmed {
            return "Čekám na ostatní hráče...".into();
        }
        if room.status.started
            && (now.saturating_sub(room.prompt_since) / PROMPT_BLINK_MS).is_multiple_of(2)
        {
            return "Hra je vytvořena, stiskněte Start...".into();
        }
        if !room.status.started && room.seats.start != 0 {
            return "Čekám na hostitele...".into();
        }
        String::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::input::Input;
    use crate::menus::tests::{click, menus, press, replace_text, type_text};
    use crate::menus::MenuAction;
    use winit::keyboard::KeyCode::*;

    const FULL: &[&str] = &["Ada", "Boris", "Cyril", "Dana"];
    const SHORT: &[&str] = &["Ada", "Cyril", "Dana"];

    fn update(
        menu: &mut Menus,
        lobby: Lobby,
        names: &[&str],
        first: usize,
        revision: u32,
        started: bool,
    ) {
        let roster: Vec<_> = names
            .iter()
            .enumerate()
            .map(|(slot, name)| LocalPlayer {
                name: (*name).into(),
                color: slot as u8,
            })
            .collect();
        let status = RoomStatus {
            revision,
            acknowledged: 0,
            choice: GameChoice {
                map_key: STOCK_LEVELS[0],
                rules: Default::default(),
            },
            request: None,
            catalog: revision,
            shared_count: Some(0),
            can_start: (first == 0) != started && names.len() == lobby.total as usize,
            started,
            confirmed: first == 0 && started,
        };
        menu.update_room(
            lobby,
            RoomUpdate {
                seats: first..first + lobby.local,
                status,
                roster: &roster,
                shared: Some(&[]),
                pending: false,
            },
            u64::from(revision) * 100,
        );
    }

    #[test]
    fn guest_name_and_help_caret_move_with_the_local_seats() {
        for browser in [false, true] {
            let lobby = Lobby::parse("setup/join/4/2/lan", browser).unwrap();
            let mut menu = menus();
            update(&mut menu, lobby, FULL, 2, 1, false);
            click(&mut menu, 680, 195);
            replace_text(&mut menu, "Zora");
            press(&mut menu, ArrowLeft);
            press(&mut menu, F1);
            update(&mut menu, lobby, SHORT, 1, 2, false);
            assert_eq!(menu.page(), Some(Page::Help));
            press(&mut menu, Escape);
            assert_eq!(menu.editing, Some(Field::Name(2)));
            type_text(&mut menu, "k");
            assert_eq!(menu.entries[2].name, "Zorka");
            assert_eq!(menu.entries[1].name, "Cyril");
            assert_eq!(menu.entries[0].name, "Ada");
            assert!(!menu.enabled(Target::Field(Field::Name(0))));
        }
    }

    #[test]
    fn compacting_the_roster_keeps_key_capture_on_the_same_local_player() {
        let lobby = Lobby::parse("setup/join/4/2/internet", true).unwrap();
        let mut menu = menus();
        update(&mut menu, lobby, FULL, 2, 1, false);
        click(&mut menu, 550, 196);
        replace_text(&mut menu, "Čeněk");
        click(&mut menu, 680, 230);
        click(&mut menu, 420, 310);
        press(&mut menu, KeyA);
        update(&mut menu, lobby, SHORT, 1, 2, false);
        assert_eq!(menu.page(), Some(Page::Keys(1)));
        assert_eq!(menu.capture, Some(4));
        assert!(menu.message.contains("Čeněk"));
        press(&mut menu, KeyQ);
        assert!(menu.message.contains("Čeněk"));
        press(&mut menu, KeyX);
        assert_eq!(menu.settings.players(2)[1].keys[4], KeyX);
        press(&mut menu, Escape);
        assert_eq!(menu.settings.players(2)[1].keys[4], Numpad0);
        assert_eq!(menu.focus, Some(Target::Controls(1)));
    }

    #[test]
    fn name_warning_follows_a_shifted_guest_and_closes_at_confirmation() {
        let lobby = Lobby::parse("setup/join/4/2/lan", false).unwrap();
        let mut menu = menus();
        update(&mut menu, lobby, FULL, 2, 1, false);
        click(&mut menu, 680, 195);
        replace_text(&mut menu, " ");
        press(&mut menu, Enter);
        assert_eq!(menu.page(), Some(Page::InvalidName(3)));
        update(&mut menu, lobby, SHORT, 1, 2, false);
        assert_eq!(menu.page(), Some(Page::InvalidName(2)));
        assert!(menu.message.contains("3."));
        press(&mut menu, Enter);
        assert_eq!(menu.editing, Some(Field::Name(2)));
        press(&mut menu, Enter);
        update(
            &mut menu,
            lobby,
            &["Ada", "Cyril", "Dana", "Eva"],
            1,
            3,
            true,
        );
        assert_eq!(menu.page(), Some(Page::Lobby(lobby)));
        assert_eq!(menu.focus, Some(Target::Start));
        assert_eq!(menu.entries[2].name, "Dana");
        assert!(matches!(
            press(&mut menu, Enter),
            Some(MenuAction::StartRoom { revision: 3, .. })
        ));
    }

    #[test]
    fn host_rules_follow_roster_updates_until_the_round_is_locked() {
        let lobby = Lobby::parse("setup/create/4/1/lan", false).unwrap();
        let mut menu = menus();
        update(&mut menu, lobby, FULL, 0, 1, false);
        click(&mut menu, 290, 270);
        click(&mut menu, 383, 248);
        click(&mut menu, 584, 322);
        replace_text(&mut menu, "17");
        update(&mut menu, lobby, SHORT, 0, 2, false);
        assert_eq!(menu.page(), Some(Page::Rules));
        assert_eq!(menu.rules.limit(), Some(17));
        assert_eq!(menu.text_input_mode(), Some("numeric"));
        update(&mut menu, lobby, FULL, 0, 3, true);
        assert_eq!(menu.page(), Some(Page::Lobby(lobby)));
        assert_eq!(menu.text_input_mode(), None);
        assert_eq!(menu.selected_round().mode, Mode::Time);
        assert!(!menu.enabled(Target::Rules));
    }

    #[test]
    fn confirmation_shortcuts_respect_chat_and_the_launch_revision() {
        let lobby = Lobby::parse("setup/join/4/2/lan", false).unwrap();
        let mut menu = menus();
        update(&mut menu, lobby, FULL, 2, 1, false);
        click(&mut menu, 680, 195);
        press(&mut menu, F1);
        update(&mut menu, lobby, FULL, 2, 2, true);
        press(&mut menu, Escape);
        assert_eq!(menu.editing, None);
        assert_eq!(menu.focus, Some(Target::Start));
        let mut ctrl_enter = Input::default();
        ctrl_enter.key(ControlLeft, true);
        ctrl_enter.key(Enter, true);
        assert!(menu.update(&ctrl_enter).is_none());
        menu.chat.set_players(vec![(2, 2), (3, 3)]);
        let mut switch = Input::default();
        switch.mouse = (735., 478.);
        switch.button(true);
        switch.mouse = (270., 195.);
        switch.button(false);
        assert!(menu.update(&switch).is_none());
        assert_eq!(menu.focus, Some(Target::Chat));
        type_text(&mut menu, "Ahj");
        press(&mut menu, ArrowLeft);
        press(&mut menu, F1);
        assert_eq!(menu.page(), Some(Page::Help));
        press(&mut menu, Escape);
        type_text(&mut menu, "o");
        assert!(
            matches!(menu.update(&ctrl_enter), Some(MenuAction::SendChat { slot: 3, text }) if text == "Ahoj")
        );
    }
}
