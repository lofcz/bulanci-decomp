use super::{wire_id, Packet, Token};
use blake2::{
    digest::{KeyInit, Mac},
    Blake2sMac256,
};

pub(super) type Tag = [u8; 32];

pub(crate) struct Session {
    pub id: Token,
    pub secret: Token,
}

impl Session {
    fn authenticate(&self, stage: &[u8], nonce: Token) -> Blake2sMac256 {
        let mut mac = <Blake2sMac256 as KeyInit>::new_from_slice(&self.secret)
            .expect("fixed size session key");
        mac.update(b"OBAN resume");
        mac.update(stage);
        mac.update(&wire_id());
        mac.update(&self.id);
        mac.update(&nonce);
        mac
    }

    pub(super) fn request(&self, nonce: Token) -> Packet<'static> {
        Packet::Resume {
            session: self.id,
            nonce,
            tag: self
                .authenticate(b"request", nonce)
                .finalize()
                .into_bytes()
                .into(),
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn requested(&self, nonce: Token, tag: Tag) -> bool {
        self.authenticate(b"request", nonce)
            .verify_slice(&tag)
            .is_ok()
    }

    fn proof(&self, nonce: Token, cookie: Token) -> Blake2sMac256 {
        let mut mac = self.authenticate(b"enter", nonce);
        mac.update(&cookie);
        mac
    }

    pub(super) fn enter(&self, nonce: Token, cookie: Token) -> Packet<'static> {
        Packet::ResumeEnter {
            nonce,
            cookie,
            tag: self.proof(nonce, cookie).finalize().into_bytes().into(),
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn authorized(&self, nonce: Token, cookie: Token, tag: Tag) -> bool {
        self.proof(nonce, cookie).verify_slice(&tag).is_ok()
    }

    fn confirmation(&self, nonce: Token, cookie: Token, key: Token) -> Blake2sMac256 {
        let mut mac = self.authenticate(b"restored", nonce);
        mac.update(&cookie);
        mac.update(&key);
        mac
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn restored(&self, nonce: Token, cookie: Token, key: Token) -> Packet<'static> {
        Packet::Restored {
            nonce,
            cookie,
            key,
            tag: self
                .confirmation(nonce, cookie, key)
                .finalize()
                .into_bytes()
                .into(),
        }
    }

    pub(super) fn confirmed(&self, nonce: Token, cookie: Token, key: Token, tag: Tag) -> bool {
        self.confirmation(nonce, cookie, key)
            .verify_slice(&tag)
            .is_ok()
    }
}
