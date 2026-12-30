//! A phone made up for the test on Windows (`scripts/try-link.ps1`): it is paired before Serene Link starts, connects to it, serves a
//! folder as the app does, writes down what it is told, and asks the computer for each line put into a file.
//! `phone <folder> <store of Serene Link>`: `heard.txt` and `ask.txt` are beside the folder. For a throwaway machine only.
use serene_link::{PORT, files, http::{Head, Reader, encode, range, reply}, store::{Paired, Store}, tls};
use std::{fs, io::{self, Read, Seek, SeekFrom, Write}, net::TcpListener, path::{Path, PathBuf}, sync::{Arc, Mutex}, thread::{sleep, spawn}, time::Duration};

struct Test { root: PathBuf, me: Store, pc: String, heard: Mutex<fs::File>, began: std::time::Instant }

impl Test {
    fn note(&self, s: &str) { let _ = writeln!(self.heard.lock().unwrap(), "{:>7} {s}", self.began.elapsed().as_millis()); }

    fn file(&self, h: &Head) -> PathBuf { self.root.join(serene_link::http::decode(h.path()).trim_matches('/')) }

    fn entry(&self, p: &Path) -> String {
        let href = format!("/{}", p.strip_prefix(&self.root).unwrap_or(p).to_string_lossy().replace('\\', "/"));
        let m = p.metadata().unwrap();
        let kind = if m.is_dir() { "<d:resourcetype><d:collection/></d:resourcetype>".into() } else { format!("<d:resourcetype/><d:getcontentlength>{}</d:getcontentlength>", m.len()) };
        format!("<d:response><d:href>{}</d:href><d:propstat><d:prop>{kind}<d:getlastmodified>Wed, 30 Dec 2026 01:02:03 GMT</d:getlastmodified></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response>", encode(&href))
    }

    /// The list of its files as the app writes it: pictures taken an hour apart, the first in the folder a second ago.
    fn index(&self) -> String {
        fn walk(d: &Path, all: &mut Vec<PathBuf>) { for e in fs::read_dir(d).into_iter().flatten().flatten() { if e.path().is_dir() { walk(&e.path(), all); } else { all.push(e.path()); } } }
        let mut all = vec![];
        walk(&self.root, &mut all);
        all.sort();
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs();
        let lines = all.iter().enumerate().map(|(i, p)| {
            let path = p.strip_prefix(&self.root).unwrap().to_string_lossy().replace('\\', "/");
            let kind = match p.extension().and_then(|e| e.to_str()) { Some("jpg" | "png") => 'i', Some("mp4") => 'v', _ => '-' };
            let at = now - 3600 * i as u64 - 1;
            format!("{kind}\t{}\t{at}\t{}\t/{path}\n", p.metadata().map_or(0, |m| m.len()), if kind == '-' { 0 } else { at })
        });
        format!("1\n{}", lines.collect::<String>())
    }

