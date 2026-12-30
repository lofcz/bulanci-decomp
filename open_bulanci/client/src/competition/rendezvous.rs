use anyhow::Result;
use bulanci_core::arena::{wire::broker::Rendezvous, DEFAULT_PORT};
use bulanci_core::transport::{Route, BROKER_PORT, DATAGRAM_LIMIT};
use std::io;
use std::net::SocketAddr;
use web_time::Instant;

#[cfg(target_arch = "wasm32")]
pub(super) use crate::network::browser::random_token;
#[cfg(target_arch = "wasm32")]
use crate::network::browser::{self, BrowserSocket as Transport};
#[cfg(not(target_arch = "wasm32"))]
pub(super) use bulanci_core::transport::random_token;
#[cfg(not(target_arch = "wasm32"))]
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, UdpSocket as Transport};

pub(super) struct Socket {
    transport: Transport,
    target: SocketAddr,
    rendezvous: Option<Rendezvous>,
    pending: Option<Vec<u8>>,
}

#[cfg(not(target_arch = "wasm32"))]
fn open(address: &str, port: u16) -> Result<(Transport, SocketAddr)> {
    let server = crate::gameplay::resolve(address, port)?;
    let local = if server.is_ipv4() {
        IpAddr::V4(Ipv4Addr::UNSPECIFIED)
    } else {
        IpAddr::V6(Ipv6Addr::UNSPECIFIED)
    };
    let socket = bulanci_core::arena::wire::bind_udp(SocketAddr::new(local, 0))?;
    Ok((socket, server))
}

#[cfg(target_arch = "wasm32")]
fn open(address: &str, port: u16) -> Result<(Transport, SocketAddr)> {
    let secure = web_sys::window()
        .and_then(|window| window.location().protocol().ok())
        .as_deref()
        == Some("https:");
    let url = crate::gameplay::gateway_url(address, port, secure)?;
    let remote = SocketAddr::from(([0, 0, 0, 0], port));
    Ok((Transport::new(remote, Some(&url), DATAGRAM_LIMIT)?, remote))
}

#[cfg(not(target_arch = "wasm32"))]
fn send(socket: &Transport, addr: SocketAddr, bytes: &[u8]) -> io::Result<()> {
    match socket.send_to(bytes, addr) {
        Ok(_) => Ok(()),
        #[cfg(target_os = "android")]
        Err(e) if e.kind() == io::ErrorKind::PermissionDenied => Ok(()),
        Err(e)
            if matches!(
                e.kind(),
                io::ErrorKind::WouldBlock
                    | io::ErrorKind::ConnectionReset
                    | io::ErrorKind::ConnectionRefused
                    | io::ErrorKind::HostUnreachable
                    | io::ErrorKind::NetworkUnreachable
            ) =>
        {
            Ok(())
        }
        Err(e) => Err(e),
    }
}

#[cfg(target_arch = "wasm32")]
fn send(socket: &Transport, _: SocketAddr, bytes: &[u8]) -> io::Result<()> {
    socket.send_raw(bytes)
}

impl Socket {
    pub fn new(address: &str, room: Option<&str>) -> Result<Self> {
        let (transport, target) = open(
            address,
            if room.is_some() {
                BROKER_PORT
            } else {
                DEFAULT_PORT
            },
        )?;
        let rendezvous = room
            .map(|name| {
                Rendezvous::new(
                    target,
                    name,
                    random_token()?,
                    cfg!(target_arch = "wasm32"),
                    Instant::now(),
                )
            })
            .transpose()?;
        Self::start(transport, target, rendezvous)
    }

    #[cfg(target_arch = "wasm32")]
    pub fn hosted(
        address: &str,
        room: &str,
        settings: bulanci_core::arena::Settings,
        watch: bool,
    ) -> Result<Self> {
        let (transport, target) = open(address, BROKER_PORT)?;
        let rendezvous = Rendezvous::hosted(
            target,
            room,
            random_token()?,
            settings,
            watch,
            Instant::now(),
        )?;
        Self::start(transport, target, Some(rendezvous))
    }

    fn start(
        transport: Transport,
        target: SocketAddr,
        rendezvous: Option<Rendezvous>,
    ) -> Result<Self> {
        let mut socket = Self {
            transport,
            target,
            rendezvous,
            pending: None,
        };
        socket.poll()?;
        Ok(socket)
    }

    pub fn reopen(&mut self, address: &str, room: Option<&str>) -> Result<()> {
        #[cfg(target_arch = "wasm32")]
        if let Some(path) = self.rendezvous.as_mut().filter(|p| p.managed_owner()) {
            self.transport = self.transport.reopen(DATAGRAM_LIMIT)?;
            self.pending = None;
            path.rebind(Instant::now());
            return self.poll();
        }
        *self = Self::new(address, room)?;
        Ok(())
    }

    pub fn managed_owner(&self) -> bool {
        self.rendezvous
            .as_ref()
            .is_some_and(Rendezvous::managed_owner)
    }

    pub fn route(&self) -> Route {
        self.rendezvous.as_ref().map_or(Route::Direct, |r| {
            r.route(Instant::now()).unwrap_or(Route::Probing)
        })
    }

    pub fn poll(&mut self) -> Result<()> {
        if let Some(room) = &mut self.rendezvous {
            room.poll(Instant::now(), |addr, data| {
                send(&self.transport, addr, data)
            })?;
        }
        Ok(())
    }

    pub fn send(&mut self, data: &[u8]) -> Result<()> {
        if let Some(room) = &self.rendezvous {
            if let Some((addr, bytes)) = room.outgoing(data, Instant::now())? {
                send(&self.transport, addr, &bytes)?;
            } else {
                self.pending = Some(data.to_vec());
            }
        } else {
            send(&self.transport, self.target, data)?;
        }
        Ok(())
    }

    pub fn recv(&mut self, buf: &mut [u8; DATAGRAM_LIMIT + 1]) -> Result<Option<usize>> {
        #[cfg(target_arch = "wasm32")]
        use browser::receive;
        #[cfg(not(target_arch = "wasm32"))]
        use bulanci_core::transport::receive;
        let Some((size, from)) = receive(&self.transport, buf)? else {
            return Ok(None);
        };
        if let Some(room) = &mut self.rendezvous {
            let payload = room.receive(from, &buf[..size], Instant::now(), |addr, bytes| {
                send(&self.transport, addr, bytes)
            })?;
            if let Some(data) = payload {
                let len = data.len();
                buf.copy_within(size - len..size, 0);
                return Ok(Some(len));
            }
            if room.route(Instant::now()).is_some() {
                if let Some(data) = self.pending.take() {
                    self.send(&data)?;
                }
            }
            return Ok(Some(0));
        }
        Ok(Some(if from == self.target { size } else { 0 }))
    }
}

impl Drop for Socket {
    fn drop(&mut self) {
        if let Some(room) = &self.rendezvous {
            if let Ok((addr, data)) = room.unregister() {
                let _ = send(&self.transport, addr, &data);
            }
        }
    }
}
