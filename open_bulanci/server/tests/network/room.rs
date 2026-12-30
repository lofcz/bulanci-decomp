use super::*;
use bulanci_core::levels::STOCK_LEVELS;
use bulanci_core::transport::lobby::{GameChoice, RoomCommand};
use bulanci_core::{RoundMode, RoundRules};

fn renamed(name: &str, color: u8) -> LocalPlayer {
    LocalPlayer {
        name: name.into(),
        color,
    }
}

#[test]
fn a_split_lan_host_advertises_and_plays_one_room_over_ipv4_and_ipv6() {
    use std::net::Ipv6Addr;

    if UdpSocket::bind((Ipv6Addr::LOCALHOST, 0)).is_err() {
        return;
    }
    let bind = SocketAddr::from((Ipv4Addr::UNSPECIFIED, 0));
    let source = LevelSource::stock(STOCK_LEVELS[0]).unwrap();
    let mut config = MatchConfig::for_source(&source).unwrap();
    config.capacity = 4;
    config.countdown = false;
    let locals = [renamed("Ada", 0), renamed("Karel", 1)];
    let explicit =
        NetworkClient::host_source(bind, &locals, config.clone(), source.clone()).unwrap();
    assert!(explicit.local_addr().unwrap().is_ipv4());
    drop(explicit);
    let mut owner =
        Player::new(NetworkClient::host_lan_source(bind, &locals, config, source.clone()).unwrap());
    owner.client.open_lobby().unwrap();
    let port = owner.client.local_addr().unwrap().port();
    let v4 = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
    let v6 = SocketAddr::from((Ipv6Addr::LOCALHOST, port));
    let mut discover = |addresses| {
        let mut browser = LanBrowser::with_destinations(addresses).unwrap();
        let mut listing = None;
        wait(|| {
            owner.poll();
            listing = browser.poll().unwrap().pop();
            listing.is_some()
        });
        listing.unwrap()
    };
    let first = discover(vec![v4]);
    let second = discover(vec![v6]);
    assert_eq!((first.addr, second.addr), (v4, v6));
    assert_eq!(first.instance, second.instance);
    assert_eq!(first.roster, locals);
    assert_eq!(second.roster, locals);
    let mut ipv4 = Player::new(
        NetworkClient::join_lan_session(first.addr, first.instance, &[renamed("Eva", 2)]).unwrap(),
    );
    wait(|| {
        owner.poll();
        ipv4.poll();
        ipv4.client.local_slots() == [2]
    });
    let typed = network::socket_literal(&format!("[::1]:{port}"), 0).unwrap();
    let mut ipv6 = Player::new(NetworkClient::join(typed, "Jan").unwrap());
    wait(|| {
        owner.poll();
        ipv4.poll();
        ipv6.poll();
        owner
            .client
            .room_status()
            .is_some_and(|room| room.can_start)
            && ipv6.client.local_slots() == [3]
    });
    assert_eq!(owner.client.local_slots(), [0, 1]);
    assert_eq!(ipv6.client.local_slots(), [3]);
    owner.client.start_room(source).unwrap();
    let mut shot = None;
    wait(|| {
        owner.poll();
        ipv4.poll();
        ipv6.poll();
        let through = owner.tick().min(ipv4.tick()).min(ipv6.tick());
        if shot.is_none() && through > 0 {
            let tick = owner.tick().max(ipv4.tick()).max(ipv6.tick()) + 8;
            owner.client.submit(input(1, tick)).unwrap();
            ipv4.client.submit(input(2, tick)).unwrap();
            ipv6.client.submit(input(3, tick)).unwrap();
            shot = Some(tick);
        }
        shot.is_some_and(|tick| through >= tick)
    });
    let tick = shot.unwrap();
    let end = tick as usize;
    assert_eq!(owner.frames[..end], ipv4.frames[..end]);
    assert_eq!(owner.frames[..end], ipv6.frames[..end]);
    for seat in 1..4 {
        assert_eq!(owner.frames[end - 1].inputs[seat], input(seat as u8, tick));
    }
}

