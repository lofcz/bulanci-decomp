use super::rendezvous::{random_token, Socket};
use anyhow::{ensure, Result};
use bulanci_core::arena::{
    net::{Feed, Sound},
    wire::{Link, Update},
    Command, Frame, HZ,
};
use bulanci_core::transport::{DATAGRAM_LIMIT, SESSION_TIMEOUT};
use std::time::Duration;

const RETRY: Duration = Duration::from_millis(250);
const POLL_LIMIT: usize = 256;

pub(super) struct Connection {
    pub(super) link: Link,
    socket: Socket,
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
        let mut socket = Socket::new(address, room)?;
        let link = Link::new(random_token()?, name, observer);
        socket.send(&link.join()?)?;
        Ok(Self {
            link,
            socket,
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

    pub fn poll(
        &mut self,
        now: Duration,
        mut observe: impl FnMut(&Frame, &[Sound], Option<u8>, Feed),
    ) -> Result<()> {
        self.socket.poll()?;
        let mut buf = [0; DATAGRAM_LIMIT + 1];
        for _ in 0..POLL_LIMIT {
            let Some(size) = self.socket.recv(&mut buf)? else {
                break;
            };
            let before = self.link.client.server_tick();
            match self.link.receive(&buf[..size])? {
                Update::Ignore => continue,
                Update::Challenge => {
                    self.socket.send(&self.link.join()?)?;
                    self.last_join = now;
                }
                Update::Accepted => {
                    self.socket
                        .send(&self.link.command(1, Command::default())?)?;
                }
                Update::Rejected(reason) => anyhow::bail!("{}", reason.message()),
                Update::Waiting { players, minimum } => {
                    self.waiting = Some((players, minimum));
                    self.last_frame = now;
                }

                Update::Frame => {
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
        let waiting = self.link.client.latest().is_none();
        if waiting && now.saturating_sub(self.last_join) >= RETRY {
            if self.link.settings.is_some() {
                self.socket
                    .send(&self.link.command(1, Command::default())?)?;
            } else {
                self.socket.send(&self.link.hello()?)?;
            }
            self.last_join = now;
        }
        ensure!(
            now.saturating_sub(self.last_frame) < SESSION_TIMEOUT,
            "arena connection timed out"
        );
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
            self.socket.send(&data)?;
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
