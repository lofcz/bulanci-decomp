use bulanci_core::arena::wire::{
    self,
    broker::{self, Envelope, Hosting},
};
use bulanci_core::transport::{
    receive, send, Message as GameMessage, Packet, Token, DATAGRAM_LIMIT, SESSION_TIMEOUT,
};
use std::io::{self, Read, Write};
use std::net::{Ipv4Addr, Ipv6Addr, SocketAddr, TcpListener, TcpStream, UdpSocket};
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};
use tungstenite::{
    accept_with_config, protocol::WebSocketConfig, Error, HandshakeError, Message, WebSocket,
};

const MAX_SOCKETS: usize = bulanci_core::arena::MAX_PLAYERS + 32;
const HANDSHAKE_TIMEOUT: Duration = Duration::from_secs(3);
const POLL_INTERVAL: Duration = Duration::from_millis(1);

pub struct WebSocketGateway {
    listener: TcpListener,
    target: SocketAddr,
    running: Arc<AtomicBool>,
    workers: Vec<JoinHandle<()>>,
}

impl WebSocketGateway {
    pub fn bind(addr: SocketAddr, mut target: SocketAddr) -> io::Result<Self> {
        if target.ip().is_unspecified() {
            target.set_ip(if target.is_ipv4() {
                Ipv4Addr::LOCALHOST.into()
            } else {
                Ipv6Addr::LOCALHOST.into()
            });
        }
        let listener = TcpListener::bind(addr)?;
        listener.set_nonblocking(true)?;
        Ok(Self {
            listener,
            target,
            running: Arc::new(AtomicBool::new(true)),
            workers: Vec::new(),
        })
    }

    pub fn local_addr(&self) -> io::Result<SocketAddr> {
        self.listener.local_addr()
    }

    pub fn poll(&mut self) -> io::Result<()> {
        self.workers.retain(|worker| !worker.is_finished());
        while self.workers.len() < MAX_SOCKETS {
            let (stream, _) = match self.listener.accept() {
                Ok(pair) => pair,
                Err(err) if err.kind() == io::ErrorKind::WouldBlock => break,
                Err(err) => return Err(err),
            };
            let running = self.running.clone();
            let target = self.target;
            self.workers
                .push(
                    thread::Builder::new()
                        .name("websocket".into())
                        .spawn(move || {
                            let _ = bridge(stream, target, running);
                        })?,
                );
        }
        Ok(())
    }
}

impl Drop for WebSocketGateway {
    fn drop(&mut self) {
        self.running.store(false, Ordering::Release);
        for worker in self.workers.drain(..) {
            let _ = worker.join();
        }
    }
}

struct Peer {
    socket: UdpSocket,
    target: SocketAddr,
    detach: Option<Packet>,
    lease: Option<Token>,
    pending_host: Option<Token>,
    arena_lease: Option<Token>,
}

impl Peer {
    fn connect(target: SocketAddr) -> io::Result<Self> {
        let socket = UdpSocket::bind((target.ip(), 0))?;
        socket.connect(target)?;
        socket.set_nonblocking(true)?;
        Ok(Self {
            socket,
            target,
            detach: None,
            lease: None,
            pending_host: None,
            arena_lease: None,
        })
    }

    fn arena_control(&mut self, mut packet: Packet) -> io::Result<bool> {
        match &mut packet {
            Packet::Find {
                key, relay_only, ..
            }
            | Packet::Refresh {
                key, relay_only, ..
            } if self.arena_lease.is_none_or(|lease| lease == *key) => {
                *relay_only = true;
                self.arena_lease = Some(*key);
            }
            Packet::Unregister { key } if self.arena_lease == Some(*key) => self.arena_lease = None,
            _ => return Ok(false),
        }
        self.socket.send(&broker::control(&packet)?)?;
        Ok(true)
    }

