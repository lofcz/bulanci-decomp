use super::*;
use bulanci_core::levels::STOCK_LEVELS;
use bulanci_core::transport::lobby::{GameChoice, MapPage, RoomCommand, RoomStatus, MAX_LEVELS};
use bulanci_core::transport::{TransferRoute, MAX_ROOM_CHUNKS};

struct Launch {
    revision: u32,
    bytes: Vec<u8>,
    next: u32,
    sent: u32,
    retry: Instant,
}

#[derive(Default)]
pub(super) struct Lobby {
    installed: Vec<u32>,
    manual_confirmation: bool,
    confirming: Option<(u32, Instant)>,
    shared: Vec<u32>,
    status: Option<RoomStatus>,
    next_catalog: Option<Instant>,
    catalog_path: TransferRoute,
    edit: Option<(u32, RoomCommand, Instant)>,
    launch: Option<Launch>,
}

impl Lobby {
    pub(super) fn editing(&self) -> bool {
        self.edit.is_some()
    }

    pub(super) fn status(&self) -> Option<RoomStatus> {
        self.status
    }

    pub(super) fn receive(&mut self, status: RoomStatus) {
        if self.status.is_none_or(|old| old.catalog != status.catalog) {
            self.shared.clear();
            self.next_catalog = None;
            self.catalog_path = TransferRoute::default();
        }
        if self.status.is_none_or(|old| old.request != status.request) {
            self.next_catalog = None;
        }
        if self
            .edit
            .as_ref()
            .is_some_and(|(sequence, _, _)| *sequence <= status.acknowledged)
        {
            self.edit = None;
        }
        if self
            .launch
            .as_ref()
            .is_some_and(|upload| upload.revision != status.revision)
        {
            self.launch = None;
        }
        if !status.started
            || status.confirmed
            || self
                .confirming
                .is_some_and(|(revision, _)| revision != status.revision)
        {
            self.confirming = None;
        }
        if status.started
            && !status.confirmed
            && !self.manual_confirmation
            && self.confirming.is_none()
        {
            self.confirming = Some((status.revision, Instant::now()));
        }
        if status.started {
            self.edit = None;
        }
        self.status = Some(status);
    }

    pub(super) fn page(&mut self, catalog: u32, page: MapPage) {
        let Some(count) = self
            .status
            .filter(|s| s.catalog == catalog)
            .and_then(|s| s.shared_count)
        else {
            return;
        };
        if page.offset as usize + page.keys.len() <= count as usize
            && page.append_to(&mut self.shared)
        {
            self.next_catalog = None;
        }
    }

    pub(super) fn acknowledge(&mut self, revision: u32, next: u32, now: Instant) {
        if let Some(upload) = &mut self.launch {
            if upload.revision == revision && upload.next < next && next <= upload.sent {
                upload.next = next;
                upload.retry = now + RETRY;
            }
        }
    }

    fn messages(&mut self, now: Instant) -> Vec<RoomCommand> {
        let mut messages = Vec::new();
        let Some(status) = self.status else {
            return messages;
        };
        if self.next_catalog.is_none_or(|retry| now >= retry) {
            if let Some(offset) = status.request {
                if let Some(page) = MapPage::from_keys(&self.installed, offset) {
                    messages.push(RoomCommand::Maps(page));
                }
            } else if status
                .shared_count
                .is_some_and(|count| self.shared.len() < count as usize)
            {
                messages.push(RoomCommand::RequestMaps {
                    catalog: status.catalog,
                    offset: self.shared.len() as u16,
                });
            }
            self.next_catalog = Some(now + RETRY);
        }
        if let Some((_, edit, retry)) = &mut self.edit {
            if now >= *retry {
                messages.push(edit.clone());
                *retry = now + RETRY;
            }
        }
        if let Some((revision, when)) = &mut self.confirming {
            if now >= *when {
                messages.push(RoomCommand::Confirm {
                    revision: *revision,
                });
                *when = now + RETRY;
            }
        }
        if let Some(upload) = &mut self.launch {
            let revision = upload.revision;
            if now >= upload.retry {
                upload.sent = upload.next;
                upload.retry = now + RETRY;
                if upload.bytes.is_empty() {
                    messages.push(RoomCommand::Start { revision });
                }
            }
            let count = upload.bytes.len().div_ceil(CHUNK_BYTES) as u32;
            while upload.sent < count && upload.sent < upload.next + TRANSFER_WINDOW as u32 {
                let index = upload.sent;
                let start = index as usize * CHUNK_BYTES;
                let end = (start + CHUNK_BYTES).min(upload.bytes.len());
                messages.push(RoomCommand::Source {
                    revision,
                    index,
                    count,
                    data: upload.bytes[start..end].to_vec(),
                });
                upload.sent += 1;
            }
        }
        messages
    }
}

