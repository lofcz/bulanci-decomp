#[path = "../../client/src/network.rs"]
pub mod network;
#[path = "network/room.rs"]
mod room;

use bulanci_core::levels::{LevelAsset, LevelSource};
use bulanci_core::lockstep::{
    AuthoritativeFrame, Command, InputFrame, MatchConfig, Phase, Predictor, Snapshot,
};
use bulanci_core::replay::Replay;
use bulanci_core::transport::{
    random_token, receive, send, Message, Packet, Route, DATAGRAM_LIMIT,
};
use bulanci_core::FrameInputs;
use bulanci_server::{Broker, GameHost, WebSocketGateway};
use network::{LanBrowser, LocalPlayer, NetworkClient, NetworkEvent};
use std::net::{Ipv4Addr, SocketAddr, UdpSocket};
use std::thread;
use std::time::{Duration, Instant};

fn local() -> SocketAddr {
    (Ipv4Addr::LOCALHOST, 0).into()
}

fn wait(mut condition: impl FnMut() -> bool) {
    let deadline = Instant::now() + Duration::from_secs(8);
    while !condition() {
        assert!(Instant::now() < deadline, "network condition timed out");
        thread::sleep(Duration::from_millis(1));
    }
}

struct Player {
    client: NetworkClient,
    initial: Option<Snapshot>,
    frames: Vec<AuthoritativeFrame>,
    predictor: Option<Predictor>,
    chats: Vec<(u8, String)>,
    syncs: usize,
    history: Vec<Replay>,
    closed: Option<String>,
}

impl Player {
    fn new(client: NetworkClient) -> Self {
        Self {
            client,
            initial: None,
            frames: Vec::new(),
            predictor: None,
            chats: Vec::new(),
            syncs: 0,
            history: Vec::new(),
            closed: None,
        }
    }

    fn poll(&mut self) {
        for event in self.client.poll().unwrap() {
            match event {
                NetworkEvent::Started {
                    slot,
                    config,
                    players,
                    snapshot,
                } => {
                    assert!(self.initial.is_none());
                    assert_eq!(snapshot.config, config);
                    assert_eq!(players.len(), config.capacity as usize);
                    assert_eq!(self.client.local_slots()[0], slot);
                    let mut predictor = Predictor::new(snapshot.clone()).unwrap();
                    predictor.set_local_player(slot).unwrap();
                    self.predictor = Some(predictor);
                    self.initial = Some(snapshot);
                }
                NetworkEvent::Frame(frame) => {
                    let predictor = self.predictor.as_mut().unwrap();
                    assert_eq!(predictor.confirmed_tick() + 1, frame.tick);
                    predictor.receive(frame.clone()).unwrap();
                    assert_eq!(predictor.confirmed_hash(), frame.hash);
                    self.frames.push(frame);
                }
                NetworkEvent::Snapshot(snapshot) => {
                    self.predictor.as_mut().unwrap().sync(snapshot).unwrap();
                    self.syncs += 1;
                }
                NetworkEvent::Replay(replay) => self.history.push(replay),
                NetworkEvent::ReplayUnavailable => panic!("missing match history"),
                NetworkEvent::Lobby { players, capacity } => {
                    assert!(players.len() <= capacity as usize);
                }
                NetworkEvent::Chat { slot, text, .. } => self.chats.push((slot, text)),
                NetworkEvent::Disconnected(reason) => self.closed = Some(reason),
            }
        }
    }

    fn tick(&self) -> u64 {
        self.predictor.as_ref().map_or(0, Predictor::confirmed_tick)
    }

    fn phase(&self) -> Phase {
        self.predictor
            .as_ref()
            .map_or(Phase::Lobby, |p| p.confirmed_snapshot().phase)
    }

    fn finish_round(&mut self) -> Replay {
        assert_eq!(self.phase(), Phase::Ended);
        let mut recording = Replay::new(self.initial.take().unwrap());
        let peer = self.predictor.take().unwrap();
        recording.record_confirmed(&peer).unwrap();
        assert_eq!(
            recorded_frames(&recording),
            std::mem::take(&mut self.frames)
        );
        assert_eq!(recording.verify().unwrap(), *peer.confirmed_snapshot());
        recording
    }
}

fn recorded_frames(replay: &Replay) -> Vec<AuthoritativeFrame> {
    replay.frames.iter().map(|f| f.to_frame()).collect()
}

fn input(player: u8, tick: u64) -> InputFrame {
    InputFrame {
        player,
        tick,
        inputs: FrameInputs {
            right: player.is_multiple_of(2),
            left: !player.is_multiple_of(2),
            shoot: true,
            ..Default::default()
        },
    }
}

#[test]
fn lan_discovery_split_controls_chat_and_pause() {
    let mut config = MatchConfig::for_map(65855).unwrap();
    config.networked = true;
    config.capacity = 4;
    config.seed = 420;
    config.rules.limit = 9;
    let locals = [
        LocalPlayer {
            name: "Kája".into(),
            color: 7,
        },
        LocalPlayer {
            name: "Co-op".into(),
            color: 3,
        },
    ];
    let mut owner =
        Player::new(NetworkClient::host_local(local(), &locals, config.clone()).unwrap());
    let addr = owner.client.local_addr().unwrap();
    let mut browser = LanBrowser::new(addr.port()).unwrap();
    wait(|| {
        owner.poll();
        browser.poll().unwrap().iter().any(|game| {
            assert_eq!(game.name, "Kája");
            assert_eq!(game.players, 2);
            assert_eq!(game.capacity, 4);
            assert_eq!(game.roster, locals);
            assert_eq!(game.config, config);
            game.addr == addr
        })
    });
    let guests = [
        LocalPlayer {
            name: "Trojka".into(),
            color: 3,
        },
        LocalPlayer::new("Four"),
    ];
    let mut guest = Player::new(NetworkClient::join_local(addr, &guests).unwrap());
    wait(|| {
        owner.poll();
        guest.poll();
        owner.tick().min(guest.tick()) >= 1
    });
    assert_eq!(owner.client.local_slots(), &[0, 1]);
    assert_eq!(guest.client.local_slots(), &[2, 3]);
    assert_eq!(guest.client.config(), Some(&config));
    assert_eq!(guest.initial, owner.initial);
    assert_eq!(
        owner
            .client
            .roster()
            .iter()
            .map(|p| p.color)
            .collect::<Vec<_>>(),
        [7, 3, 0, 1]
    );
    let tick = guest.tick() + 5;
    assert!(guest.client.submit(input(0, tick)).is_err());
    guest.client.submit(input(2, tick)).unwrap();
    guest.client.submit(input(3, tick)).unwrap();
    owner.client.send_chat("Ahoj!").unwrap();
    wait(|| {
        owner.poll();
        guest.poll();
        owner.tick().min(guest.tick()) >= tick && !guest.chats.is_empty()
    });
    let frame = owner.frames.iter().find(|f| f.tick == tick).unwrap();
    assert_eq!(frame.inputs[0].inputs, FrameInputs::default());
    assert_eq!(frame.inputs[2], input(2, tick));
    assert_eq!(frame.inputs[3], input(3, tick));
    assert_eq!(guest.chats, [(0, "Ahoj!".to_owned())]);
    assert!(guest.client.send_chat_as(1, "wrong local player").is_err());
    assert!(guest.client.send_chat_as(2, &"1".repeat(121)).is_err());
    guest.client.send_chat_as(3, "  čtyři  ").unwrap();
    guest.client.send_chat_as(2, &"ř".repeat(120)).unwrap();
    wait(|| {
        owner.poll();
        guest.poll();
        owner.chats.len() == 3 && guest.chats.len() == 3
    });
    assert_eq!(owner.chats, guest.chats);
    assert_eq!(guest.chats[1], (3, "  čtyři  ".to_owned()));
    assert_eq!(guest.chats[2], (2, "ř".repeat(120)));
    guest.client.set_paused(true).unwrap();
    wait(|| {
        owner.poll();
        guest.poll();
        owner.phase() == Phase::Paused && guest.phase() == Phase::Paused
    });
    assert_eq!(owner.predictor.as_ref().unwrap().pause_mask(), 0b1100);
    owner.client.set_paused(true).unwrap();
    wait(|| {
        owner.poll();
        guest.poll();
        guest.predictor.as_ref().unwrap().pause_mask() == 0b1111
    });
    guest.client.set_paused(false).unwrap();
    let after = owner.tick() + 3;
    wait(|| {
        owner.poll();
        guest.poll();
        owner.tick() >= after
    });
    assert_eq!(owner.phase(), Phase::Paused);
    assert_eq!(owner.predictor.as_ref().unwrap().pause_mask(), 0b0011);
    owner.client.set_paused(false).unwrap();
    wait(|| {
        owner.poll();
        guest.poll();
        owner.phase() == Phase::Playing && guest.phase() == Phase::Playing
    });
    assert_eq!(guest.predictor.as_ref().unwrap().pause_mask(), 0);
    guest.client.disconnect();
    wait(|| {
        owner.poll();
        owner.phase() == Phase::Ended
    });
    let end = &owner.frames.last().unwrap().commands;
    assert!(end.contains(&Command::Leave(2)));
    assert!(end.contains(&Command::Leave(3)));
    assert!(end.contains(&Command::End));
}

#[test]
fn a_paused_split_pair_leaving_preserves_the_other_peers_slots_and_history() {
    let config = MatchConfig {
        capacity: 4,
        ..Default::default()
    };
    let mut host = Player::new(NetworkClient::host(local(), "Host", config).unwrap());
    let addr = host.client.local_addr().unwrap();
    let mut pair = Player::new(
        NetworkClient::join_local(addr, &[LocalPlayer::new("One"), LocalPlayer::new("Two")])
            .unwrap(),
    );
    wait(|| {
        host.poll();
        pair.poll();
        pair.client.local_slots() == [1, 2]
    });
    let mut last = Player::new(NetworkClient::join(addr, "Last").unwrap());
    wait(|| {
        host.poll();
        pair.poll();
        last.poll();
        last.tick().min(pair.tick()).min(host.tick()) >= 2
    });
    pair.client.set_paused(true).unwrap();
    wait(|| {
        host.poll();
        pair.poll();
        last.poll();
        host.phase() == Phase::Paused && last.phase() == Phase::Paused
    });
    assert_eq!(last.predictor.as_ref().unwrap().pause_mask(), 0b0110);
    pair.client.disconnect();
    wait(|| {
        host.poll();
        last.poll();
        host.phase() == Phase::Playing && last.phase() == Phase::Playing
    });
    last.client.request_snapshot().unwrap();
    wait(|| {
        host.poll();
        last.poll();
        last.syncs == 1
    });
    assert_eq!(last.client.local_slots(), [3]);
    assert_eq!(last.predictor.as_ref().unwrap().pause_mask(), 0);
    assert_eq!(
        last.predictor
            .as_ref()
            .unwrap()
            .confirmed_snapshot()
            .roster
            .iter()
            .map(|p| p.id)
            .collect::<Vec<_>>(),
        [0, 3]
    );
    let tick = host.tick() + 8;
    last.client.submit(input(3, tick)).unwrap();
    last.client.send_chat("Still here").unwrap();
    wait(|| {
        host.poll();
        last.poll();
        host.tick().min(last.tick()) >= tick && !host.chats.is_empty()
    });
    assert_eq!(host.chats, [(3, "Still here".to_owned())]);
    let frame = &host.frames[tick as usize - 1];
    assert_eq!(
        frame.inputs.iter().find(|f| f.player == 3),
        Some(&input(3, tick))
    );
    assert_eq!(frame, last.frames.iter().find(|f| f.tick == tick).unwrap());
    last.client.request_replay().unwrap();
    wait(|| {
        host.poll();
        last.poll();
        !last.history.is_empty()
    });
    let replay = &last.history[0];
    assert_eq!(recorded_frames(replay), host.frames[..replay.len()]);
}

#[test]
fn dedicated_prediction_recovery_and_replay() {
    let mut server = GameHost::bind(local(), "Arena", MatchConfig::default()).unwrap();
    let address = server.local_addr().unwrap();
    let mut a = Player::new(NetworkClient::join(address, "Alice").unwrap());
    let mut b = Player::new(NetworkClient::join(address, "Bob").unwrap());
    wait(|| {
        server.poll().unwrap();
        a.poll();
        b.poll();
        a.tick().min(b.tick()) > 0
    });
    let start = a.tick().max(b.tick()) + 6;
    for tick in start..start + 18 {
        for player in [&mut a, &mut b] {
            let frame = input(player.client.local_slots()[0], tick);
            player.client.submit(frame.clone()).unwrap();
            let predictor = player.predictor.as_mut().unwrap();
            predictor.predict(frame).unwrap();
            predictor.advance().unwrap();
        }
        server.poll().unwrap();
    }
    wait(|| {
        server.poll().unwrap();
        a.poll();
        b.poll();
        a.tick().min(b.tick()) >= start + 18
    });
    let count = a.frames.len().min(b.frames.len());
    assert_eq!(a.frames[..count], b.frames[..count]);
    let tick = a.frames.iter().find(|f| f.tick == start).unwrap();
    assert!(tick.inputs.iter().all(|i| i.inputs.shoot));
    let mut tape = Replay::new(a.initial.clone().unwrap());
    for frame in &a.frames[..count] {
        tape.record(frame.clone()).unwrap();
    }
    let final_state = Replay::decode(&tape.encode().unwrap())
        .unwrap()
        .verify()
        .unwrap();
    assert_eq!(final_state.hash, a.frames[count - 1].hash);
    assert!(a.predictor.as_ref().unwrap().rollbacks() > 0);
    b.client.request_snapshot().unwrap();
    wait(|| {
        server.poll().unwrap();
        a.poll();
        b.poll();
        b.syncs > 0 && b.tick() == server.authority().unwrap().tick()
    });
    assert_eq!(
        b.predictor.unwrap().confirmed_hash(),
        server.authority().unwrap().hash()
    );
}

struct PacketProxy {
    socket: UdpSocket,
    service: SocketAddr,
    other: Option<SocketAddr>,
    blocked: UdpSocket,
    delayed: Vec<(Instant, SocketAddr, Packet)>,
}

impl PacketProxy {
    fn new(service: SocketAddr) -> Self {
        let socket = UdpSocket::bind(local()).unwrap();
        socket.set_nonblocking(true).unwrap();
        Self {
            socket,
            service,
            other: None,
            blocked: UdpSocket::bind(local()).unwrap(),
            delayed: Vec::new(),
        }
    }

    fn addr(&self) -> SocketAddr {
        self.socket.local_addr().unwrap()
    }

    fn poll(&mut self) {
        let unreachable = self.blocked.local_addr().unwrap();
        self.forward(|packet| {
            if let Packet::Offer { peer, .. } = packet {
                *peer = Some(unreachable);
            }
            true
        });
    }

    fn forward(&mut self, mut deliver: impl FnMut(&mut Packet) -> bool) {
        self.schedule(|packet| deliver(packet).then_some(Duration::ZERO));
    }

    fn schedule(&mut self, mut delay: impl FnMut(&mut Packet) -> Option<Duration>) {
        let mut bytes = [0; DATAGRAM_LIMIT + 1];
        let now = Instant::now();
        while let Some((n, from)) = receive(&self.socket, &mut bytes).unwrap() {
            let mut packet = Packet::decode(&bytes[..n]).unwrap();
            let to = if from == self.service {
                self.other.unwrap()
            } else {
                self.other = Some(from);
                self.service
            };
            if let Some(duration) = delay(&mut packet) {
                self.delayed.push((now + duration, to, packet));
            }
        }
        self.delayed.retain(|(ready, to, packet)| {
            if *ready > now {
                return true;
            }
            send(&self.socket, *to, packet).unwrap();
            false
        });
    }
}