    fn forward(&mut self, mut packet: Packet) -> io::Result<()> {
        match &mut packet {
            Packet::Create { key, .. } => self.pending_host = Some(*key),
            Packet::Find {
                key, relay_only, ..
            } => {
                *relay_only = true;
                self.lease = Some(*key);
            }
            Packet::Refresh {
                key,
                ticket,
                relay_only,
                ..
            } => {
                *relay_only = true;
                self.lease = Some(*key);
                self.track_relay(*ticket, 0);
            }
            Packet::Direct {
                ticket,
                round,
                message: GameMessage::Accept { .. } | GameMessage::Join | GameMessage::Resume { .. },
            } => {
                self.detach = Some(Packet::Direct {
                    ticket: *ticket,
                    round: *round,
                    message: GameMessage::Detached,
                });
            }
            Packet::Relay {
                ticket,
                round,
                message: GameMessage::Accept { .. } | GameMessage::Join,
            } => self.track_relay(*ticket, *round),
            Packet::Direct {
                message: GameMessage::Leave,
                ..
            }
            | Packet::Relay {
                message: GameMessage::Leave,
                ..
            } => self.detach = None,
            Packet::Unregister { key }
                if self.lease == Some(*key) || self.pending_host == Some(*key) =>
            {
                self.lease = None;
                self.pending_host = None;
                self.detach = None;
            }
            _ => {}
        }
        send(&self.socket, self.target, &packet)
    }

    fn track_relay(&mut self, ticket: Token, round: u32) {
        self.detach = Some(Packet::Relay {
            ticket,
            round,
            message: GameMessage::Detached,
        });
    }

    fn deliver<S: Read + Write>(&mut self, ws: &mut WebSocket<S>) -> io::Result<()> {
        if !written(ws.flush())? {
            return Ok(());
        }
        let mut bytes = [0; DATAGRAM_LIMIT + 1];
        for _ in 0..64 {
            let Some((n, _)) = receive(&self.socket, &mut bytes)? else {
                break;
            };
            if self.detach.is_none() && (self.lease.is_some() || self.pending_host.is_some()) {
                if let Some(Packet::Offer { key, ticket, .. }) = Packet::decode(&bytes[..n]) {
                    if self.lease == Some(key) || self.pending_host == Some(key) {
                        self.lease = Some(key);
                        self.pending_host = None;
                        self.track_relay(ticket, 0);
                    }
                }
            }
            if !written(ws.send(Message::Binary(bytes[..n].to_vec())))? {
                break;
            }
        }
        Ok(())
    }
}

impl Drop for Peer {
    fn drop(&mut self) {
        if let Some(key) = self.arena_lease {
            if let Ok(data) = (Hosting::Detached { key }).encode() {
                let _ = self.socket.send(&data);
            }
        }
        if let Some(packet) = &self.detach {
            let _ = send(&self.socket, self.target, packet);
        } else if let Some(key) = self.lease {
            let _ = send(&self.socket, self.target, &Packet::Unregister { key });
        }
    }
}

fn written(result: Result<(), Error>) -> io::Result<bool> {
    match result {
        Ok(()) => Ok(true),
        Err(Error::Io(e)) if e.kind() == io::ErrorKind::WouldBlock => Ok(false),
        Err(e) => Err(io::Error::other(e.to_string())),
    }
}

