//! `http://127.0.0.1:47813/` is the phone's storage for this computer's programs, in practice for Serene Files, which speaks WebDAV with
//! it as with any server. In between: the password that only this user's programs know, the encrypted connection to the phone, and
//! patience. When the Wi-Fi drops in the middle of a file, the copy waits here for the phone and goes on where it was.
//!
//! `/_serene/...` is not the phone but Serene Link itself: "ring", "send this file", for the taskbar and the file menu; only "search",
//! "thumb", "log", "debugging" and what is asked about the helper are the phone's.
use serde_json::{Value, json};
use std::{io::{self, Read, Write}, net::{TcpListener, TcpStream}, path::Path, sync::Arc, time::{Duration, Instant}};
use crate::{LOCAL_PORT, http::{Head, Reader, encode, reply}, serve::Link, tls::{self, Client}};

/// How long a copy waits for a phone that went.
const PATIENCE: Duration = Duration::from_secs(90);
/// A file goes to the phone in pieces of this size, each of which can be said again.
const PIECE: usize = 4 << 20;

fn base64(b: &[u8]) -> String {
    const A: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    b.chunks(3).map(|c| {
        let n = u32::from(c[0]) << 16 | u32::from(*c.get(1).unwrap_or(&0)) << 8 | u32::from(*c.get(2).unwrap_or(&0));
        (0..4).map(|i| if i <= c.len() { A[(n >> (18 - 6 * i) & 63) as usize] as char } else { '=' }).collect::<String>()
    }).collect()
}

/// The user name in the address, and what Basic sign-in says for it.
pub const USER: &str = "serene";
pub fn sign_in(password: &str) -> String { format!("Basic {}", base64(format!("{USER}:{password}").as_bytes())) }

struct Far { link: Arc<Link>, to: Option<Reader<Client>> }

impl Far {
    fn get(&mut self) -> io::Result<&mut Reader<Client>> {
        if self.to.is_none() {
            let gone = || io::Error::new(io::ErrorKind::NotConnected, "the phone is not there");
            let phone = self.link.store.paired().ok_or_else(gone)?;
            let at = self.link.phone.near(phone.address.as_deref()).ok_or_else(gone)?;
            self.to = Some(Reader::new(tls::connect(&self.link.store, at, &phone.print)?));
        }
        self.to.as_mut().ok_or_else(|| io::ErrorKind::NotConnected.into())
    }

    /// Asks once; the head of the answer.
    fn once(&mut self, h: &Head, body: &[u8]) -> io::Result<Head> {
        let asked = (|| {
            let r = self.get()?;
            h.write(&mut r.from)?;
            r.from.write_all(body)?;
            r.from.flush()?;
            r.head()?.ok_or_else(|| io::ErrorKind::UnexpectedEof.into())
        })();
        if asked.is_err() { self.to = None; }
        asked
    }

    /// Asks until the phone answers, for as long as `until`. What it is asked must bear being said twice.
    fn ask(&mut self, h: &Head, body: &[u8], until: Instant) -> io::Result<Head> {
        loop {
            match self.once(h, body) {
                Ok(a) => return Ok(a),
                Err(e) if Instant::now() >= until => return Err(e),
                Err(_) => std::thread::sleep(Duration::from_millis(400)),
            }
        }
    }

    fn rest(&mut self, a: &Head) -> io::Result<Vec<u8>> {
        let n = a.length().unwrap_or(0);
        let b = self.get()?.all(n, 64 << 20);
        if b.is_err() { self.to = None; }
        b
    }
}

/// What the phone answers to by connecting anew.
pub const KNOCK: &str = "X-Serene-Knock";

/// Tells the phone that it is not connected here. It may not know: a phone that sleeps notices a broken connection late and tries again
/// even later, but a packet for it wakes it up. False: it is not there.
fn knock(link: &Arc<Link>) -> bool {
    let mut far = Far { link: link.clone(), to: None };
    let h = Head { first: "OPTIONS / HTTP/1.1".into(), fields: vec![("Content-Length".into(), "0".into()), (KNOCK.into(), "1".into())] };
    far.once(&h, b"").is_ok_and(|a| a.status() < 300)
}

