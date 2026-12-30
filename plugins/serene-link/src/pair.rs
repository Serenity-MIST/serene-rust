//! Pairing: this computer shows a code, the phone reads it with its camera. In it stand where the computer is, the print of its
//! certificate and a secret that counts once and for some minutes. So the phone cannot be led to another computer, and nobody who does
//! not see the screen can pair.
use std::{net::{IpAddr, UdpSocket}, sync::Mutex, time::{Duration, Instant}};
use crate::{PORT, http::encode, store::{Store, secret}};

const LASTS: Duration = Duration::from_secs(600);

#[derive(Default)]
pub struct Pairing(Mutex<Option<(String, Instant)>>);

impl Pairing {
    /// A new secret; the one before is worth nothing any more.
    pub fn begin(&self) -> String {
        let s = secret(16);
        *self.0.lock().unwrap() = Some((s.clone(), Instant::now()));
        s
    }
    pub fn end(&self) { *self.0.lock().unwrap() = None; }
    /// Whether this is the secret on the screen. Right or wrong, it is used up: nobody gets to guess.
    pub fn take(&self, said: &str) -> bool {
        self.0.lock().unwrap().take().is_some_and(|(s, at)| at.elapsed() < LASTS && s.len() == said.len() && s.bytes().zip(said.bytes()).fold(0, |a, (x, y)| a | (x ^ y)) == 0)
    }
}

/// This computer's address in the home network: the one that a packet to elsewhere would leave from (none is sent).
pub fn address() -> Option<IpAddr> {
    ["192.168.0.1:9", "10.0.0.1:9", "1.1.1.1:9"].iter().filter_map(|to| {
        let s = UdpSocket::bind("0.0.0.0:0").ok()?;
        s.connect(to).ok()?;
        s.local_addr().ok().map(|a| a.ip())
    }).find(|ip| !ip.is_loopback() && !ip.is_unspecified())
}

/// What stands in the code.
pub fn link(store: &Store, name: &str, host: &str, secret: &str) -> String {
    format!("serene://pair?h={host}&p={PORT}&f={}&s={secret}&n={}", store.print, encode(name))
}

#[cfg(test)]
#[test]
fn a_secret_counts_once() {
    let p = Pairing::default();
    assert!(!p.take(""));
    let s = p.begin();
    assert!(p.take(&s) && !p.take(&s));
    let s = p.begin();
    assert!(!p.take("x") && !p.take(&s), "a wrong guess uses it up");
    let s = p.begin();
    p.end();
    assert!(!p.take(&s));
}
