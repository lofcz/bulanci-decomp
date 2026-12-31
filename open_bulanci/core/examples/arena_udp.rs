use anyhow::{bail, ensure, Context, Result};
use bulanci_core::{
    arena::{
        bots::Squad,
        host::Host,
        map_id,
        net::{perspective, Feed, SNAPSHOT_INTERVAL, SPECTATOR_DELAY},
        rules::ObjectiveEvent,
        tape::Tape,
        wire::{bind_udp, CommandClock, Link, Packet, Update},
        Command, Event, Frame, Mode, Phase, Point, Settings, HZ, MAX_PLAYERS,
    },
    transport::DATAGRAM_LIMIT,
};
use std::collections::VecDeque;
use std::net::{Ipv4Addr, SocketAddr, UdpSocket};
use std::time::{Duration, Instant};

#[path = "arena_udp/path.rs"]
mod path;
#[path = "arena_udp/samples.rs"]
mod samples;

use path::{Queue, Route};
use samples::Report;

const BIND: SocketAddr = SocketAddr::new(std::net::IpAddr::V4(Ipv4Addr::LOCALHOST), 0);
const LOBBY: u32 = 2 * HZ;
const RETRY: Duration = Duration::from_millis(250);
const TAIL: u32 = SPECTATOR_DELAY + HZ;
const CROWD: u32 = 18 * HZ;