/// Knocks while the phone is away: soon at first, then each minute.
fn look_for_it(link: &Arc<Link>) {
    let (mut wait, mut before) = (FIRST, None);
    loop {
        std::thread::sleep(wait);
        if link.store.paired().is_none() || link.phone.at().is_some() { (wait, before) = (FIRST, None); continue; }
        let there = knock(link);
        if before.replace(there) != Some(there) { link.computer.tell(if there { "the phone is not connected, but answers: it is told to connect" } else { "the phone is not connected and does not answer" }); }
        wait = (wait * 3 / 2).min(Duration::from_secs(60));
    }
}
const FIRST: Duration = Duration::from_secs(4);

pub fn listen(link: Arc<Link>) -> io::Result<()> {
    let l = TcpListener::bind(("127.0.0.1", LOCAL_PORT))?;
    let looks = link.clone();
    std::thread::Builder::new().stack_size(256 << 10).spawn(move || look_for_it(&looks))?;
    std::thread::spawn(move || for tcp in l.incoming().flatten() {
        let link = link.clone();
        let _ = std::thread::Builder::new().stack_size(256 << 10).spawn(move || talk(link, tcp));
    });
    Ok(())
}

fn talk(link: Arc<Link>, tcp: TcpStream) -> io::Result<()> {
    tcp.set_nodelay(true)?;
    tcp.set_read_timeout(Some(Duration::from_secs(120)))?;
    let (mut near, mut far, right) = (Reader::new(tcp), Far { link: link.clone(), to: None }, sign_in(&link.store.password));
    while let Some(mut h) = near.head()? {
        if h.get("Authorization") != Some(right.as_str()) {
            // the body, if any, is not read: over
            near.from.write_all(b"HTTP/1.1 401 Unauthorized\r\nWWW-Authenticate: Basic realm=\"Serene\"\r\nContent-Length: 0\r\nConnection: close\r\n\r\n")?;
            return Ok(());
        }
        if let Some(what) = h.path().strip_prefix("/_serene/").filter(|w| !matches!(*w, "search" | "debugging" | "log" | "thumb") && (*w != "helper" || h.method() == "POST")).map(str::to_string) {
            let body = near.all(h.length().unwrap_or(0), 4 << 20)?;
            let v: Value = serde_json::from_slice(&body).unwrap_or(Value::Null);
            let (status, a) = own(&link, &what, &v);
            reply(&mut near.from, status, "application/json", a.to_string().as_bytes())?;
            continue;
        }
        let last = h.get("Connection").is_some_and(|c| c.eq_ignore_ascii_case("close"));
        h.drop("Authorization");
        h.drop("Connection");
        // the phone answers with its own name for where a file goes: only the path counts
        if let Some(d) = h.get("Destination").and_then(|d| d.split_once("://")).and_then(|d| d.1.find('/').map(|i| d.1[i..].to_string())) { h.set("Destination", d); }
        let done = match h.method() {
            "GET" => get(&mut near, &mut far, &h),
            "PUT" => put(&mut near, &mut far, &h),
            _ => other(&mut near, &mut far, h),
        };
        if done? || last { return Ok(()); }
    }
    Ok(())
}

fn gone(near: &mut Reader<TcpStream>) -> io::Result<bool> { reply(&mut near.from, 503, "", b"").map(|()| true) }

fn failed(near: &mut Reader<TcpStream>, far: &Far, what: &str, e: &io::Error) -> io::Result<bool> {
    far.link.computer.tell(&format!("the phone did not answer to {what} (connected: {}): {e}", far.link.phone.at().is_some()));
    gone(near)
}

fn other(near: &mut Reader<TcpStream>, far: &mut Far, mut h: Head) -> io::Result<bool> {
    let body = near.all(h.length().unwrap_or(0), 4 << 20)?;
    h.set("Content-Length", body.len());
    // a move or a deletion that was done must not be asked for again; a list may
    let until = Instant::now() + if h.method() == "PROPFIND" { Duration::from_secs(6) } else { Duration::ZERO };
    if far.to.is_some() && h.method() != "PROPFIND" { // an old connection may be dead without a sign
        let look = Head { first: "OPTIONS / HTTP/1.1".into(), fields: vec![("Content-Length".into(), "0".into())] };
        if let Ok(a) = far.ask(&look, b"", Instant::now() + Duration::from_secs(4)) { far.rest(&a)?; }
    }
    let a = match far.ask(&h, &body, until) { Ok(a) => a, Err(e) => return failed(near, far, h.method(), &e) };
    let b = match far.rest(&a) { Ok(b) => b, Err(e) => return failed(near, far, h.method(), &e) };
    a.write(&mut near.from)?;
    near.from.write_all(&b)?;
    near.from.flush()?;
    Ok(false)
}