fn bridge(stream: TcpStream, target: SocketAddr, running: Arc<AtomicBool>) -> io::Result<()> {
    stream.set_nodelay(true)?;
    stream.set_nonblocking(true)?;
    let config = WebSocketConfig {
        max_frame_size: Some(DATAGRAM_LIMIT),
        max_message_size: Some(DATAGRAM_LIMIT),
        write_buffer_size: 0,
        max_write_buffer_size: 128 * DATAGRAM_LIMIT,
        ..Default::default()
    };
    let deadline = Instant::now() + HANDSHAKE_TIMEOUT;
    let mut handshake = accept_with_config(stream, Some(config));
    let mut ws = loop {
        match handshake {
            Ok(ws) => break ws,
            Err(HandshakeError::Interrupted(pending)) => {
                if !running.load(Ordering::Acquire) || Instant::now() >= deadline {
                    return Ok(());
                }
                thread::sleep(POLL_INTERVAL);
                handshake = pending.handshake();
            }
            Err(HandshakeError::Failure(error)) => return Err(io::Error::other(error.to_string())),
        }
    };
    let mut peer = Peer::connect(target)?;
    let mut last_input = Instant::now();
    while running.load(Ordering::Acquire) && last_input.elapsed() < SESSION_TIMEOUT {
        for _ in 0..64 {
            match ws.read() {
                Ok(Message::Binary(data)) => {
                    let control = match Envelope::decode(&data) {
                        Some(Envelope::Control(bytes)) => Some(bytes),
                        Some(Envelope::Hosting(Hosting::Create { key, .. }))
                            if peer.arena_lease.is_none_or(|lease| lease == key) =>
                        {
                            peer.arena_lease = Some(key);
                            peer.socket.send(&data)?;
                            last_input = Instant::now();
                            continue;
                        }
                        envelope => {
                            let payload = match envelope {
                                Some(Envelope::Data {
                                    relay: true, bytes, ..
                                }) if peer.arena_lease.is_some() => Some(bytes),
                                Some(_) => continue,
                                None if data.starts_with(wire::PROTOCOL) => Some(data.as_slice()),
                                None => None,
                            };
                            if let Some(bytes) = payload {
                                if wire::Packet::decode(bytes).is_some_and(|p| p.from_guest()) {
                                    peer.socket.send(&data)?;
                                    last_input = Instant::now();
                                }
                                continue;
                            }
                            None
                        }
                    };
                    let bytes = control.unwrap_or(&data);
                    let Some(packet) = Packet::decode(bytes) else {
                        if let Some(reply) = Packet::rejection(bytes) {
                            if !written(ws.flush())? || !written(ws.send(Message::Binary(reply)))? {
                                break;
                            }
                        }
                        continue;
                    };
                    if control.is_some() {
                        if !peer.arena_control(packet)? {
                            continue;
                        }
                    } else {
                        peer.forward(packet)?;
                    }
                    last_input = Instant::now();
                }
                Ok(Message::Close(_)) => {
                    let _ = ws.flush();
                    return Ok(());
                }
                Ok(_) => {}
                Err(Error::Io(e)) if e.kind() == io::ErrorKind::WouldBlock => break,
                Err(_) => return Ok(()),
            }
        }
        peer.deliver(&mut ws)?;
        thread::sleep(POLL_INTERVAL);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use bulanci_core::transport::{random_token, CHUNK_BYTES};
    use std::io::Cursor;
    use tungstenite::protocol::Role;

    struct SlowReader {
        capacity: usize,
        bytes: Vec<u8>,
    }

    impl Read for SlowReader {
        fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
            Err(io::ErrorKind::WouldBlock.into())
        }
    }

    impl Write for SlowReader {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            if self.capacity == 0 {
                return Err(io::ErrorKind::WouldBlock.into());
            }
            let count = bytes.len().min(self.capacity);
            self.bytes.extend_from_slice(&bytes[..count]);
            self.capacity -= count;
            Ok(count)
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn interrupted_host_upload_resumes_but_a_partial_room_offer_uses_reconnect_grace() {
        use crate::Broker;
        use bulanci_core::levels::{LevelSource, STOCK_LEVELS};
        use bulanci_core::lockstep::MatchConfig;
        use bulanci_core::transport::{HostedGame, RECONNECT_GRACE};

        let mut broker = Broker::bind((Ipv4Addr::LOCALHOST, 0).into()).unwrap();
        let addr = broker.local_addr().unwrap();
        let source = LevelSource::stock(STOCK_LEVELS[0]).unwrap();
        let game = HostedGame {
            config: MatchConfig::for_source(&source).unwrap(),
            source,
            interactive: true,
        };
        let data = game.encode().unwrap();
        let create = Packet::Create {
            room: "browser".into(),
            key: random_token().unwrap(),
            chunks: data.len().div_ceil(CHUNK_BYTES) as u16,
        };
        let mut first = Peer::connect(addr).unwrap();
        first.forward(create.clone()).unwrap();
        broker.poll().unwrap();
        let transfer = *broker.uploads.keys().next().unwrap();
        drop(first);
        broker.poll().unwrap();
        assert!(broker.uploads.contains_key(&transfer));

        let mut peer = Peer::connect(addr).unwrap();
        peer.forward(create).unwrap();
        broker.poll().unwrap();
        let mut bytes = [0; DATAGRAM_LIMIT + 1];
        let (n, _) = receive(&peer.socket, &mut bytes).unwrap().unwrap();
        assert!(matches!(
            Packet::decode(&bytes[..n]),
            Some(Packet::UploadRequest { transfer: resumed, first: 0, .. }) if resumed == transfer
        ));
        for (index, chunk) in data.chunks(CHUNK_BYTES).enumerate() {
            peer.forward(Packet::Upload {
                transfer,
                index: index as u16,
                data: chunk.to_vec(),
            })
            .unwrap();
        }
        broker.poll().unwrap();
        assert_eq!(broker.hosted_count(), 1);
        let mut ws = WebSocket::from_raw_socket(
            SlowReader {
                capacity: 8,
                bytes: Vec::new(),
            },
            Role::Server,
            None,
        );
        peer.deliver(&mut ws).unwrap();
        assert_eq!(ws.get_ref().bytes.len(), 8);
        drop(peer);
        broker.poll().unwrap();
        let guest = broker.rooms["browser"].guests.values().next().unwrap();
        assert!(guest.detached);
        let deadline = guest.last_seen + RECONNECT_GRACE;
        broker.expire(deadline);
        broker.poll_hosted(deadline);
        assert_eq!(broker.hosted_count(), 0);
        assert!(broker.routes.is_empty());
    }

    #[test]
    fn partial_websocket_writes_resume_without_overflow_or_duplicate_chunks() {
        let host = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let mut peer = Peer::connect(host.local_addr().unwrap()).unwrap();
        let target = peer.socket.local_addr().unwrap();
        let ticket = random_token().unwrap();
        let mut ws = WebSocket::from_raw_socket(
            SlowReader {
                capacity: 8,
                bytes: Vec::new(),
            },
            Role::Server,
            Some(WebSocketConfig {
                write_buffer_size: 0,
                max_write_buffer_size: DATAGRAM_LIMIT,
                ..Default::default()
            }),
        );
        let chunks = [0, 1, 2].map(|index| Packet::Relay {
            ticket,
            round: 0,
            message: GameMessage::ReplayChunk {
                id: 1,
                tick: 30,
                index,
                count: 3,
                data: vec![index as u8; CHUNK_BYTES],
            },
        });
        for chunk in &chunks {
            send(&host, target, chunk).unwrap();
            peer.deliver(&mut ws).unwrap();
        }
        assert_eq!(ws.get_ref().bytes.len(), 8);
        ws.get_mut().capacity = DATAGRAM_LIMIT * chunks.len();
        peer.deliver(&mut ws).unwrap();
        let mut reader =
            WebSocket::from_raw_socket(Cursor::new(ws.get_ref().bytes.clone()), Role::Client, None);
        for chunk in chunks {
            assert_eq!(
                reader.read().unwrap(),
                Message::Binary(chunk.encode().unwrap())
            );
        }
        assert!(reader.read().is_err());
    }

    #[test]
    fn gateway_shutdown_interrupts_an_incomplete_upgrade() {
        let host = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let mut gateway =
            WebSocketGateway::bind((Ipv4Addr::LOCALHOST, 0).into(), host.local_addr().unwrap())
                .unwrap();
        let mut stream = TcpStream::connect(gateway.local_addr().unwrap()).unwrap();
        stream.write_all(b"GET / HTTP/1.1\r\n").unwrap();
        gateway.poll().unwrap();
        assert_eq!(gateway.workers.len(), 1);
        let start = Instant::now();
        drop(gateway);
        assert!(start.elapsed() < HANDSHAKE_TIMEOUT / 2);
    }
}