fn brokered(blocked: bool, relay_only: bool) {
    let mut broker = Broker::bind(local()).unwrap();
    broker.set_relay_only(relay_only);
    let addr = broker.local_addr().unwrap();
    let mut upstream = PacketProxy::new(addr);
    let mut downstream = PacketProxy::new(addr);
    let mut host = Player::new(
        NetworkClient::broker_host(
            if blocked { upstream.addr() } else { addr },
            "yellow",
            "Host",
            MatchConfig::default(),
        )
        .unwrap(),
    );
    wait(|| {
        upstream.poll();
        broker.poll().unwrap();
        host.poll();
        broker.room_count() == 1
    });
    let mut guest = Player::new(
        NetworkClient::broker_join(
            if blocked { downstream.addr() } else { addr },
            "yellow",
            "Guest",
        )
        .unwrap(),
    );
    let mut seen = false;
    wait(|| {
        upstream.poll();
        downstream.poll();
        broker.poll().unwrap();
        host.poll();
        guest.poll();
        if !seen && guest.tick() > 0 {
            guest.client.send_chat("peer").unwrap();
            guest.client.submit(input(1, guest.tick() + 6)).unwrap();
            seen = true;
        }
        !host.chats.is_empty() && guest.tick().min(host.tick()) >= 12
    });
    assert!(host.frames.iter().any(|frame| frame.inputs[1].inputs.shoot));
    assert_eq!(host.frames[..12], guest.frames[..12]);
    assert_eq!(host.chats, [(1, "peer".to_owned())]);
    if blocked || relay_only {
        assert_eq!(guest.client.route(), Some(Route::Relay));
        assert!(broker.relayed_packets() > 10);
    } else {
        assert_eq!(guest.client.route(), Some(Route::Direct));
        assert_eq!(broker.relayed_packets(), 0);
    }
    host.client.disconnect();
    wait(|| {
        upstream.poll();
        downstream.poll();
        broker.poll().unwrap();
        guest.poll();
        guest.closed.is_some() && broker.room_count() == 0
    });
}

#[test]
fn broker_introduces_direct_peer_without_relaying_game_packets() {
    brokered(false, false);
}

#[test]
fn broker_falls_back_when_both_direct_endpoints_are_unreachable() {
    brokered(true, false);
}

#[test]
fn broker_relays_when_direct_transport_is_unavailable() {
    brokered(false, true);
}

#[test]
fn delayed_lobby_chat_keeps_the_sender_when_seats_are_reassigned() {
    let config = MatchConfig {
        capacity: 4,
        ..Default::default()
    };
    let mut host = Player::new(NetworkClient::host(local(), "Host", config).unwrap());
    let addr = host.client.local_addr().unwrap();
    let mut first = Player::new(NetworkClient::join(addr, "First").unwrap());
    wait(|| {
        host.poll();
        first.poll();
        first.client.local_slots() == [1]
    });
    let mut observer = NetworkClient::join(addr, "Observer").unwrap();
    wait(|| {
        host.poll();
        first.poll();
        observer.poll().unwrap();
        observer.local_slots() == [2]
    });
    first.client.send_chat("Ahoj").unwrap();
    first.client.send_chat("Na shledanou").unwrap();
    wait(|| {
        host.poll();
        first.poll();
        first.chats.len() == 2
    });
    first.client.disconnect();
    wait(|| {
        host.poll();
        host.client.roster().len() == 2
    });
    let mut transcript = Vec::new();
    wait(|| {
        host.poll();
        for event in observer.poll().unwrap() {
            if let NetworkEvent::Chat { sender, text, .. } = event {
                transcript.push((sender, text));
            }
        }
        observer.local_slots() == [1] && transcript.len() == 2
    });
    assert_eq!(
        transcript,
        [
            ("First".to_owned(), "Ahoj".to_owned()),
            ("First".to_owned(), "Na shledanou".to_owned()),
        ]
    );
}

#[test]
fn lobby_releases_seats_and_rejects_overbooking() {
    let mut host = Player::new(
        NetworkClient::host(
            local(),
            "Host",
            MatchConfig {
                capacity: 3,
                ..Default::default()
            },
        )
        .unwrap(),
    );
    let addr = host.client.local_addr().unwrap();
    let mut first = Player::new(NetworkClient::join(addr, "First").unwrap());
    wait(|| {
        host.poll();
        first.poll();
        first.client.local_slots() == [1]
    });
    let mut extra = Player::new(
        NetworkClient::join_local(addr, &[LocalPlayer::new("One"), LocalPlayer::new("Two")])
            .unwrap(),
    );
    wait(|| {
        host.poll();
        extra.poll();
        extra.closed.is_some()
    });
    first.client.disconnect();
    wait(|| {
        host.poll();
        host.client.roster().len() == 1
    });
    let mut replacement = Player::new(
        NetworkClient::join_local(addr, &[LocalPlayer::new("One"), LocalPlayer::new("Two")])
            .unwrap(),
    );
    wait(|| {
        host.poll();
        replacement.poll();
        replacement.tick() > 0
    });
    assert_eq!(replacement.client.local_slots(), [1, 2]);
}

#[test]
fn websocket_ticket_survives_interrupted_admission_and_refresh_until_explicit_leave() {
    use tungstenite::{client, Message as WsMessage};

    let mut broker = Broker::bind(local()).unwrap();
    let target = broker.local_addr().unwrap();
    let mut host = GameHost::bind(local(), "Web", MatchConfig::default()).unwrap();
    host.register(target, "admit").unwrap();
    broker.poll().unwrap();
    let mut gateway = WebSocketGateway::bind(local(), target).unwrap();
    let addr = gateway.local_addr().unwrap();
    let worker = thread::spawn(move || {
        let key = random_token().unwrap();
        let mut ticket = None;
        for sequence in 0..=3 {
            let tcp = std::net::TcpStream::connect(addr).unwrap();
            tcp.set_read_timeout(Some(Duration::from_secs(3))).unwrap();
            let (mut socket, _) = client(format!("ws://{addr}"), tcp).unwrap();
            let request = match ticket {
                None => Packet::Find {
                    room: "admit".into(),
                    key,
                    relay_only: false,
                },
                Some(ticket) => Packet::Refresh {
                    room: "admit".into(),
                    key,
                    ticket,
                    sequence,
                    relay_only: false,
                },
            };
            socket
                .send(WsMessage::Binary(request.encode().unwrap()))
                .unwrap();
            if sequence != 1 {
                let WsMessage::Binary(data) = socket.read().unwrap() else {
                    panic!("expected broker response")
                };
                match Packet::decode(&data).unwrap() {
                    Packet::Offer {
                        key: received,
                        ticket: offered,
                        peer,
                    } if sequence < 3 => {
                        assert_eq!(received, key);
                        assert_eq!(peer, None);
                        assert_eq!(*ticket.get_or_insert(offered), offered);
                    }
                    Packet::Denied { key: received, .. } if sequence == 3 => {
                        assert_eq!(received, key);
                    }
                    response => panic!("unexpected broker response {response:?}"),
                }
            }
            if sequence == 2 {
                socket
                    .send(WsMessage::Binary(
                        Packet::Unregister { key }.encode().unwrap(),
                    ))
                    .unwrap();
            }
            socket.close(None).unwrap();
            while !matches!(socket.read().unwrap(), WsMessage::Close(_)) {}
        }
    });
    wait(|| {
        gateway.poll().unwrap();
        broker.poll().unwrap();
        host.poll().unwrap();
        worker.is_finished()
    });
    worker.join().unwrap();
    assert!(host.roster().is_empty());
}

#[test]
fn websocket_and_native_udp_share_authority_without_cross_slot_inputs() {
    crossplay(false);
}

#[test]
fn websocket_clients_use_broker_relay_and_release_seats_on_close() {
    crossplay(true);
}

fn crossplay(relayed: bool) {
    use tungstenite::{client, Message as WsMessage};
    let mut server = GameHost::bind(local(), "Crossplay", MatchConfig::default()).unwrap();
    let udp = server.local_addr().unwrap();
    let mut broker = Broker::bind(local()).unwrap();
    let target = if relayed {
        let endpoint = broker.local_addr().unwrap();
        server.register(endpoint, "crossplay").unwrap();
        broker.poll().unwrap();
        endpoint
    } else {
        udp
    };
    let mut gateway = WebSocketGateway::bind(local(), target).unwrap();
    let addr = gateway.local_addr().unwrap();
    let mut native = Player::new(NetworkClient::join(udp, "Native").unwrap());
    wait(|| {
        server.poll().unwrap();
        native.poll();
        native.client.local_slots() == [0]
    });
    let worker = thread::spawn(move || {
        let tcp = std::net::TcpStream::connect(addr).unwrap();
        tcp.set_nodelay(true).unwrap();
        tcp.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
        let (mut socket, _) = client(format!("ws://{addr}"), tcp).unwrap();
        let ticket = if relayed {
            let key = random_token().unwrap();
            let find = Packet::Find {
                room: "crossplay".into(),
                key,
                relay_only: false,
            };
            socket
                .send(WsMessage::Binary(find.encode().unwrap()))
                .unwrap();
            let WsMessage::Binary(bytes) = socket.read().unwrap() else {
                panic!("missing offer")
            };
            let Some(Packet::Offer {
                key: received,
                ticket,
                peer,
            }) = Packet::decode(&bytes)
            else {
                panic!("invalid offer")
            };
            assert_eq!(received, key);
            assert!(peer.is_none());
            ticket
        } else {
            random_token().unwrap()
        };
        let packet = |message| {
            let envelope = if relayed {
                Packet::Relay {
                    ticket,
                    round: 0,
                    message,
                }
            } else {
                Packet::Direct {
                    ticket,
                    round: 0,
                    message,
                }
            };
            WsMessage::Binary(envelope.encode().unwrap())
        };
        socket.send(packet(Message::Join)).unwrap();
        let mut sent = false;
        loop {
            let WsMessage::Binary(bytes) = socket.read().unwrap() else {
                continue;
            };
            let (received, message) = match Packet::decode(&bytes) {
                Some(Packet::Direct {
                    ticket,
                    round: 0,
                    message,
                }) if !relayed => (ticket, message),
                Some(Packet::Relay {
                    ticket,
                    round: 0,
                    message,
                }) if relayed => (ticket, message),
                _ => continue,
            };
            assert_eq!(ticket, received);
            match message {
                Message::Challenge(challenge) => socket
                    .send(packet(Message::Accept {
                        challenge,
                        instance: None,
                        players: vec![LocalPlayer::new("Browser")],
                        expected: None,
                    }))
                    .unwrap(),
                Message::SnapshotChunk {
                    id, slot, index, ..
                } => {
                    assert_eq!(slot, 1);
                    socket
                        .send(packet(Message::ChunkAck { id, index }))
                        .unwrap();
                }
                Message::Live { tick } if !sent => {
                    sent = true;
                    socket
                        .send(packet(Message::Chat {
                            sequence: 1,
                            local_player: 1,
                            text: "Foreign seat".to_owned(),
                        }))
                        .unwrap();
                    socket
                        .send(packet(Message::Chat {
                            sequence: 2,
                            local_player: 0,
                            text: "Browser".to_owned(),
                        }))
                        .unwrap();
                    socket
                        .send(packet(Message::Inputs(vec![input(0, tick + 10)])))
                        .unwrap();
                    socket
                        .send(packet(Message::Inputs(vec![input(1, tick + 10)])))
                        .unwrap();
                }
                Message::Frame(frame) if frame.tick == 10 => return frame,
                _ => {}
            }
        }
    });
    wait(|| {
        gateway.poll().unwrap();
        broker.poll().unwrap();
        server.poll().unwrap();
        native.poll();
        worker.is_finished() && native.tick() >= 10
    });
    let frame = worker.join().unwrap();
    assert_eq!(frame, native.frames[9]);
    assert_eq!(native.chats, [(1, "Browser".to_owned())]);
    assert_eq!(frame.inputs[0].inputs, FrameInputs::default());
    assert_eq!(frame.inputs[1], input(1, 10));
    wait(|| {
        gateway.poll().unwrap();
        broker.poll().unwrap();
        server.poll().unwrap();
        native.poll();
        native.phase() == Phase::Ended
    });
    assert!(native
        .frames
        .last()
        .unwrap()
        .commands
        .contains(&Command::Leave(1)));
    assert_eq!(broker.relayed_packets() > 0, relayed);
    native.client.disconnect();
    wait(|| {
        broker.poll().unwrap();
        server.poll().unwrap();
        server.authority().is_none() && server.roster().is_empty()
    });
    let mut again = Player::new(NetworkClient::join(udp, "Native").unwrap());
    let mut peer = Player::new(if relayed {
        NetworkClient::rendezvous(target, "crossplay", &[LocalPlayer::new("Browser")], true)
            .unwrap()
    } else {
        NetworkClient::join(udp, "Browser").unwrap()
    });
    wait(|| {
        broker.poll().unwrap();
        server.poll().unwrap();
        again.poll();
        peer.poll();
        again.tick().min(peer.tick()) > 0
    });
    assert_eq!(again.initial, peer.initial);
    assert_eq!(again.initial.unwrap().tick, 0);
}

#[test]
fn bad_packets_and_bad_names_never_reserve_a_slot() {
    let mut game = GameHost::bind(local(), "Room", MatchConfig::default()).unwrap();
    let addr = game.local_addr().unwrap();
    assert!(NetworkClient::join(addr, "  ").is_err());
    assert!(NetworkClient::join(addr, "a\0b").is_err());
    assert!(NetworkClient::broker_join(addr, "bad room!", "Peer").is_err());
    let socket = UdpSocket::bind(local()).unwrap();
    let packet = Packet::Direct {
        ticket: random_token().unwrap(),
        round: 0,
        message: Message::Join,
    };
    let mut trailing = packet.encode().unwrap();
    trailing.push(0);
    assert!(Packet::decode(&trailing).is_none());
    for bytes in [
        vec![0; DATAGRAM_LIMIT * 2],
        vec![7, 42],
        trailing,
        packet.encode().unwrap(),
    ] {
        socket.send_to(&bytes, addr).unwrap();
    }
    game.poll().unwrap();
    assert!(game.roster().is_empty());
    let mut valid = Player::new(NetworkClient::join(addr, "Valid").unwrap());
    wait(|| {
        game.poll().unwrap();
        valid.poll();
        valid.client.local_slots() == [0]
    });
}

fn community_level(title: &str) -> LevelSource {
    let mut program = vec![0];
    for (slot, text) in [(0, title), (2, "f9be9619-421d-40bc-b362-23dda18569cb")] {
        program.extend([11, slot, 27]);
        for unit in text.encode_utf16().chain([0]) {
            program.extend(unit.to_le_bytes());
        }
    }
    program.extend([11, 1, 0, 1, 0, 0, 0, 17, 0, 0, 0, 0, 0]);
    let noop = program.len() as u32;
    program.extend([0, 17, 0, 0, 0, 0, 0]);
    let mut bytecode = Vec::new();
    for field in [program.len() as u32, 11, 3] {
        bytecode.extend(field.to_le_bytes());
    }
    bytecode.extend(program);
    bytecode.extend(0u32.to_le_bytes());
    for _ in 1..11 {
        bytecode.extend(noop.to_le_bytes());
    }
    let assets = (1..=512)
        .map(|id| {
            (
                id,
                LevelAsset {
                    width: (id * 73 % 227 + 1) as i32,
                    height: (id * 97 % 233 + 1) as i32,
                    frames: Vec::new(),
                },
            )
        })
        .collect();
    LevelSource::community(70123, &bytecode, assets).unwrap()
}

#[test]
fn community_game_rejects_mismatches_and_recovers_lost_chunks_frames_and_chat() {
    let level = community_level("Courtyard");
    let config = MatchConfig::for_source(&level).unwrap();
    let mut owner = Player::new(
        NetworkClient::host_source(local(), &[LocalPlayer::new("Owner")], config, level.clone())
            .unwrap(),
    );
    let addr = owner.client.local_addr().unwrap();
    let mut incompatible = Player::new(NetworkClient::join(addr, "Other").unwrap());
    incompatible
        .client
        .require_source(&community_level("Different"))
        .unwrap();
    wait(|| {
        owner.poll();
        incompatible.poll();
        incompatible.closed.is_some()
    });
    assert!(incompatible.closed.unwrap().contains("map differs"));
    assert_eq!(owner.client.roster().len(), 1);
    let mut proxy = PacketProxy::new(addr);
    let mut guest = Player::new(NetworkClient::join(proxy.addr(), "Guest").unwrap());
    guest.client.require_source(&level).unwrap();
    let mut dropped = [false; 7];
    let mut sent = false;
    wait(|| {
        owner.poll();
        proxy.forward(|packet| {
            let Packet::Direct { message, .. } = packet else {
                unreachable!()
            };
            let index = match message {
                Message::SnapshotChunk {
                    index: 0, count, ..
                } if *count > 1 => 0,
                Message::Frame(frame) if frame.tick == 2 => 1,
                Message::Chat { .. } => 2,
                Message::ChatLine(_) => 3,
                Message::ChatAck { .. } => 4,
                Message::ChunkAck { index: 0, .. } => 5,
                Message::Inputs(_) => 6,
                _ => return true,
            };
            std::mem::replace(&mut dropped[index], true)
        });
        guest.poll();
        if !sent && guest.tick() > 0 {
            guest.client.send_chat("first").unwrap();
            guest.client.send_chat("second").unwrap();
            guest.client.submit(input(1, guest.tick() + 10)).unwrap();
            sent = true;
        }
        owner.chats.len() >= 2 && guest.chats.len() >= 2 && owner.tick().min(guest.tick()) >= 16
    });
    assert_eq!(dropped, [true; 7]);
    assert_eq!(guest.initial, owner.initial);
    assert!(owner
        .frames
        .iter()
        .any(|frame| frame.inputs[1].inputs.shoot));
    assert_eq!(owner.frames[..12], guest.frames[..12]);
    assert_eq!(
        guest.chats,
        [(1, "first".to_string()), (1, "second".to_string())]
    );
    assert_eq!(owner.chats, guest.chats);
    let active = guest.predictor.as_ref().unwrap().confirmed_snapshot();
    assert_eq!(active.level.as_ref().unwrap().source, level);
    let mut late = Player::new(NetworkClient::join(addr, "Too late").unwrap());
    wait(|| {
        owner.poll();
        proxy.forward(|_| true);
        guest.poll();
        late.poll();
        late.closed.is_some()
    });
    assert!(late.closed.unwrap().contains("already started"));
    assert_eq!(owner.client.roster().len(), 2);
}

