use super::super::lobby::{GameChoice, MapPage, RoomCommand, RoomStatus};
use super::*;
use crate::levels::STOCK_LEVELS;

#[derive(Default)]
pub(super) struct Member {
    keys: Vec<u32>,
    complete: bool,
    acknowledged: u32,
    confirmed: bool,
}

pub(super) struct Lobby {
    choice: GameChoice,
    started: bool,
    revision: u32,
    catalog: u32,
    shared: Option<Vec<u32>>,
    upload: Option<Upload>,
}

struct Upload {
    count: u32,
    next: u32,
    pending: HashMap<u32, Vec<u8>>,
    bytes: Vec<u8>,
}

impl Lobby {
    fn available(&self, key: u32) -> bool {
        STOCK_LEVELS.contains(&key)
            || self
                .shared
                .as_ref()
                .is_some_and(|maps| maps.binary_search(&key).is_ok())
    }

    fn changed(&mut self) {
        self.revision = self.revision.wrapping_add(1).max(1);
        self.upload = None;
    }
}

impl GameHost {
    pub fn open_lobby(&mut self) -> io::Result<()> {
        if !self.embedded || self.authority.is_some() || self.clients.len() > 1 {
            return Err(invalid("only a hosting player can open a setup room"));
        }
        self.lobby = Some(Lobby {
            choice: GameChoice {
                map_key: self.config.map_key,
                rules: self.config.rules,
            },
            started: false,
            revision: 1,
            catalog: 1,
            shared: None,
            upload: None,
        });
        self.send_lobby(Instant::now())
    }

    pub(super) fn refresh_catalog(&mut self) {
        let Some(room) = &mut self.lobby else { return };
        room.changed();
        room.started = false;
        for player in &mut self.clients {
            player.member.confirmed = false;
        }
        room.catalog = room.catalog.wrapping_add(1).max(1);
        room.shared = None;
        let Some((owner, guests)) = self.clients.split_first() else {
            return;
        };
        if !owner.member.complete || guests.iter().any(|peer| !peer.member.complete) {
            return;
        }
        let mut common = owner.member.keys.clone();
        for other in guests {
            common.retain(|key| other.member.keys.binary_search(key).is_ok());
        }
        room.shared = Some(common);
        if !room.available(room.choice.map_key) {
            room.choice.map_key = STOCK_LEVELS[0];
        }
    }

    pub(super) fn room_status(&self, client: &Participant) -> Option<RoomStatus> {
        let room = self.lobby.as_ref()?;
        let roster = self.roster();
        Some(RoomStatus {
            revision: room.revision,
            acknowledged: client.member.acknowledged,
            choice: room.choice,
            request: (!client.member.complete).then_some(client.member.keys.len() as u16),
            catalog: room.catalog,
            shared_count: room.shared.as_ref().map(|maps| maps.len() as u16),
            started: room.started,
            confirmed: client.member.confirmed,
            can_start: !client.member.confirmed
                && (client.slot == 0 || room.started)
                && room.shared.is_some()
                && roster.len() == self.config.capacity as usize
                && !roster
                    .iter()
                    .enumerate()
                    .any(|(i, p)| roster[..i].iter().any(|other| p.name == other.name)),
        })
    }

    fn edit_room(
        &mut self,
        index: usize,
        sequence: u32,
        players: Vec<LocalPlayer>,
        choice: Option<GameChoice>,
    ) {
        let client = &mut self.clients[index];
        if client.member.acknowledged >= sequence
            || players.len() != client.players.len()
            || validate_players(&players).is_err()
            || players.iter().any(|p| p.color == AUTO_COLOR)
        {
            return;
        }
        client.member.acknowledged = sequence;
        let room = self.lobby.as_mut().unwrap();
        if room.started {
            return;
        }
        let mut changed = client.players != players;
        client.players = players;
        if let Some(game) = choice.filter(|g| {
            index == 0
                && !g.rules.training
                && (1..=9999).contains(&g.rules.limit)
                && room.available(g.map_key)
        }) {
            changed |= game != room.choice;
            room.choice = game;
        }
        if changed {
            room.changed();
        }
    }

