use super::{Authority, Instant};

#[derive(Default)]
pub(super) struct InputGrace {
    expected: u8,
    pending: Option<(u64, Instant)>,
}

impl InputGrace {
    pub(super) fn accepts(&self, tick: u64, now: Instant) -> bool {
        self.pending
            .is_none_or(|(waiting, expires)| tick != waiting || now <= expires)
    }

    pub(super) fn wait(
        &mut self,
        authority: &Authority,
        active: u8,
        deadline: Instant,
        now: Instant,
    ) -> bool {
        let tick = authority.tick() + 1;
        let received = authority.queued_input_mask(tick) & active;
        if self.expected & active & !received != 0 {
            let config = authority.config();
            let expires =
                deadline + config.tick_duration_after(tick) + config.tick_duration_after(tick + 1);
            if now < expires {
                self.pending = Some((tick, expires));
                return true;
            }
        }
        self.pending = None;
        self.expected = received;
        false
    }
}

#[cfg(test)]
mod tests {
    use super::super::{tests::finish_snapshot, *};
    use crate::{FrameInputs, RoundMode, RoundRules};
    use std::net::Ipv4Addr;

    fn input(tick: u64, player: u8, shoot: bool) -> InputFrame {
        InputFrame {
            tick,
            player,
            inputs: FrameInputs {
                shoot,
                ..Default::default()
            },
        }
    }

    fn send_controls(host: &mut GameHost, tick: u64, skip: Option<u8>, now: Instant) {
        for i in 0..host.clients.len() {
            let batch = (0..4)
                .filter(|&id| Some(id) != skip && host.clients[i].owns(id))
                .map(|id| input(tick, id, false))
                .collect();
            host.client_message(i, Message::Inputs(batch), now).unwrap();
        }
    }

    fn arena() -> (GameHost, [UdpSocket; 3]) {
        let now = Instant::now();
        let local = SocketAddr::from((Ipv4Addr::LOCALHOST, 0));
        let mut host = GameHost::bind(
            local,
            "Jitter",
            MatchConfig {
                capacity: 4,
                rules: RoundRules {
                    mode: RoundMode::ScoreLimit,
                    limit: 1,
                    ..Default::default()
                },
                ..Default::default()
            },
        )
        .unwrap();
        let profiles: [&[&str]; 3] = [&["East", "West"], &["North"], &["South"]];
        let sockets = profiles.map(|names| {
            let socket = UdpSocket::bind(local).unwrap();
            let link = Link::new(
                random_token().unwrap(),
                Some(socket.local_addr().unwrap()),
                None,
                now,
            );
            let players = names.iter().map(|name| LocalPlayer::new(name)).collect();
            host.admit(link, players, None, now).unwrap();
            socket
        });
        for i in 0..sockets.len() {
            finish_snapshot(&mut host, i, now);
        }
        host.advance(now).unwrap();
        for tick in 1..=2 {
            let deadline = host.next_tick.unwrap();
            send_controls(&mut host, tick, None, deadline);
            host.advance(deadline).unwrap();
            assert_eq!(host.authority().unwrap().tick(), tick);
        }
        (host, sockets)
    }

    #[test]
    fn reordered_split_seat_shot_matches_punctual_flight_score_and_replay() {
        let (mut host, _sockets) = arena();
        let mut punctual = Authority::from_snapshot(host.authority().unwrap().snapshot()).unwrap();
        let shot = input(3, 0, true);
        assert!(punctual.submit(shot.clone()).unwrap());
        let deadline = host.next_tick.unwrap();
        send_controls(&mut host, 3, Some(0), deadline);
        host.client_message(1, Message::Inputs(vec![shot.clone()]), deadline)
            .unwrap();
        host.advance(deadline).unwrap();
        let fourth = deadline + host.config.tick_duration_after(3);
        send_controls(&mut host, 4, None, fourth);
        host.advance(fourth).unwrap();
        assert_eq!(host.authority().unwrap().tick(), 2);
        assert_eq!(host.replay.as_ref().unwrap().last_tick(), 2);
        let late = deadline + Duration::from_millis(30);
        host.client_message(0, Message::Inputs(vec![shot, input(3, 0, false)]), late)
            .unwrap();
        host.advance(late).unwrap();
        assert_eq!(host.authority().unwrap().tick(), 4);
        assert_eq!(
            host.next_tick,
            Some(fourth + host.config.tick_duration_after(4))
        );
        for tick in 3..=40 {
            if tick > 4 {
                let at = host.next_tick.unwrap();
                send_controls(&mut host, tick, None, at);
                host.advance(at).unwrap();
            }
            let expected = punctual.advance().unwrap();
            let actual = host.authority().unwrap();
            assert_eq!(actual.frame(tick), Some(&expected));
            if tick >= 4 {
                assert_eq!(actual.world().bullets, punctual.world().bullets);
            }
            if actual.phase() == Phase::Ended {
                break;
            }
        }
        let game = host.authority().unwrap();
        assert_eq!(game.world().round.winner, Some(0));
        assert_eq!(game.simulation().player(1).unwrap().deaths, 1);
        let replay = host.replay.as_ref().unwrap();
        assert_eq!(replay.verify().unwrap().hash, game.hash());
        let mut playback = replay.player().unwrap();
        playback.seek(3).unwrap();
        assert_eq!(playback.snapshot().simulation.state.bullets.len(), 1);
        playback.seek(game.tick()).unwrap();
        assert_eq!(playback.snapshot().hash, game.hash());
    }

