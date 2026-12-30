use super::rendezvous::{random_token, Socket};
use anyhow::{ensure, Result};
use bulanci_core::arena::{
    net::{Feed, Sound},
    wire::{Link, Update, RECONNECT_TIMEOUT},
    Command, Frame, HZ,
};
use bulanci_core::transport::{DATAGRAM_LIMIT, SESSION_TIMEOUT};
use std::time::Duration;

const RETRY: Duration = Duration::from_millis(250);
const RESUME_AFTER: Duration = Duration::from_secs(2);
const REOPEN_AFTER: Duration = Duration::from_secs(4);
const POLL_LIMIT: usize = 256;

pub(super) struct Connection {
    pub(super) link: Link,
    socket: Socket,
    address: String,
    room: Option<String>,
    last_resume: Option<Duration>,
    last_join: Duration,
    last_frame: Duration,
    last_sent: u32,
    previous: Command,
    next_input: Duration,
    pub(super) steps: u32,
    pub(super) waiting: Option<(u8, u8)>,
    pub(super) gaps: u32,
}

impl Connection {
    pub fn new(address: &str, name: &str, observer: bool, room: Option<&str>) -> Result<Self> {
        Self::start(address, name, observer, room, Socket::new(address, room)?)
    }

    #[cfg(target_arch = "wasm32")]
    pub fn hosted(
        address: &str,
        room: &str,
        name: &str,
        observer: bool,
        settings: bulanci_core::arena::Settings,
    ) -> Result<Self> {
        Self::start(
            address,
            name,
            observer,
            Some(room),
            Socket::hosted(address, room, settings, observer)?,
        )
    }

    fn start(
        address: &str,
        name: &str,
        observer: bool,
        room: Option<&str>,
        mut socket: Socket,
    ) -> Result<Self> {
        let link = Link::new(random_token()?, name, observer);
        socket.send(&link.join()?)?;
        Ok(Self {
            link,
            socket,
            address: address.to_owned(),
            room: room.map(str::to_owned),
            last_resume: None,
            last_join: Duration::ZERO,
            last_frame: Duration::ZERO,
            last_sent: 0,
            previous: Command::default(),
            next_input: Duration::ZERO,
            steps: 0,
            waiting: None,
            gaps: 0,
        })
    }

    pub(super) fn managed_owner(&self) -> bool {
        self.socket.managed_owner()
    }

    pub(super) fn reconnecting(&self) -> bool {
        self.last_resume.is_some()
    }

    fn resume(&mut self, now: Duration, reopen: bool) -> Result<()> {
        self.last_resume = Some(now);
        self.last_join = now;
        self.previous = Command::default();
        self.last_sent = 0;
        self.next_input = now;
        let request = self.link.reconnect(random_token()?)?;
        if reopen {
            let _ = self.socket.reopen(&self.address, self.room.as_deref());
        }
        let _ = self.socket.send(&request);
        Ok(())
    }

    fn interrupted(&mut self, now: Duration, error: anyhow::Error) -> Result<()> {
        if self.link.settings.is_none()
            || error.is::<bulanci_core::arena::wire::broker::RoomClosed>()
        {
            return Err(error);
        }
        if self
            .last_resume
            .is_none_or(|t| now.saturating_sub(t) >= RESUME_AFTER)
        {
            self.resume(now, true)?;
        }
        Ok(())
    }