fn elapsed(tick: u32) -> Duration {
    Duration::from_secs_f64(f64::from(tick) / f64::from(HZ))
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Profile {
    Lan,
    Wan,
    Late,
}

impl Profile {
    fn join(self, index: u32) -> u32 {
        match (self, MAX_PLAYERS as u32 - index) {
            (Self::Late, 2) => LOBBY + HZ,
            (Self::Late, 1) => LOBBY + 4 * HZ,
            (Self::Late, 0) => LOBBY + 6 * HZ,
            _ => 0,
        }
    }
}

struct Prediction {
    tick: u32,
    baseline: u32,
    sent: Duration,
    fire: bool,
    position: Point,
}

struct Seat {
    socket: UdpSocket,
    link: Link,
    clock: CommandClock,
    route: Route,
    phase: Duration,
    join: u32,
    retry: Duration,
    interrupted: Option<u32>,
    up: Queue,
    down: Queue,
    ai: Squad,
    input: [Command; MAX_PLAYERS],
    pending: VecDeque<Prediction>,
    last_warp: u32,
    path: VecDeque<Point>,
    thought: u32,
    hotspot: Option<Point>,
}

impl Seat {
    fn new(
        index: u32,
        seed: u32,
        addr: SocketAddr,
        hotspot: Option<Point>,
        profile: Profile,
    ) -> Result<Self> {
        let socket = bind_udp(BIND)?;
        socket.connect(addr)?;
        let watch = index == MAX_PLAYERS as u32;
        let name = format!("Pilot {index}");
        let join = profile.join(index);
        let seed = seed.wrapping_add(index.wrapping_mul(0x9e3779b9));
        Ok(Self {
            socket,
            link: Link::new([index as u8; 16], &name, watch),
            clock: CommandClock::default(),
            route: if profile == Profile::Lan {
                Route::lan()
            } else {
                Route::wan(index)
            },
            phase: Duration::from_nanos(u64::from(seed % (1_000_000_000 / HZ))),
            join,
            retry: Duration::ZERO,
            interrupted: None,
            up: Queue::new(seed),
            down: Queue::new(!seed),
            ai: Squad::default(),
            input: [Command::default(); MAX_PLAYERS],
            pending: VecDeque::new(),
            last_warp: 0,
            path: VecDeque::new(),
            thought: 0,
            hotspot,
        })
    }

    fn send(&mut self, now: Duration, report: &mut Report) -> Result<()> {
        while let Some(bytes) = self.up.receive(now, &mut report.up) {
            ensure!(self.socket.send(&bytes)? == bytes.len());
        }
        Ok(())
    }

    fn collect(&mut self, tick: u32, now: Duration, report: &mut Report) -> Result<()> {
        let mut buf = [0; DATAGRAM_LIMIT + 1];
        let mut bytes = 0;
        loop {
            let n = match self.socket.recv(&mut buf) {
                Ok(n) => n,
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => break,
                Err(e) => return Err(e.into()),
            };
            if let Some(Packet::World { .. }) = Packet::decode(&buf[..n]) {
                report.datagrams += 1;
                bytes += n as u64;
            }
            self.down
                .send(self.route, tick, now, buf[..n].to_vec(), &mut report.down);
        }
        if bytes != 0 {
            if self.link.client.feed() == Feed::Delayed {
                report.delayed_frames += 1;
                report.delayed_bytes += bytes;
            } else {
                report.live_frames += 1;
                report.live_bytes += bytes;
            }
        }
        Ok(())
    }

    fn verify(
        &mut self,
        history: &VecDeque<Frame>,
        prev: u32,
        now: Duration,
        report: &mut Report,
    ) -> Result<()> {
        let client = &self.link.client;
        let live = client.server_tick();
        let sample = client.latest().unwrap();
        let tick = history.back().context("missing authority")?.tick;
        ensure!(prev < live && live <= tick);
        if prev == 0 && self.join > LOBBY {
            report.late.time(now - elapsed(self.join));
            if let Some(id) = self.link.seat {
                let inherited = history
                    .iter()
                    .rev()
                    .filter_map(|f| f.player(id))
                    .find(|actor| actor.bot);
                if inherited.is_some_and(|actor| !actor.alive() && actor.lives == 0) {
                    ensure!(
                        sample
                            .player(id)
                            .is_some_and(|p| !p.alive() && p.lives == 0),
                        "eliminated bot respawned at handoff"
                    );
                    report.inherited |= 1u128 << id;
                }
            }
        }
        if prev != 0 {
            report.skipped += u64::from((live - prev) / SNAPSHOT_INTERVAL - 1);
            report.gaps.time(now - self.clock.last_frame);
        }
        if let Some(end) = self.interrupted.filter(|&end| live >= end) {
            report.recovery.time(now - elapsed(LOBBY + end));
            self.interrupted = None;
        }
        report.frames += 1;
        report.age.time(now - elapsed(LOBBY + live));
        report.rtt.push(client.latency_ticks());
        self.clock.last_frame = now;
        if client.feed() == Feed::Delayed && live <= SPECTATOR_DELAY {
            ensure!(sample.players.iter().all(|actor| !actor.visible));
            return Ok(());
        }
        let source = &history[history.len() - 1 - (tick - sample.tick) as usize];
        ensure!(source.tick == sample.tick && sample.players.len() == source.players.len());
        if client.feed() == Feed::Delayed {
            ensure!(
                sample.tick + SPECTATOR_DELAY == live && sample.players == source.players,
                "delayed feed differs at {live}"
            );
        } else {
            let id = self.link.seat.unwrap();
            ensure!(
                sample.tick == live && sample.player(id) == source.player(id),
                "predicted state entered authoritative snapshot"
            );
            let viewer = source.player(id).context("missing seat")?;
            if sample.mode == Mode::Ctf {
                ensure!(
                    sample.scores == source.scores
                        && sample.objectives.flags == source.objectives.flags,
                    "flag state diverged at {live}"
                );
            }
            let mut shown = 0;
            for (p, truth) in sample.players.iter().zip(&source.players) {
                if p.id == id {
                    continue;
                }
                let ally = viewer.allied(truth);
                if ally {
                    ensure!(
                        p.visible
                            && p.ammo == truth.ammo
                            && p.cash == truth.cash
                            && p.fire_ready == truth.fire_ready
                            && p.reload_ready == truth.reload_ready
                            && p.dash_ready == truth.dash_ready
                            && p.motion == truth.motion,
                        "teammate {} state diverged at {live}",
                        p.id
                    );
                } else {
                    ensure!(
                        p.ammo == [0; 10]
                            && p.cash == 0
                            && p.fire_ready == 0
                            && p.reload_ready == 0
                            && p.dash_ready == 0
                            && p.motion == Default::default(),
                        "opponent {} exposed private state at {live}",
                        p.id
                    );
                }
                if p.visible {
                    ensure!(p.pos == truth.pos);
                    shown += u32::from(!ally);
                } else {
                    ensure!(p.pos == Point::default() && p.aim == Point::default());
                }
            }
            if sample.player(id).unwrap().alive() {
                report.visible.push(shown);
            }
            if (live / SNAPSHOT_INTERVAL + u32::from(id)).is_multiple_of(HZ) {
                let (scoped, _) = perspective(source, id);
                ensure!(
                    scoped.players == sample.players
                        && scoped.broken_lights == sample.broken_lights
                );
            }
            report.sounds += client.sounds().len() as u64;
            let mut after = prev + 1;
            for event in &sample.events {
                if !matches!(event,Event::Hit{player,..} if *player==id) {
                    continue;
                }
                let at = history
                    .iter()
                    .rev()
                    .take_while(|f| f.tick >= after)
                    .filter(|f| f.tick <= live && f.events.contains(event))
                    .last()
                    .context("unconfirmed own hit")?
                    .tick;
                report.feedback.time(now - elapsed(LOBBY + at));
                after = at;
            }
        }
        report.actor_checks += sample.players.len() as u64;
        Ok(())
    }

    fn decide(&mut self, now: Duration) -> Command {
        let Some(id) = self.link.seat else {
            return Command::default();
        };
        let client = &self.link.client;
        if client.feed() == Feed::Delayed || !client.latest().unwrap().player(id).unwrap().alive() {
            return Command::default();
        }
        let mut frame = client.view(self.clock.render_tick(client, now)).unwrap();
        self.thought = (self.thought + 1).max(frame.tick);
        frame.tick = self.thought;
        for actor in &mut frame.players {
            actor.bot = actor.id == id;
        }
        self.ai.command(&frame, &mut self.input);
        let mut input = self.input[usize::from(id)];
        if let Some(center) = self.hotspot.filter(|_| frame.tick < CROWD) {
            let actor = frame.player(id).unwrap();
            if (frame.tick + u32::from(id)).is_multiple_of(HZ / 2) {
                self.path = frame.map().route(actor.pos, center).into();
            }
            while self
                .path
                .front()
                .is_some_and(|p| p.distance_squared(actor.pos) < 12 * 12)
            {
                self.path.pop_front();
            }
            let direction = self.path.front().copied().unwrap_or(center) - actor.pos;
            let axis = |v: i32| if v.abs() > 4 { v.signum() as i8 } else { 0 };
            input.mx = axis(direction.x);
            input.my = axis(direction.y);
            input.dash = frame.tick >= actor.dash_ready;
            input.fire = false;
        }
        input
    }

    fn drive(&mut self, step: u32, history: &VecDeque<Frame>, report: &mut Report) -> Result<()> {
        if step < self.join {
            return Ok(());
        }
        let now = elapsed(step) + self.phase;
        let tick = step.saturating_sub(LOBBY);
        if tick > 0 {
            report.client_ticks += 1;
        }
        if let Some(end) = self.route.blackout(tick) {
            self.interrupted = Some(end);
        }
        self.collect(tick, elapsed(step), report)?;
        while let Some(bytes) = self.down.receive(now, &mut report.down) {
            let prev = self.link.client.server_tick();
            match self.link.receive(&bytes)? {
                Update::Frame => self.verify(history, prev, now, report)?,
                Update::Challenge | Update::Accepted => {
                    let response = if self.link.settings.is_some() {
                        self.link.retry()?
                    } else {
                        self.link.join()?
                    };
                    self.up
                        .send(self.route, tick, now, response, &mut report.up);
                    self.retry = now + RETRY;
                }
                Update::Ignore => {}
                other => bail!("unexpected reply {other:?}"),
            }
        }
        if self.link.client.latest().is_none() {
            if now >= self.retry {
                let retry = self.link.retry()?;
                self.up.send(self.route, tick, now, retry, &mut report.up);
                self.retry = now + RETRY;
            }
            return Ok(());
        }
        let input = self.decide(now);
        let mut target = None;
        for (t, action) in self.clock.commands(&self.link.client, now, input) {
            let packet = self.link.command(t, action)?;
            self.up.send(self.route, tick, now, packet, &mut report.up);
            target = Some(t);
        }
        if let (Some(t), Some(id)) = (target, self.link.seat) {
            let client = &self.link.client;
            if client.feed() != Feed::Delayed
                && client.latest().unwrap().player(id).unwrap().alive()
            {
                report.spoke |= 1u128 << id;
                if t > tick {
                    let display = client.view(self.clock.render_tick(client, now)).unwrap();
                    let position = display.player(id).unwrap().pos;
                    self.pending.push_back(Prediction {
                        tick: t,
                        baseline: client.latest().unwrap().tick,
                        sent: now,
                        fire: input.fire,
                        position,
                    });
                }
            }
        }
        Ok(())
    }

    fn compare(&mut self, frame: &Frame, now: Duration, report: &mut Report) {
        let Some(id) = self.link.seat else { return };
        let actual = frame.player(id).unwrap();
        if !frame.map().interactions.portals.is_empty()
            && frame
                .events
                .iter()
                .any(|e| matches!(e, Event::Portal { pos } if *pos == actual.pos))
        {
            self.last_warp = frame.tick;
        }
        if let Some(prediction) = self.pending.pop_front_if(|p| p.tick == frame.tick) {
            if actual.alive() && frame.phase == Phase::Live {
                let error = actual.pos.distance_squared(prediction.position).isqrt() as u32;
                report.prediction(error, self.last_warp > prediction.baseline);
            }
            if prediction.fire
                && frame
                    .events
                    .iter()
                    .any(|e| matches!(e,Event::Shot{player,..} if *player==id))
            {
                report.fire.time(now - prediction.sent);
            }
        }
    }
}

fn main() -> Result<()> {
    run(std::env::args().skip(1))
}

fn run(mut args: impl Iterator<Item = String>) -> Result<()> {
    let map = map_id(args.next().as_deref().unwrap_or("grove"))?;
    let scenario = args.next().unwrap_or_else(|| "normal".into());
    let mode = match scenario.as_str() {
        "normal" | "crowd" => Mode::BattleRoyale,
        "ctf" => Mode::Ctf,
        "tdm" => Mode::Tdm,
        _ => bail!("expected normal, crowd, ctf or tdm"),
    };
    let mut settings = Settings {
        map,
        seats: MAX_PLAYERS as u8,
        ..Settings::new(mode)
    };
    let limit = args.next().as_deref().unwrap_or("36000").parse::<u32>()?;
    settings.seed = args.next().as_deref().unwrap_or("1").parse()?;
    let pace = args.next().unwrap_or_else(|| "fast".into());
    let network = args.next().unwrap_or_else(|| "wan".into());
    let profile = match network.as_str() {
        "lan" => Profile::Lan,
        "wan" => Profile::Wan,
        "late" => Profile::Late,
        _ => bail!("expected lan, wan or late"),
    };
    ensure!(
        matches!(pace.as_str(), "fast" | "realtime")
            && (8 * HZ + 1..=u32::MAX - LOBBY - TAIL).contains(&limit)
            && args.next().is_none(),
        "usage: arena_udp [map] [normal|crowd|ctf|tdm] [ticks] [seed] [fast|realtime] [wan|lan|late]"
    );
    let mut host = Host::bind(BIND, settings, None, true)?;
    let map = host.frame().map();
    let center = Point::new(map.width / 2, map.height / 2, 0);
    let hotspot = if scenario == "crowd" {
        Some(
            *map.drops
                .iter()
                .min_by_key(|p| p.distance_squared(center))
                .context("crowd scenario requires a drop point")?,
        )
    } else {
        None
    };
    println!(
        "{} {scenario} seed {} at {HZ} Hz, {pace}, {network} loopback, {limit} ticks max",
        map.name, settings.seed
    );
    let mut seats = (0..=MAX_PLAYERS as u32)
        .map(|index| {
            Seat::new(
                index,
                settings.seed as u32,
                host.local_addr()?,
                hotspot,
                profile,
            )
        })
        .collect::<Result<Vec<_>>>()?;
    let mut report = Report::default();
    let mut history = VecDeque::new();
    let (mut takes, mut returns, mut captures) = (0u32, 0u32, 0u32);
    let start = Instant::now();
    let mut game_start = start;
    let mut ended = None;
    for step in 0..=LOBBY + limit + TAIL {
        let now = elapsed(step);
        if pace == "realtime" {
            std::thread::sleep(now.saturating_sub(start.elapsed()));
        }
        let whole = Instant::now();
        for seat in &mut seats {
            seat.send(now, &mut report)?;
        }
        let server = Instant::now();
        host.poll()?;
        let polled = server.elapsed();
        if step > LOBBY {
            let frame = host.step(Command::default())?;
            let elapsed = server.elapsed();
            if pace == "realtime" {
                report.schedule.time(start.elapsed().saturating_sub(now));
            }
            report.poll.time(polled);
            report.host.time(elapsed);
            let alive = frame.players.iter().filter(|p| p.alive()).count();
            if frame.tick.is_multiple_of(SNAPSHOT_INTERVAL) {
                report.published.time(elapsed);
                if alive >= 80 {
                    report.hotspot.time(elapsed);
                }
            }
            if frame.tick.is_multiple_of(30 * HZ) {
                println!(
                    "{} ticks, {alive} alive, {} shots and {} hits",
                    frame.tick, report.shots, report.hits
                );
            }
            for event in &frame.events {
                match event {
                    Event::Shot { .. } => report.shots += 1,
                    Event::Hit { .. } => report.hits += 1,
                    Event::Objective(ObjectiveEvent::FlagTaken { .. }) => takes += 1,
                    Event::Objective(ObjectiveEvent::FlagReturned { .. }) => returns += 1,
                    Event::Objective(ObjectiveEvent::Captured { .. }) => captures += 1,
                    _ => {}
                }
            }
            for seat in &mut seats {
                seat.compare(frame, now, &mut report);
            }
            history.push_back(frame.clone());
            if history.len() > (SPECTATOR_DELAY + 3 * HZ) as usize {
                history.pop_front();
            }
            if host.active() == MAX_PLAYERS && host.observers() == 1 {
                report.full += 1;
            }
        }
        for seat in &mut seats {
            seat.drive(step, &history, &mut report)
                .with_context(|| format!("tick {} seat {:?}", host.frame().tick, seat.link.seat))?;
        }
        if step > LOBBY {
            report.clients.time(whole.elapsed());
        } else if step == LOBBY {
            if profile != Profile::Late {
                ensure!(
                    host.active() == MAX_PLAYERS && host.observers() == 1,
                    "lobby closed before every remote client joined"
                );
            }
            game_start = Instant::now();
        }
        let frame = host.frame();
        if frame.phase == Phase::Finished {
            let at = *ended.get_or_insert(frame.tick);
            if frame.tick - at >= TAIL {
                break;
            }
        } else if frame.tick >= limit {
            break;
        }
    }
    let frame = host.frame();
    println!(
        "Elapsed {:?}, {} alive, phase {:?}",
        start.elapsed(),
        frame.players.iter().filter(|p| p.alive()).count(),
        frame.phase
    );
    if mode == Mode::Ctf {
        println!(
            "{takes} flag takes, {returns} returns, {captures} captures, score {:?}",
            frame.scores
        );
        ensure!(captures == frame.scores.iter().copied().map(u32::from).sum::<u32>());
    }
    report.print(frame.tick, game_start.elapsed());
    let (sent, failed) = host.counts();
    ensure!(
        failed == 0 && sent == report.datagrams,
        "UDP delivery mismatch before path simulation: {sent} sent, {failed} failed, {} received",
        report.datagrams
    );
    if profile != Profile::Late {
        ensure!(
            report.full == frame.tick,
            "a client dropped during the match"
        );
    }
    if profile == Profile::Lan {
        let expected = u64::from(frame.tick / SNAPSHOT_INTERVAL) * seats.len() as u64;
        ensure!(
            report.frames == expected && report.skipped == 0,
            "clean loopback must deliver all {expected} snapshots with every seat active"
        );
    }
    ensure!(
        host.active() == MAX_PLAYERS
            && host.observers() == 1
            && report.spoke & report.inherited == 0
            && (report.spoke | report.inherited).count_ones() == MAX_PLAYERS as u32
    );
    ensure!(seats
        .iter()
        .all(|seat| frame.tick.saturating_sub(seat.link.client.server_tick()) < 2 * HZ));
    if let Some(at) = ended {
        for seat in &seats {
            let sample = seat
                .link
                .client
                .latest()
                .context("missing final snapshot")?;
            ensure!(
                sample.phase == Phase::Finished
                    && sample.objectives.winner == frame.objectives.winner
                    && sample.objectives.reason == frame.objectives.reason
                    && sample.scores == frame.scores,
                "seat {:?} missed the final standings at {at}",
                seat.link.seat
            );
        }
        println!(
            "Match ended at {at}, all {} clients received the final result",
            seats.len()
        );
    }
    let bytes = host.finish()?.context("recording disabled")?.encode()?;
    let tape = Tape::decode(&bytes)?;
    ensure!(
        tape.ticks == host.frame().tick && &tape.verify()? == host.frame(),
        "replay diverged"
    );
    println!(
        "Verified all {} ticks, {} replay bytes",
        tape.ticks,
        bytes.len()
    );
    Ok(())
}

#[test]
#[ignore]
fn full_rosters_and_late_handoffs_survive_early_eliminations() -> Result<()> {
    for profile in ["wan", "late"] {
        let args = ["retail_eight_bit", "normal", "600", "2", "fast", profile];
        run(args.into_iter().map(str::to_owned))?;
    }
    Ok(())
}

#[test]
#[ignore]
fn team_modes_keep_allied_loadouts_private_from_opponents() -> Result<()> {
    for (mode, profile) in [("ctf", "lan"), ("tdm", "wan")] {
        let args = ["rooftops", mode, "600", "5", "fast", profile];
        run(args.into_iter().map(str::to_owned))?;
    }
    Ok(())
}
