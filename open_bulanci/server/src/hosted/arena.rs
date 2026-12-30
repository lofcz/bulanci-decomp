use super::{Broker, Engine, Hosted, Member, Room, MAX_HOSTED_ROOMS};
use crate::Cancellation;
use bulanci_core::{
    arena::{
        host::Host,
        net::{SNAPSHOT_INTERVAL, SPECTATOR_DELAY},
        wire::{broker::Hosting, Refusal},
        wire_id, Command, Phase, Settings, HZ,
    },
    transport::{random_token, valid_room, Packet, Token},
};
use std::collections::HashMap;
use std::io;
use std::net::SocketAddr;
use std::time::{Duration, Instant};

#[cfg(test)]
mod tests;

const MAX_CHALLENGES: usize = 4 * MAX_HOSTED_ROOMS;
const CHALLENGE_TIMEOUT: Duration = Duration::from_secs(3);
const MAX_STEPS: u32 = 3;
const MAX_DURATION: Duration = Duration::from_secs(4 * 60 * 60);

#[derive(PartialEq, Eq)]
struct Request {
    room: String,
    key: Token,
    settings: Settings,
    watch: bool,
}

pub(crate) struct Challenge {
    request: Request,
    cookie: Token,
    opened: Instant,
}

impl Challenge {
    pub(crate) fn valid(&self, now: Instant) -> bool {
        now.saturating_duration_since(self.opened) < CHALLENGE_TIMEOUT
    }
    pub(crate) fn matches(&self, key: Token) -> bool {
        self.request.key == key
    }
}

pub(super) struct Managed {
    host: Host,
    settings: Settings,
    watch: bool,
    started: Option<Instant>,
    finished: Option<u32>,
}

impl Managed {
    pub(super) fn started(&self) -> bool {
        self.started.is_some()
    }

    pub(super) fn poll(&mut self, now: Instant) -> io::Result<Option<&'static str>> {
        self.host.poll().map_err(io::Error::other)?;
        if !self.started() {
            if self.host.owner_joined() {
                self.started = Some(now);
            }
            return Ok(None);
        }
        if !self.host.owner_present() {
            return Ok(Some("Host left the room"));
        }
        let elapsed = now.saturating_duration_since(self.started.unwrap());
        if elapsed >= MAX_DURATION {
            return Ok(Some("Arena time limit reached"));
        }
        let target = (elapsed.as_nanos() * u128::from(HZ) / 1_000_000_000) as u32;
        let due = target.saturating_sub(self.host.frame().tick).min(MAX_STEPS);
        for _ in 0..due {
            let frame = self
                .host
                .step(Command::default())
                .map_err(io::Error::other)?;
            if frame.phase == Phase::Finished {
                let ended = *self.finished.get_or_insert(frame.tick);
                if frame.tick - ended >= SPECTATOR_DELAY + 2 * SNAPSHOT_INTERVAL {
                    return Ok(Some("The match has ended"));
                }
            }
        }
        Ok(None)
    }
}

