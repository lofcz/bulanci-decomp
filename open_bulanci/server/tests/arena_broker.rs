#![cfg(not(target_arch = "wasm32"))]

use bulanci_core::{
    arena::{
        host::Host,
        net::{SNAPSHOT_INTERVAL, SPECTATOR_DELAY},
        tape::Tape,
        wire::{
            broker::{control, Envelope, Rendezvous, MAX_ROUTES},
            Link, Packet as Arena, Update,
        },
        Command, Mode, Point, Settings, MAX_PLAYERS,
    },
    transport::{receive, Packet, Route, DATAGRAM_LIMIT, KEEPALIVE, LEASE_REFRESH, RETRY},
};
use bulanci_server::Broker;
use std::io;
use std::net::{IpAddr, Ipv4Addr, SocketAddr, UdpSocket};
use std::time::{Duration, Instant};

type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error + Send + Sync>>;
const LOCAL: SocketAddr = SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), 0);
const ROOM: &str = "freight";
const WAIT: Duration = Duration::from_secs(3);

fn socket() -> io::Result<UdpSocket> {
    let socket = UdpSocket::bind(LOCAL)?;
    socket.set_nonblocking(true)?;
    Ok(socket)
}

fn send(socket: &UdpSocket, addr: SocketAddr, data: &[u8]) -> io::Result<()> {
    assert!(data.len() <= DATAGRAM_LIMIT);
    assert_eq!(socket.send_to(data, addr)?, data.len());
    Ok(())
}

struct Guest {
    path: Rendezvous,
    link: Link,
    socket: UdpSocket,
    frames: u32,
}

impl Guest {
    fn open(broker: &Broker, id: u8, watch: bool, relay: bool, now: Instant) -> Result<Self> {
        let path = Rendezvous::new(broker.local_addr()?, ROOM, [id; 16], relay, now)?;
        let link = Link::new([id.wrapping_add(1); 16], &format!("guest-{id}"), watch);
        let mut guest = Self {
            path,
            link,
            socket: socket()?,
            frames: 0,
        };
        guest.poll(now)?;
        Ok(guest)
    }

    fn poll(&mut self, now: Instant) -> Result {
        self.path
            .poll(now, |addr, bytes| send(&self.socket, addr, bytes))?;
        let mut buf = [0; DATAGRAM_LIMIT + 1];
        while let Some((n, from)) = receive(&self.socket, &mut buf)? {
            assert!(n <= DATAGRAM_LIMIT);
            let fresh = self.path.route(now).is_none();
            let reply = self.path.receive(from, &buf[..n], now, |addr, bytes| {
                send(&self.socket, addr, bytes)
            })?;
            if fresh && self.path.route(now).is_some() {
                self.send(&self.link.join()?, now)?;
            }
            if let Some(packet) = reply {
                match self.link.receive(packet)? {
                    Update::Challenge => self.send(&self.link.join()?, now)?,
                    Update::Accepted => {
                        let bootstrap = self.link.retry()?;
                        self.send(&bootstrap, now)?;
                    }
                    Update::Frame => self.frames += 1,
                    Update::Ignore | Update::Waiting { .. } => {}
                    Update::Rejected(reason) => panic!("unexpected rejection {reason:?}"),
                }
            }
        }
        Ok(())
    }

    fn send(&self, bytes: &[u8], now: Instant) -> Result {
        let (addr, bytes) = self.path.outgoing(bytes, now)?.unwrap();
        send(&self.socket, addr, &bytes)?;
        Ok(())
    }

    fn command(&mut self, tick: u32, now: Instant) -> Result {
        let data = self.link.command(
            tick,
            Command {
                mx: if tick & 32 == 0 { 1 } else { -1 },
                aim: Point::new(2048, 2048, 16),
                fire: tick.is_multiple_of(9),
                ..Command::default()
            },
        )?;
        self.send(&data, now)
    }

    fn leave(&self) -> Result {
        let (addr, data) = self.path.unregister()?;
        send(&self.socket, addr, &data)?;
        Ok(())
    }
}