#[test]
fn lan_discovery_accepts_a_late_second_host_but_rejects_a_reused_session_address() {
    let mut slow =
        Player::new(NetworkClient::host(local(), "Twin", MatchConfig::default()).unwrap());
    let mut fast =
        Player::new(NetworkClient::host(local(), "Twin", MatchConfig::default()).unwrap());
    let fast_addr = fast.client.local_addr().unwrap();
    let mut proxy = PacketProxy::new(slow.client.local_addr().unwrap());
    let mut browser = LanBrowser::with_destinations(vec![proxy.addr(), fast_addr]).unwrap();
    let mut delayed = None;
    let mut probes = 0;
    let mut selected = None;
    wait(|| {
        slow.poll();
        fast.poll();
        proxy.forward(|packet| match packet {
            Packet::Discover { .. } => {
                probes += 1;
                probes == 1
            }
            Packet::Advertise { .. } => {
                delayed = Some(packet.clone());
                false
            }
            _ => true,
        });
        let games = browser.poll().unwrap();
        selected = games.iter().find(|game| game.addr == fast_addr).cloned();
        probes >= 2 && delayed.is_some() && selected.is_some()
    });
    send(&proxy.socket, proxy.other.unwrap(), &delayed.unwrap()).unwrap();
    let games = browser.poll().unwrap();
    assert_eq!(games.len(), 2);
    assert_ne!(games[0].instance, games[1].instance);
    let selected = selected.unwrap();
    fast.client.disconnect();
    let mut replacement =
        Player::new(NetworkClient::host(fast_addr, "Twin", MatchConfig::default()).unwrap());
    let join = |instance| {
        Player::new(
            NetworkClient::join_lan_session(fast_addr, instance, &[LocalPlayer::new("Guest")])
                .unwrap(),
        )
    };
    let mut stale = join(selected.instance);
    wait(|| {
        replacement.poll();
        stale.poll();
        stale.closed.is_some()
    });
    assert!(stale.closed.unwrap().contains("no longer available"));
    assert_eq!(replacement.client.roster().len(), 1);
    let mut current = None;
    wait(|| {
        replacement.poll();
        slow.poll();
        proxy.forward(|_| true);
        let games = browser.poll().unwrap();
        let mut at_addr = games.iter().filter(|game| game.addr == fast_addr);
        current = at_addr.next().map(|game| game.instance);
        assert!(at_addr.next().is_none());
        current.is_some_and(|id| id != selected.instance)
    });
    let mut guest = join(current.unwrap());
    wait(|| {
        replacement.poll();
        guest.poll();
        replacement.tick().min(guest.tick()) > 0
    });
    assert_eq!(guest.client.local_slots(), [1]);
    assert_eq!(guest.initial, replacement.initial);
}

#[test]
fn lan_discovery_rejects_reordered_replies_during_play_and_after_a_seat_leaves() {
    let mut host =
        Player::new(NetworkClient::host(local(), "Host", MatchConfig::default()).unwrap());
    let addr = host.client.local_addr().unwrap();
    let mut proxy = PacketProxy::new(addr);
    let mut browser = LanBrowser::with_destinations(vec![proxy.addr()]).unwrap();
    let mut query = None;
    let mut open = None;
    wait(|| {
        host.poll();
        proxy.forward(|packet| {
            match packet {
                Packet::Discover { .. } => query = Some(packet.clone()),
                Packet::Advertise { .. } => open = Some(packet.clone()),
                _ => {}
            }
            true
        });
        browser.poll().unwrap().len() == 1
    });
    let query = query.unwrap();
    let open = open.unwrap();
    let mut guest = Player::new(NetworkClient::join(addr, "Guest").unwrap());
    wait(|| {
        host.poll();
        guest.poll();
        host.tick().min(guest.tick()) > 0
    });
    for leave in [false, true] {
        if leave {
            guest.client.disconnect();
            wait(|| {
                host.poll();
                host.phase() == Phase::Ended
            });
        }
        send(&proxy.socket, addr, &query).unwrap();
        host.poll();
        let mut seen = false;
        proxy.forward(|packet| {
            if let Packet::Advertise {
                accepting, roster, ..
            } = packet
            {
                assert!(!*accepting);
                assert_eq!(roster.len(), if leave { 1 } else { 2 });
                seen = true;
            }
            true
        });
        assert!(seen);
        send(&proxy.socket, proxy.other.unwrap(), &open).unwrap();
        assert!(browser.poll().unwrap().is_empty());
    }
}

#[test]
fn lan_discovery_tracks_host_renames_full_rooms_and_reopened_seats() {
    let mut host =
        Player::new(NetworkClient::host(local(), "Ada", MatchConfig::default()).unwrap());
    host.client.open_lobby().unwrap();
    let addr = host.client.local_addr().unwrap();
    let mut proxy = PacketProxy::new(addr);
    let mut browser = LanBrowser::with_destinations(vec![proxy.addr()]).unwrap();
    let scan = |host: &mut Player, proxy: &mut PacketProxy, browser: &mut LanBrowser| {
        let mut reply = None;
        let mut games = Vec::new();
        wait(|| {
            host.poll();
            proxy.forward(|packet| {
                if matches!(packet, Packet::Advertise { .. }) {
                    reply = Some(packet.clone());
                }
                true
            });
            games = browser.poll().unwrap();
            reply.is_some()
        });
        (games, reply.unwrap())
    };
    let (games, original) = scan(&mut host, &mut proxy, &mut browser);
    assert_eq!(games[0].name, "Ada");
    host.client
        .edit_room(vec![renamed("Žofie", 2)], None)
        .unwrap();
    wait(|| {
        host.poll();
        !host.client.room_pending()
    });
    let mut guest = Player::new(NetworkClient::join(addr, "Ben").unwrap());
    wait(|| {
        host.poll();
        guest.poll();
        guest.client.local_slots() == [1]
    });
    let (games, full) = scan(&mut host, &mut proxy, &mut browser);
    assert!(games.is_empty());
    send(&proxy.socket, proxy.other.unwrap(), &original).unwrap();
    assert!(browser.poll().unwrap().is_empty());
    guest.client.disconnect();
    wait(|| {
        host.poll();
        host.client.roster().len() == 1
    });
    let (games, _) = scan(&mut host, &mut proxy, &mut browser);
    assert_eq!(games.len(), 1);
    assert_eq!(games[0].name, "Žofie");
    assert_eq!(games[0].roster, [renamed("Žofie", 2)]);
    send(&proxy.socket, proxy.other.unwrap(), &full).unwrap();
    send(&proxy.socket, proxy.other.unwrap(), &original).unwrap();
    assert_eq!(browser.poll().unwrap()[0].name, "Žofie");
}

