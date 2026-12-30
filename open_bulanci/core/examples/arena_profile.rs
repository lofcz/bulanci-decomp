use anyhow::{ensure, Result};
use bulanci_core::arena::net::{
    Client, Feed, Peer, Replicator, DATAGRAM_LIMIT, SNAPSHOT_INTERVAL, SPECTATOR_DELAY,
};
use bulanci_core::arena::{
    map_id, rules::ObjectiveEvent, Event, Match, Mode, Phase, Settings, Weapon, HZ, SOLO,
};
use std::time::{Duration, Instant};

#[derive(Default)]
struct Traffic {
    snapshots: u64,
    packets: usize,
    bytes: u64,
    peak: u64,
}

impl Traffic {
    fn add(&mut self, packets: usize, bytes: u64) {
        self.snapshots += 1;
        self.packets += packets;
        self.bytes += bytes;
        self.peak = self.peak.max(bytes);
    }

    fn report(&self, label: &str) {
        if self.snapshots == 0 {
            return;
        }
        let seconds = self.snapshots as f64 * f64::from(SNAPSHOT_INTERVAL) / f64::from(HZ);
        println!(
            "{label}  {} snapshots, {} packets, {:.1} KiB/s per recipient, peak {} bytes per snapshot",
            self.snapshots, self.packets, self.bytes as f64 / 1024. / seconds, self.peak
        );
    }
}

fn report(label: &str, samples: &mut [Duration]) {
    samples.sort_unstable();
    let mean = samples.iter().sum::<Duration>() / samples.len() as u32;
    println!(
        "{label} avg {mean:?} median {:?} p95 {:?} p99 {:?} max {:?}",
        samples[samples.len() / 2],
        samples[samples.len() * 95 / 100],
        samples[samples.len() * 99 / 100],
        samples.last().unwrap()
    );
}