fn get(near: &mut Reader<TcpStream>, far: &mut Far, h: &Head) -> io::Result<bool> {
    let a = match far.ask(h, b"", Instant::now() + Duration::from_secs(6)) { Ok(a) => a, Err(e) => return failed(near, far, "GET", &e) };
    let Some(length) = a.length() else { return gone(near) };
    a.write(&mut near.from)?;
    if a.status() >= 300 { let b = far.rest(&a)?; near.from.write_all(&b)?; near.from.flush()?; return Ok(false); }
    // where the answer begins in the file, for going on after a break
    let start = a.get("Content-Range").and_then(|r| r.strip_prefix("bytes ")?.split('-').next()?.parse::<u64>().ok()).unwrap_or(0);
    let (whole, stamp) = (start + length, a.get("Last-Modified").map(str::to_string));
    let (mut at, mut b) = (start, vec![0u8; 256 << 10]);
    while at < whole {
        let most = b.len().min((whole - at) as usize);
        match far.get().and_then(|r| r.read(&mut b[..most])) {
            Ok(n) if n > 0 => { near.from.write_all(&b[..n])?; at += n as u64; }
            _ => {
                far.to = None;
                let mut again = h.clone();
                again.set("Range", format!("bytes={at}-{}", whole - 1));
                let a = far.ask(&again, b"", Instant::now() + PATIENCE)?;
                // another file by now: a copy made of two would be worse than none
                if a.status() != 206 || a.get("Last-Modified").map(str::to_string) != stamp { return Err(io::ErrorKind::InvalidData.into()); }
            }
        }
    }
    near.from.flush()?;
    Ok(false)
}

fn put(near: &mut Reader<TcpStream>, far: &mut Far, h: &Head) -> io::Result<bool> {
    let Some(total) = h.length() else { return gone(near) };
    let (mut at, mut b) = (0u64, vec![0u8; PIECE.min(total as usize)]);
    loop {
        let n = b.len().min((total - at) as usize);
        near.read_exact(&mut b[..n])?;
        match piece(far, h, &b[..n], at, total) {
            Ok(a) if a.status() < 300 => { at += n as u64; if at >= total { return reply(&mut near.from, 201, "", b"").map(|()| false); } }
            Ok(a) => return reply(&mut near.from, a.status(), "", b"").map(|()| true),
            Err(e) => return failed(near, far, "PUT", &e),
        }
    }
}

fn piece(far: &mut Far, h: &Head, b: &[u8], at: u64, total: u64) -> io::Result<Head> {
    let mut p = h.clone();
    p.set("Content-Length", b.len());
    p.set("X-Serene-Offset", at);
    p.set("X-Serene-Total", total);
    p.drop("Expect");
    let a = far.ask(&p, b, Instant::now() + PATIENCE)?;
    far.rest(&a)?;
    Ok(a)
}

/// What the taskbar, the file menu and Settings ask Serene Link itself.
fn own(link: &Arc<Link>, what: &str, v: &Value) -> (u16, Value) {
    let yes = |b: bool| if b { (200, json!({})) } else { (503, json!({ "error": "the phone is not there" })) };
    match what {
        "ring" => yes(link.phone.tell("ring", json!({}))),
        "open" => yes(link.phone.tell("open", json!({ "address": v["address"] }))),
        "answer" => yes(link.phone.tell("answer", v.clone())),
        "tell" => yes(link.phone.tell(v["t"].as_str().unwrap_or("nothing"), v.clone())),
        "unpair" => { // the answer goes first: without a phone this program ends
            let link = link.clone();
            std::thread::spawn(move || { std::thread::sleep(Duration::from_millis(100)); link.unpair() });
            (200, json!({}))
        }
        "send" => {
            let files: Vec<String> = v["files"].as_array().into_iter().flatten().filter_map(|f| f.as_str().map(Into::into)).collect();
            if link.phone.at().is_none() && !knock(link) { return yes(false); }
            let link = link.clone();
            std::thread::spawn(move || {
                let mut far = Far { link: link.clone(), to: None };
                let (all, sent) = (files.len(), files.iter().filter(|f| send(&mut far, Path::new(f), "/Download").is_ok()).count());
                link.computer.notice(&json!({ "kind": "sent", "sent": sent, "of": all }));
            });
            (200, json!({}))
        }
        "helper" => match link.phone.at() { Some(_) => (200, { link.computer.asked(what, v); json!({}) }), None => yes(false) },
        w => if link.computer.asked(w, v) { (200, json!({})) } else { (404, Value::Null) },
    }
}

