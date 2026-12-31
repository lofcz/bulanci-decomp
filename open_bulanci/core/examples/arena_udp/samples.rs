use super::{HZ, SNAPSHOT_INTERVAL};
use bulanci_core::transport::DATAGRAM_LIMIT;
use std::time::Duration;

#[derive(Default)]
pub struct Samples(Vec<u32>);

impl Samples {
    pub fn push(&mut self, value: u32) {
        self.0.push(value);
    }

    pub fn time(&mut self, duration: Duration) {
        self.push(duration.as_micros() as u32);
    }

    pub fn report(&mut self, name: &str) {
        if self.0.is_empty() {
            return;
        }
        self.0.sort_unstable();
        let n = self.0.len();
        let mean = self.0.iter().map(|&v| u64::from(v)).sum::<u64>() as f64 / n as f64;
        let q = |p: usize| self.0[(n * p).div_ceil(1000) - 1];
        println!(
            "{name:28} n {n:7} mean {mean:8.1} p50 {:6} p95 {:6} p99 {:6} p99.9 {:6} max {:6}",
            q(500),
            q(950),
            q(990),
            q(999),
            q(1000)
        );
    }
}

#[derive(Default)]
pub struct Traffic {
    sizes: Samples,
    pub dropped: u32,
    pub reordered: u32,
    pub bytes: u64,
}

impl Traffic {
    pub fn add(&mut self, len: usize) {
        assert!(len <= DATAGRAM_LIMIT);
        self.sizes.push(len as u32);
        self.bytes += len as u64;
    }

    fn report(&mut self, name: &str, seconds: f64, client_seconds: f64) {
        self.sizes.report(&format!("{name} packet bytes"));
        let packets = self.sizes.0.len() as u64;
        let ip = self.bytes + packets * 28;
        println!("{name} {} bytes, {} injected losses, {} reordered, {:.0} packets/s, {:.2} KiB/s per client, {:.2} Mbit/s incl. IPv4 + UDP",
            self.bytes, self.dropped, self.reordered, packets as f64 / seconds, self.bytes as f64 / client_seconds / 1024., ip as f64 * 8. / seconds / 1e6);
    }
}

#[derive(Default)]
pub struct Report {
    pub up: Traffic,
    pub down: Traffic,
    pub client_ticks: u64,
    pub frames: u64,
    pub datagrams: u64,
    pub schedule: Samples,
    pub skipped: u64,
    pub clients: Samples,
    pub published: Samples,
    pub poll: Samples,
    pub host: Samples,
    pub hotspot: Samples,
    pub live_frames: u64,
    pub live_bytes: u64,
    pub delayed_frames: u64,
    pub delayed_bytes: u64,
    pub visible: Samples,
    pub sounds: u64,
    pub hits: u64,
    pub shots: u64,
    pub late: Samples,
    pub age: Samples,
    pub rtt: Samples,
    pub gaps: Samples,
    pub recovery: Samples,
    pub fire: Samples,
    pub feedback: Samples,
    error: Samples,
    warped: Samples,
    pub full: u32,
    pub actor_checks: u64,
    pub spoke: u128,
    pub inherited: u128,
}

impl Report {
    pub fn prediction(&mut self, distance: u32, warped: bool) {
        if warped {
            self.warped.push(distance);
        } else {
            self.error.push(distance);
        }
    }

    pub fn print(&mut self, ticks: u32, wall: Duration) {
        let seconds = f64::from(ticks) / f64::from(HZ);
        let online = self.client_ticks as f64 / f64::from(HZ);
        let over = self.host.0.iter().filter(|&&t| t > 1_000_000 / HZ).count();
        let frequency = f64::from(HZ) / f64::from(SNAPSHOT_INTERVAL);
        let bandwidth =
            |bytes: u64, count: u64| bytes as f64 * frequency / count.max(1) as f64 / 1024.;
        println!("{ticks} ticks, {seconds:.3} s game time in {:.3} s wall time excluding lobby, {:.1} ticks/s",
            wall.as_secs_f64(), f64::from(ticks) / wall.as_secs_f64());
        println!("{} ticks with all seats and observer, {} controls, inherited eliminations {}, {} shots and {} hits, {over} host ticks over budget",
            self.full, self.spoke.count_ones(), self.inherited.count_ones(), self.shots, self.hits);
        println!(
            "{} world datagrams, {} snapshots, {} skipped, {} cues, {} replicated actors checked",
            self.datagrams, self.frames, self.skipped, self.sounds, self.actor_checks
        );
        println!(
            "{} live frames ({:.2} KiB/s), {} delayed ({:.2} KiB/s)",
            self.live_frames,
            bandwidth(self.live_bytes, self.live_frames),
            self.delayed_frames,
            bandwidth(self.delayed_bytes, self.delayed_frames)
        );
        self.up.report("Up", seconds, online);
        self.down.report("Down", seconds, online);
        self.poll.report("Receive + ack (us)");
        self.host.report("Host full tick (us)");
        self.published.report("Host publish tick (us)");
        self.hotspot.report("Publish, 80+ alive (us)");
        self.clients.report("Tick incl. all clients (us)");
        self.schedule.report("Host finish lag (us)");
        self.visible.report("Visible rivals");
        self.rtt.report("Client RTT (ticks)");
        self.late.report("Late join (us)");
        self.age.report("Delivered frame age (us)");
        self.gaps.report("Frame interval (us)");
        self.recovery.report("Post-outage recovery (us)");
        self.fire.report("Input to shot (us)");
        self.feedback.report("Hit to shooter HUD (us)");
        if !self.warped.0.is_empty() {
            self.error.report("No server warp (px)");
            self.warped.report("Server warp (px)");
            self.error.0.append(&mut self.warped.0);
        }
        self.error.report("Prediction error (px)");
    }
}