    pub fn poll(
        &mut self,
        now: Duration,
        mut observe: impl FnMut(&Frame, &[Sound], Option<u8>, Feed),
    ) -> Result<()> {
        let timeout = if self.link.settings.is_some() {
            RECONNECT_TIMEOUT
        } else {
            SESSION_TIMEOUT
        };
        ensure!(
            now.saturating_sub(self.last_frame) < timeout,
            "arena connection timed out"
        );
        if let Err(error) = self.socket.poll() {
            return self.interrupted(now, error);
        }
        let mut buf = [0; DATAGRAM_LIMIT + 1];
        for _ in 0..POLL_LIMIT {
            let size = match self.socket.recv(&mut buf) {
                Ok(Some(n)) => n,
                Ok(None) => break,
                Err(error) => return self.interrupted(now, error),
            };
            let before = self.link.client.server_tick();
            match self.link.receive(&buf[..size])? {
                Update::Ignore => continue,
                update @ (Update::Challenge | Update::Accepted) => {
                    let reply = if update == Update::Challenge {
                        self.link.join()?
                    } else {
                        self.link.retry()?
                    };
                    if let Err(error) = self.socket.send(&reply) {
                        return self.interrupted(now, error);
                    }
                    self.last_join = now;
                }
                Update::Rejected(reason) => anyhow::bail!("{}", reason.message()),
                Update::Waiting { players, minimum } => {
                    self.last_resume = None;
                    self.waiting = Some((players, minimum));
                    self.last_frame = now;
                }

                Update::Frame => {
                    self.last_resume = None;
                    self.waiting = None;
                    let client = &self.link.client;
                    self.last_frame = now;
                    if before != 0 {
                        let count = (client.server_tick() - before)
                            / bulanci_core::arena::net::SNAPSHOT_INTERVAL;
                        self.steps += count;
                        self.gaps += count.saturating_sub(1);
                    }
                    if let Some(frame) = client.latest() {
                        observe(frame, client.sounds(), self.link.seat, client.feed());
                    }
                }
            }
        }
        if self.link.settings.is_some() && now.saturating_sub(self.last_frame) >= RESUME_AFTER {
            match self.last_resume {
                None => return self.resume(now, false),
                Some(t) if now.saturating_sub(t) >= REOPEN_AFTER => return self.resume(now, true),
                _ => {}
            }
        }
        let waiting = self.link.client.latest().is_none() || self.reconnecting();
        if waiting && now.saturating_sub(self.last_join) >= RETRY {
            if let Err(error) = self.socket.send(&self.link.retry()?) {
                return self.interrupted(now, error);
            }
            self.last_join = now;
        }
        Ok(())
    }

    pub fn route(&self) -> bulanci_core::transport::Route {
        self.socket.route()
    }

    fn clock(&self, now: Duration) -> f64 {
        let age = now.saturating_sub(self.last_frame).as_secs_f64() * f64::from(HZ);
        f64::from(self.link.client.server_tick()) + age
    }

    pub fn view(&self, now: Duration) -> Option<Frame> {
        self.link.client.view(self.clock(now))
    }

    pub fn send(&mut self, now: Duration, input: Command) -> Result<bool> {
        if self.reconnecting() {
            return Ok(true);
        }
        if self.link.client.latest().is_none() || now < self.next_input {
            return Ok(false);
        }
        let client = &self.link.client;
        let target = (self.clock(now) as u32)
            .saturating_add(client.input_lead())
            .min(client.server_tick().saturating_add(HZ));
        if target <= self.last_sent {
            return Ok(false);
        }
        let start = (self.last_sent + 1).max(target.saturating_sub(4));
        for tick in start..=target {
            let action = if tick == target {
                input
            } else {
                bridge(self.previous, input)
            };
            let data = self.link.command(tick, action)?;
            if let Err(error) = self.socket.send(&data) {
                self.interrupted(now, error)?;
                return Ok(true);
            }
            self.last_sent = tick;
        }
        self.previous = input;
        let step = Duration::from_secs_f64(1. / f64::from(HZ));
        self.next_input = (self.next_input + step).max(now);
        Ok(true)
    }
}

fn bridge(previous: Command, next: Command) -> Command {
    Command {
        mx: if previous.mx == next.mx {
            previous.mx
        } else {
            0
        },
        my: if previous.my == next.my {
            previous.my
        } else {
            0
        },
        fire: previous.fire && next.fire,
        walk: previous.walk || next.walk,
        interact: previous.interact && next.interact,
        aim: previous.aim,
        ..Command::default()
    }
}