struct Room {
    host: Host,
    broker: Broker,
    guests: Vec<Guest>,
}

impl Room {
    fn new(force_relay: bool) -> Result<Self> {
        let mut broker = Broker::bind(LOCAL)?;
        broker.set_relay_only(force_relay);
        let settings = Settings::new(Mode::BattleRoyale);
        let mut host = Host::bind(LOCAL, settings, None, true)?;
        host.register(broker.local_addr()?, ROOM)?;
        broker.poll()?;
        host.poll()?;
        Ok(Self {
            host,
            broker,
            guests: Vec::new(),
        })
    }

    fn until(&mut self, now: Instant, ready: impl Fn(&Self) -> bool) -> Result {
        let started = Instant::now();
        loop {
            self.broker.poll()?;
            self.host.poll()?;
            self.broker.poll()?;
            for guest in &mut self.guests {
                guest.poll(now)?;
            }
            if ready(self) {
                return Ok(());
            };
            assert!(
                started.elapsed() < WAIT,
                "arena stalled after {} ticks, {} ready",
                self.host.frame().tick,
                self.host.active()
            );
            std::thread::yield_now();
        }
    }

    fn add(&mut self, watch: bool, relay: bool, now: Instant) -> Result {
        let id = self.guests.len() as u8;
        self.guests
            .push(Guest::open(&self.broker, id, watch, relay, now)?);
        self.until(now, |r| {
            r.guests[usize::from(id)].link.settings.is_some()
                && r.host.active() + r.host.observers() == r.guests.len()
        })?;
        assert_eq!(
            self.guests[usize::from(id)].link.seat,
            (!watch).then_some(id)
        );
        Ok(())
    }

    fn publish(&mut self, now: Instant) -> Result<Duration> {
        for guest in &mut self.guests {
            guest.command(self.host.frame().tick + 2, now)?;
        }
        let started = Instant::now();
        self.broker.poll()?;
        self.host.poll()?;
        let tick = self.host.step(Command::default())?.tick;
        self.broker.poll()?;
        let server_time = started.elapsed();
        if tick.is_multiple_of(SNAPSHOT_INTERVAL) {
            self.until(now, |r| {
                r.guests.iter().all(|g| g.link.client.server_tick() == tick)
            })?;
            for guest in &self.guests {
                let snapshot = guest.link.client.latest().unwrap();
                if let Some(id) = guest.link.seat {
                    assert_eq!(snapshot.player(id), self.host.frame().player(id));
                    assert_eq!(snapshot.tick, tick);
                } else if tick <= SPECTATOR_DELAY {
                    assert!(snapshot.players.iter().all(|p| !p.visible));
                    assert!(snapshot.events.is_empty());
                } else {
                    assert_eq!(snapshot.tick, tick - SPECTATOR_DELAY);
                }
            }
        }
        Ok(server_time)
    }
}

