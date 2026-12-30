use super::browser_flow::{self, SocketState};
use bulanci_core::transport::Packet;
use std::{
    cell::RefCell,
    collections::VecDeque,
    io,
    net::{Ipv4Addr, SocketAddr},
    rc::Rc,
};
use wasm_bindgen::{closure::Closure, JsCast, JsValue};
use web_sys::{BinaryType, MessageEvent, WebSocket};

fn invalid(reason: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, reason)
}

fn js_error(error: JsValue) -> io::Error {
    io::Error::other(error.as_string().unwrap_or_else(|| format!("{error:?}")))
}

pub fn random_token() -> io::Result<[u8; 16]> {
    let mut token: [u8; 16] = [0; 16];
    web_sys::window()
        .ok_or_else(|| invalid("no browser window"))?
        .crypto()
        .map_err(js_error)?
        .get_random_values_with_u8_array(&mut token)
        .map_err(js_error)?;
    Ok(token)
}

pub struct BrowserSocket {
    socket: WebSocket,
    remote: SocketAddr,
    queue: Rc<RefCell<VecDeque<Vec<u8>>>>,
    _on_message: Closure<dyn FnMut(MessageEvent)>,
}

impl BrowserSocket {
    pub fn new(remote: SocketAddr, custom: Option<&str>, max_packet: usize) -> io::Result<Self> {
        let url = if let Some(url) = custom {
            if !url.starts_with("ws://") && !url.starts_with("wss://") {
                return Err(invalid("Expected a WebSocket URL"));
            }
            url.to_owned()
        } else {
            let port = remote
                .port()
                .checked_add(1)
                .ok_or_else(|| invalid("invalid gateway port"))?;
            let endpoint = SocketAddr::new(remote.ip(), port);
            let secure = web_sys::window()
                .and_then(|w| w.location().protocol().ok())
                .as_deref()
                == Some("https:");
            format!("{}://{endpoint}", if secure { "wss" } else { "ws" })
        };
        let socket = WebSocket::new(&url).map_err(js_error)?;
        socket.set_binary_type(BinaryType::Arraybuffer);
        let queue = Rc::new(RefCell::new(VecDeque::new()));
        let incoming = queue.clone();
        let handler = Closure::wrap(Box::new(move |event: MessageEvent| {
            let Ok(buffer) = event.data().dyn_into::<js_sys::ArrayBuffer>() else {
                return;
            };
            let bytes = js_sys::Uint8Array::new(&buffer);
            if bytes.length() as usize <= max_packet {
                browser_flow::enqueue(&mut incoming.borrow_mut(), bytes.to_vec());
            }
        }) as Box<dyn FnMut(MessageEvent)>);
        socket.set_onmessage(Some(handler.as_ref().unchecked_ref()));
        Ok(Self {
            socket,
            remote,
            queue,
            _on_message: handler,
        })
    }

    pub fn local_addr(&self) -> io::Result<SocketAddr> {
        Ok((Ipv4Addr::UNSPECIFIED, 0).into())
    }

    pub(crate) fn send_raw(&self, bytes: &[u8]) -> io::Result<()> {
        if self.writable() {
            self.socket.send_with_u8_array(bytes).map_err(js_error)?;
        }
        Ok(())
    }

    pub(super) fn state(&self) -> SocketState {
        if !self.queue.borrow().is_empty() {
            return SocketState::Pending;
        }
        match self.socket.ready_state() {
            WebSocket::OPEN => SocketState::Open,
            WebSocket::CLOSING | WebSocket::CLOSED => SocketState::Closed,
            _ => SocketState::Pending,
        }
    }

    pub fn writable(&self) -> bool {
        self.socket.ready_state() == WebSocket::OPEN
            && browser_flow::writable(self.socket.buffered_amount())
    }

    pub fn reopen(&self, max_packet: usize) -> io::Result<Self> {
        Self::new(self.remote, Some(&self.socket.url()), max_packet)
    }
}

pub fn send(socket: &BrowserSocket, packet: &Packet) -> io::Result<()> {
    let ws = &socket.socket;
    if ws.ready_state() == WebSocket::OPEN && browser_flow::can_send(ws.buffered_amount(), packet) {
        ws.send_with_u8_array(&packet.encode()?).map_err(js_error)?;
    }
    Ok(())
}

pub fn receive(
    socket: &BrowserSocket,
    buffer: &mut [u8],
) -> io::Result<Option<(usize, SocketAddr)>> {
    if let Some(bytes) = socket.queue.borrow_mut().pop_front() {
        buffer
            .get_mut(..bytes.len())
            .ok_or_else(|| invalid("packet too long"))?
            .copy_from_slice(&bytes);
        return Ok(Some((bytes.len(), socket.remote)));
    }
    Ok(None)
}

impl Drop for BrowserSocket {
    fn drop(&mut self) {
        self.socket.set_onmessage(None);
        let _ = self.socket.close();
    }
}
