//! What the phone asks this computer for. Only the paired phone gets an answer; the one thing a stranger can do is to pair, with the
//! secret from the screen.
use serde_json::{Value, json};
use std::{io::{self, Read, Seek, SeekFrom, Write}, net::{IpAddr, TcpListener}, path::{Path, PathBuf}, sync::{Arc, atomic::{AtomicUsize, Ordering::SeqCst}}, time::Duration};
use crate::{Computer, PORT, files, index::Index, http::{Head, Reader, range, reply}, pair::Pairing, phone::Phone, store::{Paired, Store}, tls::{self, Server}};

/// More than a phone ever opens; a flood of others must not take all threads.
const MOST: usize = 48;
/// A sign of life on the open connection: without one for twice as long, the other side is gone.
const PULSE: Duration = Duration::from_secs(50);

pub struct Link { pub store: Arc<Store>, pub phone: Phone, pub index: Index, pub pairing: Pairing, pub computer: Box<dyn Computer>, open: AtomicUsize }

struct Open(Arc<Link>);
impl Drop for Open { fn drop(&mut self) { self.0.open.fetch_sub(1, SeqCst); } }

impl Link {
    pub fn new(store: Arc<Store>, computer: Box<dyn Computer>) -> Arc<Self> { Arc::new(Self { store, phone: Phone::default(), index: Index::default(), pairing: Pairing::default(), computer, open: AtomicUsize::new(0) }) }

    pub fn listen(self: &Arc<Self>) -> io::Result<()> {
        let (listen, config) = (TcpListener::bind(("0.0.0.0", PORT))?, tls::server(&self.store).map_err(io::Error::other)?);
        let link = self.clone();
        std::thread::spawn(move || for tcp in listen.incoming() {
            let Ok(tcp) = tcp else { std::thread::sleep(Duration::from_millis(200)); continue };
            if link.open.fetch_add(1, SeqCst) >= MOST { link.open.fetch_sub(1, SeqCst); continue; }
            let (open, config) = (Open(link.clone()), config.clone());
            let _ = std::thread::Builder::new().stack_size(256 << 10).spawn(move || {
                let Ok(from) = tcp.peer_addr() else { return };
                if let Ok((s, print)) = tls::accept(&config, tcp) { let _ = open.0.talk(s, &print, from.ip()); }
            });
        });
        Ok(())
    }

    fn is_paired(&self, print: &str) -> bool { self.store.paired().is_some_and(|p| p.print == print) }

    fn talk(self: &Arc<Self>, tls: Server, print: &str, ip: IpAddr) -> io::Result<()> {
        let mut r = Reader::new(tls);
        while let Some(h) = r.head()? {
            if h.path() == "/pair" && h.method() == "POST" { self.pair(&h, &mut r, print, ip)?; continue; }
            if !self.is_paired(print) { return reply(&mut r.from, 403, "", b""); }
            let _ = r.from.sock.set_read_timeout(Some(Duration::from_secs(120)));
            match (h.method(), h.path()) {
                ("GET", "/events") => return self.events(r, ip),
                ("GET", "/input") => return self.touch(r),
                ("GET", "/file") => self.give(&h, &mut r)?,
                ("PUT", "/file") => self.take(&h, &mut r)?,
                _ => {
                    let body = r.all(h.length().unwrap_or(0), 4 << 20)?;
                    let v = if body.is_empty() { Value::Null } else { serde_json::from_slice(&body).unwrap_or(Value::Null) };
                    match self.answer(&h, &v) {
                        Some(v) => reply(&mut r.from, 200, "application/json", v.to_string().as_bytes())?,
                        None => reply(&mut r.from, 404, "", b"")?,
                    }
                }
            }
        }
        Ok(())
    }

