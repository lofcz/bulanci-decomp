use bulanci_core::transport::{receive, send, Packet, DATAGRAM_LIMIT, SESSION_TIMEOUT};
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
    let socket = UdpSocket::bind((target.ip(), 0))?;
    socket.connect(target)?;
    socket.set_nonblocking(true)?;
    let mut bytes = [0; DATAGRAM_LIMIT + 1];
    let mut last_input = Instant::now();
    while running.load(Ordering::Acquire) && last_input.elapsed() < SESSION_TIMEOUT {
        for _ in 0..64 {
            match ws.read() {
                Ok(Message::Binary(data)) => {
                    let Some(mut packet) = Packet::decode(&data) else {
                        continue;
                    };
                    if let Packet::Find { relay_only, .. } = &mut packet {
                        *relay_only = true;
                    }
                    last_input = Instant::now();
                    send(&socket, target, &packet)?;
                }
                Ok(Message::Close(_)) => return Ok(()),
                Ok(_) => {}
                Err(Error::Io(e)) if e.kind() == io::ErrorKind::WouldBlock => break,
                Err(_) => return Ok(()),
            }
        }
        for _ in 0..64 {
            let Some((n, _)) = receive(&socket, &mut bytes)? else {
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