#[test]
fn direct_udp_recovers_via_broker_on_stall_and_reprobes_without_a_new_seat() -> Result {
    let now = Instant::now();
    let mut room = Room::new(false)?;
    room.add(false, false, now)?;
    room.until(now, |r| r.guests[0].path.route(now) == Some(Route::Direct))?;
    let relayed = room.broker.relayed_packets();
    for _ in 0..SNAPSHOT_INTERVAL {
        room.publish(now)?;
    }
    assert_eq!(room.broker.relayed_packets(), relayed);
    let mut refresh = false;
    let stall = now + 2 * KEEPALIVE;
    room.guests[0].path.poll(stall, |_, data| {
        if let Some(Envelope::Control(bytes)) = Envelope::decode(data) {
            refresh = matches!(
                Packet::decode(bytes),
                Some(Packet::Refresh {
                    relay_only: true,
                    ..
                })
            );
        }
        Ok(())
    })?;
    assert!(refresh);
    let stalled = stall + RETRY;
    room.until(stalled, |r| {
        r.guests[0].path.route(stalled) == Some(Route::Relay)
    })?;
    for _ in 0..SNAPSHOT_INTERVAL {
        room.publish(stalled)?;
    }
    assert!(room.broker.relayed_packets() >= relayed + u64::from(SNAPSHOT_INTERVAL + 1));
    let recovered = stalled + LEASE_REFRESH * 5;
    room.until(recovered, |r| {
        r.guests[0].path.route(recovered) == Some(Route::Direct)
    })?;
    let relayed = room.broker.relayed_packets();
    for _ in 0..SNAPSHOT_INTERVAL {
        room.publish(recovered)?;
    }
    assert_eq!(room.broker.relayed_packets(), relayed);
    assert_eq!(room.guests[0].frames, 3);
    assert_eq!(room.guests[0].link.seat, Some(0));
    assert_eq!(room.host.connections(), 1);
    let goodbye = room.guests[0].link.leave()?.unwrap();
    room.guests[0].send(&goodbye, recovered)?;
    room.until(recovered, |r| r.host.connections() == 0)?;
    room.guests[0].leave()?;
    assert!(room.host.frame().players[0].bot);
    Ok(())
}

#[test]
fn forced_relay_handles_a_full_royale_and_delayed_broadcast() -> Result {
    let mut room = Room::new(true)?;
    let now = Instant::now();
    for _ in 0..MAX_PLAYERS {
        room.add(false, false, now)?
    }
    room.add(true, false, now)?;
    assert_eq!(room.host.active(), MAX_PLAYERS);
    assert_eq!(room.host.observers(), 1);
    assert!(room
        .guests
        .iter()
        .all(|g| g.path.route(now) == Some(Route::Relay)));
    let mut history = Vec::new();
    let mut samples = Vec::new();
    let mut server_times = Vec::new();
    for _ in 0..SPECTATOR_DELAY + SNAPSHOT_INTERVAL * 2 {
        let start = Instant::now();
        let server_time = room.publish(now)?;
        if room.host.frame().tick.is_multiple_of(SNAPSHOT_INTERVAL) {
            server_times.push(server_time);
            samples.push(start.elapsed());
        }
        history.push(room.host.frame().clone());
    }
    let watch = room.guests.last().unwrap().link.client.latest().unwrap();
    assert_eq!(watch.players, history[watch.tick as usize - 1].players);
    assert!(watch.players.iter().all(|p| p.visible));
    let tape = room.host.finish()?.unwrap();
    let playback = Tape::decode(&tape.encode()?)?.verify()?;
    assert_eq!(&playback, room.host.frame());
    let count = room.broker.relayed_packets();
    assert!(count >= history.len() as u64 * room.guests.len() as u64);
    samples.sort();
    server_times.sort();
    let median = samples.len() / 2;
    let p95 = samples.len() * 95 / 100;
    eprintln!(
        "{} clients · {} ticks · {} relayed packets · host and relay p50 {:?} p95 {:?} · with clients p50 {:?} p95 {:?}",
        room.guests.len(), history.len(), count, server_times[median], server_times[p95], samples[median], samples[p95]
    );
    drop(room.host);
    room.broker.poll()?;
    assert_eq!(room.broker.room_count(), 0);
    Ok(())
}