    #[test]
    fn late_dodge_at_the_corner_only_changes_unconfirmed_split_shots() -> anyhow::Result<()> {
        use crate::{lockstep::Predictor, Position};

        const DODGE: u64 = 11;
        const IMPACT: u64 = 27;
        let cover = Position::new(500, 80).rect(60, 85);
        for accepted in [true, false] {
            let (mut host, _clients) = arena();
            let mut initial = host.authority().unwrap().snapshot();
            initial.simulation.player_mut(1).unwrap().pos = Position::new(200, 126);
            initial.simulation.player_mut(2).unwrap().pos = Position::new(600, 161);
            initial.simulation.state.obstacles.push(cover);
            initial.hash = initial.state_hash()?;
            host.authority = Some(Authority::from_snapshot(initial.clone())?);
            host.replay = Some(Arc::new(Replay::new(initial.clone())));
            let mut punctual = Authority::from_snapshot(initial.clone())?;
            let mut peer = Predictor::new(initial)?;
            let now = host.next_tick.unwrap();
            let mut dodge = input(DODGE, 2, false);
            dodge.inputs.up = true;
            for tick in 3..=IMPACT {
                let split = vec![input(tick, 0, tick == 3), input(tick, 1, tick == 3)];
                for shot in &split {
                    peer.predict(shot.clone())?;
                    punctual.submit(shot.clone())?;
                }
                host.client_message(0, Message::Inputs(split), now)?;
                let mut target = input(tick, 2, false);
                target.inputs.up = tick >= DODGE;
                if tick != DODGE || accepted {
                    punctual.submit(target.clone())?;
                }
                if tick != DODGE {
                    host.client_message(1, Message::Inputs(vec![target]), now)?;
                }
                host.client_message(2, Message::Inputs(vec![input(tick, 3, false)]), now)?;
            }
            peer.advance_to(IMPACT)?;
            assert_eq!(peer.world().round.winner, Some(0));
            assert_eq!(peer.predicted_scores().count(), 1);
            while punctual.tick() < IMPACT {
                let due = host.next_tick.unwrap();
                host.advance(due)?;
                if punctual.tick() == DODGE - 1 {
                    let waiting = host.authority().unwrap();
                    assert_eq!(waiting.tick(), DODGE - 1);
                    assert_eq!(waiting.world().bullets.len(), 2);
                    assert_eq!(waiting.world().bullets[0].step, 2);
                    let expires = due
                        + host.config.tick_duration_after(DODGE)
                        + host.config.tick_duration_after(DODGE + 1);
                    let at = expires + Duration::from_nanos(u64::from(!accepted));
                    host.client_message(1, Message::Inputs(vec![dodge.clone()]), at)?;
                    host.advance(at)?;
                }
                let actual = host.authority().unwrap();
                assert!(actual.tick() > punctual.tick());
                while punctual.tick() < actual.tick() {
                    let frame = punctual.advance()?;
                    assert_eq!(actual.frame(frame.tick), Some(&frame));
                    peer.receive(frame)?;
                }
                assert_eq!(actual.world().bullets, punctual.world().bullets);
                if actual.tick() == IMPACT - 1 {
                    let bullets = &actual.world().bullets;
                    assert_eq!(bullets.len(), 1);
                    assert_eq!((bullets[0].owner_id, bullets[0].step), (0, 7));
                    assert_eq!(bullets[0].pos, Position::new(530, cover.y2));
                    let target = actual.simulation().player(2).unwrap().hitbox();
                    assert_eq!(target.y2 - cover.y2, if accepted { -3 } else { 1 });
                    assert_eq!(peer.predicted_scores().count(), usize::from(!accepted));
                }
            }
            let sealed = punctual.hash();
            host.client_message(1, Message::Inputs(vec![dodge]), host.next_tick.unwrap())?;
            let actual = host.authority().unwrap();
            assert_eq!(actual.hash(), sealed);
            assert_eq!(peer.hash(), sealed);
            assert!(peer.rollbacks() > 0);
            assert_eq!(peer.simulation().player(2).unwrap().is_alive, accepted);
            assert_eq!(peer.world().bullets.len(), usize::from(accepted));
            assert_eq!(peer.world().deaths.len(), usize::from(!accepted));
            for id in [0, 1] {
                assert_eq!(peer.simulation().player(id).unwrap().ammo[0], 4);
            }
            let replay = host.replay.as_ref().unwrap();
            assert_eq!(replay.verify()?.hash, sealed);
            let mut playback = replay.player()?;
            for tick in [IMPACT, DODGE - 1, IMPACT - 1, IMPACT] {
                playback.seek(tick)?;
                assert_eq!(playback.snapshot().hash, punctual.frame(tick).unwrap().hash);
            }
        }
        Ok(())
    }

