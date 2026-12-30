use bulanci_core::transport::{
    receive, send, Message as GameMessage, Packet, Token, DATAGRAM_LIMIT, SESSION_TIMEOUT,
};
use std::io;
use std::net::{Ipv4Addr, Ipv6Addr, SocketAddr, TcpListener, TcpStream, UdpSocket};
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};
use tungstenite::{accept_with_config, protocol::WebSocketConfig, Error, Message};

const MAX_SOCKETS: usize = 64;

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
        })
    }

    fn forward(&mut self, mut packet: Packet) -> io::Result<()> {
        match &mut packet {
            Packet::Create { key, .. } => self.lease = Some(*key),
            Packet::Find {
                key, relay_only, ..
            }
            | Packet::Refresh {
                key, relay_only, ..
            } => {
                *relay_only = true;
                self.lease = Some(*key);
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
            } => {
                self.detach = Some(Packet::Relay {
                    ticket: *ticket,
                    round: *round,
                    message: GameMessage::Detached,
                });
            }
            Packet::Direct {
                message: GameMessage::Leave,
                ..
            }
            | Packet::Relay {
                message: GameMessage::Leave,
                ..
            } => self.detach = None,
            Packet::Unregister { key } if self.lease == Some(*key) => self.lease = None,
            _ => {}
        }
        send(&self.socket, self.target, &packet)
    }
}

impl Drop for Peer {
    fn drop(&mut self) {
        if let Some(packet) = &self.detach {
            let _ = send(&self.socket, self.target, packet);
        } else if let Some(key) = self.lease {
            let _ = send(&self.socket, self.target, &Packet::Unregister { key });
        }
    }
}

fn bridge(stream: TcpStream, target: SocketAddr, running: Arc<AtomicBool>) -> io::Result<()> {
    stream.set_nodelay(true)?;
    stream.set_nonblocking(false)?;
    stream.set_read_timeout(Some(Duration::from_secs(3)))?;
    stream.set_write_timeout(Some(Duration::from_secs(3)))?;
    let config = WebSocketConfig {
        max_frame_size: Some(DATAGRAM_LIMIT),
        max_message_size: Some(DATAGRAM_LIMIT),
        write_buffer_size: 0,
        max_write_buffer_size: 128 * DATAGRAM_LIMIT,
        ..Default::default()
    };
    let mut ws =
        accept_with_config(stream, Some(config)).map_err(|e| io::Error::other(e.to_string()))?;
    ws.get_mut().set_nonblocking(true)?;
    let mut peer = Peer::connect(target)?;
    let mut bytes = [0; DATAGRAM_LIMIT + 1];
    let mut last_input = Instant::now();
    while running.load(Ordering::Acquire) && last_input.elapsed() < SESSION_TIMEOUT {
        for _ in 0..64 {
            match ws.read() {
                Ok(Message::Binary(data)) => {
                    let Some(packet) = Packet::decode(&data) else {
                        if let Some(reply) = Packet::rejection(&data) {
                            ws.send(Message::Binary(reply))
                                .map_err(|e| io::Error::other(e.to_string()))?;
                        }
                        continue;
                    };
                    last_input = Instant::now();
                    peer.forward(packet)?;
                }
                Ok(Message::Close(_)) => return Ok(()),
                Ok(_) => {}
                Err(Error::Io(e)) if e.kind() == io::ErrorKind::WouldBlock => break,
                Err(_) => return Ok(()),
            }
        }
        for _ in 0..64 {
            let Some((n, _)) = receive(&peer.socket, &mut bytes)? else {
                break;
            };
            match ws.send(Message::Binary(bytes[..n].to_vec())) {
                Ok(()) => {}
                Err(Error::Io(e)) if e.kind() == io::ErrorKind::WouldBlock => break,
                Err(_) => return Ok(()),
            }
        }
        match ws.flush() {
            Ok(()) => {}
            Err(Error::Io(e)) if e.kind() == io::ErrorKind::WouldBlock => {}
            Err(_) => return Ok(()),
        }
        thread::sleep(Duration::from_millis(1));
    }
    Ok(())
}
