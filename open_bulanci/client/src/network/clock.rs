use super::{
    AuthoritativeFrame, FrameInputs, InputFrame, Instant, VecDeque, MAX_ADAPTIVE_DELAY,
    MAX_INPUT_LEAD, TICK_RATE,
};

const CLOCK_SAMPLES: usize = 16;
const TICKS_PER_MS: f64 = TICK_RATE as f64 / 1000.0;
const DEAD_ZONE: f64 = 10.0 * TICKS_PER_MS;
const FULL_CORRECTION: f64 = 90.0 * TICKS_PER_MS;
const RESET_DRIFT: f64 = 150.0 * TICKS_PER_MS;
const MAX_SLEW: f64 = 0.2;
pub(crate) const MAX_INTERPOLATION: u64 = TICK_RATE / 10;

#[derive(Default)]
pub(super) struct ServerClock {
    latest: Option<(Instant, u64)>,
    phase: f64,
    samples: VecDeque<(f64, u64)>,
    early: u64,
    buffer: u64,
}

impl ServerClock {
    pub fn observe(&mut self, now: Instant, tick: u64, confirmed: u64) {
        let Some((at, previous)) = self.latest else {
            self.latest = Some((now, tick));
            self.samples
                .push_back((0.0, tick.saturating_sub(confirmed)));
            return;
        };
        if tick < previous || now < at {
            return;
        }
        let elapsed = now.duration_since(at).as_secs_f64() * TICK_RATE as f64;
        let phase = self.phase + elapsed - (tick - previous) as f64;
        if tick == previous {
            self.early = (-phase).max(0.0) as u64;
            return;
        }
        self.latest = Some((now, tick));
        if phase.abs() > RESET_DRIFT {
            self.samples.clear();
            self.samples
                .push_back((0.0, tick.saturating_sub(confirmed)));
            self.phase = 0.0;
            self.early = 0;
            self.buffer = 0;
            return;
        }
        if self.samples.len() == CLOCK_SAMPLES {
            self.samples.pop_front();
        }
        self.samples
            .push_back((phase, tick.saturating_sub(confirmed)));
        let mean =
            self.samples.iter().map(|(offset, _)| offset).sum::<f64>() / self.samples.len() as f64;
        let strength = ((mean.abs() - DEAD_ZONE) / (FULL_CORRECTION - DEAD_ZONE)).clamp(0.0, 1.0);
        let adjustment = mean.signum() * mean.abs().min(elapsed * MAX_SLEW * strength);
        self.phase = phase - adjustment;
        self.early = (-self.phase).max(0.0) as u64;
        let mut variation = 0.0_f64;
        for (offset, gap) in &mut self.samples {
            variation = variation.max((*offset - mean).abs()).max(*gap as f64);
            *offset -= adjustment;
        }
        self.buffer = (variation.round() as u64)
            .saturating_add(1)
            .min(MAX_INTERPOLATION);
    }

    pub fn interpolation_delay(&self) -> u64 {
        self.buffer.max(1)
    }

    pub fn input_lead(&self, minimum: u64, budget: u64) -> u64 {
        budget.saturating_sub(self.early).max(minimum)
    }
}

pub(super) struct InputDeadlines {
    sent: [(u8, u8); MAX_INPUT_LEAD as usize],
    missed: u64,
    floor: u64,
    margin: u64,
    relax_at: u64,
}

impl Default for InputDeadlines {
    fn default() -> Self {
        Self {
            sent: [(0, 0); MAX_INPUT_LEAD as usize],
            missed: 0,
            floor: 0,
            margin: 0,
            relax_at: 0,
        }
    }
}

impl InputDeadlines {
    pub fn sent(&mut self, tick: u64, latest: u64) {
        self.sent[(tick % MAX_INPUT_LEAD) as usize] =
            (tick.saturating_sub(latest) as u8, self.margin as u8);
    }