    fn pair(&self, h: &Head, r: &mut Reader<Server>, print: &str, ip: IpAddr) -> io::Result<()> {
        let v: Value = serde_json::from_slice(&r.all(h.length().unwrap_or(0), 4096)?).unwrap_or(Value::Null);
        if !self.pairing.take(v["secret"].as_str().unwrap_or_default()) { return reply(&mut r.from, 403, "", b""); }
        let name: String = v["name"].as_str().unwrap_or("Phone").chars().filter(|c| !c.is_control()).take(40).collect();
        self.store.pair(Some(Paired { name: name.clone(), print: print.into(), address: Some(ip.to_string()) }))?;
        self.computer.phone_changed(&crate::phone::About { name, ..self.phone.about() });
        reply(&mut r.from, 200, "application/json", json!({ "name": self.computer.name() }).to_string().as_bytes())
    }

    /// Forgets the phone and tells it so.
    pub fn unpair(&self) {
        if self.phone.tell("unpaired", json!({})) { std::thread::sleep(Duration::from_millis(300)); } // it has to be on its way
        self.forget();
    }

    fn forget(&self) {
        let _ = self.store.pair(None);
        self.computer.phone_changed(&Default::default());
        self.computer.unpaired();
    }

    /// The connection that stays: lines from here to the phone, until one of them is gone.
    fn events(&self, mut r: Reader<Server>, ip: IpAddr) -> io::Result<()> {
        let name = self.store.paired().map(|p| p.name).unwrap_or_default();
        // where to knock after the next start of this computer
        if let Some(p) = self.store.paired() { let _ = self.store.pair(Some(Paired { address: Some(ip.to_string()), ..p })); }
        let (which, news) = self.phone.came(&name, ip);
        let since = std::time::Instant::now();
        self.computer.tell("the phone connected");
        self.computer.phone_changed(&self.phone.about());
        let mut tell = || -> io::Result<()> {
            Head { first: "HTTP/1.1 200 OK".into(), fields: vec![("Content-Type".into(), "application/x-ndjson".into()), ("Connection".into(), "close".into())] }.write(&mut r.from)?;
            r.from.write_all(format!("{}\n", json!({ "t": "state", "state": self.computer.state() })).as_bytes())?;
            r.from.flush()?;
            loop {
                let line = match news.recv_timeout(PULSE) {
                    Ok(l) => l,
                    Err(std::sync::mpsc::RecvTimeoutError::Timeout) => "{}".into(),
                    Err(_) => return Ok(()), // the phone connected anew
                };
                if !self.store.paired().is_some_and(|p| p.name == name) && !line.contains("unpaired") { return Ok(()); }
                r.from.write_all(line.as_bytes())?;
                r.from.write_all(b"\n")?;
                r.from.flush()?;
            }
        };
        let done = tell();
        self.computer.tell(&format!("the phone's connection ended after {} s: {}", since.elapsed().as_secs(), done.as_ref().map_or_else(|e| e.to_string(), |()| "it connected anew, or was forgotten".into())));
        if self.phone.went(which) { self.computer.phone_changed(&self.phone.about()); }
        done
    }

    /// The touchpad and the keys of the phone, a line for each move.
    fn touch(&self, mut r: Reader<Server>) -> io::Result<()> {
        Head { first: "HTTP/1.1 200 OK".into(), fields: vec![("Connection".into(), "close".into())] }.write(&mut r.from)?;
        r.from.flush()?;
        while let Some(l) = r.line()? { self.computer.input(&l); }
        Ok(())
    }