#[test]
fn the_broker_authenticates_the_ticket_address_and_direction_and_bounds_rooms() -> Result {
    let now = Instant::now();
    let mut room = Room::new(false)?;
    room.add(false, true, now)?;
    let owner = &room.guests[0];
    let stranger = socket()?;
    let (to, bytes) = owner
        .path
        .outgoing(&owner.link.leave()?.unwrap(), now)?
        .unwrap();
    let Envelope::Data {
        ticket,
        relay: true,
        ..
    } = Envelope::decode(&bytes).unwrap()
    else {
        panic!("expected relay")
    };
    let count = room.broker.relayed_packets();
    send(&stranger, to, &bytes)?;
    let (_, forged) = owner
        .path
        .outgoing(
            &Arena::World {
                key: [0; 16],
                data: &[1, 2, 3],
            }
            .encode()?,
            now,
        )?
        .unwrap();
    send(&owner.socket, to, &forged)?;
    let unknown = [9; 16];
    let (_, mut no_ticket) = owner.path.outgoing(&owner.link.join()?, now)?.unwrap();
    let start = no_ticket
        .windows(ticket.len())
        .position(|w| w == ticket)
        .unwrap();
    no_ticket[start..start + ticket.len()].copy_from_slice(&unknown);
    send(&owner.socket, to, &no_ticket)?;
    send(&owner.socket, to, &bytes[..bytes.len() - 1])?;
    send(
        &owner.socket,
        room.host.local_addr()?,
        &owner.link.leave()?.unwrap(),
    )?;
    room.broker.poll()?;
    room.host.poll()?;
    assert_eq!(room.host.active(), 1);
    assert_eq!(room.broker.relayed_packets(), count);

    let query = |index: u8| Packet::Find {
        room: ROOM.into(),
        key: [index; 16],
        relay_only: true,
    };
    send(&stranger, to, &query(1).encode()?)?;
    room.broker.poll()?;
    let mut buf = [0; DATAGRAM_LIMIT + 1];
    let (n, _) = receive(&stranger, &mut buf)?.unwrap();
    assert!(matches!(
        Packet::decode(&buf[..n]),
        Some(Packet::Denied { .. })
    ));
    for index in 1..=MAX_ROUTES {
        let request = control(&query(index as u8))?;
        send(&stranger, to, &request)?;
        room.broker.poll()?;
        let (n, _) = receive(&stranger, &mut buf)?.unwrap();
        let reply = Packet::decode(&buf[..n]).unwrap();
        if index < MAX_ROUTES {
            assert!(matches!(reply, Packet::Offer { peer: None, .. }));
        } else {
            assert!(
                matches!(reply, Packet::Denied { reason,.. } if reason == "Room connections full")
            );
        }
    }
    Ok(())
}

fn websocket_frame(
    room: &mut Room,
    gateway: &mut bulanci_server::WebSocketGateway,
    link: &mut Link,
    id: u8,
    now: Instant,
) -> Result {
    use std::{net::TcpStream, thread};
    use tungstenite::{client, Error, Message};
    let broker = room.broker.local_addr()?;
    let through = room.host.frame().tick + SNAPSHOT_INTERVAL;
    let addr = gateway.local_addr()?;
    let connect = thread::spawn(move || {
        let tcp = TcpStream::connect(addr).unwrap();
        tcp.set_nodelay(true).unwrap();
        client(format!("ws://{addr}"), tcp).unwrap().0
    });
    let started = Instant::now();
    while !connect.is_finished() {
        gateway.poll()?;
        assert!(started.elapsed() < WAIT);
        thread::yield_now();
    }
    let mut ws = connect.join().unwrap();
    ws.get_mut().set_nonblocking(true)?;
    let mut path = Rendezvous::new(broker, ROOM, [id; 16], false, now)?;
    let mut sent = Vec::new();
    path.poll(now, |_, data| {
        sent.push(data.to_vec());
        Ok(())
    })?;
    ws.send(Message::Binary(sent.pop().unwrap()))?;
    let mut step = false;
    loop {
        room.broker.poll()?;
        room.host.poll()?;
        if step && room.host.frame().tick < through {
            room.host.step(Command::default())?;
        }
        room.broker.poll()?;
        assert!(
            started.elapsed() < WAIT,
            "WebSocket arena handshake timeout"
        );
        let bytes = match ws.read() {
            Ok(Message::Binary(bytes)) => bytes,
            Err(Error::Io(e)) if e.kind() == io::ErrorKind::WouldBlock => {
                thread::yield_now();
                continue;
            }
            msg => panic!("unexpected gateway reply {msg:?}"),
        };
        let data = path.receive(broker, &bytes, now, |_, _| {
            panic!("direct probe from a browser")
        })?;
        let reply = if let Some(data) = data {
            match link.receive(data)? {
                Update::Challenge => link.join()?,
                Update::Accepted => {
                    step = true;
                    link.command(1, Command::default())?
                }
                Update::Frame => break,
                Update::Ignore => continue,
                other => panic!("unexpected frame {other:?}"),
            }
        } else {
            assert_eq!(path.route(now), Some(Route::Relay));
            link.join()?
        };
        let (to, bytes) = path.outgoing(&reply, now)?.unwrap();
        assert_eq!(to, broker);
        ws.send(Message::Binary(bytes))?;
        if step {
            let count = room.broker.relayed_packets();
            while room.broker.relayed_packets() == count {
                room.broker.poll()?;
                assert!(started.elapsed() < WAIT);
            }
        }
    }
    assert_eq!(link.client.server_tick(), through);
    assert_eq!(link.seat, None);
    assert_eq!(room.host.connections(), 2);
    assert_eq!(room.host.observers(), 1);
    assert_eq!(room.host.active(), 1);
    ws.close(None)?;
    room.until(now, |r| r.host.observers() == 0)?;
    assert_eq!(room.host.active(), 1);
    Ok(())
}