#[test]
fn delayed_lobby_cannot_restore_a_departed_player_or_move_their_successor_back() {
    let config = MatchConfig {
        capacity: 4,
        ..MatchConfig::default()
    };
    let mut host = Player::new(NetworkClient::host(local(), "Host", config).unwrap());
    let addr = host.client.local_addr().unwrap();
    let mut leaving = Player::new(NetworkClient::join(addr, "First").unwrap());
    wait(|| {
        host.poll();
        leaving.poll();
        leaving.client.local_slots() == [1]
    });
    let mut proxy = PacketProxy::new(addr);
    let mut remaining = Player::new(NetworkClient::join(proxy.addr(), "Second").unwrap());
    let mut delayed = None;
    wait(|| {
        host.poll();
        leaving.poll();
        proxy.forward(|packet| {
            if matches!(
                packet,
                Packet::Direct {
                    message: Message::Lobby { slot: 2, .. },
                    ..
                }
            ) {
                delayed = Some(packet.clone());
            }
            true
        });
        remaining.poll();
        remaining.client.local_slots() == [2]
    });
    leaving.client.disconnect();
    wait(|| {
        host.poll();
        proxy.forward(|_| true);
        remaining.poll();
        remaining.client.local_slots() == [1] && host.client.roster().len() == 2
    });
    send(&proxy.socket, proxy.other.unwrap(), &delayed.unwrap()).unwrap();
    remaining.poll();
    assert_eq!(remaining.client.local_slots(), [1]);
    assert_eq!(remaining.client.roster(), host.client.roster());
    remaining.client.send_chat_as(1, "Still here").unwrap();
    wait(|| {
        remaining.poll();
        proxy.forward(|_| true);
        host.poll();
        !host.chats.is_empty()
    });
    assert_eq!(host.chats, [(1, "Still here".to_string())]);
}

#[test]
fn hosted_lobby_resumes_a_partial_upload_and_reuses_a_lost_offer_after_rebinding() {
    resume_hosted_upload(0);
}

#[test]
fn hosted_lobby_keeps_out_of_order_map_data_when_the_senders_address_changes() {
    resume_hosted_upload(1);
}

fn resume_hosted_upload(delivered: u16) {
    let mut broker = Broker::bind(local()).unwrap();
    broker.set_hosted_limit(1).unwrap();
    let addr = broker.local_addr().unwrap();
    let mut first = PacketProxy::new(addr);
    let mut route = PacketProxy::new(first.addr());
    let source = community_level("Courtyard");
    let mut config = MatchConfig::for_source(&source).unwrap();
    config.rules.limit = 1;
    let mut host = Player::new(
        NetworkClient::hosted_lobby(
            route.addr(),
            "room",
            &[LocalPlayer::new("Ada")],
            config,
            source.clone(),
        )
        .unwrap(),
    );
    host.client.set_installed_maps([source.map_key()]).unwrap();
    let mut create = None;
    let mut partial = false;
    wait(|| {
        route.forward(|_| true);
        first.forward(|packet| {
            match packet {
                Packet::Create { chunks, .. } => {
                    assert!(*chunks > 1);
                    create = Some(packet.clone());
                }
                Packet::Upload { index, .. } => {
                    partial |= *index == delivered;
                    return *index == delivered;
                }
                _ => {}
            }
            true
        });
        broker.poll().unwrap();
        host.poll();
        partial
    });
    assert_eq!(broker.hosted_count(), 0);
    let mut second = PacketProxy::new(addr);
    route.service = second.addr();
    host.client.reconnect().unwrap();
    let mut resumed_at = None;
    let mut lost_ticket = None;
    wait(|| {
        route.forward(|_| true);
        second.forward(|packet| {
            match packet {
                Packet::UploadRequest { first, .. } => {
                    resumed_at.get_or_insert(*first);
                }
                Packet::Upload { index, .. } if *index == delivered => return false,
                Packet::Offer { ticket, .. } => {
                    lost_ticket = Some(*ticket);
                    return false;
                }
                _ => {}
            }
            true
        });
        broker.poll().unwrap();
        host.poll();
        assert_eq!(host.closed, None);
        lost_ticket.is_some()
    });
    assert_eq!(resumed_at, Some(u16::from(delivered == 0)));
    assert_eq!(broker.hosted_count(), 1);
    let mut third = PacketProxy::new(addr);
    route.service = third.addr();
    host.client.reconnect().unwrap();
    let mut pump = |host: &mut Player| {
        route.forward(|_| true);
        third.forward(|packet| {
            if let Packet::Offer { ticket, .. } = packet {
                assert_eq!(Some(*ticket), lost_ticket);
            }
            true
        });
        broker.poll().unwrap();
        assert_eq!(broker.hosted_count(), 1);
        host.poll();
        assert_eq!(host.closed, None);
    };
    wait(|| {
        pump(&mut host);
        host.client.local_slots() == [0]
    });
    let create = create.unwrap();
    let Packet::Create { key, .. } = &create else {
        unreachable!()
    };
    send(&second.socket, addr, &create).unwrap();
    send(&second.socket, addr, &Packet::Unregister { key: *key }).unwrap();
    let mut guest = Player::new(NetworkClient::broker_join(addr, "room", "Ben").unwrap());
    guest.client.set_installed_maps([source.map_key()]).unwrap();
    wait(|| {
        pump(&mut host);
        guest.poll();
        host.client.room_status().is_some_and(|s| s.can_start)
            && host.client.shared_maps() == Some(&[source.map_key()][..])
    });
    assert_eq!(guest.client.local_slots(), [1]);
    host.client.start_room(source).unwrap();
    wait(|| {
        pump(&mut host);
        guest.poll();
        host.phase() == Phase::Ended && guest.phase() == Phase::Ended
    });
    assert_eq!(host.finish_round(), guest.finish_round());
}