    pub fn finish(&mut self, frame: &AuthoritativeFrame, pending: &mut Vec<InputFrame>) {
        let mut missed = false;
        let mut active = false;
        pending.retain(|planned| {
            if planned.tick != frame.tick {
                return planned.tick > frame.tick;
            }
            if let Some(actual) = frame.inputs.iter().find(|f| f.player == planned.player) {
                missed |= actual.inputs != planned.inputs;
                active |= planned.inputs != FrameInputs::default();
            }
            false
        });
        if missed {
            self.missed += 1;
            let (lead, margin) = self.sent[(frame.tick % MAX_INPUT_LEAD) as usize];
            if u64::from(lead) < MAX_ADAPTIVE_DELAY {
                self.floor = self.floor.max(u64::from(lead) + 1);
                self.margin = self.margin.max(u64::from(margin) + 1).min(self.floor);
            }
            self.relax_at = frame.tick.saturating_add(TICK_RATE);
        } else if active && self.floor > 0 && frame.tick >= self.relax_at {
            self.floor -= 1;
            self.margin = self.margin.saturating_sub(1);
            self.relax_at = frame.tick.saturating_add(TICK_RATE);
        }
    }

    pub fn protect(&self, lead: u64) -> u64 {
        lead.max(self.floor.min(lead + self.margin))
            .min(MAX_ADAPTIVE_DELAY)
    }