#[test]
fn websocket_guests_use_relay_only_and_resume_delayed_views_after_closure() -> Result {
    let now = Instant::now();
    let mut room = Room::new(false)?;
    room.add(false, false, now)?;
    let mut gateway = bulanci_server::WebSocketGateway::bind(LOCAL, room.broker.local_addr()?)?;
    let mut link = Link::new([221; 16], "Web viewer", true);
    websocket_frame(&mut room, &mut gateway, &mut link, 131, now)?;
    assert!(link
        .client
        .latest()
        .unwrap()
        .players
        .iter()
        .all(|p| !p.visible));
    let expected = room.host.frame().clone();
    for _ in SNAPSHOT_INTERVAL..SPECTATOR_DELAY {
        room.host.step(Command::default())?;
    }
    link.reconnect([222; 16])?;
    websocket_frame(&mut room, &mut gateway, &mut link, 132, now)?;
    let recovered = link.client.latest().unwrap();
    assert_eq!(recovered.tick, expected.tick);
    assert_eq!(recovered.players, expected.players);
    assert_eq!(link.client.server_tick() - recovered.tick, SPECTATOR_DELAY);
    Ok(())
}

#[test]
fn rebinding_preserves_the_seat_and_an_old_guest_address_cannot_take_it_back() -> Result {
    let now = Instant::now();
    let mut room = Room::new(true)?;
    room.add(false, true, now)?;
    for _ in 0..SNAPSHOT_INTERVAL {
        room.publish(now)?;
    }
    let guest = &mut room.guests[0];
    let (to, bytes) = guest
        .path
        .outgoing(&guest.link.leave()?.unwrap(), now)?
        .unwrap();
    let Some(Envelope::Data { ticket, .. }) = Envelope::decode(&bytes) else {
        panic!("missing guest ticket")
    };
    let old = std::mem::replace(&mut guest.socket, socket()?);
    let rebound = now + LEASE_REFRESH;
    guest.poll(rebound)?;
    room.broker.poll()?;
    room.host.poll()?;
    send(
        &old,
        to,
        &control(&Packet::Refresh {
            room: ROOM.into(),
            key: [0; 16],
            ticket,
            sequence: 1,
            relay_only: false,
        })?,
    )?;
    send(&old, to, &bytes)?;
    let count = room.broker.relayed_packets();
    room.broker.poll()?;
    room.host.poll()?;
    assert_eq!(room.broker.relayed_packets(), count);
    assert_eq!(room.host.active(), 1);
    for _ in 0..SNAPSHOT_INTERVAL {
        room.publish(rebound)?;
    }
    assert_eq!(room.guests[0].link.seat, Some(0));
    assert_eq!(room.guests[0].frames, 2);
    assert_eq!(room.host.connections(), 1);
    Ok(())
}