struct RecordingDir(std::path::PathBuf);

impl RecordingDir {
    fn new() -> Self {
        let id = u128::from_le_bytes(random_token().unwrap());
        let dir = std::env::temp_dir().join(format!("bulanci-recordings-{id:x}"));
        std::fs::create_dir(&dir).unwrap();
        Self(dir)
    }

    fn files(&self) -> Vec<std::path::PathBuf> {
        let mut files: Vec<_> = std::fs::read_dir(&self.0)
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .filter(|file| file.extension().is_some_and(|ext| ext == "obr"))
            .collect();
        files.sort();
        files
    }
}

impl Drop for RecordingDir {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.0).unwrap();
    }
}

struct ServerProcess {
    child: std::process::Child,
    addr: SocketAddr,
}

impl ServerProcess {
    fn start(args: &[&str]) -> Self {
        use std::io::{BufRead, BufReader};
        use std::process::{Command, Stdio};
        let child = Command::new(env!("CARGO_BIN_EXE_bulanci_server"))
            .args(["--bind", "127.0.0.1:0", "--no-ws"])
            .args(args)
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let mut service = Self {
            child,
            addr: local(),
        };
        let mut reader = BufReader::new(service.child.stdout.take().unwrap());
        let mut line = String::new();
        reader.read_line(&mut line).unwrap();
        service.addr = line
            .trim()
            .split_once(" listening on UDP ")
            .unwrap()
            .1
            .parse()
            .unwrap();
        assert!(service.addr.ip().is_loopback());
        service
    }
}

