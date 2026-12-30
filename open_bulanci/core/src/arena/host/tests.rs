use super::*;
use crate::arena::{
    net::{perspective, Feed},
    wire::{Link, Update},
    Mode, VoteCommand,
};
use std::net::{IpAddr, Ipv4Addr};

const LOCAL: SocketAddr = SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), 0);

fn lobby() -> Result<Host> {
    let mut settings = Settings::new(Mode::Tdm);
    settings.seats = 2;
    Host::bind(LOCAL, settings, Some("Alpha"), true)
}

struct Path(UdpSocket);

impl Path {
    fn open(host: &Host) -> Result<Self> {
        let socket = UdpSocket::bind(LOCAL)?;
        socket.connect(host.local_addr()?)?;
        socket.set_read_timeout(Some(Duration::from_secs(2)))?;
        Ok(Self(socket))
    }

    fn send(&self, host: &mut Host, data: &[u8], now: Instant) -> Result<()> {
        self.0.send(data)?;
        host.poll_at(now)
    }

    fn receive(&self) -> Result<Vec<u8>> {
        let mut bytes = [0; DATAGRAM_LIMIT + 1];
        let len = self.0.recv(&mut bytes)?;
        Ok(bytes[..len].to_vec())
    }

    fn join(&self, host: &mut Host, link: &mut Link, now: Instant) -> Result<()> {
        for update in [Update::Challenge, Update::Accepted] {
            self.send(host, &link.join()?, now)?;
            assert_eq!(link.receive(&self.receive()?)?, update);
        }
        self.send(host, &link.retry()?, now)
    }
}

#[test]
fn reconnect_rebinds_only_after_proof_and_rejects_stale_handshakes() -> Result<()> {
    let mut host = lobby()?;
    let now = Instant::now();
    let mut link = Link::new([1; 16], "Bravo", false);
    let first = Path::open(&host)?;
    let next = Path::open(&host)?;
    let other = Path::open(&host)?;
    let hello = link.hello()?;
    first.send(&mut host, &hello, now)?;
    let challenge = first.receive()?;
    assert_eq!(link.receive(&challenge)?, Update::Challenge);
    let enter = link.join()?;
    first.send(&mut host, &enter, now)?;
    let welcome = first.receive()?;
    first.send(&mut host, &hello, now)?;
    assert_eq!(challenge, first.receive()?);
    first.send(&mut host, &enter, now)?;
    assert_eq!(welcome, first.receive()?);
    assert_eq!(link.receive(&welcome)?, Update::Accepted);
    first.send(&mut host, &link.retry()?, now)?;
    let old_leave = link.leave()?.unwrap();
    let old_move = link.command(
        2,
        Command {
            mx: 1,
            dash: true,
            ..Default::default()
        },
    )?;
    first.send(&mut host, &old_move, now)?;
    assert_eq!(host.active(), 2);

    let request = link.reconnect([2; 16])?;
    assert_eq!(link.receive(&welcome)?, Update::Ignore);
    assert_eq!(link.receive(&challenge)?, Update::Ignore);
    let mut invalid = request.clone();
    *invalid.last_mut().unwrap() ^= 1;
    next.send(&mut host, &invalid, now)?;
    assert!(host.pending.is_empty());

    next.send(&mut host, &request, now)?;
    let issued = next.receive()?;
    assert_eq!(link.receive(&issued)?, Update::Challenge);
    let proof = link.join()?;
    let mut forged = proof.clone();
    *forged.last_mut().unwrap() ^= 1;
    next.send(&mut host, &forged, now)?;
    next.send(&mut host, &enter, now)?;
    other.send(&mut host, &request, now)?;
    other.send(&mut host, &proof, now)?;
    assert_eq!(link.receive(&other.receive()?)?, Update::Challenge);
    let other_proof = link.join()?;
    assert_ne!(other_proof, proof);
    assert_eq!(host.active(), 2);
    assert_eq!(host.pending.len(), 2);

    assert_eq!(link.receive(&issued)?, Update::Challenge);
    next.send(&mut host, &proof, now)?;
    let confirmed = next.receive()?;
    assert!(host.pending.is_empty());
    assert_eq!(host.active(), 1);
    let mut forged = confirmed.clone();
    *forged.last_mut().unwrap() ^= 1;
    assert_eq!(link.receive(&forged)?, Update::Ignore);
    next.send(&mut host, &request, now)?;
    assert_eq!(issued, next.receive()?);
    next.send(&mut host, &proof, now)?;
    assert_eq!(confirmed, next.receive()?);
    assert_eq!(link.receive(&confirmed)?, Update::Accepted);
    assert_eq!(link.receive(&confirmed)?, Update::Ignore);
    assert_ne!(link.leave()?.unwrap(), old_leave);

    other.send(&mut host, &other_proof, now)?;
    next.send(&mut host, &old_move, now)?;
    next.send(&mut host, &old_leave, now)?;
    first.send(&mut host, &old_move, now)?;
    first.send(&mut host, &old_leave, now)?;
    first.send(&mut host, &enter, now)?;
    first.send(&mut host, &hello, now)?;
    assert_eq!(host.active(), 1);
    assert_eq!(host.connections(), 1);
    next.send(&mut host, &link.retry()?, now)?;
    assert_eq!(host.active(), 2);
    assert_eq!(
        host.clients.values_mut().next().unwrap().peer.command(2),
        Command::default()
    );
    next.send(&mut host, &proof, now)?;
    assert_eq!(host.active(), 2);
    let _ = link.reconnect([3; 16])?;
    next.join(&mut host, &mut link, now)?;
    other.send(&mut host, &request, now)?;
    other.send(&mut host, &other_proof, now)?;
    assert_eq!(host.active(), 2);
    next.send(&mut host, &link.leave()?.unwrap(), now)?;
    assert!(host.frame().players[1].bot);
    assert_eq!(host.connections(), 0);
    Ok(())
}

