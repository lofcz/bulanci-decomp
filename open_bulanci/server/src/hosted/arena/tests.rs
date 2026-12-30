use super::*;
use bulanci_core::arena::{wire::broker::Envelope, Mode};
use std::net::{Ipv4Addr, UdpSocket};

const LOCAL: SocketAddr = SocketAddr::new(std::net::IpAddr::V4(Ipv4Addr::LOCALHOST), 0);
const OWNER: Token = [7; 16];

fn open(cookie: Option<Token>) -> Hosting<'static> {
    Hosting::Create {
        room: "cellar",
        key: OWNER,
        build: wire_id(),
        settings: Settings::new(Mode::Tdm),
        watch: false,
        cookie,
    }
}

fn received(socket: &UdpSocket) -> Vec<u8> {
    socket
        .set_read_timeout(Some(Duration::from_secs(2)))
        .unwrap();
    let mut buffer = [0; 1201];
    let size = socket.recv(&mut buffer).unwrap();
    buffer[..size].to_vec()
}

fn challenge(socket: &UdpSocket) -> Token {
    let Some(Envelope::Hosting(Hosting::Challenge { key, cookie })) =
        Envelope::decode(&received(socket))
    else {
        panic!("expected a challenge")
    };
    assert_eq!(key, OWNER);
    cookie
}

fn denied(socket: &UdpSocket, expected: &str) {
    let Some(Packet::Denied { reason, .. }) = Packet::decode(&received(socket)) else {
        panic!("expected denial")
    };
    assert_eq!(reason, expected);
}

#[test]
fn managed_arena_proves_the_endpoint_before_reserving_the_name_or_spending_a_slot() -> io::Result<()>
{
    let mut broker = Broker::bind(LOCAL)?;
    let owner = UdpSocket::bind(LOCAL)?;
    let other = UdpSocket::bind(LOCAL)?;
    let from = owner.local_addr()?;
    let stranger = other.local_addr()?;
    let now = Instant::now();
    broker.set_hosted_limit(0)?;
    broker.hosting(from, open(None), now)?;
    denied(&owner, "Managed rooms disabled on this broker");
    broker.set_hosted_limit(1)?;
    let mut stale = open(None);
    if let Hosting::Create { build, .. } = &mut stale {
        build[0] ^= 1;
    }
    broker.hosting(from, stale, now)?;
    denied(&owner, Refusal::Version.message());
    let mut invalid = open(None);
    if let Hosting::Create { settings, .. } = &mut invalid {
        settings.seats = 101;
    }
    broker.hosting(from, invalid, now)?;
    denied(&owner, "Invalid arena room or match settings");
    assert!(broker.arena_challenges.is_empty());
    broker.hosting(from, open(None), now)?;
    let cookie = challenge(&owner);
    broker.hosting(from, open(None), now)?;
    assert_eq!(challenge(&owner), cookie);
    broker.hosting(stranger, open(Some(cookie)), now)?;
    assert_ne!(challenge(&other), cookie);
    let expired = now + CHALLENGE_TIMEOUT;
    broker.hosting(from, open(Some(cookie)), expired)?;
    let fresh = challenge(&owner);
    assert_ne!(fresh, cookie);
    assert_eq!(broker.hosted_count(), 0);
    broker.hosting(from, open(Some(fresh)), expired)?;
    assert_eq!(broker.hosted_count(), 1);
    let offer = Packet::decode(&received(&owner));
    let Some(Packet::Offer {
        ticket, peer: None, ..
    }) = offer
    else {
        panic!("expected a relay ticket")
    };
    broker.hosting(from, open(Some(fresh)), expired)?;
    assert!(
        matches!(Packet::decode(&received(&owner)),Some(Packet::Offer{ticket:t,peer:None,..}) if t==ticket)
    );
    broker.handle_request(
        Packet::Find {
            room: "cellar".into(),
            key: [6; 16],
            relay_only: false,
        },
        stranger,
        expired,
        true,
    )?;
    denied(&other, "Room not found");
    broker.hosting(stranger, open(Some(fresh)), expired)?;
    denied(&other, "Room name already in use");
    assert_eq!(broker.routes.len(), 1);
    broker.create(stranger, "classic".into(), [8; 16], 1, expired)?;
    denied(&other, "No hosted rooms available");
    broker.poll_hosted(expired + bulanci_core::transport::SESSION_TIMEOUT);
    assert_eq!(broker.hosted_count(), 0);
    assert!(broker.routes.is_empty() && broker.leases.is_empty());
    broker.hosting(from, open(Some(fresh)), expired)?;
    assert_eq!(broker.hosted_count(), 0);
    Ok(())
}

#[test]
fn managed_arena_shares_classic_upload_limits_and_bounds_pending_challenges() -> io::Result<()> {
    let now = Instant::now();
    let mut broker = Broker::bind(LOCAL)?;
    broker.set_hosted_limit(1)?;
    let owner = UdpSocket::bind(LOCAL)?;
    let from = owner.local_addr()?;
    let classic = UdpSocket::bind(LOCAL)?;
    let old = classic.local_addr()?;
    broker.create(old, "cellar".into(), [5; 16], 1, now)?;
    broker.hosting(from, open(None), now)?;
    denied(&owner, "Room name already in use");
    broker.handle(Packet::Unregister { key: [5; 16] }, old, now)?;
    broker.create(old, "upload".into(), [6; 16], 1, now)?;
    broker.hosting(from, open(None), now)?;
    denied(&owner, "No hosted rooms available");
    broker.handle(Packet::Unregister { key: [6; 16] }, old, now)?;
    let pending = (0..MAX_CHALLENGES)
        .map(|_| UdpSocket::bind(LOCAL))
        .collect::<io::Result<Vec<_>>>()?;
    for socket in &pending {
        broker.hosting(socket.local_addr()?, open(None), now)?;
    }
    broker.hosting(from, open(None), now)?;
    denied(&owner, "Too many pending room requests");
    assert_eq!(broker.arena_challenges.len(), MAX_CHALLENGES);
    assert_eq!(broker.hosted_count(), 0);
    broker.expire(now + CHALLENGE_TIMEOUT);
    assert!(broker.arena_challenges.is_empty());
    broker.hosting(from, open(None), now + CHALLENGE_TIMEOUT)?;
    let cookie = challenge(&owner);
    broker.handle_request(
        Packet::Unregister { key: OWNER },
        from,
        now + CHALLENGE_TIMEOUT,
        true,
    )?;
    broker.hosting(from, open(Some(cookie)), now + CHALLENGE_TIMEOUT)?;
    assert!(broker.arena_challenges.is_empty());
    assert_eq!(broker.hosted_count(), 0);
    Ok(())
}
