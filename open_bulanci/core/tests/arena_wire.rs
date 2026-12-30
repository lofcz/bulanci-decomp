#![cfg(not(target_arch = "wasm32"))]

use anyhow::{bail, ensure, Context, Result};
use bulanci_core::{
    arena::{
        host::Host,
        net::{perspective, Feed, SoundKind, SNAPSHOT_INTERVAL, SPECTATOR_DELAY},
        rules::ObjectiveEvent,
        tape::Tape,
        wire::{Link, Packet, Refusal, Update},
        Command, Event, Frame, Mode, Point, Settings, VoteCommand, HZ, MAX_PLAYERS,
    },
    transport::DATAGRAM_LIMIT,
};
use std::io;
use std::net::{Ipv4Addr, SocketAddr, UdpSocket};
use std::time::{Duration, Instant};

const BIND: SocketAddr = SocketAddr::new(std::net::IpAddr::V4(Ipv4Addr::LOCALHOST), 0);
const SUBJECT: u8 = MAX_PLAYERS as u8 - 1;
const WAIT: Duration = Duration::from_secs(3);

struct Endpoint {
    socket: UdpSocket,
    link: Link,
    kicked: bool,
    target: u32,
}

impl Endpoint {
    fn connect(server: &mut Host, id: u8, watch: bool) -> Result<Self> {
        let socket = UdpSocket::bind(BIND)?;
        socket.connect(server.local_addr()?)?;
        socket.set_nonblocking(true)?;
        let mut link = Link::new([id; 16], &format!("Guest {id}"), watch);
        for expected in [Update::Challenge, Update::Accepted] {
            socket.send(&link.join()?)?;
            let start = Instant::now();
            let mut buf = [0; DATAGRAM_LIMIT + 1];
            loop {
                server.poll()?;
                match socket.recv(&mut buf) {
                    Ok(n) => {
                        assert_eq!(link.receive(&buf[..n])?, expected);
                        break;
                    }
                    Err(e) if e.kind() == io::ErrorKind::WouldBlock => {
                        ensure!(start.elapsed() < WAIT, "handshake timeout for {id}");
                        std::thread::yield_now();
                    }
                    Err(e) => return Err(e.into()),
                }
            }
        }
        assert_eq!(link.seat, (!watch).then_some(id));
        socket.send(&link.command(1, Command::default())?)?;
        server.poll()?;
        Ok(Self {
            socket,
            link,
            kicked: false,
            target: 1,
        })
    }

    fn send(&mut self, now: u32, vote_at: u32, loss: &mut Loss) -> Result<()> {
        if self.kicked {
            return Ok(());
        }
        self.target = (self.target + 1).max(now + self.link.client.input_lead());
        let cmd = self.controls(now, vote_at);
        let packet = self.link.command(self.target, cmd)?;
        assert!(packet.len() <= DATAGRAM_LIMIT);
        if !loss.discard() {
            self.socket.send(&packet)?;
        }
        Ok(())
    }

    fn controls(&self, now: u32, vote_at: u32) -> Command {
        let Some(id) = self.link.seat else {
            return Command::default();
        };
        let latest = self.link.client.latest();
        let phase = (now + u32::from(id) * 7) % (2 * HZ);
        let (mx, my) = [(1, 0), (0, 1), (-1, 0), (0, -1)][(phase / (HZ / 2)) as usize];
        let pos = latest
            .and_then(|frame| frame.player(id))
            .map(|p| p.pos)
            .unwrap_or_default();
        let aim = pos + Point::new(mx * 320, my * 320, 16);
        let vote = if latest.is_some_and(|frame| frame.objectives.vote.is_some()) {
            VoteCommand::Yes
        } else if id == 0 && (vote_at..vote_at + HZ / 2).contains(&now) {
            VoteCommand::Kick(SUBJECT)
        } else if id == 1 && (vote_at + HZ..vote_at + HZ * 2).contains(&now) {
            VoteCommand::Map(2)
        } else {
            VoteCommand::None
        };
        Command {
            mx: mx as i8,
            my: my as i8,
            aim,
            dash: phase == HZ,
            fire: phase.is_multiple_of(9),
            vote,
            ..Command::default()
        }
    }
}