#[test]
fn reconnect_preserves_the_electorate_and_rebuilds_scoped_state_after_timeout() -> Result<()> {
    let mut host = lobby()?;
    let now = Instant::now();
    let mut link = Link::new([2; 16], "Bravo", false);
    let first = Path::open(&host)?;
    first.join(&mut host, &mut link, now)?;
    for _ in 0..SNAPSHOT_INTERVAL {
        host.step(Command::default())?;
    }
    assert_eq!(link.receive(&first.receive()?)?, Update::Frame);
    for _ in 0..SNAPSHOT_INTERVAL {
        host.step(Command::default())?;
    }
    let old_world = first.receive()?;
    let grenade = link.command(
        host.frame().tick + 1,
        Command {
            fire: true,
            aim: host.frame().players[1].pos,
            weapon: Some(crate::arena::Weapon::Explosive),
            ..Default::default()
        },
    )?;
    first.send(&mut host, &grenade, now)?;
    host.step(Command::default())?;
    let late = now + SESSION_TIMEOUT;
    host.poll_at(late)?;
    assert_eq!(host.active(), 1);
    assert_eq!(host.connections(), 1);
    let stranger = Path::open(&host)?;
    let mut fake = Link::new([90; 16], "Bravo", false);
    stranger.send(&mut host, &fake.join()?, late)?;
    assert_eq!(fake.receive(&stranger.receive()?)?, Update::Challenge);
    stranger.send(&mut host, &fake.join()?, late)?;
    assert_eq!(
        fake.receive(&stranger.receive()?)?,
        Update::Rejected(Refusal::Full)
    );
    first.send(&mut host, &link.leave()?.unwrap(), late)?;
    assert_eq!(host.connections(), 1);

    for _ in 0..(4 * crate::arena::HZ) {
        host.step(Command::default())?;
    }
    assert_eq!(host.frame().phase, Phase::Live);
    let map = if host.frame().map == 0 { 2 } else { 0 };
    host.step(Command {
        vote: VoteCommand::Map(map),
        ..Default::default()
    })?;
    let before = host.frame().clone();
    assert!(before.objectives.vote.unwrap().eligible(1));
    assert_ne!(before.players[1].score, 0);
    assert_eq!(before.players[1].deaths, 1);
    let next = Path::open(&host)?;
    link.reconnect([4; 16])?;
    next.join(&mut host, &mut link, late)?;
    assert_eq!(link.receive(&old_world)?, Update::Ignore);
    assert_eq!(host.active(), 2);
    assert_eq!(host.frame(), &before);
    assert_eq!(link.seat, Some(1));
    while !host.frame().tick.is_multiple_of(SNAPSHOT_INTERVAL) {
        host.step(Command::default())?;
    }
    assert_eq!(link.receive(&next.receive()?)?, Update::Frame);
    assert_eq!(link.client.feed(), Feed::Playing(1));
    let frame = link.client.latest().unwrap();
    let (scoped, _) = perspective(host.frame(), 1);
    assert_eq!(frame.players, scoped.players);
    assert_eq!(frame.objectives.vote, before.objectives.vote);
    assert_eq!(frame.tick, host.frame().tick);
    let approve = link.command(
        frame.tick + 1,
        Command {
            vote: VoteCommand::Yes,
            ..Default::default()
        },
    )?;
    next.send(&mut host, &approve, late)?;
    host.step(Command::default())?;
    assert_eq!(host.frame().objectives.next_map, Some(map));
    assert_eq!(&host.finish()?.unwrap().verify()?, host.frame());
    Ok(())
}

