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
        let total = net.config().unwrap().capacity;
        let shifted = self.room.as_ref().is_none_or(|room| room.seats != seats);
        if shifted {
            self.close();
            self.room = Some(Room {
                seats: seats.clone(),
                status,
                shared: None,
                sent: roster[seats.clone()].to_owned(),
                choice: status.choice,
                pending: net.room_pending(),
                prompt_since: now_ms,
            });
            self.push(Page::Lobby(Lobby {
                join: first != 0,
                total,
                local,
                network,
                browser: cfg!(target_arch = "wasm32"),
            }));
            self.focus = Some(Target::Color(seats.start));
        }
        let room = self.room.as_mut().unwrap();
        let catalog_changed = shifted
            || room.status.catalog != status.catalog
            || (room.shared.is_none() && net.shared_maps().is_some());
        if catalog_changed {
            room.shared = net.shared_maps().map(<[u32]>::to_vec);
        }
        if shifted || room.status.revision != status.revision {
            self.entries.truncate(roster.len());
            for (slot, player) in roster.iter().enumerate() {
                if !shifted && seats.contains(&slot) && !status.started {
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
        let starting = status.started && !room.status.started;
        let choice_changed = shifted || (room.choice != status.choice && !net.room_pending());
        if choice_changed {
            let round = self.network_round.as_mut().unwrap();
            round.mode = status.choice.rules.mode.into();
            round.weapon_mode = status.choice.rules.weapon_mode;
            round.limits[round.mode as usize] = status.choice.rules.limit;
            round.level = status.choice.map_key;
            room.choice = status.choice;
        }
        room.pending = net.room_pending();
        room.status = status;
        if starting {
            room.prompt_since = now_ms;
            self.chat.blur();
            self.editing = None;
            self.press = None;
            if self.page().is_some_and(|p| matches!(p, Page::Lobby(_))) {
                self.focus = Some(Target::Start);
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
            let round = self.network_round.unwrap();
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
        self.settings.level = config.map_key;
        self.settings.mode = config.rules.mode.into();
        self.settings.weapon_mode = config.rules.weapon_mode;
        self.settings.limits[self.settings.mode as usize] = config.rules.limit;
        setup.level = self.settings.level;
        setup.mode = self.settings.mode;
        setup.weapon_mode = self.settings.weapon_mode;
        setup.limit = self.settings.limit();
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