#[test]
fn reconnect_across_new_room_tickets_preserves_player_and_delayed_observer() -> Result {
    let now = Instant::now();
    for force_relay in [true, false] {
        let mut room = Room::new(force_relay)?;
        room.add(false, false, now)?;
        room.add(true, true, now)?;
        for _ in 0..SNAPSHOT_INTERVAL {
            room.publish(now)?;
        }
        let mut old = std::mem::take(&mut room.guests);
        let stale = old[0].link.leave()?.unwrap();
        for guest in &old {
            guest.leave()?;
        }
        room.until(now, |r| r.host.active() == 0 && r.host.observers() == 0)?;
        assert_eq!(room.host.connections(), 2);
        assert_eq!(room.host.frame().players[0].name, "guest-0");
        for _ in 0..SPECTATOR_DELAY {
            room.host.step(Command::default())?;
        }
        let before = room.host.frame().clone();
        for (index, guest) in old.iter_mut().enumerate() {
            let viewer = index == 1;
            let mut fresh = Guest::open(&room.broker, 100 + index as u8, viewer, viewer, now)?;
            std::mem::swap(&mut fresh.link, &mut guest.link);
            fresh.link.reconnect([50 + index as u8; 16])?;
            room.guests.push(fresh);
        }
        room.until(now, |r| r.host.active() == 1 && r.host.observers() == 1)?;
        assert_eq!(room.host.frame(), &before);
        for _ in 0..(2 * SNAPSHOT_INTERVAL) {
            room.publish(now)?;
        }
        old[0].send(&stale, now)?;
        room.guests[0].send(&stale, now)?;
        room.broker.poll()?;
        room.host.poll()?;
        assert_eq!(room.host.active(), 1);
        assert_eq!(room.host.observers(), 1);
        assert_eq!(room.host.connections(), 2);
        assert_eq!(room.guests[0].link.seat, Some(0));
        assert_eq!(room.guests[1].link.seat, None);
        assert_eq!(
            room.guests[1].link.client.latest().unwrap().tick,
            room.host.frame().tick - SPECTATOR_DELAY
        );
        assert_eq!(room.guests[1].path.route(now), Some(Route::Relay));
        let route = if force_relay {
            Route::Relay
        } else {
            Route::Direct
        };
        room.until(now, |r| r.guests[0].path.route(now) == Some(route))?;
        assert_eq!(&room.host.finish()?.unwrap().verify()?, room.host.frame());
    }
    Ok(())
}

fn managed_owner(broker: &Broker, watch: bool) -> Result<Guest> {
    let now = Instant::now();
    let mut settings = Settings::new(Mode::Tdm);
    settings.seats = 4;
    let path = Rendezvous::hosted(broker.local_addr()?, ROOM, [221; 16], settings, watch, now)?;
    let link = Link::new([222; 16], "Web host", watch);
    let mut owner = Guest {
        path,
        link,
        socket: socket()?,
        frames: 0,
    };
    owner.poll(now)?;
    Ok(owner)
}

fn advance_managed(broker: &mut Broker, clients: &mut [&mut Guest], target: u32) -> Result {
    let start = Instant::now();
    while clients.iter().any(|g| g.link.client.server_tick() < target) {
        broker.poll()?;
        for guest in clients.iter_mut() {
            let previous = guest.link.client.server_tick();
            let now = Instant::now();
            guest.poll(now)?;
            let tick = guest.link.client.server_tick();
            if tick > previous {
                guest.command(tick + guest.link.client.input_lead(), now)?;
            }
        }
        assert!(
            start.elapsed() < WAIT * 2,
            "managed room did not reach tick {target}"
        );
        std::thread::sleep(Duration::from_millis(1));
    }
    Ok(())
}

