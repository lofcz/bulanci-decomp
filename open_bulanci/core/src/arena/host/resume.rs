use super::{transmit, Admission, Endpoint, Host, Peer, Refusal, Token};
use crate::transport::random_token;
use anyhow::Result;
use std::time::Instant;

impl Host {
    fn owner(&self, session: Token) -> Option<Endpoint> {
        self.clients
            .iter()
            .find_map(|(&addr, c)| (c.session.id == session).then_some(addr))
    }

    fn reject_removed(&self, addr: Endpoint, nonce: Token, session: Token) -> Result<()> {
        let reason = if self.kicked.values().any(|k| k.session == session) {
            Refusal::Kicked
        } else {
            Refusal::Expired
        };
        self.reject(addr, nonce, reason)
    }

    pub(super) fn resume(
        &mut self,
        addr: Endpoint,
        session: Token,
        nonce: Token,
        tag: [u8; 32],
        now: Instant,
    ) -> Result<()> {
        let Some(owner) = self.owner(session) else {
            return self.reject_removed(addr, nonce, session);
        };
        let c = &self.clients[&owner];
        if nonce == session || !c.session.requested(nonce, tag) {
            return Ok(());
        }
        if nonce == c.nonce {
            if addr == owner && !c.ready && !c.detached {
                self.challenge(addr, nonce, c.cookie)?;
            }
            return Ok(());
        }
        if self.kicked.contains_key(&addr) {
            return self.reject(addr, nonce, Refusal::Kicked);
        }
        if addr != owner && self.clients.contains_key(&addr) {
            return Ok(());
        }
        self.issue_challenge(addr, nonce, Admission::Resume { session }, now)
    }

    pub(super) fn restore(
        &mut self,
        addr: Endpoint,
        nonce: Token,
        cookie: Token,
        tag: [u8; 32],
        now: Instant,
    ) -> Result<()> {
        if let Some(c) = self.clients.get(&addr).filter(|c| c.nonce == nonce) {
            if !c.ready
                && !c.detached
                && c.cookie == cookie
                && c.session.authorized(nonce, cookie, tag)
            {
                self.restored(addr)?;
            }
            return Ok(());
        }
        let Some(request) = self
            .pending
            .get(&addr)
            .filter(|r| r.nonce == nonce && r.cookie == cookie)
        else {
            return Ok(());
        };
        let Admission::Resume { session } = request.admission else {
            return Ok(());
        };
        let Some(owner) = self.owner(session) else {
            return self.reject_removed(addr, nonce, session);
        };
        if (addr != owner && self.clients.contains_key(&addr))
            || self.kicked.contains_key(&addr)
            || !self.clients[&owner].session.authorized(nonce, cookie, tag)
        {
            return Ok(());
        }

        let key = random_token()?;
        self.pending
            .retain(|_, r| !matches!(r.admission, Admission::Resume{session:id} if id == session));
        let mut c = self.clients.remove(&owner).unwrap();
        c.key = key;
        c.nonce = nonce;
        c.cookie = cookie;
        c.seen = now;
        c.ready = false;
        c.detached = false;
        c.peer = Peer::new(c.seat);
        self.clients.insert(addr, c);
        self.restored(addr)
    }

    fn restored(&self, addr: Endpoint) -> Result<()> {
        let c = &self.clients[&addr];
        transmit(
            &self.socket,
            self.registration.as_ref(),
            addr,
            &c.session.restored(c.nonce, c.cookie, c.key),
        )?;
        Ok(())
    }
}