#[test]
fn interactive_lan_keeps_the_host_in_control_across_catalog_and_edit_loss() {
    let config = MatchConfig {
        capacity: 3,
        countdown: false,
        ..MatchConfig::default()
    };
    let mut host = Player::new(NetworkClient::host(local(), "Alice", config).unwrap());
    host.client.open_lobby().unwrap();
    let first = 0x80000000;
    let installed = (first..first + 760).collect::<Vec<_>>();
    host.client.set_installed_maps(installed.clone()).unwrap();
    let mut proxy = PacketProxy::new(host.client.local_addr().unwrap());
    let mut guest = Player::new(
        NetworkClient::join_local(
            proxy.addr(),
            &[LocalPlayer::new("Bob"), LocalPlayer::new("Eve")],
        )
        .unwrap(),
    );
    guest
        .client
        .set_installed_maps(first + 1..first + 800)
        .unwrap();
    let mut loss = [false; 5];
    let mut pump = |owner: &mut Player, guest: &mut Player| {
        owner.poll();
        proxy.forward(|packet| {
            let Packet::Direct { message, .. } = packet else {
                unreachable!()
            };
            let i = match message {
                Message::Room(RoomCommand::Maps(page)) if page.offset > 0 => 0,
                Message::SharedMaps { page, .. } if page.offset > 0 => 1,
                Message::Room(RoomCommand::Edit { .. }) => 2,
                Message::Room(RoomCommand::RequestMaps { .. }) => 3,
                Message::Room(RoomCommand::Confirm { .. }) => 4,
                _ => return true,
            };
            std::mem::replace(&mut loss[i], true)
        });
        guest.poll();
    };
    wait(|| {
        pump(&mut host, &mut guest);
        host.client.shared_maps() == Some(&installed[1..])
            && guest.client.shared_maps() == Some(&installed[1..])
    });
    assert!(host.initial.is_none() && guest.initial.is_none());
    assert_eq!(guest.client.local_slots(), [1, 2]);
    assert!(guest
        .client
        .start_room(LevelSource::stock(STOCK_LEVELS[0]).unwrap())
        .is_err());
    let choice = GameChoice {
        map_key: STOCK_LEVELS[4],
        rules: RoundRules {
            mode: RoundMode::TimeLimit,
            limit: 1,
            ..Default::default()
        },
    };
    let names = vec![renamed("Žofka", 5), renamed("Adam", 6)];
    assert!(guest.client.edit_room(names.clone(), Some(choice)).is_err());
    assert!(guest.client.edit_room(names[..1].to_owned(), None).is_err());
    guest.client.edit_room(names.clone(), None).unwrap();
    host.client
        .edit_room(vec![renamed("Jirka", 4)], Some(choice))
        .unwrap();
    wait(|| {
        pump(&mut host, &mut guest);
        !host.client.room_pending()
            && !guest.client.room_pending()
            && guest.client.room_status().unwrap().choice == choice
            && host.client.roster() == guest.client.roster()
    });
    assert_eq!(&host.client.roster()[1..], &names);
    assert_eq!(host.client.roster()[0], renamed("Jirka", 4));
    guest.client.send_chat_as(2, "Ahoj").unwrap();
    wait(|| {
        pump(&mut host, &mut guest);
        !host.chats.is_empty() && !guest.chats.is_empty()
    });
    assert_eq!(host.chats, [(2, "Ahoj".into())]);
    assert!(host.initial.is_none() && guest.initial.is_none());
    host.client
        .start_room(LevelSource::stock(choice.map_key).unwrap())
        .unwrap();
    wait(|| {
        pump(&mut host, &mut guest);
        host.phase() == Phase::Ended && guest.phase() == Phase::Ended
    });
    assert_eq!(loss, [true; 5]);
    assert_eq!(host.initial, guest.initial);
    assert_eq!(
        host.initial.as_ref().unwrap().config.map_key,
        choice.map_key
    );
    assert_eq!(host.initial.as_ref().unwrap().config.rules, choice.rules);
    assert_eq!(
        host.finish_round().encode().unwrap(),
        guest.finish_round().encode().unwrap()
    );
}