    pub fn missed(&self) -> u64 {
        self.missed
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    use crate::network::{
        receive, split_guest, Latency, Message, Packet, Predictor, DATAGRAM_LIMIT,
        INPUT_BACKUP_TICKS,
    };
    use bulanci_core::lockstep::Command;
    use std::time::Duration;

    #[derive(Default)]
    struct Probes(Vec<(u32, Instant)>);

    impl Probes {
        fn poll(&mut self, latency: &mut Latency, now: Instant, rtt: u64) {
            self.0.retain(|&(id, arrival)| {
                if arrival <= now {
                    latency.pong(id, arrival);
                }
                arrival > now
            });
            if let Some(Message::Ping(id)) = latency.poll_ping(now) {
                self.0.push((id, now + Duration::from_millis(rtt)));
            }
        }
    }

    #[test]
    fn alternating_slow_and_fast_replies_still_protect_against_jitter() {
        let mut latency = Latency::default();
        let mut probes = Probes::default();
        let start = Instant::now();
        for ms in (0..=5000).step_by(10) {
            let rtt = if ms / 250 % 2 == 0 { 600 } else { 300 };
            probes.poll(&mut latency, start + Duration::from_millis(ms), rtt);
            if ms >= 600 {
                assert_eq!(latency.worst_rtt_ms(), 600);
                assert!(latency.jitter_ms > 0);
            }
        }
    }

    #[test]
    fn a_faster_route_drains_the_lead_without_gaps_in_split_controls() {
        let (mut host, mut guest, _socket) = split_guest(2);
        let mut peer = Predictor::new(host.snapshot()).unwrap();
        let delay = host.config().input_delay;
        host.schedule(1, Command::Start).unwrap();
        guest.latency = Latency::default();
        let mut probes = Probes::default();
        let start = Instant::now();
        for ms in (0..1500).step_by(10) {
            probes.poll(&mut guest.latency, start + Duration::from_millis(ms), 1260);
        }
        let slow = Latency::budget(delay, 1260);
        assert_eq!(guest.input_lead(delay), slow);
        let switched = start + Duration::from_millis(1500);
        let mut last = 0;
        let mut release = None;
        let mut skipped = false;
        for step in 0..7 * TICK_RATE {
            let elapsed = Duration::from_secs_f64(step as f64 / TICK_RATE as f64);
            let now = switched + elapsed;
            probes.poll(&mut guest.latency, now, 20);
            let frame = host.advance().unwrap();
            guest
                .handle(Message::Frame(frame.clone()), now, &mut Vec::new())
                .unwrap();
            peer.receive(frame).unwrap();
            guest.clock.observe(now, guest.high_water, guest.through);
            assert!(guest.input_lead(delay) <= slow);
            if elapsed >= Duration::from_millis(20) {
                assert_eq!(guest.latency.samples.back(), Some(&20));
            }
            if elapsed >= Duration::from_millis(520) {
                assert_eq!(guest.input_lead(delay), u64::from(delay));
            }
            let Some(tick) = guest.next_input_tick(peer.tick(), delay) else {
                assert!(!skipped);
                skipped = true;
                release.get_or_insert(last + 1);
                continue;
            };
            skipped = false;
            if last != 0 {
                assert_eq!(tick, last + 1);
            }
            last = tick;
            for player in 1..=2 {
                let input = InputFrame {
                    player,
                    tick,
                    inputs: FrameInputs {
                        right: player == 1 && release.is_none(),
                        left: player == 2,
                        ..Default::default()
                    },
                };
                guest
                    .queue_predicted(&mut peer, input.clone(), &mut Vec::new())
                    .unwrap();
                assert!(host.submit(input).unwrap());
            }
            peer.advance_to(tick).unwrap();
        }
        assert!(last - host.tick() <= u64::from(delay) + 1);
        while host.tick() < last {
            peer.receive(host.advance().unwrap()).unwrap();
        }
        let release = release.unwrap();
        for frame in host.frames_since(slow) {
            assert_eq!(frame.inputs[1].inputs.right, frame.tick < release);
            assert!(frame.inputs[2].inputs.left);
        }
        assert_eq!(guest.missed_input_deadlines(), 0);
        assert_eq!(peer.hash(), host.hash());
    }

    #[test]
    fn batched_frames_and_early_bursts_never_add_a_second_latency_budget() {
        let (_, mut guest, _socket) = split_guest(1);
        let delay = guest.config.as_ref().unwrap().input_delay;
        guest.latency.samples.push_back(350);
        guest.latency.jitter_ms = 80;
        let budget = guest.latency.delay(delay);
        let baseline = Latency::budget(delay, 350);
        let start = Instant::now();
        let at = |tick: u64| start + Duration::from_secs_f64(tick as f64 / TICK_RATE as f64);
        let mut sample = |time, tick: u64, confirmed: u64| {
            guest.high_water = tick;
            guest.through = confirmed;
            guest.clock.observe(at(time), tick, confirmed);
            let lead = guest.next_input_tick(confirmed, delay).unwrap() - tick;
            (lead, guest.interpolation_delay_ticks())
        };
        for tick in (0..=120).step_by(4) {
            assert_eq!(sample(tick, tick, tick), (budget, 1));
        }
        let (lead, buffer) = sample(121, 125, 125);
        assert!((baseline..budget).contains(&lead));
        assert!((2..=MAX_INTERPOLATION).contains(&buffer));
        assert_eq!(sample(125, 125, 125).0, budget);
        assert_eq!(sample(133, 133, 125), (budget, MAX_INTERPOLATION));
        for tick in 134..=165 {
            assert!((baseline..=budget).contains(&sample(tick, tick, tick).0));
        }
        assert_eq!(sample(166, 166, 166), (budget, 1));
        assert_eq!(sample(300, 167, 167), (budget, 1));
    }

    #[test]
    fn persistent_drift_slews_before_resettling_and_stale_ticks_do_not_move_time() {
        let mut clock = ServerClock::default();
        let start = Instant::now();
        let at = |tick: u64| start + Duration::from_secs_f64(tick as f64 / TICK_RATE as f64);
        clock.observe(start, 0, 0);
        clock.observe(at(1), 5, 5);
        assert!((-4.0..-3.0).contains(&clock.phase));
        let first = clock.phase;
        clock.observe(at(2), 3, 3);
        assert_eq!(clock.phase, first);
        for time in 2..=120 {
            clock.observe(at(time), time + 4, time + 4);
        }
        assert!(clock.phase.abs() < 1.0);
        assert_eq!(clock.interpolation_delay(), 1);
    }

    #[test]
    fn recurring_uplink_queues_between_probes_stop_losing_split_controls() {
        let (mut host, mut guest, _socket) = split_guest(2);
        let mut peer = Predictor::new(host.snapshot()).unwrap();
        host.schedule(1, Command::Start).unwrap();
        let delay = host.config().input_delay;
        let period = TICK_RATE / 4;
        let start = Instant::now();
        let mut probes = Probes::default();
        probes.poll(&mut guest.latency, start, 33);
        let mut uplink = VecDeque::<(u64, InputFrame)>::new();
        let mut taps = Vec::new();
        for wall in 1..=13 * period {
            let now = start + Duration::from_secs_f64(wall as f64 / TICK_RATE as f64);
            probes.poll(&mut guest.latency, now, 33);
            while uplink.front().is_some_and(|(due, _)| *due <= wall) {
                let (_, input) = uplink.pop_front().unwrap();
                host.submit(input).unwrap();
            }
            host.advance().unwrap();
            let phase = wall % period;
            if phase != 12 {
                for tick in guest.through + 1..wall {
                    let frame = host.frame(tick).unwrap().clone();
                    guest
                        .handle(Message::Frame(frame.clone()), now, &mut Vec::new())
                        .unwrap();
                    peer.receive(frame).unwrap();
                }
            }
            guest.clock.observe(now, guest.high_water, guest.through);
            if wall == 1 {
                continue;
            }
            let tap = phase == 1;
            let Some(tick) = guest.next_input_tick(peer.tick(), delay) else {
                assert!(!tap);
                continue;
            };
            if tap && wall > 9 * period {
                taps.push(tick);
            }
            let queued = guest.inputs.len();
            for player in 1..=2 {
                let input = InputFrame {
                    player,
                    tick,
                    inputs: FrameInputs {
                        shoot: player == 1 && tap,
                        right: player == 2,
                        ..Default::default()
                    },
                };
                guest
                    .queue_predicted(&mut peer, input, &mut Vec::new())
                    .unwrap();
            }
            let arrival = if wall > period && (1..=8).contains(&phase) {
                wall + 10 - phase
            } else {
                wall + 1
            };
            uplink.extend(guest.inputs[queued..].iter().cloned().map(|f| (arrival, f)));
            peer.advance_to(tick).unwrap();
        }
        for (_, input) in uplink {
            host.submit(input).unwrap();
        }
        while host.tick() < peer.tick() {
            host.advance().unwrap();
        }
        for frame in host.frames_since(peer.confirmed_tick()) {
            peer.receive(frame.clone()).unwrap();
        }
        assert_eq!(guest.latency.worst_rtt_ms(), 33);
        assert!(guest.missed_input_deadlines() > 0);
        assert_eq!(taps.len(), 4);
        for frame in host.frames_since(taps[0] - 1) {
            assert_eq!(frame.inputs[1].inputs.shoot, taps.contains(&frame.tick));
            assert!(frame.inputs[2].inputs.right);
        }
        assert_eq!(peer.hash(), host.hash());
    }

    #[test]
    fn one_late_batch_on_the_old_route_only_raises_the_new_margin_once() {
        for (first, margin) in [(81, 1), (MAX_ADAPTIVE_DELAY, 0)] {
            let (mut host, mut guest, _socket) = split_guest(1);
            let now = Instant::now();
            let delay = host.config().input_delay;
            host.schedule(1, Command::Start).unwrap();
            for tick in first..first + 8 {
                let input = InputFrame {
                    player: 1,
                    tick,
                    inputs: FrameInputs {
                        right: true,
                        ..Default::default()
                    },
                };
                guest.queue_input(input, &mut Vec::new()).unwrap();
            }
            for _ in 0..first + 8 {
                guest
                    .handle(
                        Message::Frame(host.advance().unwrap()),
                        now,
                        &mut Vec::new(),
                    )
                    .unwrap();
            }
            assert_eq!(guest.missed_input_deadlines(), 8);
            assert_eq!(guest.input_lead(delay), u64::from(delay) + margin);
        }
    }

    #[test]
    fn a_missed_split_deadline_counts_once_after_reordering_and_relaxes_after_success() {
        let (mut host, mut guest, _socket) = split_guest(2);
        let now = Instant::now();
        let mut events = Vec::new();
        host.schedule(1, Command::Start).unwrap();
        guest
            .handle(Message::Frame(host.advance().unwrap()), now, &mut events)
            .unwrap();
        let delay = host.config().input_delay;
        let target = guest.next_input_tick(host.tick(), delay).unwrap();
        let shot = |player, tick| InputFrame {
            player,
            tick,
            inputs: FrameInputs {
                shoot: true,
                ..Default::default()
            },
        };
        guest.submit(shot(1, target)).unwrap();
        guest.submit(shot(2, target)).unwrap();
        let mut frames = Vec::new();
        while host.tick() < target {
            frames.push(host.advance().unwrap());
        }
        let early = Message::Frame(frames.pop().unwrap());
        guest.handle(early.clone(), now, &mut events).unwrap();
        guest.handle(early.clone(), now, &mut events).unwrap();
        assert_eq!(guest.missed_input_deadlines(), 0);
        for frame in frames {
            guest
                .handle(Message::Frame(frame), now, &mut events)
                .unwrap();
        }
        guest.handle(early, now, &mut events).unwrap();
        assert_eq!(guest.missed_input_deadlines(), 1);
        let raised = u64::from(delay) + 1;
        assert_eq!(guest.next_input_tick(target, delay), Some(target + raised));
        while host.tick() < target + TICK_RATE {
            let input = shot(1, host.tick() + raised);
            guest.submit(input.clone()).unwrap();
            assert!(host.submit(input).unwrap());
            guest
                .handle(Message::Frame(host.advance().unwrap()), now, &mut events)
                .unwrap();
        }
        assert_eq!(guest.missed_input_deadlines(), 1);
        assert_eq!(guest.input_lead(delay), u64::from(delay));
    }

    #[test]
    fn releasing_a_held_control_sends_explicit_neutral_frames_across_a_lead_jump() {
        let (mut host, mut guest, socket) = split_guest(1);
        host.schedule(1, Command::Start).unwrap();
        host.advance().unwrap();
        let mut peer = Predictor::new(host.snapshot()).unwrap();
        guest.through = host.tick();
        guest.high_water = host.tick();
        let first = guest
            .next_input_tick(peer.tick(), host.config().input_delay)
            .unwrap();
        let pressed = FrameInputs {
            right: true,
            shoot: true,
            ..Default::default()
        };
        guest
            .submit_predicted(
                &mut peer,
                InputFrame {
                    player: 1,
                    tick: first,
                    inputs: pressed,
                },
            )
            .unwrap();
        guest.latency.samples.push_back(350);
        let last = guest
            .next_input_tick(first, host.config().input_delay)
            .unwrap();
        assert!(last > first + INPUT_BACKUP_TICKS);
        guest
            .submit_predicted(
                &mut peer,
                InputFrame {
                    player: 1,
                    tick: last,
                    inputs: pressed,
                },
            )
            .unwrap();
        let release = last + 1;
        guest.latency.samples.push_back(600);
        let next = guest
            .next_input_tick(last, host.config().input_delay)
            .unwrap();
        assert!(next > release + INPUT_BACKUP_TICKS);
        guest
            .submit_predicted(
                &mut peer,
                InputFrame {
                    player: 1,
                    tick: next,
                    inputs: FrameInputs::default(),
                },
            )
            .unwrap();
        let mut bytes = [0; DATAGRAM_LIMIT + 1];
        let mut received = std::collections::BTreeMap::new();
        while let Some((n, _)) = receive(&socket, &mut bytes).unwrap() {
            if let Some(Packet::Direct {
                message: Message::Inputs(inputs),
                ..
            }) = Packet::decode(&bytes[..n])
            {
                for input in inputs {
                    received.insert(input.tick, input.inputs);
                }
            }
        }
        for tick in first..=next {
            let expected = if tick < release {
                pressed
            } else {
                FrameInputs::default()
            };
            assert_eq!(received.get(&tick), Some(&expected), "tick {tick}");
        }
    }
}