impl Broker {
    pub(crate) fn hosting(
        &mut self,
        from: SocketAddr,
        message: Hosting<'_>,
        now: Instant,
    ) -> io::Result<()> {
        let (room, key, settings, watch, cookie) = match message {
            Hosting::Detached { key } => return self.detach_arena(from, key, now),
            Hosting::Challenge { .. } => return Ok(()),
            Hosting::Create {
                room,
                key,
                settings,
                watch,
                cookie,
                build,
            } => {
                if build != wire_id() {
                    return self.deny(from, key, Refusal::Version.message());
                }
                (room, key, settings, watch, cookie)
            }
        };
        if self.cancellations.contains_key(&Cancellation::Lease(key))
            || self
                .cancellations
                .contains_key(&Cancellation::Endpoint(from, key))
        {
            return Ok(());
        }
        if !valid_room(room) || settings.validate().is_err() {
            return self.deny(from, key, "Invalid arena room or match settings");
        }
        if let Some(active) = self.rooms.get(room) {
            if active.hosted.as_ref().is_some_and(|h|h.owned_by(from,key) && matches!(&h.game,Engine::Arena(game) if game.settings==settings && game.watch==watch)) {
                return self.handle_request(Packet::Find{room:room.to_owned(),key,relay_only:true},from,now,true);
            }
            return self.deny(from, key, "Room name already in use");
        }

        if self.hosted_limit == 0 {
            return self.deny(from, key, "Managed rooms disabled on this broker");
        }
        if self.uploads.values().any(|u| u.reserves(room)) {
            return self.deny(from, key, "Room name already in use");
        }
        if self.leases.contains_key(&key) {
            return self.deny(from, key, "Lease belongs to another room");
        }
        if self.uploads.len() + self.hosted_count() >= self.hosted_limit || self.at_capacity() {
            return self.deny(from, key, "No hosted rooms available");
        }
        let request = Request {
            room: room.to_owned(),
            key,
            settings,
            watch,
        };
        let reserved = self
            .arena_challenges
            .get(&from)
            .filter(|c| c.valid(now) && c.request == request);
        if reserved.is_none_or(|c| Some(c.cookie) != cookie) {
            let cookie = if let Some(challenge) = reserved {
                challenge.cookie
            } else {
                if self.arena_challenges.len() >= MAX_CHALLENGES
                    && !self.arena_challenges.contains_key(&from)
                {
                    return self.deny(from, key, "Too many pending room requests");
                }
                let cookie = random_token()?;
                self.arena_challenges.insert(
                    from,
                    Challenge {
                        request,
                        cookie,
                        opened: now,
                    },
                );
                cookie
            };
            let data = Hosting::Challenge { key, cookie }.encode()?;
            return match self.socket.send_to(&data, from) {
                Ok(_) => Ok(()),
                Err(err)
                    if matches!(
                        err.kind(),
                        io::ErrorKind::WouldBlock
                            | io::ErrorKind::ConnectionReset
                            | io::ErrorKind::ConnectionRefused
                            | io::ErrorKind::NetworkUnreachable
                            | io::ErrorKind::HostUnreachable
                    ) =>
                {
                    Ok(())
                }
                Err(err) => Err(err),
            };
        }
        self.arena_challenges.remove(&from);
        let ticket = random_token()?;
        let (host, host_key) =
            match Host::managed(self.local_endpoint()?, room, settings, ticket, watch) {
                Ok(pair) => pair,
                Err(_) => return self.deny(from, key, "Cannot host this arena"),
            };
        let member = |addr, key| Member {
            addr,
            key,
            sequence: 0,
            last_seen: now,
            detached: false,
            relay_only: true,
        };
        let game = Managed {
            host,
            settings,
            watch,
            started: None,
            finished: None,
        };
        let owner = member(from, key);
        self.rooms.insert(
            room.to_owned(),
            Room {
                arena: true,
                host: member(game.host.local_addr()?, host_key),
                guests: HashMap::from([(ticket, member(from, key))]),
                hosted: Some(Box::new(Hosted {
                    owner,
                    game: Engine::Arena(Box::new(game)),
                })),
            },
        );
        self.routes.insert(ticket, room.to_owned());
        self.leases.insert(key, ticket);
        self.handle_request(
            Packet::Find {
                room: room.to_owned(),
                key,
                relay_only: true,
            },
            from,
            now,
            true,
        )
    }

    fn detach_arena(&mut self, from: SocketAddr, key: Token, now: Instant) -> io::Result<()> {
        if let Some(ticket) = self.leases.get(&key) {
            if let Some(room) = self
                .routes
                .get(ticket)
                .and_then(|name| self.rooms.get_mut(name))
            {
                if room.arena && room.hosted.as_ref().is_some_and(|h| h.owned_by(from, key)) {
                    if let Some(owner) = room.guests.get_mut(ticket).filter(|owner| !owner.detached)
                    {
                        owner.detached = true;
                        owner.last_seen = now;
                    }
                    return Ok(());
                }
            }
        }
        self.handle_request(Packet::Unregister { key }, from, now, true)
    }
}