    fn launch(&mut self, source: LevelSource, now: Instant) -> io::Result<()> {
        let choice = self.lobby.as_ref().unwrap().choice;
        if source.map_key() != choice.map_key
            || source.is_stock() != STOCK_LEVELS.contains(&choice.map_key)
        {
            return self.send_lobby(now);
        }
        let base = MatchConfig::for_source(&source).map_err(invalid)?;
        self.config = MatchConfig {
            rules: choice.rules,
            map_key: base.map_key,
            community: base.community,
            content_hash: base.content_hash,
            ..self.config.clone()
        };
        self.source = (!source.is_stock()).then_some(source);
        let room = self.lobby.as_mut().unwrap();
        room.changed();
        room.started = true;
        self.clients[0].member.confirmed = true;
        self.send_lobby(now)
    }

    fn upload_source(
        &mut self,
        revision: u32,
        index: u32,
        count: u32,
        data: Vec<u8>,
        now: Instant,
    ) -> io::Result<()> {
        if count == 0
            || count as usize > MAX_ROOM_CHUNKS
            || index >= count
            || data.is_empty()
            || data.len() > CHUNK_BYTES
            || (index + 1 < count && data.len() != CHUNK_BYTES)
        {
            return Ok(());
        }
        let room = self.lobby.as_mut().unwrap();
        let upload = room.upload.get_or_insert_with(|| Upload {
            count,
            next: 0,
            pending: HashMap::new(),
            bytes: Vec::new(),
        });
        if count != upload.count {
            return Ok(());
        }
        if index >= upload.next && index - upload.next < TRANSFER_WINDOW as u32 {
            upload.pending.entry(index).or_insert(data);
            while let Some(chunk) = upload.pending.remove(&upload.next) {
                upload.bytes.extend(chunk);
                upload.next += 1;
            }
        }
        if upload.next < count {
            return self.clients[0].send(
                &self.socket,
                now,
                Message::SourceAck {
                    revision,
                    next: upload.next,
                },
            );
        }
        let data = room.upload.take().unwrap();
        match HostedGame::decode(&data.bytes) {
            Ok(level)
                if level.source.map_key() == room.choice.map_key
                    && level.source.validate().is_ok() =>
            {
                self.launch(level.source, now)
            }
            _ => {
                room.changed();
                self.send_lobby(now)
            }
        }
    }

    pub(super) fn room_command(
        &mut self,
        index: usize,
        cmd: RoomCommand,
        now: Instant,
        relayed: bool,
    ) -> io::Result<()> {
        let member = &self.clients[index];
        let room = self.lobby.as_ref().unwrap();
        match cmd {
            RoomCommand::Maps(page) => {
                let member = &mut self.clients[index].member;
                let last = page.last;
                if !member.complete && page.append_to(&mut member.keys) && last {
                    member.complete = true;
                    self.refresh_catalog();
                }
            }
            RoomCommand::RequestMaps { catalog, offset } => {
                if let Some(page) = room
                    .shared
                    .as_ref()
                    .filter(|_| room.catalog == catalog)
                    .and_then(|keys| MapPage::from_keys(keys, offset))
                {
                    let route = if relayed {
                        Route::Relay
                    } else {
                        member.link.route(now)
                    };
                    let (to, packet) = member
                        .link
                        .packet_on(route, Message::SharedMaps { catalog, page });
                    return send(&self.socket, to, &packet);
                }
            }
            RoomCommand::Edit {
                sequence,
                players,
                choice,
            } => self.edit_room(index, sequence, players, choice),
            RoomCommand::Confirm { revision }
                if index > 0 && room.started && revision == room.revision =>
            {
                self.clients[index].member.confirmed = true;
                if self.clients.iter().all(|c| c.member.confirmed) {
                    return self.start_if_full(now);
                }
            }
            RoomCommand::Start { revision } | RoomCommand::Source { revision, .. }
                if index == 0
                    && revision == room.revision
                    && self.room_status(member).is_some_and(|s| s.can_start) =>
            {
                let key = room.choice.map_key;
                if STOCK_LEVELS.contains(&key) {
                    return self.launch(LevelSource::stock(key).map_err(invalid)?, now);
                }
                if let RoomCommand::Source {
                    index, count, data, ..
                } = cmd
                {
                    return self.upload_source(revision, index, count, data, now);
                }
                if let Some(level) = self.source.as_ref().filter(|level| level.map_key() == key) {
                    return self.launch(level.clone(), now);
                }
            }
            _ => {}
        }
        self.send_lobby(now)
    }
}