    fn give(&self, h: &Head, r: &mut Reader<Server>) -> io::Result<()> {
        let Ok((mut f, size)) = files::open(Path::new(&h.query("path").unwrap_or_default())) else { return reply(&mut r.from, 404, "", b"") };
        let asked = h.get("Range");
        let (from, length) = match asked.map(|a| range(a, size)) {
            Some(Some(x)) => x,
            Some(None) => return reply(&mut r.from, 416, "", b""),
            None => (0, size),
        };
        let mut a = Head { first: format!("HTTP/1.1 {}", if asked.is_some() { "206 Partial Content" } else { "200 OK" }), fields: vec![] };
        a.set("Content-Length", length);
        if asked.is_some() { a.set("Content-Range", format!("bytes {from}-{}/{size}", from + length - 1)); }
        a.write(&mut r.from)?;
        f.seek(SeekFrom::Start(from))?;
        let mut b = vec![0u8; 256 << 10];
        let mut left = length;
        while left > 0 {
            let n = f.read(&mut b[..left.min(256 << 10) as usize])?;
            if n == 0 { return Err(io::ErrorKind::UnexpectedEof.into()); } // it got shorter meanwhile
            r.from.write_all(&b[..n])?;
            left -= n as u64;
        }
        r.from.flush()
    }

    fn target(&self, h: &Head) -> Option<(PathBuf, bool)> {
        if let Some(p) = h.query("path") { return Some((PathBuf::from(p), true)); }
        let photo = h.query("to")? == "photos";
        Some((self.computer.inbox(photo).join(files::plain_name(&h.query("name")?)?), photo))
    }

    fn take(&self, h: &Head, r: &mut Reader<Server>) -> io::Result<()> {
        let length = h.length().unwrap_or(0);
        let number = |n: &str| h.query(n).and_then(|v| v.parse::<u64>().ok());
        let (Some((path, _)), Some(offset), Some(total)) = (self.target(h), number("offset"), number("total")) else { return reply(&mut r.from, 400, "", b"").and(Err(io::ErrorKind::InvalidInput.into())) };
        let (photo, over) = (h.query("to").as_deref() == Some("photos"), h.query("over").is_some());
        match files::take(&path, offset, length, total, over, r) {
            Ok(whole) => {
                if let Some(f) = whole { self.computer.arrived(&f, photo); }
                reply(&mut r.from, 201, "", b"")
            }
            // what is left of the body is not read: this connection is over
            Err(e) => { let _ = reply(&mut r.from, 409, "text/plain", e.to_string().as_bytes()); Err(e) }
        }
    }

    fn answer(self: &Arc<Self>, h: &Head, v: &Value) -> Option<Value> {
        let text = |n: &str| v[n].as_str();
        Some(match (h.method(), h.path()) {
            ("GET", "/state") => self.computer.state(),
            ("GET", "/places") => self.computer.places().into_iter().map(|(n, p)| json!({ "n": n, "p": p.to_string_lossy() })).collect(),
            ("GET", "/list") => files::list(Path::new(&h.query("path")?)).ok()?,
            // how much of a file is here: a copy that broke off goes on there; a photo that is here is not sent again
            ("GET", "/have") => {
                let (p, photo) = self.target(h)?;
                let size = h.query("total").and_then(|t| t.parse::<u64>().ok());
                json!({ "have": files::have(&p), "whole": photo && std::fs::metadata(&p).is_ok_and(|m| Some(m.len()) == size) })
            }
            ("GET", "/search") => self.computer.search(&h.query("q")?).into_iter().map(|p| {
                let m = std::fs::metadata(&p).ok();
                json!({ "n": p.file_name().unwrap_or_default().to_string_lossy(), "p": p.to_string_lossy(), "d": m.as_ref().is_some_and(|m| m.is_dir()), "s": m.map_or(0, |m| m.len()) })
            }).collect(),
            ("POST", "/about") => { self.phone.said(v); self.computer.phone_changed(&self.phone.about()); if let Some(s) = text("files") { self.index.changed(self, s); } json!({}) }
            ("POST", "/clip") => { self.computer.set_clipboard(text("text")?); json!({}) }
            ("POST", "/open") => { self.computer.open(text("address")?); json!({}) }
            ("POST", "/notice") => { self.computer.notice(v); json!({}) }
            ("POST", "/do") => { if !self.computer.act(text("what")?, &v["value"]) { return None; } json!({ "state": self.computer.state() }) }
            ("POST", "/unpair") => { self.forget(); json!({}) }
            _ => return None,
        })
    }
}