impl Drop for ServerProcess {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

#[test]
fn dedicated_and_broker_binaries_share_scores_hits_round_end_and_replay() {
    let recordings = RecordingDir::new();
    let broker = ServerProcess::start(&["--broker", "--relay-only"]);
    let server = ServerProcess::start(&[
        "--record-dir",
        recordings.0.to_str().unwrap(),
        "--players",
        "2",
        "--map",
        "0",
        "--mode",
        "score",
        "--weapons",
        "basic",
        "--limit",
        "1",
        "--seed",
        "101",
        "--no-countdown",
        "--room",
        "duel",
        "--rendezvous",
        &broker.addr.to_string(),
    ]);
    let mut shooter = Player::new(NetworkClient::join(server.addr, "Shooter").unwrap());
    wait(|| {
        shooter.poll();
        shooter.client.local_slots() == [0]
    });
    let mut target =
        Player::new(NetworkClient::broker_join(broker.addr, "duel", "Target").unwrap());
    wait(|| {
        shooter.poll();
        target.poll();
        shooter.tick().min(target.tick()) > 0
    });
    assert_eq!(target.client.route(), Some(Route::Relay));
    assert_eq!(target.initial, shooter.initial);
    let initial = shooter.initial.as_ref().unwrap();
    assert_eq!(initial.config.seed, 101);
    assert_eq!(
        initial.config.rules.mode,
        bulanci_core::RoundMode::ScoreLimit
    );
    assert_eq!(initial.config.rules.limit, 1);
    assert_eq!(
        initial.config.rules.weapon_mode,
        bulanci_core::WeaponMode::BasicWeapons
    );
    assert!(!initial.config.countdown);
    let shot = InputFrame {
        tick: shooter.tick() + 6,
        player: 0,
        inputs: FrameInputs {
            shoot: true,
            ..Default::default()
        },
    };
    shooter.client.submit(shot).unwrap();
    wait(|| {
        shooter.poll();
        target.poll();
        shooter.phase() == Phase::Ended && target.phase() == Phase::Ended
    });
    assert_eq!(target.frames, shooter.frames);
    target.client.request_replay().unwrap();
    wait(|| {
        shooter.poll();
        target.poll();
        !target.history.is_empty()
    });
    let mut tape = Replay::new(target.initial.unwrap());
    tape.record_confirmed(target.predictor.as_ref().unwrap())
        .unwrap();
    assert_eq!(target.history, [tape.clone()]);
    wait(|| !recordings.files().is_empty());
    let files = recordings.files();
    assert_eq!(files.len(), 1);
    assert_eq!(std::fs::read(&files[0]).unwrap(), tape.encode().unwrap());
    let result = Replay::decode(&tape.encode().unwrap())
        .unwrap()
        .verify()
        .unwrap();
    assert_eq!(
        &result,
        shooter.predictor.as_ref().unwrap().confirmed_snapshot()
    );
    let state = result.simulation.state;
    assert!(state.round.finished);
    assert_eq!(state.round.winner, Some(0));
    assert_eq!(state.players[0].score, 1);
    assert_eq!(state.players[0].kills, 1);
    assert_eq!(state.players[1].deaths, 1);
}

#[test]
fn bonus_key_sequences_survive_reordering_and_belong_to_their_peer() {
    let mut host =
        Player::new(NetworkClient::host(local(), "Host", MatchConfig::default()).unwrap());
    let mut proxy = PacketProxy::new(host.client.local_addr().unwrap());
    let mut guest = Player::new(NetworkClient::join(proxy.addr(), "Guest").unwrap());
    wait(|| {
        host.poll();
        proxy.forward(|_| true);
        guest.poll();
        host.tick().min(guest.tick()) > 0
    });
    assert!(guest.client.send_bonus_key(4).is_err());
    for key in [0, 3, 3, 1] {
        host.client.send_bonus_key(key).unwrap();
    }
    for key in [1, 1, 2, 1] {
        guest.client.send_bonus_key(key).unwrap();
    }
    let mut lost_ack = false;
    let mut retried = false;
    wait(|| {
        host.poll();
        proxy.schedule(|packet| {
            if let Packet::Direct { message, .. } = packet {
                match message {
                    Message::BonusKeys { keys, .. } if keys.len() == 1 => return None,
                    Message::BonusKeys { keys, .. } if keys.len() < 4 => {
                        return Some(Duration::from_millis(220))
                    }
                    Message::BonusKeys { .. } if lost_ack => retried = true,
                    Message::BonusAck { .. } if !lost_ack => {
                        lost_ack = true;
                        return None;
                    }
                    _ => {}
                }
            }
            Some(Duration::ZERO)
        });
        guest.poll();
        host.tick().min(guest.tick()) > 36
    });
    assert!(lost_ack && retried);
    let commands = |slot| {
        host.frames
            .iter()
            .flat_map(|frame| &frame.commands)
            .filter_map(|command| match command {
                Command::BonusKey { source, key } if *source == slot => Some(*key),
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(commands(0), [0, 3, 3, 1]);
    assert_eq!(commands(1), [1, 1, 2, 1]);
    assert_eq!(host.frames[..36], guest.frames[..36]);
    for peer in [&host, &guest] {
        let mut tape = Replay::new(peer.initial.clone().unwrap());
        tape.record_confirmed(peer.predictor.as_ref().unwrap())
            .unwrap();
        let state = tape.verify().unwrap().simulation.state;
        assert!(state.players[0].invisible && state.players[1].invulnerable);
    }
}

#[test]
fn a_pause_overtaking_a_split_bonus_preserves_its_owner_through_rebind_and_rematch() {
    let mut host = Player::new(
        NetworkClient::host(
            local(),
            "Owner",
            MatchConfig {
                capacity: 3,
                ..Default::default()
            },
        )
        .unwrap(),
    );
    let mut guest = Player::new(
        NetworkClient::join_local(
            host.client.local_addr().unwrap(),
            &[LocalPlayer::new("One"), LocalPlayer::new("Two")],
        )
        .unwrap(),
    );
    wait(|| {
        host.poll();
        guest.poll();
        host.tick().min(guest.tick()) > 0
    });
    let keys = |peer: &Player| {
        peer.frames
            .iter()
            .flat_map(|frame| &frame.commands)
            .filter_map(|command| match command {
                Command::BonusKey { source, key } => Some((*source, *key)),
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    for key in [2, 1, 2] {
        guest.client.send_bonus_key(key).unwrap();
    }
    wait(|| {
        host.poll();
        guest.poll();
        keys(&guest).len() == 3
    });
    host.client.set_paused(true).unwrap();
    wait(|| {
        host.poll();
        host.phase() == Phase::Paused
    });
    assert_eq!(guest.phase(), Phase::Playing);
    guest.client.send_bonus_key(1).unwrap();
    let paused = host.tick();
    wait(|| {
        host.poll();
        guest.poll();
        guest.tick() >= paused + 2
    });
    guest.client.reconnect().unwrap();
    guest.client.set_paused(true).unwrap();
    let mask = |peer: &Player| peer.predictor.as_ref().unwrap().pause_mask();
    wait(|| {
        host.poll();
        guest.poll();
        mask(&host) == 0b111 && mask(&guest) == 0b111
    });
    host.client.set_paused(false).unwrap();
    wait(|| {
        host.poll();
        guest.poll();
        mask(&host) == 0b110 && mask(&guest) == 0b110
    });
    assert_eq!(keys(&guest), [(1, 2), (1, 1), (1, 2)]);
    guest.client.set_paused(false).unwrap();
    wait(|| {
        host.poll();
        guest.poll();
        guest.phase() == Phase::Playing
    });
    let resumed = guest.tick();
    wait(|| {
        host.poll();
        guest.poll();
        guest.tick() >= resumed + 30
    });
    assert_eq!(keys(&guest), [(1, 2), (1, 1), (1, 2), (1, 1)]);
    let peer = guest.predictor.as_ref().unwrap();
    assert!(peer.simulation().player(2).unwrap().invulnerable);
    assert!(!peer.simulation().player(1).unwrap().invulnerable);
    host.client.set_paused(true).unwrap();
    wait(|| {
        host.poll();
        host.phase() == Phase::Paused
    });
    guest.client.send_bonus_key(0).unwrap();
    host.poll();
    guest.client.reconnect().unwrap();
    guest.client.end_round().unwrap();
    wait(|| {
        host.poll();
        guest.poll();
        host.phase() == Phase::Ended && guest.phase() == Phase::Ended
    });
    assert_eq!(host.finish_round(), guest.finish_round());
    guest.client.reconnect().unwrap();
    guest.client.rematch().unwrap();
    host.client.rematch().unwrap();
    wait(|| {
        host.poll();
        guest.poll();
        host.tick().min(guest.tick()) > 5
    });
    assert_eq!(guest.client.local_slots(), [1, 2]);
    assert_eq!(mask(&guest), 0);
    assert!(keys(&guest).is_empty());
}

#[test]
fn a_silent_round_tail_recovers_after_losing_the_first_progress_request() {
    let mut host =
        Player::new(NetworkClient::host(local(), "Host", MatchConfig::default()).unwrap());
    let mut proxy = PacketProxy::new(host.client.local_addr().unwrap());
    let mut guest = Player::new(NetworkClient::join(proxy.addr(), "Guest").unwrap());
    wait(|| {
        host.poll();
        proxy.forward(|_| true);
        guest.poll();
        guest.tick() > 0
    });
    host.client.end_round().unwrap();
    let mut missing = None;
    let mut requests = 0;
    wait(|| {
        host.poll();
        proxy.forward(|packet| {
            let Packet::Direct { message, .. } = packet else {
                return true;
            };
            match message {
                Message::Live { .. } | Message::RoundEnded { .. } => false,
                Message::Frame(frame) if frame.commands.contains(&Command::End) => {
                    assert_eq!(*missing.get_or_insert(frame.tick), frame.tick);
                    requests >= 2
                }
                Message::Progress { through } if missing.is_some() => {
                    assert_eq!(Some(*through + 1), missing);
                    requests += 1;
                    requests >= 2
                }
                _ => true,
            }
        });
        guest.poll();
        host.phase() == Phase::Ended && guest.phase() == Phase::Ended
    });
    assert!(requests >= 2);
    assert_eq!(missing, Some(guest.tick()));
    assert_eq!(guest.syncs, 0);
    assert_eq!(guest.finish_round(), host.finish_round());
}

#[test]
fn paused_round_end_recovers_lost_requests_and_final_frames_without_ending_the_rematch() {
    let mut host = Player::new(
        NetworkClient::host(
            local(),
            "Host",
            MatchConfig {
                capacity: 3,
                ..Default::default()
            },
        )
        .unwrap(),
    );
    let addr = host.client.local_addr().unwrap();
    let mut proxy = PacketProxy::new(addr);
    let mut guest = Player::new(
        NetworkClient::join_local(
            proxy.addr(),
            &[LocalPlayer::new("One"), LocalPlayer::new("Two")],
        )
        .unwrap(),
    );
    assert!(guest.client.end_round().is_err());
    wait(|| {
        host.poll();
        proxy.forward(|_| true);
        guest.poll();
        guest.tick().min(host.tick()) > 0
    });
    host.client.set_paused(true).unwrap();
    guest.client.set_paused(true).unwrap();
    wait(|| {
        host.poll();
        proxy.forward(|_| true);
        guest.poll();
        [&host, &guest]
            .iter()
            .all(|p| p.predictor.as_ref().unwrap().pause_mask() == 0b111)
    });
    guest.client.end_round().unwrap();
    guest.client.end_round().unwrap();
    let mut requests = 0;
    let mut early_request = None;
    let mut early_reply = None;
    let mut lost_final = false;
    let mut confirmed = false;
    wait(|| {
        host.poll();
        let mut duplicate = None;
        proxy.forward(|packet| {
            let Packet::Direct {
                round: 0, message, ..
            } = packet
            else {
                return true;
            };
            match message {
                Message::EndRound => {
                    requests += 1;
                    if requests == 1 {
                        early_request = Some(packet.clone());
                        return false;
                    }
                    if requests == 2 {
                        duplicate = Some(packet.clone());
                    }
                }
                Message::Frame(frame) if !confirmed && frame.commands.contains(&Command::End) => {
                    lost_final = true;
                    return false;
                }
                Message::RoundEnded { .. } if early_reply.is_none() => {
                    early_reply = Some(packet.clone());
                    return false;
                }
                Message::RoundEnded { .. } => confirmed = true,
                Message::Live { .. } | Message::Progress { .. } if !confirmed => return false,
                _ => {}
            }
            true
        });
        if let Some(packet) = duplicate {
            send(&proxy.socket, addr, &packet).unwrap();
        }
        guest.poll();
        host.phase() == Phase::Ended && guest.phase() == Phase::Ended
    });
    assert!(requests >= 3 && confirmed && lost_final);
    assert_eq!(guest.predictor.as_ref().unwrap().pause_mask(), 0);
    let tape = host.finish_round();
    assert_eq!(guest.finish_round(), tape);
    assert_eq!(
        tape.frames.last().unwrap().commands.as_ref(),
        [Command::End]
    );
    guest.client.request_replay().unwrap();
    host.client.rematch().unwrap();
    guest.client.rematch().unwrap();
    wait(|| {
        host.poll();
        proxy.forward(|_| true);
        guest.poll();
        guest.tick().min(host.tick()) >= 3
    });
    assert_eq!(guest.history, [tape]);
    assert_eq!(guest.client.local_slots(), [1, 2]);
    send(&proxy.socket, addr, &early_request.unwrap()).unwrap();
    send(&proxy.socket, proxy.other.unwrap(), &early_reply.unwrap()).unwrap();
    let tick = host.tick().max(guest.tick()) + 8;
    guest.client.submit(input(2, tick)).unwrap();
    wait(|| {
        host.poll();
        proxy.forward(|_| true);
        guest.poll();
        guest.tick().min(host.tick()) >= tick
    });
    assert_eq!(guest.phase(), Phase::Playing);
    assert_eq!(host.frames[tick as usize - 1].inputs[2], input(2, tick));
    let observed = guest.tick();
    assert!(guest.client.next_input_tick(observed, 3).is_some());
    host.client.end_round().unwrap();
    wait(|| {
        host.poll();
        proxy.forward(|_| true);
        guest.poll();
        guest.phase() == Phase::Ended && host.phase() == Phase::Ended
    });
    assert_eq!(host.finish_round(), guest.finish_round());
}

#[test]
fn brokered_round_end_follows_departing_seats_even_when_the_last_opponent_leaves() {
    for keep_opponent in [false, true] {
        let mut broker = Broker::bind(local()).unwrap();
        broker.set_relay_only(true);
        let addr = broker.local_addr().unwrap();
        let config = MatchConfig {
            capacity: if keep_opponent { 4 } else { 3 },
            ..Default::default()
        };
        let mut host =
            Player::new(NetworkClient::broker_host(addr, "end", "Host", config).unwrap());
        let mut pair = Player::new(
            NetworkClient::broker_join_local(
                addr,
                "end",
                &[LocalPlayer::new("One"), LocalPlayer::new("Two")],
            )
            .unwrap(),
        );
        wait(|| {
            broker.poll().unwrap();
            host.poll();
            pair.poll();
            pair.client.local_slots() == [1, 2]
        });
        let mut other = keep_opponent
            .then(|| Player::new(NetworkClient::broker_join(addr, "end", "Other").unwrap()));
        wait(|| {
            broker.poll().unwrap();
            host.poll();
            pair.poll();
            if let Some(other) = &mut other {
                other.poll();
            }
            host.tick().min(pair.tick()) > 0
        });
        pair.client.set_paused(true).unwrap();
        wait(|| {
            broker.poll().unwrap();
            host.poll();
            pair.poll();
            if let Some(other) = &mut other {
                other.poll();
            }
            host.phase() == Phase::Paused && pair.phase() == Phase::Paused
        });
        if let Some(other) = &mut other {
            other.client.end_round().unwrap();
        }
        pair.client.disconnect();
        broker.poll().unwrap();
        host.client.end_round().unwrap();
        wait(|| {
            broker.poll().unwrap();
            host.poll();
            if let Some(other) = &mut other {
                other.poll();
            }
            host.phase() == Phase::Ended && other.as_ref().is_none_or(|p| p.phase() == Phase::Ended)
        });
        let tape = host.finish_round();
        assert_eq!(
            tape.frames.last().unwrap().commands.as_ref(),
            [Command::Leave(1), Command::Leave(2), Command::End]
        );
        if let Some(mut other) = other {
            assert_eq!(tape, other.finish_round());
        }
    }
}

#[test]
fn losing_the_lan_rematch_cancel_does_not_reopen_an_expired_seat() {
    for rounds in [1, 2] {
        let mut config = MatchConfig::default();
        config.rules.limit = 1;
        let mut game = GameHost::bind(local(), "Podium", config).unwrap();
        let addr = game.local_addr().unwrap();
        let mut proxy = PacketProxy::new(addr);
        let mut guest = Player::new(NetworkClient::join(proxy.addr(), "Returning").unwrap());
        let mut other = Player::new(NetworkClient::join(addr, "Leaving").unwrap());
        let mut admission = None;
        for round in 1..=rounds {
            wait(|| {
                game.poll().unwrap();
                proxy.forward(|packet| {
                    if matches!(
                        packet,
                        Packet::Direct {
                            message: Message::Challenge(_),
                            ..
                        }
                    ) {
                        admission = Some(packet.clone());
                    }
                    true
                });
                guest.poll();
                other.poll();
                guest.phase() == Phase::Ended && other.phase() == Phase::Ended
            });
            assert_eq!(guest.finish_round(), other.finish_round());
            guest.client.rematch().unwrap();
            wait(|| {
                game.poll().unwrap();
                proxy.forward(|_| true);
                guest.poll();
                other.poll();
                other.client.rematch_status() == Some((1, 2))
            });
            if round < rounds {
                other.client.rematch().unwrap();
            }
        }
        other.client.disconnect();
        let mut lost = 0;
        wait(|| {
            game.poll().unwrap();
            proxy.forward(|packet| {
                if matches!(
                    packet,
                    Packet::Direct {
                        message: Message::Closed(_),
                        ..
                    }
                ) {
                    lost += 1;
                    return false;
                }
                true
            });
            guest.poll();
            !game.has_players() && lost > 0
        });
        assert!(guest.closed.is_none());
        guest.client.reconnect().unwrap();
        proxy.forward(|_| true);
        send(&proxy.socket, proxy.other.unwrap(), &admission.unwrap()).unwrap();
        guest.poll();
        assert!(guest.closed.is_none());
        wait(|| {
            game.poll().unwrap();
            proxy.forward(|_| true);
            guest.poll();
            guest.closed.is_some()
        });
        assert!(guest.closed.unwrap().contains("reservation expired"));
        let mut next = Player::new(NetworkClient::join(addr, "Newcomer").unwrap());
        wait(|| {
            game.poll().unwrap();
            next.poll();
            next.client.local_slots() == [0]
        });
        assert_eq!(game.roster().len(), 1);
    }
}

#[test]
fn brokered_podium_departures_reach_the_other_voter_when_the_direct_path_breaks() {
    for (host_leaves, reorder) in [(false, false), (true, false), (false, true), (true, true)] {
        let mut broker = Broker::bind(local()).unwrap();
        let mut upstream = PacketProxy::new(broker.local_addr().unwrap());
        let mut downstream = PacketProxy::new(broker.local_addr().unwrap());
        let path = UdpSocket::bind(local()).unwrap();
        path.set_nonblocking(true).unwrap();
        let direct = path.local_addr().unwrap();
        let mut config = MatchConfig {
            capacity: 3,
            ..Default::default()
        };
        config.rules.limit = 1;
        let mut host = Player::new(
            NetworkClient::broker_host(upstream.addr(), "vote", "Host", config).unwrap(),
        );
        let mut guest = Player::new(
            NetworkClient::broker_join_local(
                downstream.addr(),
                "vote",
                &[LocalPlayer::new("One"), LocalPlayer::new("Two")],
            )
            .unwrap(),
        );
        let mut delayed = 0;
        let mut pump = |host: &mut Player, guest: &mut Player, online: bool| {
            for gateway in [&mut upstream, &mut downstream] {
                gateway.schedule(|packet| {
                    if let Packet::Offer { peer, .. } = packet {
                        *peer = Some(direct);
                    }
                    if reorder
                        && !online
                        && matches!(
                            packet,
                            Packet::Relay {
                                message: Message::Leave | Message::Closed(_),
                                ..
                            }
                        )
                    {
                        delayed += 1;
                        Some(Duration::from_millis(80))
                    } else {
                        Some(Duration::ZERO)
                    }
                });
            }
            broker.poll().unwrap();
            if online {
                let mut bytes = [0; DATAGRAM_LIMIT + 1];
                while let Some((n, source)) = receive(&path, &mut bytes).unwrap() {
                    let to = if Some(source) == upstream.other {
                        downstream.other.unwrap()
                    } else {
                        upstream.other.unwrap()
                    };
                    path.send_to(&bytes[..n], to).unwrap();
                }
            }
            host.poll();
            guest.poll();
            broker.room_count()
        };
        wait(|| {
            pump(&mut host, &mut guest, true);
            host.phase() == Phase::Ended && guest.phase() == Phase::Ended
        });
        assert_eq!(host.finish_round(), guest.finish_round());
        if host_leaves {
            guest.client.rematch().unwrap();
        } else {
            host.client.rematch().unwrap();
        }
        wait(|| {
            pump(&mut host, &mut guest, true);
            if host_leaves {
                host.client.rematch_status() == Some((2, 3))
            } else {
                guest.client.rematch_status() == Some((1, 3))
            }
        });
        assert_eq!(guest.client.route(), Some(Route::Direct));
        if host_leaves {
            host.client.disconnect();
        } else {
            guest.client.disconnect();
        }
        wait(|| {
            pump(&mut host, &mut guest, false) == 0
                && (guest.closed.is_some() || host.closed.is_some())
        });
        assert_eq!(delayed > 0, reorder);
        if host_leaves {
            assert!(guest.closed.unwrap().contains("Host left"));
        } else {
            assert!(host.closed.unwrap().contains("Rematch canceled"));
        }
    }
}

#[test]
fn rematch_keeps_seats_and_isolates_inputs_frames_and_replays() {
    let mut config = MatchConfig::default();
    config.rules.mode = bulanci_core::RoundMode::ScoreLimit;
    config.rules.limit = 1;
    let mut game = GameHost::bind(local(), "Duels", config).unwrap();
    let recordings = RecordingDir::new();
    bulanci_server::Recordings::open(&recordings.0)
        .unwrap()
        .attach(&mut game);
    let addr = game.local_addr().unwrap();
    let mut proxy = PacketProxy::new(addr);
    let mut shooter = Player::new(NetworkClient::join(proxy.addr(), "Shooter").unwrap());
    wait(|| {
        game.poll().unwrap();
        proxy.forward(|_| true);
        shooter.poll();
        shooter.client.local_slots() == [0]
    });
    let mut target = Player::new(NetworkClient::join(addr, "Target").unwrap());
    wait(|| {
        game.poll().unwrap();
        proxy.forward(|_| true);
        shooter.poll();
        target.poll();
        shooter.tick().min(target.tick()) > 0
    });
    let first = shooter.initial.clone().unwrap();
    let roster = shooter.client.roster().to_owned();
    let fire = |tick| InputFrame {
        player: 0,
        tick,
        inputs: FrameInputs {
            shoot: true,
            ..Default::default()
        },
    };
    let shot = shooter.tick() + 10;
    shooter.client.submit(fire(shot)).unwrap();
    let mut stale_input = None;
    let mut stale_frame = None;
    wait(|| {
        game.poll().unwrap();
        proxy.forward(|packet| {
            if let Packet::Direct {
                round: 0, message, ..
            } = packet
            {
                match message {
                    Message::Inputs(_) => stale_input = Some(packet.clone()),
                    Message::Frame(frame) if frame.tick == shot => {
                        stale_frame = Some(packet.clone())
                    }
                    _ => {}
                }
            }
            true
        });
        shooter.poll();
        target.poll();
        shooter.phase() == Phase::Ended && target.phase() == Phase::Ended
    });
    let tape = shooter.finish_round();
    assert_eq!(target.finish_round(), tape);
    shooter.client.request_replay().unwrap();
    shooter.client.rematch().unwrap();
    assert!(shooter.client.rematch_requested());
    let mut lost_ready = false;
    wait(|| {
        game.poll().unwrap();
        proxy.forward(|packet| {
            if matches!(
                packet,
                Packet::Direct {
                    message: Message::Rematch,
                    ..
                }
            ) && !lost_ready
            {
                lost_ready = true;
                return false;
            }
            true
        });
        shooter.poll();
        target.poll();
        target.client.rematch_status() == Some((1, 2))
            && shooter.client.rematch_status() == Some((1, 2))
    });
    assert!(lost_ready && !target.client.rematch_requested());
    assert_eq!(shooter.history, std::slice::from_ref(&tape));
    assert!(shooter.initial.is_none() && target.initial.is_none());
    target.client.rematch().unwrap();
    let mut lost_snapshot = false;
    wait(|| {
        game.poll().unwrap();
        proxy.forward(|packet| {
            if matches!(
                packet,
                Packet::Direct {
                    round: 1,
                    message: Message::SnapshotChunk { .. },
                    ..
                }
            ) && !lost_snapshot
            {
                lost_snapshot = true;
                return false;
            }
            true
        });
        shooter.poll();
        target.poll();
        shooter.tick().min(target.tick()) > 0
    });
    assert!(lost_snapshot);
    assert!(!shooter.client.rematch_requested());
    assert!(target.client.rematch_status().is_none());
    assert_eq!(shooter.client.local_slots(), [0]);
    assert_eq!(target.client.local_slots(), [1]);
    assert_eq!(shooter.client.roster(), roster);
    assert_eq!(shooter.initial, target.initial);
    assert_eq!(shooter.initial.as_ref().unwrap(), &first);
    assert!(shooter.tick() < shot);
    send(&proxy.socket, addr, &stale_input.unwrap()).unwrap();
    send(&proxy.socket, proxy.other.unwrap(), &stale_frame.unwrap()).unwrap();
    let shot2 = shot + 6;
    shooter.client.submit(fire(shot2)).unwrap();
    wait(|| {
        game.poll().unwrap();
        proxy.forward(|_| true);
        shooter.poll();
        target.poll();
        shooter.phase() == Phase::Ended && target.phase() == Phase::Ended
    });
    assert!(!shooter.frames[shot as usize - 1].inputs[0].inputs.shoot);
    assert_eq!(target.frames[shot2 as usize - 1].inputs[0], fire(shot2));
    let tape2 = shooter.finish_round();
    assert_eq!(target.finish_round(), tape2);
    assert_ne!(tape.frames, tape2.frames);
    shooter.client.request_replay().unwrap();
    shooter.client.rematch().unwrap();
    wait(|| {
        game.poll().unwrap();
        proxy.forward(|_| true);
        shooter.poll();
        target.poll();
        target.client.rematch_status() == Some((1, 2))
    });
    assert_eq!(shooter.history, [tape, tape2]);
    wait(|| recordings.files().len() >= 2);
    for (file, tape) in recordings.files().iter().zip(&shooter.history) {
        assert_eq!(std::fs::read(file).unwrap(), tape.encode().unwrap());
    }
    target.client.disconnect();
    wait(|| {
        game.poll().unwrap();
        proxy.forward(|_| true);
        shooter.poll();
        shooter.closed.is_some()
    });
    assert!(shooter.closed.unwrap().contains("Rematch canceled"));
    assert!(!game.has_players());
    assert_eq!(recordings.files().len(), 2);
    let mut newcomer = Player::new(NetworkClient::join(addr, "Newcomer").unwrap());
    wait(|| {
        game.poll().unwrap();
        newcomer.poll();
        newcomer.client.local_slots() == [0]
    });
}

#[test]
fn relay_jitter_adjusts_input_deadlines_without_losing_or_duplicating_taps() {
    let mut broker = Broker::bind(local()).unwrap();
    broker.set_relay_only(true);
    let addr = broker.local_addr().unwrap();
    let mut proxy = PacketProxy::new(addr);
    let config = MatchConfig::default();
    let mut owner =
        Player::new(NetworkClient::broker_host(addr, "delay", "Host", config.clone()).unwrap());
    broker.poll().unwrap();
    let mut guest =
        Player::new(NetworkClient::broker_join(proxy.addr(), "delay", "Guest").unwrap());
    let mut taps = Vec::new();
    let mut last_input = 0;
    let mut elapsed_ticks = 0;
    let mut slowest = 0;
    let mut max_jitter = 0;
    let mut max_delay = 0;
    let mut actual_delay = 0;
    let mut pending_shot = false;
    const SAMPLES: u64 = 312;
    let mut next = None;
    let start = Instant::now();
    wait(|| {
        let ms = start.elapsed().as_millis();
        let delay = match ms {
            0..=1150 => 130,
            1151..=1950 if ms % 280 < 140 => 8,
            1151..=1950 => 123,
            _ => 1,
        };
        proxy.schedule(|_| Some(Duration::from_millis(delay)));
        broker.poll().unwrap();
        owner.poll();
        guest.poll();
        if guest.tick() == 0 {
            return false;
        }
        let latency = guest.client.stats().unwrap();
        assert_eq!(latency.route, Route::Relay);
        slowest = slowest.max(latency.rtt_ms);
        max_jitter = max_jitter.max(latency.jitter_ms);
        max_delay = max_delay.max(latency.input_delay);
        let now = Instant::now();
        let deadline = next.get_or_insert(now);
        if now >= *deadline && elapsed_ticks < SAMPLES {
            pending_shot |= elapsed_ticks % 13 == 0;
            *deadline += config.tick_duration_after(elapsed_ticks);
            elapsed_ticks += 1;
            let prediction = guest.predictor.as_mut().unwrap();
            let Some(tick) = guest
                .client
                .next_input_tick(prediction.tick(), config.input_delay)
            else {
                return false;
            };
            actual_delay = tick - prediction.confirmed_tick();
            assert!(tick > last_input);
            last_input = tick;
            let shoot = std::mem::take(&mut pending_shot);
            if shoot {
                taps.push(tick);
            }
            let frame = InputFrame {
                tick,
                player: 1,
                inputs: FrameInputs {
                    shoot,
                    ..Default::default()
                },
            };
            guest.client.submit_predicted(prediction, frame).unwrap();
            assert_eq!(
                u64::from(guest.client.stats().unwrap().input_delay),
                actual_delay
            );
            prediction.advance_to(tick).unwrap();
        }
        elapsed_ticks == SAMPLES && guest.tick().min(owner.tick()) >= last_input
    });
    let count = last_input as usize;
    assert!(slowest >= 240 && max_jitter > 0);
    assert!(max_delay > 12);
    let target = guest.client.stats().unwrap().input_delay;
    assert!(target < max_delay);
    assert!(
        actual_delay <= u64::from(target) + 2,
        "scheduled {actual_delay} ticks ahead with target {target}"
    );
    assert_eq!(taps.len() as u64, SAMPLES / 13);
    assert_eq!(owner.frames[..count], guest.frames[..count]);
    let executed: Vec<_> = owner.frames[..count]
        .iter()
        .filter(|f| f.inputs[1].inputs.shoot)
        .map(|f| f.tick)
        .collect();
    assert_eq!(executed, taps);
}

#[test]
fn split_inputs_survive_a_burst_of_lost_relay_packets_before_their_deadlines() {
    let mut broker = Broker::bind(local()).unwrap();
    broker.set_relay_only(true);
    let addr = broker.local_addr().unwrap();
    let mut proxy = PacketProxy::new(addr);
    let mut config = MatchConfig {
        input_delay: 22,
        capacity: 4,
        ..MatchConfig::default()
    };
    config.rules.limit = 2;
    let mut owner = Player::new(
        NetworkClient::broker_host_local(
            addr,
            "burst",
            &[LocalPlayer::new("One"), LocalPlayer::new("Two")],
            config.clone(),
        )
        .unwrap(),
    );
    broker.poll().unwrap();
    let mut guest = Player::new(
        NetworkClient::broker_join_local(
            proxy.addr(),
            "burst",
            &[LocalPlayer::new("Three"), LocalPlayer::new("Four")],
        )
        .unwrap(),
    );
    let mut expected = Vec::new();
    let mut dropped = 0;
    let mut step = 0;
    let mut next = None;
    wait(|| {
        proxy.schedule(|packet| {
            if step <= 8
                && matches!(
                    packet,
                    Packet::Relay {
                        message: Message::Inputs(_),
                        ..
                    }
                )
            {
                dropped += 1;
                None
            } else {
                Some(Duration::from_millis(80))
            }
        });
        broker.poll().unwrap();
        owner.poll();
        guest.poll();
        if guest.tick() < 5 {
            return false;
        }
        let now = Instant::now();
        let deadline = next.get_or_insert(now);
        if now >= *deadline && step < 72 {
            let prediction = guest.predictor.as_mut().unwrap();
            *deadline += config.tick_duration_after(step);
            let Some(tick) = guest
                .client
                .next_input_tick(prediction.tick(), config.input_delay)
            else {
                return false;
            };
            for player in [2, 3] {
                let frame = InputFrame {
                    tick,
                    player,
                    inputs: FrameInputs {
                        left: player == 2,
                        right: player == 3,
                        shoot: step == 0,
                        next_weapon: step == 1,
                        ..Default::default()
                    },
                };
                guest
                    .client
                    .submit_predicted(prediction, frame.clone())
                    .unwrap();
                expected.push(frame);
            }
            prediction.advance_to(tick).unwrap();
            step += 1;
        }
        owner.phase() == Phase::Ended && guest.phase() == Phase::Ended
    });
    let stats = guest.client.stats().unwrap();
    assert_eq!(stats.route, Route::Relay);
    assert!(stats.rtt_ms >= 150 && dropped >= 16);
    assert_eq!(step, 72);
    for frame in expected {
        let confirmed = &owner.frames[frame.tick as usize - 1].inputs[frame.player as usize];
        assert_eq!(confirmed, &frame);
    }
    assert_eq!(owner.finish_round(), guest.finish_round());
}

#[test]
fn incompatible_builds_get_a_version_error_before_the_payload_is_decoded() {
    use bulanci_core::lockstep::SIMULATION_ID;
    let mut game = GameHost::bind(local(), "Versions", MatchConfig::default()).unwrap();
    let socket = UdpSocket::bind(local()).unwrap();
    socket
        .set_read_timeout(Some(Duration::from_secs(2)))
        .unwrap();
    let addr = socket.local_addr().unwrap();
    let mut player = Player::new(NetworkClient::join(addr, "Peer").unwrap());
    let mut bytes = [0; DATAGRAM_LIMIT];
    let (n, client) = socket.recv_from(&mut bytes).unwrap();
    assert!(matches!(
        Packet::decode(&bytes[..n]),
        Some(Packet::Direct {
            message: Message::Join,
            ..
        })
    ));
    let id = bytes[..n]
        .windows(SIMULATION_ID.len())
        .position(|slice| slice == SIMULATION_ID)
        .unwrap();
    bytes[id] ^= 1;
    bytes[n - 1] = 255;
    assert!(Packet::decode(&bytes[..n]).is_none());
    let authority = game.local_addr().unwrap();
    socket.send_to(&bytes[..n], authority).unwrap();
    game.poll().unwrap();
    let destination = loop {
        let (n, from) = socket.recv_from(&mut bytes).unwrap();
        if from == authority {
            break n;
        }
    };
    bytes[id] ^= 1;
    socket.send_to(&bytes[..destination], client).unwrap();
    wait(|| {
        player.poll();
        player.closed.is_some()
    });
    let reason = player.closed.unwrap();
    assert!(
        reason.contains("incompatible simulation/engine version"),
        "{reason}"
    );
    assert!(game.roster().is_empty());
}

#[test]
fn split_prediction_releases_idle_controls_when_input_delay_grows() {
    let config = MatchConfig {
        capacity: 3,
        ..Default::default()
    };
    let mut host = Player::new(NetworkClient::host(local(), "Host", config).unwrap());
    let mut guest = Player::new(
        NetworkClient::join_local(
            host.client.local_addr().unwrap(),
            &[LocalPlayer::new("One"), LocalPlayer::new("Two")],
        )
        .unwrap(),
    );
    wait(|| {
        host.poll();
        guest.poll();
        guest.tick() >= 3
    });
    let first = guest.tick() + 5;
    let last = first + 6;
    let peer = guest.predictor.as_mut().unwrap();
    for tick in [first, last] {
        for player in [1, 2] {
            let frame = InputFrame {
                player,
                tick,
                inputs: FrameInputs {
                    left: player == 1 && tick == first,
                    right: player == 2,
                    ..Default::default()
                },
            };
            guest.client.submit_predicted(peer, frame).unwrap();
        }
    }
    peer.advance_to(last - 1).unwrap();
    assert!(!peer.simulation().player(1).unwrap().previous_input.left);
    assert!(peer.simulation().player(2).unwrap().previous_input.right);
    let predicted = peer.hash();
    wait(|| {
        host.poll();
        guest.poll();
        guest.tick().min(host.tick()) >= last
    });
    assert_eq!(host.frames[last as usize - 2].hash, predicted);
    assert_eq!(guest.frames[..last as usize], host.frames[..last as usize]);
}

#[test]
fn a_new_tap_after_confirmed_idle_frames_is_not_backdated_as_a_hold() {
    let mut host =
        Player::new(NetworkClient::host(local(), "Host", MatchConfig::default()).unwrap());
    let mut guest =
        Player::new(NetworkClient::join(host.client.local_addr().unwrap(), "Guest").unwrap());
    wait(|| {
        host.poll();
        guest.poll();
        guest.tick() >= 3
    });
    let first = guest.tick() + 5;
    guest
        .client
        .submit_predicted(guest.predictor.as_mut().unwrap(), input(1, first))
        .unwrap();
    wait(|| {
        host.poll();
        guest.poll();
        guest.tick() > first + 2
    });
    let second = guest.tick() + 6;
    guest
        .client
        .submit_predicted(guest.predictor.as_mut().unwrap(), input(1, second))
        .unwrap();
    wait(|| {
        host.poll();
        guest.poll();
        guest.tick().min(host.tick()) >= second
    });
    let shots: Vec<_> = host
        .frames
        .iter()
        .filter(|frame| frame.inputs[1].inputs.shoot)
        .map(|frame| frame.tick)
        .collect();
    assert_eq!(shots, [first, second]);
    assert_eq!(
        guest.frames[..second as usize],
        host.frames[..second as usize]
    );
}

#[test]
fn held_controls_cover_input_lead_increases_and_stale_checkpoints_are_ignored() {
    let mut owner =
        Player::new(NetworkClient::host(local(), "Host", MatchConfig::default()).unwrap());
    let mut proxy = PacketProxy::new(owner.client.local_addr().unwrap());
    let mut guest = Player::new(NetworkClient::join(proxy.addr(), "Guest").unwrap());
    let mut delayed = Vec::new();
    wait(|| {
        owner.poll();
        proxy.forward(|packet| {
            if matches!(
                packet,
                Packet::Direct {
                    message: Message::SnapshotChunk { .. },
                    ..
                }
            ) {
                delayed.push(packet.clone());
            }
            true
        });
        guest.poll();
        owner.tick().min(guest.tick()) > 1
    });
    let started = guest.tick();
    assert!(!delayed.is_empty());
    for mut packet in delayed {
        if let Packet::Direct {
            message: Message::SnapshotChunk { id, .. },
            ..
        } = &mut packet
        {
            *id += 1;
        }
        send(&proxy.socket, proxy.other.unwrap(), &packet).unwrap();
    }
    guest.poll();
    assert!(guest.tick() >= started);
    assert_eq!(guest.syncs, 0);
    let first = guest.tick() + 8;
    let last = first + 18;
    let controls = |tick, shoot, next_weapon| InputFrame {
        player: 1,
        tick,
        inputs: FrameInputs {
            left: true,
            shoot,
            next_weapon,
            ..Default::default()
        },
    };
    for frame in [
        controls(first, true, false),
        controls(last, true, false),
        controls(last + 1, false, true),
    ] {
        guest
            .client
            .submit_predicted(guest.predictor.as_mut().unwrap(), frame)
            .unwrap();
        proxy.forward(|_| true);
        owner.poll();
    }
    assert_eq!(guest.client.next_input_tick(first, 1), Some(last + 2));
    wait(|| {
        owner.poll();
        proxy.forward(|_| true);
        guest.poll();
        guest.tick().min(owner.tick()) >= last + 2
    });
    let frames = &owner.frames[(first - 1) as usize..(last + 2) as usize];
    assert!(frames[..19]
        .iter()
        .all(|frame| frame.inputs[1].inputs.shoot && frame.inputs[1].inputs.left));
    assert_eq!(
        frames
            .iter()
            .filter(|frame| frame.inputs[1].inputs.next_weapon)
            .count(),
        1
    );
    assert!(!frames[19].inputs[1].inputs.shoot);
    assert_eq!(
        &guest.frames[(first - 1) as usize..(last + 2) as usize],
        frames
    );
}

struct BrowserTunnel {
    local: UdpSocket,
    client: Option<SocketAddr>,
    websocket: tungstenite::WebSocket<std::net::TcpStream>,
    uploads: usize,
}

impl BrowserTunnel {
    fn new(gateway: &mut WebSocketGateway) -> Self {
        let local = UdpSocket::bind(local()).unwrap();
        local.set_nonblocking(true).unwrap();
        let addr = gateway.local_addr().unwrap();
        let handshake = thread::spawn(move || {
            let stream = std::net::TcpStream::connect(addr).unwrap();
            stream.set_nodelay(true).unwrap();
            tungstenite::client(format!("ws://{addr}"), stream)
                .unwrap()
                .0
        });
        wait(|| {
            gateway.poll().unwrap();
            handshake.is_finished()
        });
        let mut websocket = handshake.join().unwrap();
        websocket.get_mut().set_nonblocking(true).unwrap();
        Self {
            local,
            client: None,
            websocket,
            uploads: 0,
        }
    }

    fn poll(&mut self) {
        use tungstenite::{Error, Message};
        let mut bytes = [0; DATAGRAM_LIMIT + 1];
        while let Some((n, client)) = receive(&self.local, &mut bytes).unwrap() {
            self.client = Some(client);
            if matches!(Packet::decode(&bytes[..n]), Some(Packet::Upload { .. })) {
                self.uploads += 1;
            }
            self.websocket
                .send(Message::Binary(bytes[..n].to_vec()))
                .unwrap();
        }
        loop {
            match self.websocket.read() {
                Ok(Message::Binary(bytes)) => {
                    self.local.send_to(&bytes, self.client.unwrap()).unwrap();
                }
                Ok(_) => {}
                Err(Error::Io(e)) if e.kind() == std::io::ErrorKind::WouldBlock => break,
                Err(error) => panic!("WebSocket read failed: {error}"),
            }
        }
    }
}

#[test]
fn browser_creates_community_match_on_broker_and_native_guests_join_over_udp() {
    let recordings = RecordingDir::new();
    let mut broker = Broker::bind(local()).unwrap();
    broker.record_hosted_matches(bulanci_server::Recordings::open(&recordings.0).unwrap());
    broker.set_hosted_limit(1).unwrap();
    let addr = broker.local_addr().unwrap();
    let mut gateway = WebSocketGateway::bind(local(), addr).unwrap();
    let mut tunnel = BrowserTunnel::new(&mut gateway);
    let source = community_level("Community");
    let mut config = MatchConfig::for_source(&source).unwrap();
    config.capacity = 4;
    config.rules.limit = 2;
    config.seed = 9234;
    let locals = [
        LocalPlayer::new("One"),
        LocalPlayer {
            name: "Two".into(),
            color: 0,
        },
    ];
    let mut owner = Player::new(
        NetworkClient::hosted_room(
            tunnel.local.local_addr().unwrap(),
            "online",
            &locals,
            config.clone(),
            source.clone(),
        )
        .unwrap(),
    );
    wait(|| {
        gateway.poll().unwrap();
        tunnel.poll();
        broker.poll().unwrap();
        owner.poll();
        owner.client.local_slots() == [0, 1]
    });
    assert!(tunnel.uploads > 1);
    assert_eq!(owner.client.roster()[1].color, 0);
    assert_eq!(broker.hosted_count(), 1);
    let mut extra = Player::new(
        NetworkClient::hosted_room(addr, "extra", &locals, config.clone(), source.clone()).unwrap(),
    );
    wait(|| {
        tunnel.poll();
        broker.poll().unwrap();
        owner.poll();
        extra.poll();
        extra.closed.is_some()
    });
    assert!(extra.closed.unwrap().contains("No hosted rooms"));
    let mut guest = Player::new(
        NetworkClient::broker_join_local(
            addr,
            "online",
            &[LocalPlayer::new("Three"), LocalPlayer::new("Four")],
        )
        .unwrap(),
    );
    guest.client.require_source(&source).unwrap();
    let mut shot_tick = None;
    wait(|| {
        gateway.poll().unwrap();
        tunnel.poll();
        broker.poll().unwrap();
        owner.poll();
        guest.poll();
        if shot_tick.is_none() && owner.tick().min(guest.tick()) >= 7 {
            let tick = owner.tick().max(guest.tick()) + 8;
            owner.client.submit(input(1, tick)).unwrap();
            guest.client.submit(input(2, tick)).unwrap();
            shot_tick = Some(tick);
        }
        shot_tick.is_some_and(|tick| owner.tick().min(guest.tick()) >= tick)
    });
    assert_eq!(guest.client.local_slots(), [2, 3]);
    assert_eq!(guest.client.route(), Some(Route::Relay));
    assert_eq!(guest.initial, owner.initial);
    let through = shot_tick.unwrap() as usize;
    assert_eq!(guest.frames[..through], owner.frames[..through]);
    let shot = &guest.frames[through - 1];
    assert_eq!(shot.tick as usize, through);
    assert!(shot.inputs[1].inputs.shoot && shot.inputs[2].inputs.shoot);
    assert_eq!(guest.client.config().unwrap().seed, config.seed);
    assert_eq!(guest.client.config().unwrap().rules.limit, 2);
    tunnel.websocket.close(None).unwrap();
    let before = guest.tick();
    wait(|| {
        gateway.poll().unwrap();
        broker.poll().unwrap();
        guest.poll();
        guest.tick() >= before + 10
    });
    tunnel.websocket = BrowserTunnel::new(&mut gateway).websocket;
    owner.client.reconnect().unwrap();
    wait(|| {
        gateway.poll().unwrap();
        tunnel.poll();
        broker.poll().unwrap();
        guest.poll();
        owner.poll();
        owner.tick() >= before + 15
    });
    assert_eq!(owner.client.local_slots(), [0, 1]);
    assert_eq!(owner.client.roster().len(), 4);
    assert_eq!(
        owner.frames[..(before + 15) as usize],
        guest.frames[..(before + 15) as usize]
    );
    wait(|| {
        gateway.poll().unwrap();
        tunnel.poll();
        broker.poll().unwrap();
        guest.poll();
        owner.poll();
        guest.phase() == Phase::Ended && owner.phase() == Phase::Ended
    });
    let first = owner.finish_round();
    assert_eq!(guest.finish_round(), first);
    owner.client.rematch().unwrap();
    wait(|| {
        gateway.poll().unwrap();
        tunnel.poll();
        broker.poll().unwrap();
        guest.poll();
        owner.poll();
        guest.client.rematch_status() == Some((2, 4))
    });
    guest.client.rematch().unwrap();
    wait(|| {
        gateway.poll().unwrap();
        tunnel.poll();
        broker.poll().unwrap();
        guest.poll();
        owner.poll();
        guest.tick().min(owner.tick()) >= 5
    });
    assert_eq!(owner.client.local_slots(), [0, 1]);
    assert_eq!(guest.client.local_slots(), [2, 3]);
    assert_eq!(guest.frames[..5], owner.frames[..5]);
    assert_eq!(owner.initial.as_ref().unwrap(), &first.initial);
    assert_eq!(guest.initial, owner.initial);
    assert_eq!(guest.client.route(), Some(Route::Relay));
    assert_eq!(broker.hosted_count(), 1);
    let before_close = guest.frames[..5].to_vec();
    drop(tunnel);
    wait(|| {
        gateway.poll().unwrap();
        broker.poll().unwrap();
        guest.poll();
        guest.closed.is_some() && broker.room_count() == 0 && broker.hosted_count() == 0
    });
    assert!(guest.closed.unwrap().contains("Host left"));
    drop(broker);
    let files = recordings.files();
    assert_eq!(files.len(), 2);
    assert_eq!(std::fs::read(&files[0]).unwrap(), first.encode().unwrap());
    let interrupted = Replay::load(&files[1]).unwrap();
    assert_eq!(interrupted.initial, first.initial);
    assert_eq!(recorded_frames(&interrupted)[..5], before_close);
    assert_eq!(interrupted.verify().unwrap().tick, interrupted.last_tick());
}

#[test]
fn a_rebound_managed_owner_can_close_a_split_rematch_when_unregister_is_lost() {
    let mut broker = Broker::bind(local()).unwrap();
    let addr = broker.local_addr().unwrap();
    let mut former = PacketProxy::new(addr);
    let mut gateway = PacketProxy::new(former.addr());
    let source = LevelSource::stock(bulanci_core::levels::STOCK_LEVELS[0]).unwrap();
    let mut config = MatchConfig::for_source(&source).unwrap();
    config.capacity = 4;
    let mut owner = Player::new(
        NetworkClient::hosted_room(
            gateway.addr(),
            "returning",
            &["One", "Two"].map(LocalPlayer::new),
            config,
            source,
        )
        .unwrap(),
    );
    let mut ticket = None;
    wait(|| {
        gateway.forward(|_| true);
        former.forward(|packet| {
            if let Packet::Offer { ticket: id, .. } = packet {
                ticket = Some(*id);
            }
            true
        });
        broker.poll().unwrap();
        owner.poll();
        owner.client.local_slots() == [0, 1]
    });
    let mut guest = Player::new(
        NetworkClient::broker_join_local(
            addr,
            "returning",
            &["Three", "Four"].map(LocalPlayer::new),
        )
        .unwrap(),
    );
    wait(|| {
        gateway.forward(|_| true);
        former.forward(|_| true);
        broker.poll().unwrap();
        owner.poll();
        guest.poll();
        if owner.tick().min(guest.tick()) >= 2 {
            owner.client.end_round().unwrap();
        }
        owner.phase() == Phase::Ended && guest.phase() == Phase::Ended
    });
    assert_eq!(owner.finish_round(), guest.finish_round());
    let former_owner = |message| Packet::Relay {
        ticket: ticket.unwrap(),
        round: 0,
        message,
    };
    send(&former.socket, addr, &former_owner(Message::Detached)).unwrap();
    broker.poll().unwrap();
    assert_eq!(broker.hosted_count(), 1);
    gateway.forward(|_| true);
    gateway.service = addr;
    owner.client.reconnect().unwrap();
    owner.client.rematch().unwrap();
    guest.client.rematch().unwrap();
    wait(|| {
        gateway.forward(|_| true);
        broker.poll().unwrap();
        owner.poll();
        guest.poll();
        owner.tick().min(guest.tick()) >= 3
    });
    assert_eq!(owner.client.local_slots(), [0, 1]);
    assert_eq!(guest.client.local_slots(), [2, 3]);
    assert_eq!(owner.frames[..3], guest.frames[..3]);
    send(&former.socket, addr, &former_owner(Message::Leave)).unwrap();
    broker.poll().unwrap();
    assert_eq!(broker.hosted_count(), 1);
    owner.client.disconnect();
    let mut lost = false;
    wait(|| {
        gateway.forward(|packet| {
            if matches!(packet, Packet::Unregister { .. }) {
                lost = true;
                return false;
            }
            true
        });
        broker.poll().unwrap();
        guest.poll();
        lost && guest.closed.is_some() && broker.room_count() == 0
    });
    assert_eq!(guest.closed.as_deref(), Some("Host left the room"));
}

#[test]
fn disabled_and_wrong_gateways_reject_room_creation() {
    let mut broker = Broker::bind(local()).unwrap();
    broker.set_hosted_limit(0).unwrap();
    let mut server = GameHost::bind(local(), "Dedicated", MatchConfig::default()).unwrap();
    for (addr, reason) in [
        (broker.local_addr().unwrap(), "disabled"),
        (server.local_addr().unwrap(), "broker gateway"),
    ] {
        let source = LevelSource::stock(65855).unwrap();
        let mut creator = Player::new(
            NetworkClient::hosted_room(
                addr,
                "new",
                &[LocalPlayer::new("Creator")],
                MatchConfig::for_source(&source).unwrap(),
                source,
            )
            .unwrap(),
        );
        wait(|| {
            broker.poll().unwrap();
            server.poll().unwrap();
            creator.poll();
            creator.closed.is_some()
        });
        assert!(creator.closed.unwrap().contains(reason));
    }
    assert!(server.roster().is_empty());
    assert_eq!(broker.room_count(), 0);
}

#[test]
fn direct_probes_reject_expired_reordered_and_previous_endpoint_replies() {
    use bulanci_core::transport::{Link, BROKER_PORT, DEFAULT_PORT, KEEPALIVE};

    fn probe(link: &mut Link, time: Instant) -> Message {
        let (_, packet) = link.probe(time).unwrap();
        let Packet::Direct {
            message: Message::Probe(sequence),
            ..
        } = packet
        else {
            unreachable!()
        };
        Message::ProbeAck(sequence)
    }

    let start = Instant::now();
    let peer = SocketAddr::from((Ipv4Addr::LOCALHOST, DEFAULT_PORT));
    let broker = SocketAddr::from((Ipv4Addr::LOCALHOST, BROKER_PORT));
    let mut link = Link::new(random_token().unwrap(), Some(peer), Some(broker), start);
    let first = probe(&mut link, start);
    let fallback = start + Duration::from_secs(2);
    link.observe(fallback, &first, false);
    assert_eq!(link.route(fallback), Route::Relay);
    assert_eq!(link.last_seen, start);
    let slow = probe(&mut link, fallback);
    let newer = probe(&mut link, fallback + KEEPALIVE);
    let reply = fallback + KEEPALIVE * 2;
    link.observe(reply, &slow, false);
    assert_eq!(link.route(reply), Route::Direct);
    link.observe(reply + Duration::from_millis(1), &newer, false);
    let last_seen = link.last_seen;
    let pending = probe(&mut link, reply + KEEPALIVE * 2);
    let outage = reply + KEEPALIVE * 4;
    link.observe(outage, &pending, false);
    link.observe(outage, &newer, false);
    assert_eq!(link.route(outage), Route::Relay);
    assert_eq!(link.last_seen, last_seen);
    let old = probe(&mut link, outage);
    link.update_peer(Some(SocketAddr::from((
        Ipv4Addr::LOCALHOST,
        BROKER_PORT + 1,
    ))));
    let fresh = probe(&mut link, outage);
    link.observe(outage, &old, false);
    link.observe(outage, &fresh, true);
    assert_eq!(link.packet(outage, Message::Join).0, broker);
    link.observe(outage, &fresh, false);
    assert_eq!(link.route(outage), Route::Direct);
    let older = probe(&mut link, outage + KEEPALIVE);
    let latest = outage + KEEPALIVE * 2;
    let newer = probe(&mut link, latest);
    link.observe(latest, &newer, false);
    link.observe(latest + Duration::from_millis(1), &older, false);
    assert_eq!(link.last_seen, latest);
}

#[test]
fn late_lease_packets_cannot_redirect_a_reconnected_relay_match() {
    let mut broker = Broker::bind(local()).unwrap();
    broker.set_relay_only(true);
    let addr = broker.local_addr().unwrap();
    let mut hosting = PacketProxy::new(addr);
    let mut first = PacketProxy::new(addr);
    let mut second = PacketProxy::new(addr);
    let mut route = PacketProxy::new(first.addr());
    let mut host = Player::new(
        NetworkClient::broker_host(hosting.addr(), "lease", "Host", MatchConfig::default())
            .unwrap(),
    );
    let mut guest =
        Player::new(NetworkClient::broker_join(route.addr(), "lease", "Guest").unwrap());
    let mut registration = None;
    wait(|| {
        hosting.forward(|packet| {
            if matches!(packet, Packet::Register { .. }) {
                registration = Some(packet.clone());
            }
            true
        });
        route.forward(|_| true);
        first.forward(|_| true);
        broker.poll().unwrap();
        host.poll();
        guest.poll();
        guest.tick() >= 3
    });
    guest.client.reconnect().unwrap();
    let mut refresh = None;
    wait(|| {
        route.forward(|_| true);
        first.forward(|packet| {
            if matches!(packet, Packet::Refresh { .. }) {
                refresh = Some(packet.clone());
            }
            false
        });
        refresh.is_some()
    });
    route.service = second.addr();
    guest.client.reconnect().unwrap();
    let resumed = guest.tick() + 3;
    let mut pump = |broker: &mut Broker, host: &mut Player, guest: &mut Player| {
        hosting.forward(|_| true);
        route.forward(|_| true);
        second.forward(|_| true);
        broker.poll().unwrap();
        host.poll();
        guest.poll();
    };
    wait(|| {
        pump(&mut broker, &mut host, &mut guest);
        guest.tick() >= resumed
    });
    let old_host = UdpSocket::bind(local()).unwrap();
    send(&old_host, addr, &registration.unwrap()).unwrap();
    send(&first.socket, addr, &refresh.unwrap()).unwrap();
    broker.poll().unwrap();
    let tick = guest.tick() + 12;
    guest.client.submit(input(1, tick)).unwrap();
    wait(|| {
        pump(&mut broker, &mut host, &mut guest);
        host.tick() >= tick && guest.tick() >= tick
    });
    assert_eq!(host.frames[tick as usize - 1].inputs[1], input(1, tick));
    assert_eq!(
        host.frames[tick as usize - 1],
        guest.frames[tick as usize - 1]
    );
}

#[test]
fn a_roaming_host_keeps_the_first_split_taps_through_relay_and_recovers_direct_play() {
    let mut broker = Broker::bind(local()).unwrap();
    let addr = broker.local_addr().unwrap();
    let mut hosting = PacketProxy::new(addr);
    let mut moved = PacketProxy::new(addr);
    let mut joining = PacketProxy::new(addr);
    let first = UdpSocket::bind(local()).unwrap();
    let second = UdpSocket::bind(local()).unwrap();
    for path in [&first, &second] {
        path.set_nonblocking(true).unwrap();
    }
    let initial = first.local_addr().unwrap();
    let rebound = second.local_addr().unwrap();
    let mut host = Player::new(
        NetworkClient::broker_host(
            hosting.addr(),
            "roam",
            "Host",
            MatchConfig {
                capacity: 3,
                ..Default::default()
            },
        )
        .unwrap(),
    );
    let mut guest = Player::new(
        NetworkClient::broker_join_local(
            joining.addr(),
            "roam",
            &[LocalPlayer::new("One"), LocalPlayer::new("Two")],
        )
        .unwrap(),
    );
    let mut registration = None;
    let mut shot = None;
    let mut relayed = [false; 2];
    wait(|| {
        hosting.forward(|packet| {
            match packet {
                Packet::Register { .. } => registration = Some(packet.clone()),
                Packet::Offer { peer, .. } => *peer = Some(initial),
                _ => {}
            }
            true
        });
        moved.forward(|_| true);
        broker.poll().unwrap();
        joining.forward(|packet| {
            match packet {
                Packet::Offer { peer, .. } => {
                    *peer = Some(if *peer == Some(moved.addr()) {
                        rebound
                    } else {
                        initial
                    });
                }
                Packet::Relay {
                    message: Message::Inputs(inputs),
                    ..
                } => {
                    for frame in inputs {
                        if Some(frame.tick) == shot && frame.inputs.shoot {
                            relayed[frame.player as usize - 1] = true;
                        }
                    }
                }
                _ => {}
            }
            true
        });
        let current = if shot.is_some() { &second } else { &first };
        let mut bytes = [0; DATAGRAM_LIMIT + 1];
        for path in [&first, &second] {
            while let Some((n, source)) = receive(path, &mut bytes).unwrap() {
                if Some(source) == hosting.other {
                    current
                        .send_to(&bytes[..n], joining.other.unwrap())
                        .unwrap();
                } else if path.local_addr().unwrap() == current.local_addr().unwrap() {
                    assert_eq!(Some(source), joining.other);
                    first.send_to(&bytes[..n], hosting.other.unwrap()).unwrap();
                }
            }
        }
        host.poll();
        guest.poll();
        assert!(host.closed.is_none() && guest.closed.is_none());
        if shot.is_none() && guest.tick() >= 5 && guest.client.route() == Some(Route::Direct) {
            let mut register = registration.take().unwrap();
            let Packet::Register { sequence, .. } = &mut register else {
                unreachable!()
            };
            *sequence += 1;
            moved.other = Some(hosting.addr());
            hosting.service = moved.addr();
            send(&moved.socket, addr, &register).unwrap();
            let tick = host.tick().max(guest.tick()) + 12;
            shot = Some(tick);
            for seat in [1, 2] {
                guest.client.submit(input(seat, tick)).unwrap();
            }
        }
        shot.is_some_and(|tick| host.tick().min(guest.tick()) >= tick)
            && guest.client.route() == Some(Route::Direct)
    });
    let tick = shot.unwrap();
    assert_eq!(relayed, [true; 2]);
    assert_eq!(guest.client.local_slots(), [1, 2]);
    for seat in [1, 2] {
        assert_eq!(
            host.frames[tick as usize - 1].inputs[seat as usize],
            input(seat, tick)
        );
    }
    assert_eq!(guest.frames[..tick as usize], host.frames[..tick as usize]);
}

#[test]
fn a_rebound_guest_relays_until_the_new_direct_path_is_confirmed() {
    let mut broker = Broker::bind(local()).unwrap();
    let addr = broker.local_addr().unwrap();
    let mut config = MatchConfig {
        capacity: 3,
        ..Default::default()
    };
    config.rules.limit = 2;
    let mut host = Player::new(NetworkClient::broker_host(addr, "switch", "Host", config).unwrap());
    let mut guest = Player::new(
        NetworkClient::broker_join_local(
            addr,
            "switch",
            &[LocalPlayer::new("One"), LocalPlayer::new("Two")],
        )
        .unwrap(),
    );
    wait(|| {
        broker.poll().unwrap();
        host.poll();
        guest.poll();
        guest.tick() >= 3 && guest.client.route() == Some(Route::Direct)
    });
    let relayed = broker.relayed_packets();
    guest.client.reconnect().unwrap();
    assert_eq!(guest.client.route(), Some(Route::Relay));
    let tick = guest.tick() + 12;
    for seat in [1, 2] {
        guest.client.submit(input(seat, tick)).unwrap();
    }
    wait(|| {
        broker.poll().unwrap();
        host.poll();
        guest.poll();
        host.phase() == Phase::Ended && guest.phase() == Phase::Ended
    });
    assert!(broker.relayed_packets() > relayed);
    assert_eq!(guest.client.route(), Some(Route::Direct));
    assert_eq!(guest.client.local_slots(), [1, 2]);
    for seat in [1, 2] {
        assert_eq!(
            host.frames[tick as usize - 1].inputs[seat as usize],
            input(seat, tick)
        );
    }
    assert_eq!(host.finish_round(), guest.finish_round());
}

#[test]
fn large_transfers_use_the_broker_while_small_packets_keep_playing_directly() {
    use bulanci_core::transport::CHUNK_BYTES;

    let mut broker = Broker::bind(local()).unwrap();
    let mut host_gateway = PacketProxy::new(broker.local_addr().unwrap());
    let mut guest_gateway = PacketProxy::new(broker.local_addr().unwrap());
    let path = UdpSocket::bind(local()).unwrap();
    path.set_nonblocking(true).unwrap();
    let direct = path.local_addr().unwrap();
    let source = community_level("Courtyard");
    let mut host = Player::new(
        NetworkClient::broker_host_source(
            host_gateway.addr(),
            "transfer",
            &[LocalPlayer::new("Host")],
            MatchConfig::for_source(&source).unwrap(),
            source.clone(),
        )
        .unwrap(),
    );
    let mut guest =
        Player::new(NetworkClient::broker_join(guest_gateway.addr(), "transfer", "Guest").unwrap());
    guest.client.require_source(&source).unwrap();
    let mut blocked = [false; 2];
    let mut relayed = [false; 2];
    let mut lost_retry = false;
    let mut shot = None;
    let mut requested = false;
    let mut live_frame = 0;
    wait(|| {
        for gateway in [&mut host_gateway, &mut guest_gateway] {
            gateway.forward(|packet| {
                match packet {
                    Packet::Offer { peer, .. } => *peer = Some(direct),
                    Packet::Relay {
                        message: Message::SnapshotChunk { index, .. },
                        ..
                    } => {
                        relayed[0] = true;
                        if *index == 0 && !lost_retry {
                            lost_retry = true;
                            return false;
                        }
                    }
                    Packet::Relay {
                        message: Message::ReplayChunk { .. },
                        ..
                    } => relayed[1] = true,
                    _ => {}
                }
                true
            });
        }
        broker.poll().unwrap();
        let mut bytes = [0; DATAGRAM_LIMIT + 1];
        while let Some((n, from)) = receive(&path, &mut bytes).unwrap() {
            let Packet::Direct { message, .. } = Packet::decode(&bytes[..n]).unwrap() else {
                panic!("unexpected direct packet");
            };
            match message {
                Message::SnapshotChunk { .. } if n > CHUNK_BYTES => {
                    blocked[0] = true;
                    continue;
                }
                Message::ReplayChunk { .. } if n > CHUNK_BYTES => {
                    blocked[1] = true;
                    continue;
                }
                Message::Frame(frame) => live_frame = frame.tick,
                _ => {}
            }
            let to = if Some(from) == host_gateway.other {
                guest_gateway.other.unwrap()
            } else {
                assert_eq!(Some(from), guest_gateway.other);
                host_gateway.other.unwrap()
            };
            path.send_to(&bytes[..n], to).unwrap();
        }
        host.poll();
        guest.poll();
        assert!(host.closed.is_none() && guest.closed.is_none());
        if shot.is_none() && guest.tick() > 0 {
            assert_eq!(guest.client.route(), Some(Route::Direct));
            let tick = host.tick().max(guest.tick()) + 8;
            guest.client.submit(input(1, tick)).unwrap();
            shot = Some(tick);
        }
        if !requested && shot.is_some_and(|tick| guest.tick() >= tick) {
            guest.client.request_replay().unwrap();
            requested = true;
        }
        !guest.history.is_empty()
    });
    assert_eq!(blocked, [true; 2]);
    assert_eq!(relayed, [true; 2]);
    assert!(lost_retry);
    assert_eq!(guest.client.route(), Some(Route::Direct));
    assert_eq!(guest.initial, host.initial);
    let tick = shot.unwrap();
    assert_eq!(guest.frames[tick as usize - 1].inputs[1], input(1, tick));
    let replay = &guest.history[0];
    assert!(live_frame > replay.last_tick());
    assert_eq!(recorded_frames(replay), host.frames[..replay.len()]);
    assert_eq!(
        replay.verify().unwrap().hash,
        guest.frames[replay.len() - 1].hash
    );
}

#[test]
fn stalled_frame_batches_use_the_relay_while_small_direct_probes_still_work() {
    let mut broker = Broker::bind(local()).unwrap();
    let mut hosting = PacketProxy::new(broker.local_addr().unwrap());
    let mut joining = PacketProxy::new(broker.local_addr().unwrap());
    let path = UdpSocket::bind(local()).unwrap();
    path.set_nonblocking(true).unwrap();
    let direct = path.local_addr().unwrap();
    let mut host = Player::new(
        NetworkClient::broker_host(
            hosting.addr(),
            "batches",
            "Host",
            MatchConfig {
                capacity: 3,
                ..Default::default()
            },
        )
        .unwrap(),
    );
    let mut guest = Player::new(
        NetworkClient::broker_join_local(
            joining.addr(),
            "batches",
            &["One", "Two"].map(LocalPlayer::new),
        )
        .unwrap(),
    );
    let mut stage = 0;
    let mut single = 0;
    let mut blocked = 0;
    let mut probe_ack = false;
    let mut lost_refresh = false;
    let mut relayed = false;
    let mut tap = 0;
    wait(|| {
        for gateway in [&mut hosting, &mut joining] {
            gateway.forward(|packet| {
                match packet {
                    Packet::Offer {
                        peer: Some(peer), ..
                    } => *peer = direct,
                    Packet::Refresh {
                        relay_only: true, ..
                    } if !lost_refresh => {
                        assert_eq!(stage, 1);
                        lost_refresh = true;
                        return false;
                    }
                    Packet::Relay {
                        message: Message::Frames(_),
                        ..
                    } => relayed = true,
                    _ => {}
                }
                true
            });
        }
        broker.poll().unwrap();
        let mut bytes = [0; DATAGRAM_LIMIT + 1];
        while let Some((n, from)) = receive(&path, &mut bytes).unwrap() {
            let to = if Some(from) == hosting.other {
                let Packet::Direct { message, .. } = Packet::decode(&bytes[..n]).unwrap() else {
                    unreachable!();
                };
                if single == 0 && matches!(&message, Message::Frame(frame) if frame.tick >= 3) {
                    single = n;
                    continue;
                }
                if stage == 1 {
                    if n > single {
                        blocked += 1;
                        continue;
                    }
                    probe_ack |= matches!(message, Message::ProbeAck(_));
                }
                joining.other.unwrap()
            } else {
                assert_eq!(Some(from), joining.other);
                hosting.other.unwrap()
            };
            path.send_to(&bytes[..n], to).unwrap();
        }
        host.poll();
        guest.poll();
        assert!(host.closed.is_none() && guest.closed.is_none());
        match stage {
            0 if guest.tick() >= 10 => {
                assert!(single > 0);
                assert_eq!(guest.client.route(), Some(Route::Direct));
                assert_eq!(broker.relayed_packets(), 0);
                stage = 1;
            }
            1 if relayed && guest.tick() + 1 >= host.tick() => {
                assert!(lost_refresh && probe_ack && blocked > 0);
                assert_eq!(guest.client.route(), Some(Route::Relay));
                tap = guest.tick().max(host.tick()) + 12;
                for seat in [1, 2] {
                    guest.client.submit(input(seat, tap)).unwrap();
                }
                stage = 2;
            }
            2 if guest.client.route() == Some(Route::Direct) => stage = 3,
            _ => {}
        }
        stage == 3 && guest.tick().min(host.tick()) >= tap
    });
    assert_eq!(guest.client.local_slots(), [1, 2]);
    assert_eq!(guest.syncs, 0);
    for seat in [1, 2] {
        assert_eq!(
            guest.frames[tap as usize - 1].inputs[seat as usize],
            input(seat, tap)
        );
    }
    let confirmed = host.frames.len().min(guest.frames.len());
    assert_eq!(guest.frames[..confirmed], host.frames[..confirmed]);
}

#[test]
fn active_peers_switch_to_relay_during_a_direct_outage_and_return_without_restarting() {
    let mut broker = Broker::bind(local()).unwrap();
    let mut host_gateway = PacketProxy::new(broker.local_addr().unwrap());
    let mut guest_gateway = PacketProxy::new(broker.local_addr().unwrap());
    let path = UdpSocket::bind(local()).unwrap();
    path.set_nonblocking(true).unwrap();
    let direct = path.local_addr().unwrap();
    let mut host = Player::new(
        NetworkClient::broker_host(
            host_gateway.addr(),
            "switch",
            "Host",
            MatchConfig::default(),
        )
        .unwrap(),
    );
    let mut guest =
        Player::new(NetworkClient::broker_join(guest_gateway.addr(), "switch", "Guest").unwrap());
    let mut stage = 0;
    let mut sent = 0;
    let mut intercepted = 0;
    let mut old_ack = None;
    wait(|| {
        for gateway in [&mut host_gateway, &mut guest_gateway] {
            gateway.forward(|packet| {
                if let Packet::Offer { peer, .. } = packet {
                    *peer = Some(direct);
                }
                true
            });
        }
        broker.poll().unwrap();
        let mut bytes = [0; DATAGRAM_LIMIT + 1];
        while let Some((n, source)) = receive(&path, &mut bytes).unwrap() {
            if matches!(stage, 1 | 2) {
                intercepted += 1;
                continue;
            }
            let to = if Some(source) == host_gateway.other {
                if matches!(
                    Packet::decode(&bytes[..n]),
                    Some(Packet::Direct {
                        message: Message::ProbeAck(_),
                        ..
                    })
                ) {
                    old_ack = Some(bytes[..n].to_vec());
                }
                guest_gateway.other.unwrap()
            } else {
                assert_eq!(Some(source), guest_gateway.other);
                host_gateway.other.unwrap()
            };
            path.send_to(&bytes[..n], to).unwrap();
        }
        host.poll();
        guest.poll();
        match stage {
            0 if guest.tick() >= 6 && guest.client.route() == Some(Route::Direct) => {
                assert_eq!(broker.relayed_packets(), 0);
                stage = 1;
            }
            1 if guest.client.route() == Some(Route::Relay)
                && broker.relayed_packets() > 10
                && guest.tick() + 1 >= host.tick() =>
            {
                path.send_to(old_ack.as_ref().unwrap(), guest_gateway.other.unwrap())
                    .unwrap();
                guest.poll();
                assert_eq!(guest.client.route(), Some(Route::Relay));
                guest.client.send_chat("via relay").unwrap();
                stage = 2;
            }
            2 if host.chats.len() == 1 && guest.chats.len() == 1 => stage = 3,
            3 if guest.client.route() == Some(Route::Direct) => {
                sent = host.tick() + 8;
                guest.client.submit(input(1, sent)).unwrap();
                stage = 4;
            }
            _ => {}
        }
        stage == 4 && guest.tick().min(host.tick()) >= sent
    });
    assert!(intercepted > 60);
    assert_eq!(guest.initial, host.initial);
    assert_eq!(guest.frames[..sent as usize], host.frames[..sent as usize]);
    assert_eq!(guest.frames[sent as usize - 1].inputs[1], input(1, sent));
    assert_eq!(host.chats, [(1, "via relay".to_owned())]);
    assert_eq!(guest.chats, host.chats);
}

#[test]
fn a_canceled_admission_cannot_claim_a_seat_with_a_delayed_accept_on_lan_or_relay() {
    for relayed in [false, true] {
        let mut server = GameHost::bind(local(), "Arena", MatchConfig::default()).unwrap();
        let addr = server.local_addr().unwrap();
        let mut broker = Broker::bind(local()).unwrap();
        let relay = broker.local_addr().unwrap();
        let mut path = PacketProxy::new(if relayed { relay } else { addr });
        if relayed {
            broker.set_relay_only(true);
            server.register(path.addr(), "cancel").unwrap();
        }
        let mut owner = Player::new(NetworkClient::join(addr, "Owner").unwrap());
        wait(|| {
            path.forward(|_| true);
            broker.poll().unwrap();
            server.poll().unwrap();
            owner.poll();
            owner.client.local_slots() == [0]
        });
        let guest_addr = path.addr();
        let join = |name| {
            Player::new(if relayed {
                NetworkClient::broker_join(relay, "cancel", name).unwrap()
            } else {
                NetworkClient::join(guest_addr, name).unwrap()
            })
        };
        let mut guest = join("Canceled");
        let mut accept = None;
        let mut left = false;
        let mut reorder = |cancel: bool| {
            if cancel {
                guest.client.disconnect();
            }
            wait(|| {
                broker.poll().unwrap();
                path.forward(|packet| {
                    if let Packet::Direct { message, .. } | Packet::Relay { message, .. } = packet {
                        match message {
                            Message::Accept { .. } => {
                                accept = Some(packet.clone());
                                return false;
                            }
                            Message::Leave => left = true,
                            _ => {}
                        }
                    }
                    true
                });
                server.poll().unwrap();
                owner.poll();
                guest.poll();
                if cancel {
                    left
                } else {
                    accept.is_some()
                }
            });
        };
        reorder(false);
        reorder(true);
        send(&path.socket, addr, &accept.unwrap()).unwrap();
        server.poll().unwrap();
        assert!(server.authority().is_none());
        assert_eq!(server.roster().len(), 1);
        let mut replacement = join("Replacement");
        wait(|| {
            path.forward(|_| true);
            broker.poll().unwrap();
            server.poll().unwrap();
            owner.poll();
            replacement.poll();
            owner.tick().min(replacement.tick()) >= 3
        });
        assert_eq!(replacement.client.local_slots(), [1]);
        assert_eq!(owner.client.roster()[1].name, "Replacement");
        assert_eq!(owner.frames[..3], replacement.frames[..3]);
    }
}

#[test]
fn a_lan_port_change_during_admission_replaces_only_the_pending_challenge() {
    let mut server = GameHost::bind(local(), "Arena", MatchConfig::default()).unwrap();
    let addr = server.local_addr().unwrap();
    let mut path = PacketProxy::new(addr);
    let mut guest = Player::new(NetworkClient::join(path.addr(), "Guest").unwrap());
    let old = UdpSocket::bind(local()).unwrap();
    old.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
    let mut join = None;
    wait(|| {
        path.forward(|packet| {
            if matches!(
                packet,
                Packet::Direct {
                    message: Message::Join,
                    ..
                }
            ) {
                join = Some(packet.clone());
            }
            false
        });
        guest.poll();
        join.is_some()
    });
    let join = join.unwrap();
    let Packet::Direct { ticket, .. } = join else {
        unreachable!()
    };
    let receive_challenge = || {
        let mut bytes = [0; DATAGRAM_LIMIT];
        let (n, _) = old.recv_from(&mut bytes).unwrap();
        let Some(Packet::Direct {
            ticket: received,
            message,
            ..
        }) = Packet::decode(&bytes[..n])
        else {
            panic!("expected direct reply");
        };
        assert_eq!(received, ticket);
        message
    };
    send(&old, addr, &join).unwrap();
    server.poll().unwrap();
    let Message::Challenge(stale) = receive_challenge() else {
        panic!("expected initial challenge");
    };
    send(&path.socket, addr, &join).unwrap();
    let mut replacement = None;
    wait(|| {
        server.poll().unwrap();
        path.forward(|packet| {
            if let Packet::Direct {
                message: Message::Challenge(value),
                ..
            } = packet
            {
                replacement = Some(*value);
            }
            true
        });
        replacement.is_some()
    });
    assert_ne!(replacement.unwrap(), stale);
    let direct = |message| Packet::Direct {
        ticket,
        round: 0,
        message,
    };
    let obsolete = direct(Message::Accept {
        challenge: stale,
        instance: None,
        players: vec![LocalPlayer::new("Old")],
        expected: None,
    });
    send(&old, addr, &obsolete).unwrap();
    send(&path.socket, addr, &obsolete).unwrap();
    server.poll().unwrap();
    assert!(server.roster().is_empty());
    wait(|| {
        guest.poll();
        path.forward(|_| true);
        server.poll().unwrap();
        guest.client.local_slots() == [0]
    });
    assert_eq!(server.roster()[0].name, "Guest");
    send(&old, addr, &join).unwrap();
    server.poll().unwrap();
    let Message::ResumeChallenge(challenge) = receive_challenge() else {
        panic!("an active seat must require a resume proof");
    };
    send(
        &old,
        addr,
        &direct(Message::Resume {
            challenge,
            previous: stale,
        }),
    )
    .unwrap();
    let mut second = Player::new(NetworkClient::join(addr, "Second").unwrap());
    let mut shot = None;
    wait(|| {
        path.forward(|_| true);
        server.poll().unwrap();
        guest.poll();
        second.poll();
        if shot.is_none() && guest.tick() > 0 {
            let tick = guest.tick().max(second.tick()) + 8;
            guest.client.submit(input(0, tick)).unwrap();
            shot = Some(tick);
        }
        shot.is_some_and(|tick| guest.tick().min(second.tick()) >= tick)
    });
    let tick = shot.unwrap();
    assert_eq!(guest.frames[tick as usize - 1].inputs[0], input(0, tick));
    assert_eq!(
        guest.frames[..tick as usize],
        second.frames[..tick as usize]
    );
}

#[test]
fn reconnecting_a_split_client_rebinds_its_seats_without_admitting_late_joiners() {
    let mut host = Player::new(
        NetworkClient::host(
            local(),
            "Owner",
            MatchConfig {
                capacity: 3,
                ..Default::default()
            },
        )
        .unwrap(),
    );
    let addr = host.client.local_addr().unwrap();
    let mut guest = Player::new(
        NetworkClient::join_local(addr, &[LocalPlayer::new("One"), LocalPlayer::new("Two")])
            .unwrap(),
    );
    wait(|| {
        host.poll();
        guest.poll();
        guest.tick().min(host.tick()) >= 2
    });
    let old = guest.client.local_addr().unwrap();
    let roster = guest.client.roster().to_owned();
    guest.client.set_paused(true).unwrap();
    wait(|| {
        host.poll();
        guest.poll();
        host.phase() == Phase::Paused
    });
    let gap = host.tick() + 15;
    wait(|| {
        host.poll();
        host.tick() >= gap
    });
    guest.client.reconnect().unwrap();
    assert_ne!(guest.client.local_addr().unwrap(), old);
    wait(|| {
        host.poll();
        guest.poll();
        guest.tick() >= gap
    });
    assert_eq!(guest.client.roster(), roster);
    assert_eq!(guest.client.local_slots(), [1, 2]);
    assert_eq!(guest.predictor.as_ref().unwrap().pause_mask(), 0b110);
    guest.client.set_paused(false).unwrap();
    let tick = host.tick() + 8;
    guest.client.submit(input(2, tick)).unwrap();
    wait(|| {
        host.poll();
        guest.poll();
        host.tick().min(guest.tick()) >= tick
    });
    assert_eq!(host.frames[..tick as usize], guest.frames[..tick as usize]);
    assert!(matches!(host.phase(), Phase::Playing));
    assert_eq!(host.frames[tick as usize - 1].inputs[2], input(2, tick));
}

#[test]
fn a_tap_survives_a_lost_datagram_and_a_sender_stall_past_its_deadline() {
    let mut host =
        Player::new(NetworkClient::host(local(), "Host", MatchConfig::default()).unwrap());
    let mut proxy = PacketProxy::new(host.client.local_addr().unwrap());
    let mut guest = Player::new(NetworkClient::join(proxy.addr(), "Guest").unwrap());
    wait(|| {
        host.poll();
        proxy.forward(|_| true);
        guest.poll();
        guest.tick() >= 3
    });
    for next_weapon in [false, true] {
        let tick = guest.tick() + 3;
        let tap = InputFrame {
            tick,
            player: 1,
            inputs: FrameInputs {
                shoot: !next_weapon,
                next_weapon,
                ..Default::default()
            },
        };
        guest
            .client
            .submit_predicted(guest.predictor.as_mut().unwrap(), tap.clone())
            .unwrap();
        let mut dropped = false;
        wait(|| {
            proxy.forward(|packet| {
                !matches!(
                    packet,
                    Packet::Direct {
                        message: Message::Inputs(_),
                        ..
                    }
                ) || std::mem::replace(&mut dropped, true)
            });
            host.poll();
            host.tick() > tick
        });
        assert!(dropped);
        assert_eq!(host.frames[tick as usize - 1].inputs[1], tap);
        wait(|| {
            proxy.forward(|_| true);
            guest.poll();
            guest.tick() == host.tick()
        });
        assert_eq!(guest.frames, host.frames);
    }
}

#[test]
fn the_first_tap_after_lan_rebinding_survives_a_gap_in_the_frames() {
    let mut config = MatchConfig::default();
    config.rules.limit = 4;
    let mut host = Player::new(NetworkClient::host(local(), "Host", config.clone()).unwrap());
    let mut guest =
        Player::new(NetworkClient::join(host.client.local_addr().unwrap(), "Guest").unwrap());
    wait(|| {
        host.poll();
        guest.poll();
        guest.tick() >= 3
    });
    let before = guest.tick();
    let addr = guest.client.local_addr().unwrap();
    let resume = before + 144;
    wait(|| {
        host.poll();
        host.tick() >= resume
    });
    guest.client.reconnect().unwrap();
    assert_ne!(guest.client.local_addr().unwrap(), addr);
    let mut tap = None;
    let mut observed_partial_gap = false;
    wait(|| {
        host.poll();
        guest.poll();
        if guest.tick() > before && guest.tick() < resume {
            observed_partial_gap = true;
        }
        let peer = guest.predictor.as_mut().unwrap();
        if tap.is_none() && peer.confirmed_tick() > before {
            if let Some(tick) = guest
                .client
                .next_input_tick(peer.tick(), config.input_delay)
            {
                let frame = InputFrame {
                    tick,
                    player: 1,
                    inputs: FrameInputs {
                        shoot: true,
                        ..Default::default()
                    },
                };
                guest.client.submit_predicted(peer, frame).unwrap();
                peer.advance_to(tick).unwrap();
                tap = Some(tick);
            }
        }
        host.phase() == Phase::Ended && guest.phase() == Phase::Ended
    });
    assert!(observed_partial_gap);
    let shots: Vec<_> = host
        .frames
        .iter()
        .filter(|frame| frame.inputs[1].inputs.shoot)
        .map(|frame| frame.tick)
        .collect();
    assert_eq!(shots, [tap.unwrap()]);
    assert_eq!(host.finish_round(), guest.finish_round());
}

#[test]
fn queued_frames_from_before_a_render_stall_do_not_spend_the_next_tap() {
    let mut host =
        Player::new(NetworkClient::host(local(), "Host", MatchConfig::default()).unwrap());
    let mut proxy = PacketProxy::new(host.client.local_addr().unwrap());
    let mut guest = Player::new(NetworkClient::join(proxy.addr(), "Guest").unwrap());
    wait(|| {
        host.poll();
        proxy.forward(|_| true);
        guest.poll();
        guest.tick() >= 3
    });
    let before = guest.tick();
    let mut queued = 0;
    let mut delayed = None;
    wait(|| {
        host.poll();
        proxy.forward(|packet| {
            if queued < 2
                && matches!(
                    packet,
                    Packet::Direct {
                        message: Message::Frame(_),
                        ..
                    }
                )
            {
                queued += 1;
                delayed = Some(packet.clone());
                true
            } else {
                false
            }
        });
        host.tick() >= before + 75
    });
    guest.poll();
    assert_eq!(guest.tick(), before + 2);
    let peer = guest.predictor.as_ref().unwrap();
    assert!(guest
        .client
        .next_input_tick(peer.tick(), peer.config().input_delay)
        .is_none());
    send(&proxy.socket, proxy.other.unwrap(), &delayed.unwrap()).unwrap();
    guest.poll();
    let peer = guest.predictor.as_ref().unwrap();
    assert!(guest
        .client
        .next_input_tick(peer.tick(), peer.config().input_delay)
        .is_none());
    wait(|| {
        host.poll();
        proxy.forward(|_| true);
        guest.poll();
        guest.tick() + 1 >= host.tick()
    });
    let peer = guest.predictor.as_ref().unwrap();
    assert!(
        guest
            .client
            .next_input_tick(peer.tick(), peer.config().input_delay)
            .unwrap()
            > host.tick()
    );
}

#[test]
fn a_stalled_rendering_host_does_not_inflate_relay_latency_on_resume() {
    let mut broker = Broker::bind(local()).unwrap();
    broker.set_relay_only(true);
    let addr = broker.local_addr().unwrap();
    let mut host = Player::new(
        NetworkClient::broker_host(addr, "pause", "Host", MatchConfig::default()).unwrap(),
    );
    broker.poll().unwrap();
    let mut guest = Player::new(NetworkClient::broker_join(addr, "pause", "Guest").unwrap());
    wait(|| {
        broker.poll().unwrap();
        host.poll();
        guest.poll();
        guest.tick() >= 4
    });
    let before = guest.tick();
    let pause = Instant::now();
    wait(|| {
        broker.poll().unwrap();
        guest.poll();
        pause.elapsed() >= Duration::from_millis(1700)
    });
    wait(|| {
        broker.poll().unwrap();
        host.poll();
        guest.poll();
        guest.tick() > before
    });
    let stats = guest.client.stats().unwrap();
    assert_eq!(stats.route, Route::Relay);
    assert!(
        u64::from(stats.input_delay) < bulanci_core::lockstep::MAX_PREDICTION,
        "{stats:?}"
    );
    let peer = guest.predictor.as_mut().unwrap();
    let tick = guest
        .client
        .next_input_tick(peer.tick(), peer.config().input_delay)
        .unwrap();
    let action = input(1, tick);
    guest.client.submit_predicted(peer, action.clone()).unwrap();
    peer.advance_to(tick).unwrap();
    assert_eq!(peer.tick(), tick);
    wait(|| {
        broker.poll().unwrap();
        host.poll();
        guest.poll();
        host.tick().min(guest.tick()) >= tick
    });
    assert_eq!(host.frames[tick as usize - 1].inputs[1], action);
    assert_eq!(host.frames[..tick as usize], guest.frames[..tick as usize]);
}

#[test]
fn history_retries_keep_the_clients_prefix_and_only_transfer_new_commands() {
    use bulanci_core::engine::TICK_RATE;
    use bulanci_core::replay::{REPLAY_MAGIC, REPLAY_TAIL_MAGIC};
    let mut host =
        Player::new(NetworkClient::host(local(), "Host", MatchConfig::default()).unwrap());
    let mut proxy = PacketProxy::new(host.client.local_addr().unwrap());
    let mut guest = Player::new(NetworkClient::join(proxy.addr(), "Guest").unwrap());
    wait(|| {
        host.poll();
        proxy.forward(|_| true);
        guest.poll();
        guest.tick() >= 2 * TICK_RATE
    });
    let mut prefix = Replay::new(guest.initial.clone().unwrap());
    prefix
        .record_confirmed(guest.predictor.as_ref().unwrap())
        .unwrap();
    let cursor = prefix.cursor();
    let mut original = Some(prefix);
    guest.client.request_history(&mut original).unwrap();
    assert!(original.is_none());
    let mut lost = [false; 3];
    let mut transfer = std::collections::BTreeMap::new();
    wait(|| {
        host.poll();
        proxy.forward(|packet| {
            let Packet::Direct { message, .. } = packet else {
                return true;
            };
            let index = match message {
                Message::RequestReplaySince { through, hash } => {
                    assert_eq!((*through, *hash), cursor);
                    0
                }
                Message::RequestReplay => panic!("a retry lost the confirmed tick"),
                Message::ReplayChunk { index, data, .. } => {
                    transfer.insert(*index, data.clone());
                    if *index != 0 {
                        return true;
                    }
                    1
                }
                Message::ChunkAck { index: 1, .. } => 2,
                _ => return true,
            };
            std::mem::replace(&mut lost[index], true)
        });
        guest.poll();
        !guest.history.is_empty()
    });
    assert_eq!(lost, [true; 3]);
    let tape = guest.history.pop().unwrap();
    let bytes: Vec<_> = transfer.into_values().flatten().collect();
    assert!(bytes.starts_with(REPLAY_TAIL_MAGIC));
    assert_eq!(bytes, tape.encode_since(cursor).unwrap());
    assert!(bytes.len() < tape.encode().unwrap().len());
    assert_eq!(recorded_frames(&tape), host.frames[..tape.len()]);
    assert_eq!(tape.verify().unwrap().hash, tape.cursor().1);
    let mut stale = tape;
    stale.frames.last_mut().unwrap().hash[0] ^= 1;
    guest.client.request_history(&mut Some(stale)).unwrap();
    let mut full = false;
    wait(|| {
        host.poll();
        proxy.forward(|packet| {
            if let Packet::Direct {
                message: Message::ReplayChunk { index: 0, data, .. },
                ..
            } = packet
            {
                full |= data.starts_with(REPLAY_MAGIC);
            }
            true
        });
        guest.poll();
        !guest.history.is_empty()
    });
    let replacement = guest.history.pop().unwrap();
    assert!(full);
    assert_eq!(
        recorded_frames(&replacement),
        host.frames[..replacement.len()]
    );
    assert_eq!(replacement.verify().unwrap().hash, replacement.cursor().1);
}

#[test]
fn live_replay_transfer_repairs_a_gap_beyond_snapshot_history() {
    use bulanci_core::lockstep::RECOVERY_TICKS;
    let mut host =
        Player::new(NetworkClient::host(local(), "Host", MatchConfig::default()).unwrap());
    let mut proxy = PacketProxy::new(host.client.local_addr().unwrap());
    let mut guest = Player::new(NetworkClient::join(proxy.addr(), "Guest").unwrap());
    wait(|| {
        host.poll();
        proxy.forward(|_| true);
        guest.poll();
        guest.tick() > 0
    });
    let mut recording = Replay::new(guest.initial.clone().unwrap());
    recording
        .record_confirmed(guest.predictor.as_ref().unwrap())
        .unwrap();
    let resume = guest.tick() + RECOVERY_TICKS as u64 + 12;
    let deadline = Instant::now() + Duration::from_secs(30);
    while host.tick() < resume {
        host.poll();
        proxy.forward(|packet| {
            !matches!(
                packet,
                Packet::Direct {
                    message: Message::Frame(_) | Message::Live { .. } | Message::Progress { .. },
                    ..
                }
            )
        });
        guest.poll();
        assert!(Instant::now() < deadline && guest.closed.is_none());
        thread::sleep(Duration::from_millis(4));
    }
    assert!(guest.tick() + (RECOVERY_TICKS as u64) < host.tick());
    wait(|| {
        host.poll();
        proxy.forward(|_| true);
        guest.poll();
        guest.syncs > 0
    });
    let peer = guest.predictor.as_ref().unwrap();
    assert!(recording.record_confirmed(peer).is_err());
    let mut tail = Replay::new(peer.confirmed_snapshot().clone());
    guest.client.request_replay().unwrap();
    let mut lost = [false; 3];
    wait(|| {
        host.poll();
        proxy.forward(|packet| {
            let Packet::Direct { message, .. } = packet else {
                return true;
            };
            let index = match message {
                Message::RequestReplay => 0,
                Message::ReplayChunk {
                    index: 0, count, ..
                } if *count > 24 => 1,
                Message::ChunkAck { index: 1, .. } => 2,
                _ => return true,
            };
            std::mem::replace(&mut lost[index], true)
        });
        guest.poll();
        tail.record_confirmed(guest.predictor.as_ref().unwrap())
            .unwrap();
        guest
            .history
            .first()
            .is_some_and(|earlier| guest.tick() > earlier.last_tick() + 2)
    });
    assert_eq!(lost, [true; 3]);
    assert_eq!(guest.history.len(), 1);
    tail.merge_history(guest.history.pop().unwrap()).unwrap();
    assert_eq!(tail.initial.tick, 0);
    assert_eq!(recorded_frames(&tail), host.frames[..guest.tick() as usize]);
    assert_eq!(
        tail.verify().unwrap().hash,
        guest.predictor.unwrap().confirmed_hash()
    );
}
