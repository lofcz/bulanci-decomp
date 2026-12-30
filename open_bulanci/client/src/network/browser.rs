use std::{
    collections::VecDeque,
    io,
    net::{Ipv4Addr, SocketAddr},
};

fn invalid(reason: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, reason)
}
use std::{cell::RefCell, rc::Rc};
use wasm_bindgen::{closure::Closure, JsCast, JsValue};
use web_sys::{BinaryType, MessageEvent, WebSocket};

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
            let mut queue = incoming.borrow_mut();
            if bytes.length() as usize <= max_packet && queue.len() < 512 {
                queue.push_back(bytes.to_vec());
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
}

pub fn send(socket: &BrowserSocket, bytes: &[u8]) -> io::Result<()> {
    let ws = &socket.socket;
    match ws.ready_state() {
        WebSocket::CONNECTING => Ok(()),
        WebSocket::OPEN if ws.buffered_amount() < 262144 => {
            ws.send_with_u8_array(bytes).map_err(js_error)
        }
        WebSocket::OPEN => Ok(()),
        _ => Err(io::Error::new(
            io::ErrorKind::ConnectionAborted,
            "WebSocket closed",
        )),
    }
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
    if socket.socket.ready_state() == WebSocket::CLOSED {
        return Err(io::Error::new(
            io::ErrorKind::ConnectionAborted,
            "WebSocket closed",
        ));
    }
    Ok(None)
}

impl Drop for BrowserSocket {
    fn drop(&mut self) {
        self.socket.set_onmessage(None);
        let _ = self.socket.close();
    }
}