impl NetworkClient {
    pub fn set_installed_maps(&mut self, keys: impl IntoIterator<Item = u32>) -> io::Result<()> {
        if self.lobby.status.is_some() {
            return Err(invalid("map selection has already begun"));
        }
        let mut catalog: Vec<_> = keys
            .into_iter()
            .filter(|key| *key != 0 && !STOCK_LEVELS.contains(key))
            .collect();
        catalog.sort_unstable();
        catalog.dedup();
        if catalog.len() > MAX_LEVELS {
            return Err(invalid("too many community maps for this room"));
        }
        self.lobby.installed = catalog;
        Ok(())
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn open_lobby(&mut self) -> io::Result<()> {
        self.host
            .as_mut()
            .ok_or_else(|| invalid("only a hosting player can open a lobby"))?
            .open_lobby()
    }

    pub(super) fn accepts_snapshot_config(&self, received: &MatchConfig) -> bool {
        let Some(initial) = self.config.as_ref() else {
            return true;
        };
        if initial == received {
            return true;
        }
        if self.playing
            || self.initial.is_some()
            || self.lobby.status.is_none()
            || (received.community
                && self
                    .lobby
                    .installed
                    .binary_search(&received.map_key)
                    .is_err())
            || received.rules.training
        {
            return false;
        }
        let selected = MatchConfig {
            rules: received.rules,
            map_key: received.map_key,
            content_hash: received.content_hash,
            community: received.community,
            ..initial.clone()
        };
        selected == *received
    }

    pub fn wait_for_start_button(&mut self) {
        self.lobby.manual_confirmation = true;
    }
    pub fn room_status(&self) -> Option<RoomStatus> {
        self.lobby.status
    }

    pub fn shared_maps(&self) -> Option<&[u32]> {
        self.lobby
            .status?
            .shared_count
            .filter(|&count| count as usize == self.lobby.shared.len())
            .map(|_| self.lobby.shared.as_slice())
    }

    pub fn room_pending(&self) -> bool {
        self.lobby.editing() || self.start_pending()
    }

    pub(crate) fn start_pending(&self) -> bool {
        self.lobby.launch.is_some() || self.lobby.confirming.is_some()
    }

    pub fn edit_room(
        &mut self,
        players: Vec<LocalPlayer>,
        choice: Option<GameChoice>,
    ) -> io::Result<()> {
        let room = self
            .lobby
            .status
            .ok_or_else(|| invalid("not in a setup room"))?;
        validate_players(&players)?;
        if room.started
            || players.len() != self.slots.len()
            || players.iter().any(|p| p.color == AUTO_COLOR)
            || self.lobby.launch.is_some()
            || (choice.is_some() && self.slots.first() != Some(&0))
        {
            return Err(invalid("invalid player or room settings"));
        }
        if let Some(selected) = choice {
            if selected.rules.training
                || !(1..=9999).contains(&selected.rules.limit)
                || (!STOCK_LEVELS.contains(&selected.map_key)
                    && !self
                        .shared_maps()
                        .is_some_and(|maps| maps.binary_search(&selected.map_key).is_ok()))
            {
                return Err(invalid("choose an installed map and valid match rules"));
            }
        }
        let sequence = self
            .lobby
            .edit
            .as_ref()
            .map_or(room.acknowledged, |e| e.0)
            .checked_add(1)
            .ok_or_else(|| invalid("room edits exhausted"))?;
        let command = RoomCommand::Edit {
            sequence,
            players,
            choice,
        };
        self.lobby.edit = Some((sequence, command, Instant::now()));
        self.drive_room(Instant::now())
    }

    pub fn start_room(&mut self, source: LevelSource) -> io::Result<()> {
        let room = self
            .lobby
            .status
            .ok_or_else(|| invalid("not in a setup room"))?;
        if !room.can_start
            || self.shared_maps().is_none()
            || self.room_pending()
            || source.map_key() != room.choice.map_key
        {
            return Err(invalid("the lobby is not ready to start"));
        }
        let selected = MatchConfig::for_source(&source).map_err(invalid)?;
        if self.slots.first() != Some(&0) {
            if !room.started
                || !self
                    .config
                    .as_ref()
                    .is_some_and(|cfg| cfg.compatible(&selected))
            {
                return Err(invalid("selected map does not match the host"));
            }
            let now = Instant::now();
            self.lobby.confirming = Some((room.revision, now));
            return self.drive_room(now);
        }
        let bytes = if source.is_stock()
            || self
                .config
                .as_ref()
                .is_some_and(|c| c.compatible(&selected))
        {
            Vec::new()
        } else {
            HostedGame {
                config: selected,
                source,
                interactive: false,
            }
            .encode()?
        };
        if bytes.len().div_ceil(CHUNK_BYTES) > MAX_ROOM_CHUNKS {
            return Err(invalid("selected map is too large"));
        }
        let now = Instant::now();
        self.lobby.launch = Some(Launch {
            revision: room.revision,
            bytes,
            next: 0,
            sent: 0,
            retry: now,
        });
        self.drive_room(now)
    }

    pub(super) fn drive_room(&mut self, now: Instant) -> io::Result<()> {
        if !self.playing
            && !self.recovering
            && self.incoming.is_none()
            && self.initial.is_none()
            && self.lobby.status.is_some()
        {
            let advanced = self.lobby.next_catalog.is_none();
            for message in self.lobby.messages(now) {
                if matches!(
                    message,
                    RoomCommand::Maps(_) | RoomCommand::RequestMaps { .. }
                ) {
                    if let Some(link) = self.link.as_ref().filter(|_| !self.closed) {
                        if advanced {
                            self.lobby.catalog_path.progress(now);
                        }
                        let (to, packet) =
                            self.lobby
                                .catalog_path
                                .packet(link, now, Message::Room(message));
                        send(&self.socket, to, &packet)?;
                        continue;
                    }
                }
                self.send(Message::Room(message))?;
            }
        }
        Ok(())
    }
}