struct Loss {
    seed: u32,
    percent: u32,
    drops: usize,
}

impl Loss {
    fn new(percent: u32, seed: u32) -> Self {
        Self {
            seed,
            percent,
            drops: 0,
        }
    }

    fn discard(&mut self) -> bool {
        self.seed = self.seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let discard = self.seed % 100 < self.percent;
        self.drops += usize::from(discard);
        discard
    }
}

#[derive(Default)]
struct Traffic {
    bytes: usize,
    packets: usize,
    frames: usize,
    televised: usize,
    visible_steps: usize,
    heard_steps: usize,
    last_broadcast: u32,
    votes: Vec<VoteCommand>,
}

impl Traffic {
    fn drain(
        &mut self,
        connections: &mut [Endpoint],
        history: &std::collections::VecDeque<Frame>,
        expected: usize,
        loss: &mut Loss,
    ) -> Result<()> {
        let start = Instant::now();
        let initial = self.packets;
        let mut bytes = [0; DATAGRAM_LIMIT + 1];
        let now = history.back().unwrap();
        loop {
            for endpoint in connections.iter_mut() {
                loop {
                    let len = match endpoint.socket.recv(&mut bytes) {
                        Ok(n) => n,
                        Err(err) if err.kind() == io::ErrorKind::WouldBlock => break,
                        Err(err) => return Err(err.into()),
                    };
                    assert!(len <= DATAGRAM_LIMIT);
                    let bytes = &bytes[..len];
                    if let Some(Packet::World { .. }) = Packet::decode(bytes) {
                        self.packets += 1;
                        self.bytes += len;
                        if loss.discard() {
                            continue;
                        }
                    }
                    match endpoint.link.receive(bytes)? {
                        Update::Frame => self.check(&endpoint.link, history)?,
                        Update::Rejected(Refusal::Kicked) => {
                            assert_eq!(endpoint.link.seat, Some(SUBJECT));
                            endpoint.kicked = true;
                        }
                        Update::Ignore => {}
                        unexpected => bail!("unexpected arena packet {unexpected:?}"),
                    }
                }
            }
            if self.packets - initial == expected
                && connections[SUBJECT as usize].kicked == now.players[SUBJECT as usize].kicked
            {
                return Ok(());
            }
            ensure!(
                start.elapsed() < WAIT,
                "expected {expected} datagrams, received {} on tick {}",
                self.packets - initial,
                now.tick
            );
            std::thread::yield_now();
        }
    }

