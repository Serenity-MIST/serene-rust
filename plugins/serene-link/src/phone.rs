//! The paired phone as it is now. It connects to this computer whenever it is in the same network and leaves one connection open,
//! over which it is told things: a copied text, "ring", "send me ...".
use serde_json::{Value, json};
use std::{net::{IpAddr, SocketAddr}, sync::{Mutex, mpsc::{Receiver, Sender, channel}}, time::{Duration, Instant}};
use crate::PHONE_PORT;

/// What it said about itself.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct About { pub name: String, pub online: bool, pub battery: Option<u8>, pub charging: bool, pub quiet: bool }

#[derive(Default)]
struct Now { about: About, at: Option<SocketAddr>, tell: Option<(u64, Sender<String>)>, count: u64, told: Vec<(Instant, String)> }

/// What was told this short before a new connection may have gone into one that was dead already, which nobody notices for a while.
const AGAIN: Duration = Duration::from_secs(30);

#[derive(Default)]
pub struct Phone(Mutex<Now>);

/// A test tells where the phone is reached: the emulator is behind a network of its own.
fn place(ip: IpAddr) -> Option<SocketAddr> { Some(std::env::var("SERENE_LINK_PHONE").ok().and_then(|a| a.parse().ok()).unwrap_or(SocketAddr::new(ip, PHONE_PORT))) }

impl Phone {
    pub fn about(&self) -> About { self.0.lock().unwrap().about.clone() }
    /// Where its files are, while it is connected.
    pub fn at(&self) -> Option<SocketAddr> { let n = self.0.lock().unwrap(); n.about.online.then_some(n.at).flatten() }

    /// Where to try, whether it is connected or not: where it was last. Its files are open there also while the connection that stays
    /// broke off, which a phone in a pocket may not notice for hours.
    pub fn near(&self, stored: Option<&str>) -> Option<SocketAddr> {
        let n = self.0.lock().unwrap();
        n.at.or_else(|| place(stored?.parse().ok()?))
    }

    /// It connected; the lines to tell it come out here. A connection before it ends with this one.
    pub fn came(&self, name: &str, ip: IpAddr) -> (u64, Receiver<String>) {
        let (tx, rx) = channel();
        let mut n = self.0.lock().unwrap();
        n.count += 1;
        n.about.online = true;
        n.about.name = name.into();
        n.at = place(ip);
        for (_, line) in std::mem::take(&mut n.told).into_iter().filter(|t| t.0.elapsed() < AGAIN) { let _ = tx.send(line); }
        n.tell = Some((n.count, tx));
        (n.count, rx)
    }

    /// That connection is over. True: it was the last one.
    pub fn went(&self, which: u64) -> bool {
        let mut n = self.0.lock().unwrap();
        if n.tell.as_ref().is_none_or(|t| t.0 != which) { return false; }
        (n.tell, n.about.online) = (None, false);
        true
    }

    pub fn said(&self, v: &Value) {
        let a = &mut self.0.lock().unwrap().about;
        if let Some(b) = v["battery"].as_u64() { a.battery = Some(b.min(100) as u8); }
        if let Some(c) = v["charging"].as_bool() { a.charging = c; }
        if let Some(q) = v["quiet"].as_bool() { a.quiet = q; }
    }

    /// False: it is not there.
    pub fn tell(&self, what: &str, v: Value) -> bool {
        let line = { let mut m = json!({ "t": what }); if let (Some(m), Some(v)) = (m.as_object_mut(), v.as_object()) { m.extend(v.clone()); } m.to_string() };
        let mut n = self.0.lock().unwrap();
        let there = n.tell.as_ref().is_some_and(|t| t.1.send(line.clone()).is_ok());
        n.told.retain(|t| t.0.elapsed() < AGAIN);
        if there && what != "state" && what != "unpaired" { n.told.push((Instant::now(), line)); }
        there
    }
}

#[cfg(test)]
#[test]
fn a_new_connection_takes_over_from_the_old_one() {
    let (p, ip) = (Phone::default(), IpAddr::from([10, 0, 0, 5]));
    assert!(!p.tell("ring", json!({})) && p.at().is_none());
    let (a, _old) = p.came("Pixel", ip);
    let (b, rx) = p.came("Pixel", ip);
    assert!(!p.went(a) && p.about().online);
    assert!(p.tell("clip", json!({ "text": "x" })));
    assert_eq!(serde_json::from_str::<Value>(&rx.recv().unwrap()).unwrap(), json!({ "t": "clip", "text": "x" }));
    let (b, rx) = { let _ = b; p.came("Pixel", ip) };
    assert!(rx.try_recv().unwrap().contains("clip"), "said again: the old connection may have been dead");
    p.said(&json!({ "battery": 81, "charging": true }));
    assert_eq!((p.about().battery, p.about().charging, p.at()), (Some(81), true, Some(SocketAddr::new(ip, PHONE_PORT))));
    assert!(p.went(b) && p.at().is_none());
    assert_eq!(p.near(Some("10.0.0.9")), Some(SocketAddr::new(ip, PHONE_PORT)), "where it was last");
    assert_eq!((Phone::default().near(Some("10.0.0.5")), Phone::default().near(None)), (Some(SocketAddr::new(ip, PHONE_PORT)), None));
}