    fn talk(&self, tls: tls::Server) -> io::Result<()> {
        let mut r = Reader::new(tls);
        while let Some(h) = r.head()? {
            let body = r.all(h.length().unwrap_or(0), 64 << 20)?;
            let f = self.file(&h);
            self.note(&format!("asked {}", h.first));
            match h.method() {
                "GET" if h.path() == "/_serene/search" => reply(&mut r.from, 200, "application/json", br#"[{"n":"rome holiday.jpg","p":"/DCIM/rome holiday.jpg","d":false}]"#)?,
                "GET" if h.path() == "/_serene/index" && h.query("was").as_deref() == Some("1") => reply(&mut r.from, 204, "", b"")?,
                "GET" if h.path() == "/_serene/index" => reply(&mut r.from, 200, "text/plain", self.index().as_bytes())?,
                "GET" if h.path() == "/_serene/thumb" => {
                    let small = fs::read(self.root.join(h.query("p").unwrap_or_default().trim_matches('/')));
                    match small { Ok(b) => reply(&mut r.from, 200, "image/jpeg", &b)?, Err(_) => reply(&mut r.from, 404, "", b"")? }
                }
                "GET" if h.path().starts_with("/_serene/") => reply(&mut r.from, 200, "application/json", br#"{"connect":0,"pair":0}"#)?,
                "PROPFIND" if f.is_dir() => {
                    let mut all = self.entry(&f);
                    if h.get("Depth") != Some("0") { for e in fs::read_dir(&f)?.flatten() { all += &self.entry(&e.path()); } }
                    reply(&mut r.from, 207, "application/xml; charset=utf-8", format!("<?xml version=\"1.0\" encoding=\"utf-8\"?><d:multistatus xmlns:d=\"DAV:\">{all}</d:multistatus>").as_bytes())?;
                }
                "PROPFIND" if f.is_file() => reply(&mut r.from, 207, "application/xml; charset=utf-8", format!("<?xml version=\"1.0\" encoding=\"utf-8\"?><d:multistatus xmlns:d=\"DAV:\">{}</d:multistatus>", self.entry(&f)).as_bytes())?,
                "GET" if f.is_file() => {
                    let (mut from, size) = files::open(&f)?;
                    let (at, n) = h.get("Range").and_then(|t| range(t, size)).unwrap_or((0, size));
                    let mut a = Head { first: if h.get("Range").is_some() { "HTTP/1.1 206 Partial Content" } else { "HTTP/1.1 200 OK" }.into(), fields: vec![("Last-Modified".into(), "Wed, 30 Dec 2026 01:02:03 GMT".into())] };
                    a.set("Content-Length", n);
                    if h.get("Range").is_some() { a.set("Content-Range", format!("bytes {at}-{}/{size}", at + n - 1)); }
                    a.write(&mut r.from)?;
                    from.seek(SeekFrom::Start(at))?;
                    let mut b = vec![0; n as usize];
                    from.read_exact(&mut b)?;
                    r.from.write_all(&b)?;
                    r.from.flush()?;
                }
                "PUT" => {
                    let number = |n: &str| h.get(n).and_then(|v| v.parse::<u64>().ok());
                    let (at, total) = (number("X-Serene-Offset").unwrap_or(0), number("X-Serene-Total").unwrap_or(body.len() as u64));
                    files::take(&f, at, body.len() as u64, total, h.get("X-Serene-Free").is_none(), &mut &body[..])?;
                    reply(&mut r.from, 201, "", b"")?;
                }
                "MKCOL" => { fs::create_dir(&f)?; reply(&mut r.from, 201, "", b"")? }
                "OPTIONS" => reply(&mut r.from, 200, "", b"")?,
                _ => reply(&mut r.from, 404, "", b"")?,
            }
        }
        Ok(())
    }

    fn connect(&self) -> io::Result<Reader<tls::Client>> { Ok(Reader::new(tls::connect(&self.me, ([127, 0, 0, 1], PORT).into(), &self.pc)?)) }

    fn ask(&self, what: &str, body: &str) -> io::Result<u16> {
        let mut r = self.connect()?;
        Head { first: format!("{what} HTTP/1.1"), fields: vec![("Content-Length".into(), body.len().to_string())] }.write(&mut r.from)?;
        r.from.write_all(body.as_bytes())?;
        r.from.flush()?;
        Ok(r.head()?.map_or(0, |h| h.status()))
    }

    /// The connection that stays, until it breaks.
    fn stay(&self) -> io::Result<()> {
        let mut r = self.connect()?;
        Head { first: "GET /events HTTP/1.1".into(), fields: vec![] }.write(&mut r.from)?;
        r.from.flush()?;
        r.from.sock.set_read_timeout(Some(Duration::from_secs(130)))?;
        self.note(&format!("connected {}", r.head()?.map_or(0, |h| h.status())));
        self.ask("POST /about", r#"{"battery":73,"charging":true,"files":"1"}"#)?;
        while let Some(l) = r.line()? { self.note(&format!("told {l}")); }
        Ok(())
    }
}

fn main() {
    let a: Vec<PathBuf> = std::env::args_os().skip(1).map(PathBuf::from).collect();
    let (root, beside) = (a[0].canonicalize().unwrap(), a[0].parent().unwrap().to_path_buf());
    let (me, pc) = (Store::open(&beside.join("phone-store")).unwrap(), Store::open(&a[1]).unwrap());
    pc.pair(Some(Paired { name: "Pixel 9".into(), print: me.print.clone(), address: None })).unwrap();
    let t = Arc::new(Test { root, began: std::time::Instant::now(), pc: pc.print.clone(), heard: Mutex::new(fs::File::create(beside.join("heard.txt")).unwrap()), me });
    let (l, config) = (TcpListener::bind(("0.0.0.0", serene_link::PHONE_PORT)).unwrap(), tls::server(&t.me).unwrap());
    let server = t.clone();
    spawn(move || for tcp in l.incoming().flatten() {
        let (t, config) = (server.clone(), config.clone());
        spawn(move || if let Ok((s, _)) = tls::accept(&config, tcp) && let Err(e) = t.talk(s) { t.note(&format!("broke {e}")); });
    });
    let stays = t.clone();
    spawn(move || loop { if let Err(e) = stays.stay() { stays.note(&format!("lost {e}")); } sleep(Duration::from_secs(1)); });
    let mut done = 0;
    loop {
        let lines = fs::read_to_string(beside.join("ask.txt")).unwrap_or_default();
        for l in lines.lines().skip(done).filter(|l| !l.trim().is_empty()) {
            let (what, body) = l.trim_start_matches('\u{feff}').split_once(" {").map_or((l, String::new()), |(w, b)| (w, format!("{{{b}")));
            t.note(&format!("said {:?} to {what}", t.ask(what, &body).ok()));
            done += 1;
        }
        sleep(Duration::from_millis(200));
    }
}