    fn check(&mut self, link: &Link, history: &std::collections::VecDeque<Frame>) -> Result<()> {
        let now = history.back().unwrap();
        let sample = link.client.latest().context("missing decoded scene")?;
        assert_eq!(link.client.server_tick(), now.tick);
        if let Some(id) = link.seat {
            self.frames += 1;
            if link.client.feed() == Feed::Delayed {
                let source = &history[history.len() - SPECTATOR_DELAY as usize - 1];
                assert_eq!(sample.tick + SPECTATOR_DELAY, now.tick);
                assert!(!now.player(id).unwrap().alive());
                assert_eq!(sample.players, source.players);
                assert_eq!(sample.scores, source.scores);
                return Ok(());
            }
            assert_eq!(sample.tick, now.tick);
            self.visible_steps += sample
                .events
                .iter()
                .filter(|event| matches!(event, Event::Step { .. }))
                .count();
            let cues = link.client.sounds();
            for (index, cue) in cues.iter().enumerate() {
                if !matches!(cue.kind, SoundKind::Step) {
                    continue;
                }
                self.heard_steps += 1;
                assert!(!cues[..index].iter().any(|prev| {
                    prev.tick == cue.tick && prev.kind == cue.kind && prev.bearing == cue.bearing
                }));
                let origin = &history[history.len() - 1 - (now.tick - cue.tick) as usize];
                assert_eq!(origin.tick, cue.tick);
                let (scoped, sounds) = perspective(origin, id);
                assert!(sounds.contains(cue));
                assert!(origin.events.iter().any(|event| {
                    let Event::Step { player, .. } = *event else {
                        return false;
                    };
                    scoped.player(player).is_some_and(|actor| !actor.visible)
                }));
            }
            assert_eq!(
                sample.players[usize::from(id)],
                now.players[usize::from(id)]
            );
            assert_eq!(sample.scores, now.scores);
            assert_eq!(sample.map, now.map);
            let (expected, _) = perspective(now, id);
            assert_eq!(sample.players, expected.players);
            assert_eq!(sample.broken_lights, expected.broken_lights);
            for (known, actor) in sample.players.iter().zip(&now.players) {
                if actor.id != id {
                    assert_eq!(known.ammo, [0; 10]);
                    assert_eq!(known.cash, 0);
                    assert_eq!(known.dash_ready, 0);
                    assert_eq!(known.fire_ready, 0);
                    assert_eq!(known.reload_ready, 0);
                }
                if known.visible {
                    if actor.id == id {
                        assert_eq!(known, actor);
                        continue;
                    }
                    let direction = known.aim - bulanci_core::arena::combat::aim_at(actor);
                    let target = actor.aim - actor.pos;
                    assert_eq!(direction.z, 0);
                    if (target.x, target.y) == (0, 0) {
                        assert_eq!(direction, Point::default());
                    } else {
                        let distance = direction.distance_squared(Point::default()).isqrt();
                        assert!((127..=128).contains(&distance));
                        assert!(target.x * direction.x + target.y * direction.y > 0);
                        let cross = target.x * direction.y - target.y * direction.x;
                        assert!(
                            i64::from(cross).pow(2)
                                <= i64::from(target.x).pow(2) + i64::from(target.y).pow(2)
                        );
                    }
                    assert_eq!(known.pos, actor.pos);
                    assert_eq!(known.weapon, actor.weapon);
                    assert_eq!(known.dash_until, actor.dash_until);
                    assert_eq!(known.flash_until, actor.flash_until);
                } else {
                    assert_eq!(known.pos, Point::default());
                    assert_eq!(known.aim, Point::default());
                }
            }
            if id == 0 {
                let display = link.client.view(f64::from(now.tick)).unwrap();
                assert_eq!(display.tick, now.tick);
                assert_eq!(display.players.len(), MAX_PLAYERS);
                for event in &sample.events {
                    if let Event::Objective(ObjectiveEvent::VotePassed(issue)) = event {
                        self.votes.push(*issue);
                    }
                }
            }
        } else if now.tick <= SPECTATOR_DELAY {
            assert!(sample.players.iter().all(|actor| !actor.visible));
            assert!(sample.events.is_empty());
        } else {
            self.televised += 1;
            let tick = now.tick - SPECTATOR_DELAY;
            let mut source = history[history.len() - SPECTATOR_DELAY as usize - 1].clone();
            assert_eq!(source.tick, tick);
            source.events = history
                .iter()
                .filter(|s| s.tick > self.last_broadcast && s.tick <= tick)
                .flat_map(|s| s.events.iter().copied())
                .collect();
            self.last_broadcast = tick;
            assert_eq!(sample, &source);
        }
        Ok(())
    }
}