#[test]
fn reconnect_expires_unanswered_challenges_and_releases_abandoned_seats() -> Result<()> {
    let mut host = lobby()?;
    let now = Instant::now();
    let mut link = Link::new([1; 16], "Bravo", false);
    assert!(link.reconnect([2; 16]).is_err());
    let first = Path::open(&host)?;
    first.join(&mut host, &mut link, now)?;
    let next = Path::open(&host)?;
    let request = link.reconnect([2; 16])?;
    next.send(&mut host, &request, now)?;
    assert_eq!(link.receive(&next.receive()?)?, Update::Challenge);
    let expired = link.join()?;
    next.send(&mut host, &expired, now + CHALLENGE_TIMEOUT)?;
    assert!(host.pending.is_empty());
    assert_eq!(host.active(), 2);

    next.send(&mut host, &link.retry()?, now + CHALLENGE_TIMEOUT)?;
    assert_eq!(link.receive(&next.receive()?)?, Update::Challenge);
    assert_ne!(expired, link.join()?);
    next.send(&mut host, &expired, now + CHALLENGE_TIMEOUT)?;
    assert_eq!(host.active(), 2);
    let end = now + RECONNECT_TIMEOUT;
    next.send(&mut host, &request, end)?;
    assert_eq!(
        link.receive(&next.receive()?)?,
        Update::Rejected(Refusal::Expired)
    );
    assert_eq!(host.connections(), 0);
    assert!(host.frame().players[1].bot);
    let mut replacement = Link::new([3; 16], "Charlie", false);
    next.join(&mut host, &mut replacement, end)?;
    first.send(&mut host, &expired, end)?;
    assert_eq!(host.frame().players[1].name, "Charlie");
    assert_eq!(host.active(), 2);
    Ok(())
}

#[test]
fn reconnect_cannot_overturn_a_kick_after_the_challenge() -> Result<()> {
    let now = Instant::now();
    let mut settings = Settings::new(Mode::Lives);
    settings.seats = 3;
    let mut host = Host::bind(LOCAL, settings, Some("Alpha"), true)?;
    let voter = Path::open(&host)?;
    let mut voter_link = Link::new([1; 16], "Bravo", false);
    voter.join(&mut host, &mut voter_link, now)?;
    let old = Path::open(&host)?;
    let mut target = Link::new([2; 16], "Charlie", false);
    old.join(&mut host, &mut target, now)?;
    host.step(Command {
        vote: VoteCommand::Kick(2),
        ..Command::default()
    })?;
    assert!(host.frame().objectives.vote.unwrap().eligible(2));
    let next = Path::open(&host)?;
    next.send(&mut host, &target.reconnect([3; 16])?, now)?;
    assert_eq!(target.receive(&next.receive()?)?, Update::Challenge);
    let approve = voter_link.command(
        2,
        Command {
            vote: VoteCommand::Yes,
            ..Command::default()
        },
    )?;
    voter.send(&mut host, &approve, now)?;
    host.step(Command::default())?;
    assert!(host.frame().players[2].kicked);
    next.send(&mut host, &target.join()?, now)?;
    assert_eq!(
        target.receive(&next.receive()?)?,
        Update::Rejected(Refusal::Kicked)
    );
    assert_eq!(host.active(), 2);
    assert_eq!(host.connections(), 1);
    assert!(!host.frame().players[2].connected);
    assert_eq!(&host.finish()?.unwrap().verify()?, host.frame());
    Ok(())
}