    #[test]
    fn sustained_loss_and_jitter_do_not_stall_other_rooms_or_shift_deadlines() {
        let (mut delayed, _clients) = arena();
        let (mut healthy, _peers) = arena();
        let mut due = delayed.next_tick.unwrap();
        let mut punctual = healthy.next_tick.unwrap();
        let movement = |tick| {
            let mut sample = input(tick, 0, false);
            sample.inputs.right = tick % 5 == 3;
            sample.inputs.left = tick % 5 == 1;
            sample
        };
        let mut max_lag = 0;
        for tick in 3..=2 + TICK_RATE * 2 {
            send_controls(&mut delayed, tick, Some(0), due);
            send_controls(&mut healthy, tick, Some(0), punctual);
            healthy
                .client_message(0, Message::Inputs(vec![movement(tick)]), punctual)
                .unwrap();
            let retry = match tick % 5 {
                0 => Some(tick - 2),
                2 => Some(tick - 1),
                _ => None,
            };
            if let Some(retry) = retry {
                let batch = vec![movement(retry), movement(tick)];
                delayed
                    .client_message(0, Message::Inputs(batch), due)
                    .unwrap();
            }
            let interval = healthy.config.tick_duration_after(tick);
            for millis in 0..=interval.as_millis() as u64 {
                let offset = Duration::from_millis(millis);
                delayed.poll_at(due + offset).unwrap();
                healthy.poll_at(punctual + offset).unwrap();
                let live = healthy.authority().unwrap();
                let behind = delayed.authority().unwrap();
                assert_eq!(live.tick(), tick);
                assert!((tick - 2..=tick).contains(&behind.tick()));
                max_lag = max_lag.max(tick - behind.tick());
                assert_eq!(behind.hash(), live.frame(behind.tick()).unwrap().hash);
            }
            due += interval;
            punctual += interval;
        }
        assert_eq!(max_lag, 2);
        assert_eq!(delayed.next_tick, Some(due));
        assert_eq!(healthy.next_tick, Some(punctual));
        let replay = delayed.replay.as_ref().unwrap();
        assert_eq!(
            replay.verify().unwrap().hash,
            healthy.authority().unwrap().hash()
        );
    }

    #[test]
    fn missing_seats_cannot_extend_the_original_two_tick_deadline() {
        let (mut host, _sockets) = arena();
        let nominal = host.next_tick.unwrap();
        let expires =
            nominal + host.config.tick_duration_after(3) + host.config.tick_duration_after(4);
        host.advance(nominal + Duration::from_millis(15)).unwrap();
        host.advance(expires - Duration::from_nanos(1)).unwrap();
        assert_eq!(host.authority().unwrap().tick(), 2);
        let late = expires + Duration::from_nanos(1);
        host.client_message(0, Message::Inputs(vec![input(3, 0, true)]), late)
            .unwrap();
        host.advance(late).unwrap();
        assert_eq!(host.authority().unwrap().tick(), 5);
        assert!(host.authority().unwrap().world().bullets.is_empty());
        let sealed = host.authority().unwrap().hash();
        host.client_message(0, Message::Inputs(vec![input(3, 0, true)]), late)
            .unwrap();
        assert_eq!(host.authority().unwrap().hash(), sealed);
        host.advance(host.next_tick.unwrap()).unwrap();
        assert_eq!(host.authority().unwrap().tick(), 6);
        assert!(host.authority().unwrap().world().bullets.is_empty());
    }

    #[test]
    fn pause_departure_and_round_end_bypass_an_outstanding_input_wait() {
        for (command, phase, seats) in [
            (
                Message::Pause {
                    sequence: 1,
                    paused: true,
                },
                Phase::Paused,
                4,
            ),
            (Message::Leave, Phase::Playing, 3),
            (Message::EndRound, Phase::Ended, 4),
        ] {
            let (mut host, _sockets) = arena();
            let nominal = host.next_tick.unwrap();
            host.advance(nominal).unwrap();
            assert_eq!(host.authority().unwrap().tick(), 2);
            host.client_message(1, command, nominal).unwrap();
            host.advance(nominal).unwrap();
            let game = host.authority().unwrap();
            assert_eq!(game.tick(), 3);
            assert_eq!(game.phase(), phase);
            assert_eq!(game.roster().len(), seats);
            assert_eq!(
                host.replay.as_ref().unwrap().verify().unwrap().hash,
                game.hash()
            );
        }
    }
}