fn run(percent: u32, vote_at: u32) -> Result<()> {
    let settings = Settings::new(Mode::BattleRoyale);
    let mut host = Host::bind(BIND, settings, None, true)?;
    let mut seats = Vec::new();
    for seat in 0..MAX_PLAYERS as u8 {
        seats.push(Endpoint::connect(&mut host, seat, false)?);
    }
    seats.push(Endpoint::connect(&mut host, MAX_PLAYERS as u8, true)?);
    assert_eq!(host.active(), MAX_PLAYERS);
    assert_eq!(host.observers(), 1);
    let mut up = Loss::new(percent, 175);
    let mut down = Loss::new(percent, 129);
    let mut traffic = Traffic::default();
    let mut timings = Vec::new();
    let mut history = std::collections::VecDeque::new();
    let mut online_ticks = 0;
    let mut shots = 0u128;
    let mut dashes = 0u128;
    let ticks = vote_at + 8 * HZ;
    for tick in 1..=ticks {
        if tick == ticks {
            down.percent = 0;
        }
        online_ticks += host.connections();
        for endpoint in &mut seats {
            endpoint.send(tick - 1, vote_at, &mut up)?;
        }
        let sent_before = host.counts().0;
        let start = Instant::now();
        host.poll()?;
        host.step(Command::default())?;
        if tick.is_multiple_of(SNAPSHOT_INTERVAL) {
            timings.push(start.elapsed().as_micros());
        }
        for event in &host.frame().events {
            match event {
                Event::Shot { player, .. } => shots |= 1 << *player,
                Event::Dash { player } => dashes |= 1 << *player,
                _ => {}
            }
        }
        let expected = (host.counts().0 - sent_before) as usize;
        history.push_back(host.frame().clone());
        if history.len() > (SPECTATOR_DELAY + HZ) as usize {
            history.pop_front();
        }
        if expected != 0 || !seats[SUBJECT as usize].kicked && host.active() < MAX_PLAYERS {
            traffic.drain(&mut seats, &history, expected, &mut down)?;
        }
    }

    assert_eq!(host.counts(), (traffic.packets as u64, 0));
    assert_eq!(host.active(), MAX_PLAYERS - 1);
    assert_eq!(host.observers(), 1);
    assert!(seats[SUBJECT as usize].kicked);
    assert!(shots.count_ones() >= 95);
    assert!(dashes.count_ones() >= 90);
    assert_eq!(host.frame().map, 2);
    assert_eq!(
        traffic.votes,
        [VoteCommand::Kick(SUBJECT), VoteCommand::Map(2)]
    );
    assert!(traffic.televised > 0);
    assert!(traffic.visible_steps > 0 && traffic.heard_steps > 0);
    for endpoint in seats.iter().filter(|e| !e.kicked) {
        assert_eq!(endpoint.link.client.server_tick(), ticks);
        assert_eq!(endpoint.link.client.latest().unwrap().map, 2);
    }

    let encoded = host.finish()?.context("missing recording")?.encode()?;
    let replay = Tape::decode(&encoded)?;
    assert_eq!(replay.ticks, ticks);
    assert_eq!(&replay.verify()?, host.frame());
    timings.sort_unstable();
    let quantile = |pct: usize| timings[timings.len() * pct / 100];
    let bandwidth = traffic.bytes * HZ as usize / online_ticks;
    eprintln!(
        "100 players + observer / {ticks} ticks / {percent}% loss / {} upstream and {} downstream drops / {} datagrams / {} frames + {} broadcast / {} visible footsteps + {} hidden cues / {bandwidth} B/s per connection / host + polling + recording + UDP at publish p50 {} p95 {} p99 {} µs / {} replay bytes",
        up.drops, down.drops, traffic.packets, traffic.frames, traffic.televised, traffic.visible_steps, traffic.heard_steps,
        quantile(50), quantile(95), quantile(99), encoded.len()
    );
    Ok(())
}

#[test]
fn full_royale_and_delayed_broadcast_over_loopback() -> Result<()> {
    run(0, HZ * 2)
}

#[test]
fn full_royale_and_delayed_broadcast_over_lossy_loopback() -> Result<()> {
    run(7, HZ * 2)
}