#[test]
fn large_map_lists_fall_back_in_both_directions_before_direct_play() {
    use bulanci_core::transport::CHUNK_BYTES;

    let mut broker = Broker::bind(local()).unwrap();
    let addr = broker.local_addr().unwrap();
    let mut owner_path = PacketProxy::new(addr);
    let mut guest_path = PacketProxy::new(addr);
    let path = UdpSocket::bind(local()).unwrap();
    path.set_nonblocking(true).unwrap();
    let direct = path.local_addr().unwrap();
    let level = community_level("Courtyard");
    let mut config = MatchConfig::for_source(&level).unwrap();
    config.countdown = false;
    config.rules.mode = RoundMode::TimeLimit;
    config.rules.limit = 1;
    let mut host = Player::new(
        NetworkClient::broker_host_source(
            owner_path.addr(),
            "maps",
            &[LocalPlayer::new("Owner")],
            config,
            level.clone(),
        )
        .unwrap(),
    );
    host.client.open_lobby().unwrap();
    let mut guest =
        Player::new(NetworkClient::broker_join(guest_path.addr(), "maps", "Guest").unwrap());
    let first = 0x80000000;
    let common = std::iter::once(level.map_key())
        .chain(first..first + 759)
        .collect::<Vec<_>>();
    host.client.set_installed_maps(common.clone()).unwrap();
    guest
        .client
        .set_installed_maps(common.iter().copied().chain([first + 759]))
        .unwrap();
    let mut blocked = [false; 2];
    let mut relayed = [false; 2];
    let mut pump = |host: &mut Player, guest: &mut Player| {
        for gateway in [&mut owner_path, &mut guest_path] {
            gateway.forward(|packet| {
                match packet {
                    Packet::Offer { peer, .. } => *peer = Some(direct),
                    Packet::Relay {
                        message: Message::Room(RoomCommand::Maps(_)),
                        ..
                    } => relayed[0] = true,
                    Packet::Relay {
                        message: Message::SharedMaps { .. },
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
                panic!("expected direct packet");
            };
            match message {
                Message::Room(RoomCommand::Maps(_)) if n > CHUNK_BYTES => {
                    blocked[0] = true;
                    continue;
                }
                Message::SharedMaps { .. } if n > CHUNK_BYTES => {
                    blocked[1] = true;
                    continue;
                }
                _ => {}
            }
            let to = if Some(from) == owner_path.other {
                guest_path.other.unwrap()
            } else {
                assert_eq!(Some(from), guest_path.other);
                owner_path.other.unwrap()
            };
            path.send_to(&bytes[..n], to).unwrap();
        }
        host.poll();
        guest.poll();
        assert!(host.closed.is_none() && guest.closed.is_none());
    };
    wait(|| {
        pump(&mut host, &mut guest);
        host.client.shared_maps() == Some(common.as_slice())
            && guest.client.shared_maps() == Some(common.as_slice())
            && host.client.room_status().unwrap().can_start
    });
    assert_eq!(guest.client.route(), Some(Route::Direct));
    host.client.start_room(level.clone()).unwrap();
    wait(|| {
        pump(&mut host, &mut guest);
        host.phase() == Phase::Ended && guest.phase() == Phase::Ended
    });
    assert_eq!(blocked, [true; 2]);
    assert_eq!(relayed, [true; 2]);
    assert_eq!(guest.client.route(), Some(Route::Direct));
    assert_eq!(
        guest.initial.as_ref().unwrap().config.map_key,
        level.map_key()
    );
    assert_eq!(host.finish_round(), guest.finish_round());
}

#[test]
fn broker_lobby_can_change_to_a_shared_community_map_before_launch() {
    change_broker_map(false);
}

#[test]
fn broker_lobby_preserves_reordered_map_chunks_when_changing_the_selected_map() {
    change_broker_map(true);
}

fn change_broker_map(reorder: bool) {
    let mut broker = Broker::bind(local()).unwrap();
    broker.set_hosted_limit(1).unwrap();
    let addr = broker.local_addr().unwrap();
    let mut path = PacketProxy::new(addr);
    let source = community_level("Shared");
    let stock = LevelSource::stock(STOCK_LEVELS[1]).unwrap();
    let mut config = MatchConfig::for_source(&stock).unwrap();
    config.rules.limit = 1;
    config.countdown = false;
    let mut host = Player::new(
        NetworkClient::hosted_lobby(
            path.addr(),
            "game",
            &[LocalPlayer::new("Ada")],
            config,
            stock,
        )
        .unwrap(),
    );
    host.client.set_installed_maps([source.map_key()]).unwrap();
    wait(|| {
        path.forward(|_| true);
        broker.poll().unwrap();
        host.poll();
        host.client.room_status().is_some()
    });
    let mut guest = Player::new(NetworkClient::broker_join(addr, "game", "Ben").unwrap());
    guest.client.set_installed_maps([source.map_key()]).unwrap();
    guest.client.wait_for_start_button();
    let mut first_chunk = None;
    let mut sent_second = false;
    let mut reversed = false;
    let mut pump = |a: &mut Player, b: &mut Player| {
        path.forward(|packet| {
            if reorder {
                if let Packet::Relay {
                    message: Message::Room(RoomCommand::Source { index, .. }),
                    ..
                } = packet
                {
                    if *index == 0 && !sent_second {
                        first_chunk = Some(packet.clone());
                        return false;
                    }
                    if *index == 1 {
                        return !std::mem::replace(&mut sent_second, true);
                    }
                }
            }
            true
        });
        if sent_second {
            if let Some(packet) = first_chunk.take() {
                send(&path.socket, addr, &packet).unwrap();
                reversed = true;
            }
        }
        broker.poll().unwrap();
        a.poll();
        b.poll();
    };
    wait(|| {
        pump(&mut host, &mut guest);
        host.client.shared_maps() == Some(&[source.map_key()][..])
            && guest.client.shared_maps() == host.client.shared_maps()
            && host.client.room_status().unwrap().can_start
    });
    let mut selection = host.client.room_status().unwrap().choice;
    selection.map_key = source.map_key();
    host.client
        .edit_room(vec![host.client.roster()[0].clone()], Some(selection))
        .unwrap();
    wait(|| {
        pump(&mut host, &mut guest);
        guest.client.room_status().unwrap().choice == selection && !host.client.room_pending()
    });
    assert!(guest.client.start_room(source.clone()).is_err());
    host.client.start_room(source.clone()).unwrap();
    wait(|| {
        pump(&mut host, &mut guest);
        guest.client.room_status().unwrap().can_start
            && host.client.room_status().unwrap().confirmed
    });
    let ready = guest.client.room_status().unwrap();
    assert!(ready.started && !ready.confirmed);
    assert!(!host.client.room_status().unwrap().can_start);
    assert!(guest
        .client
        .start_room(LevelSource::stock(STOCK_LEVELS[0]).unwrap())
        .is_err());
    assert!(guest
        .client
        .edit_room(vec![renamed("Ben", 4)], None)
        .is_err());
    assert!(host.initial.is_none() && guest.initial.is_none());
    guest.client.start_room(source.clone()).unwrap();
    wait(|| {
        pump(&mut host, &mut guest);
        host.phase() == Phase::Ended && guest.phase() == Phase::Ended
    });
    assert_eq!(reversed, reorder);
    assert_eq!(
        guest
            .predictor
            .as_ref()
            .unwrap()
            .confirmed_snapshot()
            .level
            .as_ref()
            .unwrap()
            .source,
        source
    );
    assert_eq!(
        host.finish_round().encode().unwrap(),
        guest.finish_round().encode().unwrap()
    );
}

#[test]
fn shared_map_list_follows_the_active_seats_and_names_are_checked_before_start() {
    let level = community_level("Courtyard");
    let key = level.map_key();
    let config = MatchConfig::for_source(&level).unwrap();
    let mut host = Player::new(
        NetworkClient::host_source(local(), &[LocalPlayer::new("Player")], config, level).unwrap(),
    );
    host.client.set_installed_maps([key]).unwrap();
    host.client.open_lobby().unwrap();
    let mut guest =
        Player::new(NetworkClient::join(host.client.local_addr().unwrap(), "Player").unwrap());
    wait(|| {
        host.poll();
        guest.poll();
        host.client.roster().len() == 2
            && host.client.shared_maps() == Some(&[][..])
            && guest.client.shared_maps().is_some()
    });
    let status = host.client.room_status().unwrap();
    assert!(STOCK_LEVELS.contains(&status.choice.map_key));
    assert!(!status.can_start);
    assert!(host
        .client
        .start_room(LevelSource::stock(status.choice.map_key).unwrap())
        .is_err());
    guest
        .client
        .edit_room(vec![renamed("Second", 1)], None)
        .unwrap();
    wait(|| {
        host.poll();
        guest.poll();
        host.client.room_status().unwrap().can_start
    });
    guest.client.disconnect();
    wait(|| {
        host.poll();
        host.client.roster().len() == 1 && host.client.shared_maps() == Some(&[key][..])
    });
    assert!(!host.client.room_status().unwrap().can_start);
}

#[test]
fn chat_waits_for_the_latest_player_name_when_a_lobby_edit_is_lost() {
    let mut host = NetworkClient::host(local(), "Alice", MatchConfig::default()).unwrap();
    host.open_lobby().unwrap();
    let mut relay = PacketProxy::new(host.local_addr().unwrap());
    let mut guest = NetworkClient::join(relay.addr(), "Karel").unwrap();
    wait(|| {
        relay.forward(|_| true);
        host.poll().unwrap();
        guest.poll().unwrap();
        guest.shared_maps().is_some() && host.room_status().is_some_and(|room| room.can_start)
    });
    guest.edit_room(vec![renamed("Žof", 3)], None).unwrap();
    guest.edit_room(vec![renamed("Žofka", 6)], None).unwrap();
    guest.send_chat("Ahoj").unwrap();
    let mut dropped = false;
    let mut chat = Vec::new();
    wait(|| {
        relay.forward(|packet| {
            if let Packet::Direct {
                message: Message::Room(RoomCommand::Edit { sequence: 2, .. }),
                ..
            } = packet
            {
                return std::mem::replace(&mut dropped, true);
            }
            true
        });
        for event in host.poll().unwrap() {
            if let NetworkEvent::Chat { sender, text, .. } = event {
                chat.push((sender, text));
            }
        }
        guest.poll().unwrap();
        !guest.room_pending() && !chat.is_empty()
    });
    assert!(dropped);
    assert_eq!(host.roster()[1], renamed("Žofka", 6));
    assert_eq!(chat, [("Žofka".to_owned(), "Ahoj".to_owned())]);
}

fn restart_after_guest_leaves_mid_transfer(hold_last_chunk: bool) {
    let source = community_level("Bridge");
    let key = source.map_key();
    let mut config = MatchConfig::for_source(&source).unwrap();
    config.countdown = false;
    config.capacity = 3;
    let mut owner = Player::new(
        NetworkClient::host_source(local(), &[renamed("Alice", 0)], config, source.clone())
            .unwrap(),
    );
    owner.client.open_lobby().unwrap();
    let address = owner.client.local_addr().unwrap();
    let mut path = PacketProxy::new(address);
    let mut stalled = PacketProxy::new(address);
    let mut guest = Player::new(NetworkClient::join(path.addr(), "Ben").unwrap());
    let mut leaving = Player::new(NetworkClient::join(stalled.addr(), "Cara").unwrap());
    for peer in [&mut owner, &mut guest, &mut leaving] {
        peer.client.set_installed_maps([key]).unwrap();
    }
    wait(|| {
        path.poll();
        stalled.poll();
        owner.poll();
        guest.poll();
        leaving.poll();
        owner.client.room_status().is_some_and(|s| s.can_start)
            && [&owner, &guest, &leaving]
                .iter()
                .all(|p| p.client.shared_maps() == Some(&[key][..]))
    });
    owner.client.start_room(source).unwrap();
    let mut delayed = None;
    let mut blocked = false;
    wait(|| {
        owner.poll();
        path.forward(|p| {
            if let Packet::Direct {
                message: Message::SnapshotChunk { index, count, .. },
                ..
            } = p
            {
                assert!(*count > 1);
                if *index + 1 == *count {
                    delayed = Some(p.clone());
                    return !hold_last_chunk;
                }
            }
            true
        });
        stalled.forward(|p| {
            if matches!(
                p,
                Packet::Direct {
                    message: Message::ChunkAck { .. },
                    ..
                }
            ) {
                blocked = true;
                return false;
            }
            true
        });
        guest.poll();
        leaving.poll();
        blocked && delayed.is_some()
    });
    assert!(owner.initial.is_none() && guest.initial.is_none());
    leaving.client.disconnect();
    stalled.forward(|p| {
        !matches!(
            p,
            Packet::Direct {
                message: Message::ChunkAck { .. },
                ..
            }
        )
    });
    wait(|| {
        owner.poll();
        path.poll();
        guest.poll();
        [&owner, &guest]
            .iter()
            .all(|p| p.client.roster().len() == 2 && !p.client.room_status().unwrap().started)
    });
    send(&path.socket, path.other.unwrap(), &delayed.unwrap()).unwrap();
    guest.poll();
    assert!(guest.initial.is_none());
    let mut replacement = Player::new(NetworkClient::join(address, "Dora").unwrap());
    let mut pump = |owner: &mut Player, guest: &mut Player, newcomer: &mut Player| {
        owner.poll();
        path.poll();
        guest.poll();
        newcomer.poll();
    };
    wait(|| {
        pump(&mut owner, &mut guest, &mut replacement);
        owner.client.room_status().unwrap().can_start && guest.client.roster().len() == 3
    });
    let mut choice = owner.client.room_status().unwrap().choice;
    choice.map_key = STOCK_LEVELS[3];
    owner
        .client
        .edit_room(vec![renamed("Alice", 0)], Some(choice))
        .unwrap();
    wait(|| {
        pump(&mut owner, &mut guest, &mut replacement);
        !owner.client.room_pending() && guest.client.room_status().unwrap().choice == choice
    });
    owner
        .client
        .start_room(LevelSource::stock(choice.map_key).unwrap())
        .unwrap();
    wait(|| {
        pump(&mut owner, &mut guest, &mut replacement);
        [&owner, &guest, &replacement].iter().all(|p| p.tick() > 0)
    });
    assert_eq!(owner.initial, guest.initial);
    assert_eq!(owner.initial, replacement.initial);
    let match_start = owner.initial.unwrap();
    assert_eq!(match_start.config.map_key, choice.map_key);
    assert_eq!(match_start.roster[2].name, "Dora");
}

#[test]
fn a_new_roster_can_launch_after_canceling_a_partial_initial_snapshot() {
    restart_after_guest_leaves_mid_transfer(true)
}

#[test]
fn a_new_roster_can_launch_after_canceling_an_acknowledged_initial_snapshot() {
    restart_after_guest_leaves_mid_transfer(false)
}

#[test]
fn a_guest_confirms_the_roster_they_saw_even_if_the_cancellation_was_lost() {
    let config = MatchConfig {
        capacity: 3,
        countdown: false,
        ..Default::default()
    };
    let source = LevelSource::stock(STOCK_LEVELS[0]).unwrap();
    let mut owner = Player::new(NetworkClient::host(local(), "Alice", config).unwrap());
    owner.client.open_lobby().unwrap();
    let address = owner.client.local_addr().unwrap();
    let mut path = PacketProxy::new(address);
    let mut guest = Player::new(NetworkClient::join(path.addr(), "Ben").unwrap());
    guest.client.wait_for_start_button();
    let mut leaving = Player::new(NetworkClient::join(address, "Cara").unwrap());
    wait(|| {
        owner.poll();
        path.poll();
        guest.poll();
        leaving.poll();
        owner.client.room_status().is_some_and(|s| s.can_start)
    });
    owner.client.start_room(source.clone()).unwrap();
    wait(|| {
        owner.poll();
        path.poll();
        guest.poll();
        leaving.poll();
        guest.client.room_status().is_some_and(|s| s.can_start)
            && guest.client.shared_maps().is_some()
    });
    let chosen = guest.client.room_status().unwrap().revision;
    guest.client.start_room(source.clone()).unwrap();
    let mut delayed = None;
    path.forward(|p| {
        if matches!(p, Packet::Direct { message: Message::Room(RoomCommand::Confirm { revision }), .. } if *revision == chosen) {
            delayed = Some(p.clone());
            return false;
        }
        true
    });
    let delayed = delayed.unwrap();
    leaving.client.disconnect();
    wait(|| {
        owner.poll();
        owner.client.roster().len() == 2 && !owner.client.room_status().unwrap().started
    });
    let mut replacement = Player::new(NetworkClient::join(address, "Dora").unwrap());
    wait(|| {
        owner.poll();
        replacement.poll();
        owner.client.room_status().unwrap().can_start
    });
    owner.client.start_room(source.clone()).unwrap();
    wait(|| {
        owner.poll();
        replacement.poll();
        path.forward(|p| {
            !matches!(p, Packet::Direct {message: Message::Lobby {room: Some(s),..}, ..} if !s.started || s.revision == chosen)
        });
        guest.poll();
        guest
            .client
            .room_status()
            .is_some_and(|s| s.started && s.revision > chosen)
    });
    assert!(!guest.client.room_pending());
    send(&path.socket, address, &delayed).unwrap();
    wait(|| {
        owner.poll();
        path.poll();
        guest.poll();
        replacement.poll();
        guest.client.shared_maps().is_some()
            && replacement
                .client
                .room_status()
                .is_some_and(|s| s.confirmed)
    });
    assert!(guest.client.room_status().unwrap().can_start);
    assert!(owner.initial.is_none() && guest.initial.is_none());
    guest.client.start_room(source).unwrap();
    wait(|| {
        owner.poll();
        path.poll();
        guest.poll();
        replacement.poll();
        [&owner, &guest, &replacement]
            .iter()
            .all(|p| p.initial.is_some())
    });
}

#[test]
fn selecting_a_revised_map_with_the_same_key_uploads_the_new_contents() {
    let old = community_level("Bridge");
    let revised = community_level("Courtyard");
    let key = old.map_key();
    let config = MatchConfig::for_source(&old).unwrap();
    let selected = MatchConfig::for_source(&revised).unwrap();
    assert_eq!(key, revised.map_key());
    assert!(!selected.compatible(&config));
    let mut owner = Player::new(
        NetworkClient::host_source(local(), &[renamed("Alice", 0)], config, old).unwrap(),
    );
    owner.client.open_lobby().unwrap();
    let mut guest =
        Player::new(NetworkClient::join(owner.client.local_addr().unwrap(), "Ben").unwrap());
    guest.client.wait_for_start_button();
    for player in [&mut owner, &mut guest] {
        player.client.set_installed_maps([key]).unwrap();
    }
    wait(|| {
        owner.poll();
        guest.poll();
        owner.client.room_status().is_some_and(|s| s.can_start)
            && [&owner, &guest]
                .iter()
                .all(|p| p.client.shared_maps() == Some(&[key][..]))
    });
    owner.client.start_room(revised.clone()).unwrap();
    wait(|| {
        owner.poll();
        guest.poll();
        guest.client.room_status().unwrap().can_start
    });
    guest.client.start_room(revised.clone()).unwrap();
    wait(|| {
        owner.poll();
        guest.poll();
        !owner.frames.is_empty() && !guest.frames.is_empty()
    });
    for player in [owner, guest] {
        let active = player.predictor.as_ref().unwrap().confirmed_snapshot();
        assert_eq!(active.config.content_hash, selected.content_hash);
        assert_eq!(active.level.as_ref().unwrap().source, revised);
    }
}