impl Drop for Connection {
    fn drop(&mut self) {
        if let Ok(Some(packet)) = self.link.leave() {
            let _ = self.socket.send(&packet);
        }
    }
}
#[cfg(all(test, not(target_arch = "wasm32")))]
#[test]
fn registered_listen_host_and_guest_finish_the_handshake_with_the_relay_silent() -> Result<()> {
    use super::play::Source;
    use bulanci_core::{
        arena::{wire::broker::Envelope, Mode, Settings},
        transport::{send, Packet, Route},
    };
    use std::net::{Ipv4Addr, SocketAddr, UdpSocket};

    let broker = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0))?;
    broker.set_read_timeout(Some(Duration::from_secs(2)))?;
    let request = || -> Result<(SocketAddr, Packet)> {
        let mut bytes = [0; DATAGRAM_LIMIT + 1];
        let (size, sender) = broker.recv_from(&mut bytes)?;
        let Some(Envelope::Control(data)) = Envelope::decode(&bytes[..size]) else {
            anyhow::bail!("missing arena registration")
        };
        Ok((sender, Packet::decode(data).unwrap()))
    };
    let address = format!("localhost:{}", broker.local_addr()?.port());
    let name = "mill";
    let settings = Settings::new(Mode::Tdm);
    let Source::Host(mut host) = Source::play(
        settings,
        "Alpha",
        false,
        Some("127.0.0.1:0"),
        None,
        Some((&address, name)),
    )?
    else {
        panic!("expected listen host")
    };
    let (
        listen,
        Packet::Register {
            room,
            key: host_key,
            ..
        },
    ) = request()?
    else {
        panic!("expected Register")
    };
    assert_eq!(room, name);
    send(&broker, listen, &Packet::Registered { key: host_key })?;
    let Source::Remote(mut guest) = Source::play(
        settings,
        "Bravo",
        false,
        None,
        Some(""),
        Some((&address, name)),
    )?
    else {
        panic!("expected client")
    };
    let (
        guest_addr,
        Packet::Find {
            room,
            key,
            relay_only: false,
        },
    ) = request()?
    else {
        panic!("expected native Find")
    };
    assert_eq!(room, name);
    let ticket = [77; 16];
    send(
        &broker,
        listen,
        &Packet::Offer {
            key: host_key,
            ticket,
            peer: Some(guest_addr),
        },
    )?;
    send(
        &broker,
        guest_addr,
        &Packet::Offer {
            key,
            ticket,
            peer: Some(listen),
        },
    )?;
    let mut updates = 0;
    for tick in 1..=HZ {
        let now = Duration::from_secs_f64(tick as f64 / HZ as f64);
        host.poll()?;
        guest.poll(now, |frame, _, id, feed| {
            assert_eq!(feed, Feed::Playing(1));
            assert_eq!(id, Some(1));
            assert_eq!(frame.players[1].name, "Bravo");
            updates += 1;
        })?;
        guest.send(
            now,
            Command {
                mx: 1,
                ..Command::default()
            },
        )?;
        host.step(Command::default())?;
    }
    assert!(updates > 0);
    assert_eq!(guest.route(), Route::Direct);
    assert_eq!(host.active(), 2);
    drop(guest);
    host.poll()?;
    assert_eq!(host.active(), 1);
    host.step(Command::default())?;
    assert_eq!(&host.finish()?.unwrap().verify()?, host.frame());
    Ok(())
}