fn main() -> Result<()> {
    let mut args = std::env::args().skip(1);
    let mode = args.next().as_deref().unwrap_or("royale").parse::<Mode>()?;
    let ticks = args.next().as_deref().unwrap_or("3600").parse::<u32>()?;
    let mut settings = Settings::new(mode);
    if let Some(limit) = args.next() {
        settings.limit = limit.parse()?;
    }
    if let Some(n) = args.next() {
        settings.seats = n.parse()?;
    }
    let replicate = args.next().as_deref() != Some("solo");
    if let Some(seed) = args.next() {
        settings.seed = seed.parse()?;
    }
    if let Some(map) = args.next() {
        settings.map = map_id(&map)?;
    }
    ensure!(
        args.next().is_none(),
        "expected mode ticks limit seats [solo|network] [seed] [map]"
    );
    ensure!(ticks > 0, "positive duration required");
    let mut game = Match::new(settings, true)?;
    let mut publisher = Replicator::default();
    let mut clients = (0..settings.seats)
        .map(Some)
        .chain([None])
        .map(|id| (Peer::new(id), Client::new(id)))
        .collect::<Vec<_>>();
    let mut sim = Vec::new();
    let mut broadcasts = Vec::new();
    let mut host = Vec::new();
    let mut playing = Traffic::default();
    let mut following = Traffic::default();
    let mut delayed = Traffic::default();
    let (mut frags, mut shots, mut dashes, mut lights) = (0, 0, 0, 0);
    let mut fired = [0u32; Weapon::ALL.len()];
    let mut kills = [0u32; Weapon::ALL.len()];
    let mut first_kill = None;
    let mut pickups = 0;
    let mut planted = 0;
    let mut defused = 0;
    let mut captures = 0;
    let mut population = Vec::new();
    for _ in 0..ticks {
        let start = Instant::now();
        let frame = game.step()?;
        sim.push(start.elapsed());
        for event in &frame.events {
            match event {
                Event::Shot { weapon, .. } => {
                    fired[*weapon as usize] += 1;
                    shots += 1;
                }
                Event::Kill { killer, weapon, .. } => {
                    first_kill.get_or_insert(frame.tick);
                    if *killer != SOLO {
                        kills[*weapon as usize] += 1;
                    }
                    frags += 1;
                }
                Event::Objective(ObjectiveEvent::SupplyTaken { .. }) => pickups += 1,
                Event::Objective(ObjectiveEvent::Planted { .. }) => planted += 1,
                Event::Objective(ObjectiveEvent::Defused { .. }) => defused += 1,
                Event::Objective(ObjectiveEvent::Captured { .. }) => captures += 1,
                Event::Dash { .. } => dashes += 1,
                Event::Light { .. } => lights += 1,
                _ => {}
            }
        }
        if mode == Mode::BattleRoyale
            && (frame.tick == HZ * 2
                || frame.tick == HZ * 15 / 2
                || frame.tick == HZ * 15
                || frame.tick.is_multiple_of(HZ * 30))
        {
            population.push((
                frame.tick,
                frame.players.iter().filter(|p| p.alive()).count(),
            ));
        }
        let mut cost = start.elapsed();
        if replicate {
            let start = Instant::now();
            publisher.begin_tick(frame);
            cost += start.elapsed();
            if frame.tick.is_multiple_of(SNAPSHOT_INTERVAL) {
                let mut publish = Duration::ZERO;
                for (peer, client) in &mut clients {
                    let start = Instant::now();
                    let stream = publisher.try_packets(peer)?;
                    publish += start.elapsed();
                    let packets = stream.len();
                    let mut bytes = 0;
                    for packet in stream {
                        bytes += packet.len() as u64;
                        ensure!(packet.len() <= DATAGRAM_LIMIT);
                        client.receive(&packet)?;
                    }
                    ensure!(
                        client.server_tick() == frame.tick,
                        "missing snapshot {}",
                        frame.tick
                    );
                    let traffic = match client.feed() {
                        Feed::Playing(_) => &mut playing,
                        Feed::Following(_) => &mut following,
                        Feed::Delayed => {
                            if frame.tick > SPECTATOR_DELAY {
                                ensure!(
                                    client.latest().unwrap().tick == frame.tick - SPECTATOR_DELAY
                                );
                            }
                            &mut delayed
                        }
                    };
                    traffic.add(packets, bytes);
                    let ack = client.command(frame.tick + client.input_lead(), Default::default());
                    let start = Instant::now();
                    peer.accept(&ack, frame.tick)?;
                    peer.command(frame.tick + 1);
                    publish += start.elapsed();
                }
                ensure!(clients.last().unwrap().1.feed() == Feed::Delayed);
                broadcasts.push(publish);
                cost += publish;
            }
        }
        host.push(cost);
        if frame.phase == Phase::Finished {
            break;
        }
    }
    let frame = game.frame();
    let seconds = f64::from(frame.tick) / f64::from(HZ);
    let remaining = frame.players.iter().filter(|p| p.alive()).count();
    println!(
        "{} seed {}, {seconds:.2}s played",
        frame.map().name,
        settings.seed
    );
    println!("{:?} {} seats, {} ticks, {} alive, {frags} kills, {shots} shots, {dashes} dashes, {lights} lights; {:?} score {:?} result {:?}",frame.mode,frame.players.len(),frame.tick,remaining,frame.phase,frame.scores,frame.objectives.reason);
    if let Some(tick) = first_kill {
        println!("First death at {:.2}s", f64::from(tick) / f64::from(HZ));
    }
    if !population.is_empty() {
        let live = population
            .iter()
            .map(|(tick, count)| format!("{:.1}s={count}", f64::from(*tick) / f64::from(HZ)))
            .collect::<Vec<_>>()
            .join("  ");
        println!("Survivors  {live}");
    }
    println!("{pickups} supplies, {planted} planted, {defused} defused, {captures} flags captured");
    for (i, w) in Weapon::ALL.iter().enumerate() {
        if fired[i] != 0 {
            println!("{:16} {:5} shots {:4} kills", w.name(), fired[i], kills[i]);
        }
    }
    if !broadcasts.is_empty() {
        let packets = playing.packets + following.packets + delayed.packets;
        let bytes = playing.bytes + following.bytes + delayed.bytes;
        println!(
            "{} recipients, {packets} packets, {bytes} bytes, average {:.1} KiB/s per recipient",
            clients.len(),
            bytes as f64 / 1024. / seconds / clients.len() as f64
        );
        playing.report("Playing");
        following.report("Following a teammate");
        delayed.report("Delayed broadcast");
        report("publish + ACK", &mut broadcasts);
    }
    report("simulation + recording", &mut sim);
    report("authority + publish", &mut host);
    let recording = game.finish()?.unwrap().encode()?;
    let replayed = bulanci_core::arena::tape::Tape::decode(&recording)?.verify()?;
    ensure!(&replayed == game.frame(), "recorded state differs");
    println!(
        "Verified all {} ticks, {} bytes on disk",
        replayed.tick,
        recording.len()
    );
    Ok(())
}