#[test]
fn managed_browser_owner_and_native_guests_rebind_and_release_their_private_room() -> Result {
    use bulanci_core::arena::wire::broker::Hosting;
    let mut broker = Broker::bind(LOCAL)?;
    broker.set_hosted_limit(1)?;
    let mut owner = managed_owner(&broker, false)?;
    advance_managed(&mut broker, &mut [&mut owner], SNAPSHOT_INTERVAL)?;
    assert_eq!(owner.link.seat, Some(0));
    assert_eq!(owner.path.route(Instant::now()), Some(Route::Relay));
    let mut guest = Guest::open(&broker, 2, false, false, Instant::now())?;
    let mut viewer = Guest::open(&broker, 3, true, true, Instant::now())?;
    advance_managed(
        &mut broker,
        &mut [&mut owner, &mut guest, &mut viewer],
        3 * SNAPSHOT_INTERVAL,
    )?;
    assert_eq!(broker.hosted_count(), 1);
    assert_eq!(guest.link.seat, Some(1));
    assert_eq!(guest.path.route(Instant::now()), Some(Route::Relay));
    assert_eq!(viewer.link.seat, None);
    assert!(viewer
        .link
        .client
        .latest()
        .unwrap()
        .players
        .iter()
        .all(|actor| !actor.visible));
    let now = Instant::now();
    let detach = Hosting::Detached { key: [221; 16] }.encode()?;
    send(&owner.socket, broker.local_addr()?, &detach)?;
    broker.poll()?;
    let interrupted = owner.link.client.server_tick();
    advance_managed(
        &mut broker,
        &mut [&mut guest],
        interrupted + 2 * SNAPSHOT_INTERVAL,
    )?;
    assert_eq!(broker.hosted_count(), 1);
    let old = std::mem::replace(&mut owner.socket, socket()?);
    owner.path.rebind(now);
    owner.poll(Instant::now())?;
    broker.poll()?;
    let resume = owner.link.reconnect([223; 16])?;
    owner.send(&resume, Instant::now())?;
    send(&old, broker.local_addr()?, &detach)?;
    let (to, stale) = owner.path.unregister()?;
    send(&old, to, &stale)?;
    advance_managed(
        &mut broker,
        &mut [&mut owner, &mut guest],
        interrupted + 6 * SNAPSHOT_INTERVAL,
    )?;
    assert_eq!(owner.link.seat, Some(0));
    assert_eq!(
        owner.link.client.latest().unwrap().players[0].name,
        "Web host"
    );
    assert_eq!(broker.room_count(), 1);
    owner.leave()?;
    broker.poll()?;
    assert_eq!(broker.room_count(), 0);
    assert_eq!(broker.hosted_count(), 0);
    let close = guest.poll(Instant::now()).unwrap_err();
    assert_eq!(close.to_string(), "Host left the room");
    Ok(())
}

#[test]
fn managed_browser_observer_starts_without_a_player_and_stays_on_the_delayed_feed() -> Result {
    let mut broker = Broker::bind(LOCAL)?;
    let mut owner = managed_owner(&broker, true)?;
    advance_managed(&mut broker, &mut [&mut owner], SNAPSHOT_INTERVAL)?;
    assert_eq!(owner.link.seat, None);
    assert!(owner
        .link
        .client
        .latest()
        .unwrap()
        .players
        .iter()
        .all(|actor| !actor.visible));
    let mut player = Guest::open(&broker, 6, false, false, Instant::now())?;
    advance_managed(
        &mut broker,
        &mut [&mut owner, &mut player],
        SPECTATOR_DELAY + 6 * SNAPSHOT_INTERVAL,
    )?;
    let frame = owner.link.client.latest().unwrap();
    assert_eq!(
        frame.tick + SPECTATOR_DELAY,
        owner.link.client.server_tick()
    );
    assert!(frame.players.iter().all(|actor| actor.visible));
    assert_eq!(player.link.seat, Some(0));
    assert_eq!(frame.players[0].name, "guest-6");
    player.leave()?;
    broker.poll()?;
    assert_eq!(broker.hosted_count(), 1);
    owner.send(&owner.link.leave()?.unwrap(), Instant::now())?;
    broker.poll()?;
    assert_eq!(broker.hosted_count(), 0);
    Ok(())
}