#[cfg(all(test, not(target_arch = "wasm32")))]
#[test]
fn reconnecting_clients_restore_their_own_views_after_a_port_change_and_a_blackout() -> Result<()> {
    use bulanci_core::arena::{
        host::Host,
        net::{perspective, SPECTATOR_DELAY},
        Mode, Settings, VoteCommand,
    };
    use std::net::UdpSocket;

    let mut settings = Settings::new(Mode::Tdm);
    settings.seats = 2;
    let mut host = Host::bind("127.0.0.1:0".parse()?, settings, Some("Alpha"), true)?;
    let address = host.local_addr()?.to_string();
    let mut player = Connection::new(&address, "Bravo", false, None)?;
    let mut spectator = Connection::new(&address, "Camera", true, None)?;
    let sink = UdpSocket::bind("127.0.0.1:0")?;
    let mut history = vec![host.frame().clone()];
    let mut playing = false;
    let mut watching = false;
    let mut restored = None;
    let mut delayed = None;
    for tick in 0..10 * HZ {
        let now = Duration::from_secs_f64(f64::from(tick) / f64::from(HZ));
        if tick == HZ {
            assert_eq!(host.active(), 2);
            assert_eq!(host.observers(), 1);
            player.socket = Socket::new(&address, None)?;
            spectator.socket = Socket::new(&sink.local_addr()?.to_string(), None)?;
        }
        player.poll(now, |frame, _, seat, feed| {
            assert_eq!(seat, Some(1));
            assert_eq!(feed, Feed::Playing(1));
            let (expected, _) = perspective(&history[frame.tick as usize], 1);
            assert_eq!(frame.players, expected.players);
            if playing {
                restored.get_or_insert(tick);
            }
        })?;
        spectator.poll(now, |frame, _, seat, feed| {
            assert_eq!(seat, None);
            assert_eq!(feed, Feed::Delayed);
            if watching {
                assert_eq!(frame.tick, tick - SPECTATOR_DELAY);
                assert_eq!(frame.players, history[frame.tick as usize].players);
                delayed.get_or_insert(tick);
            } else {
                assert!(frame.players.iter().all(|actor| !actor.visible));
            }
        })?;

        playing |= player.reconnecting();
        watching |= spectator.reconnecting();
        let action = if player.reconnecting() {
            Command {
                vote: VoteCommand::Map(0),
                dash: true,
                fire: true,
                jump: true,
                ..Default::default()
            }
        } else {
            Command {
                mx: 1,
                ..Default::default()
            }
        };
        player.send(now, action)?;
        spectator.send(now, action)?;
        host.poll()?;
        history.push(host.step(Command::default())?.clone());
        assert!(host.frame().objectives.vote.is_none());
        assert!(host.connections() <= 2);
    }
    assert!(matches!(restored,Some(at) if (2*HZ..4*HZ).contains(&at)));
    assert!(matches!(delayed,Some(at) if (6*HZ..8*HZ).contains(&at)));
    assert!(!player.reconnecting() && !spectator.reconnecting());
    assert_eq!(host.active(), 2);
    assert_eq!(host.observers(), 1);
    assert_eq!(host.frame().players[1].name, "Bravo");
    assert_eq!(player.link.seat, Some(1));
    assert_eq!(spectator.link.seat, None);
    let elapsed = Duration::from_secs(10);
    assert_eq!(
        spectator.view(elapsed).unwrap().tick,
        spectator.link.client.server_tick() - SPECTATOR_DELAY
    );
    assert_eq!(
        player.view(elapsed).unwrap().tick,
        player.link.client.server_tick()
    );
    assert_eq!(&host.finish()?.unwrap().verify()?, host.frame());
    drop(player);
    drop(spectator);
    host.poll()?;
    assert_eq!(host.connections(), 0);
    Ok(())
}

#[cfg(all(test, not(target_arch = "wasm32")))]
#[test]
fn reconnecting_a_waiting_player_keeps_their_seat_before_any_snapshots() -> Result<()> {
    use bulanci_core::arena::{host::Host, Mode, Settings};

    let mut host = Host::bind(
        "127.0.0.1:0".parse()?,
        Settings::new(Mode::Tdm),
        None,
        false,
    )?;
    let address = host.local_addr()?.to_string();
    let mut player = Connection::new(&address, "Alpha", false, None)?;
    let mut interrupted = false;
    for tick in 0..4 * HZ {
        let now = Duration::from_secs_f64(f64::from(tick) / f64::from(HZ));
        if tick == HZ {
            assert_eq!(player.waiting, Some((1, 2)));
            player.socket = Socket::new(&address, None)?;
        }
        host.poll()?;
        host.notify_waiting(2)?;
        player.poll(now, |_, _, _, _| panic!("the lobby must not advance"))?;
        interrupted |= player.reconnecting();
    }
    assert!(interrupted && !player.reconnecting());
    assert_eq!(host.connections(), 1);
    assert_eq!(host.active(), 1);
    assert_eq!(host.frame().tick, 0);
    assert_eq!(host.frame().players[0].name, "Alpha");
    assert_eq!(player.link.seat, Some(0));
    assert_eq!(player.waiting, Some((1, 2)));
    drop(host);
    let expired = player.last_frame + RECONNECT_TIMEOUT;
    assert!(player.poll(expired, |_, _, _, _| {}).is_err());
    Ok(())
}