/// Copies a file or a folder into a folder of the phone, whose name for its storage is the first part of a path.
fn send(far: &mut Far, from: &Path, to: &str) -> io::Result<()> {
    let name = from.file_name().ok_or(io::ErrorKind::InvalidInput)?.to_string_lossy().into_owned();
    let there = format!("{to}/{name}");
    let look = |method: &str, path: &str| Head { first: format!("{method} {} HTTP/1.1", encode(path)), fields: vec![("Content-Length".into(), "0".into())] };
    if from.is_dir() {
        let a = far.ask(&look("MKCOL", &there), b"", Instant::now() + PATIENCE)?;
        far.rest(&a)?;
        for e in std::fs::read_dir(from)?.flatten() { send(far, &e.path(), &there)?; }
        return Ok(());
    }
    let (mut f, total) = crate::files::open(from)?;
    let mut h = look("PUT", &there);
    h.set("X-Serene-Free", 1); // a file of that name stays: this one becomes "(2)"
    let (mut at, mut b) = (0u64, vec![0u8; PIECE.min(total as usize)]);
    loop {
        let n = b.len().min((total - at) as usize);
        f.read_exact(&mut b[..n])?;
        let a = piece(far, &h, &b[..n], at, total)?;
        if a.status() >= 300 { return Err(io::Error::other(format!("the phone said {}", a.status()))); }
        at += n as u64;
        if at >= total { return Ok(()); }
    }
}

/// Asks the phone for something it answers in JSON.
pub fn phone(link: &Arc<Link>, path: &str) -> Option<Value> {
    let mut far = Far { link: link.clone(), to: None };
    let a = far.ask(&Head { first: format!("GET {path} HTTP/1.1"), fields: vec![("Content-Length".into(), "0".into())] }, b"", Instant::now() + Duration::from_secs(4)).ok()?;
    let b = far.rest(&a).ok()?;
    (a.status() == 200).then(|| serde_json::from_slice(&b).ok())?
}

/// A text of the phone; None: it says there is nothing new.
pub fn phone_text(link: &Arc<Link>, path: &str) -> io::Result<Option<String>> {
    let mut far = Far { link: link.clone(), to: None };
    let a = far.ask(&Head { first: format!("GET {path} HTTP/1.1"), fields: vec![("Content-Length".into(), "0".into())] }, b"", Instant::now() + Duration::from_secs(4))?;
    let b = far.rest(&a)?;
    match a.status() { 200 => String::from_utf8(b).map(Some).map_err(io::Error::other), 204 => Ok(None), s => Err(io::Error::other(format!("the phone said {s}"))) }
}

/// Asks the Serene Link that runs, from a program of ours.
pub fn ask(password: &str, what: &str, v: &Value) -> io::Result<u16> {
    let mut tcp = TcpStream::connect_timeout(&([127, 0, 0, 1], LOCAL_PORT).into(), Duration::from_secs(2))?;
    tcp.set_read_timeout(Some(Duration::from_secs(10)))?;
    let body = v.to_string();
    let mut h = Head { first: format!("POST /_serene/{what} HTTP/1.1"), fields: vec![("Authorization".into(), sign_in(password))] };
    h.set("Content-Length", body.len());
    h.write(&mut tcp)?;
    tcp.write_all(body.as_bytes())?;
    Ok(Reader::new(tcp).head()?.map_or(0, |a| a.status()))
}

#[cfg(test)]
#[test]
fn the_sign_in_is_what_every_program_says() {
    assert_eq!(base64(b"serene:abc"), "c2VyZW5lOmFiYw==");
    assert_eq!((base64(b"ab").as_str(), base64(b"abc").as_str(), base64(b"").as_str()), ("YWI=", "YWJj", ""));
}
