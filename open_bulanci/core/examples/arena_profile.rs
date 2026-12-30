use anyhow::{ensure, Result};
use bulanci_core::arena::net::{
    Client, Peer, Replicator, DATAGRAM_LIMIT, SNAPSHOT_INTERVAL, SPECTATOR_DELAY,
};
use bulanci_core::arena::{Event, Match, Mode, Phase, Settings, HZ};
use std::time::{Duration, Instant};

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
    let (mut bytes, mut packets) = (0u64, 0usize);
    let (mut frags, mut shots, mut dashes, mut lights) = (0, 0, 0, 0);
    for _ in 0..ticks {
        let start = Instant::now();
        let frame = game.step()?;
        sim.push(start.elapsed());
        for event in &frame.events {
            match event {
                Event::Shot { .. } => shots += 1,
                Event::Kill { .. } => frags += 1,
                Event::Dash { .. } => dashes += 1,
                Event::Light { .. } => lights += 1,
                _ => {}
            }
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
                    for packet in stream {
                        bytes += packet.len() as u64;
                        packets += 1;
                        ensure!(packet.len() <= DATAGRAM_LIMIT);
                        client.receive(&packet)?;
                    }
                    ensure!(
                        client.server_tick() == frame.tick,
                        "missing snapshot {}",
                        frame.tick
                    );
                    let ack = client.command(frame.tick + client.input_lead(), Default::default());
                    let start = Instant::now();
                    peer.accept(&ack, frame.tick)?;
                    peer.command(frame.tick + 1);
                    publish += start.elapsed();
                }
                if frame.tick > SPECTATOR_DELAY {
                    let spectator = clients.last().unwrap().1.latest().unwrap();
                    ensure!(spectator.tick == frame.tick - SPECTATOR_DELAY);
                }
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
    println!("{:?} {} seats, {} ticks, {} alive, {frags} kills, {shots} shots, {dashes} dashes, {lights} lights; {:?} score {:?} result {:?}",frame.mode,frame.players.len(),frame.tick,remaining,frame.phase,frame.scores,frame.objectives.reason);
    if !broadcasts.is_empty() {
        println!(
            "{} recipients, {packets} packets, {bytes} bytes, average {:.1} KiB/s per recipient",
            clients.len(),
            bytes as f64 / 1024. / seconds / clients.len() as f64
        );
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
