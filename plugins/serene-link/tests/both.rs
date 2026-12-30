//! This computer and a phone made up for the test, over the real connections: pairing, the files of both, and a copy that breaks off.
use serde_json::{Value, json};
use serene_link::{Computer, http::{Head, Reader, reply}, phone::About, serve::Link, store::Store, tls, tunnel};
use std::{fs, io::{Read, Write}, net::{TcpListener, TcpStream}, path::{Path, PathBuf}, sync::{Arc, Mutex, atomic::{AtomicU32, Ordering::SeqCst}}, time::Duration};

struct Notes(PathBuf, Arc<Mutex<Vec<String>>>);
impl Notes { fn add(&self, s: String) { self.1.lock().unwrap().push(s); } }
impl Computer for Notes {
    fn name(&self) -> String { "PC".into() }
    fn places(&self) -> Vec<(String, PathBuf)> { vec![("Documents".into(), self.0.clone())] }
    fn inbox(&self, photo: bool) -> PathBuf { self.0.join(if photo { "photos" } else { "inbox" }) }
    fn state(&self) -> Value { json!({ "volume": 5 }) }
    fn act(&self, what: &str, v: &Value) -> bool { self.add(format!("do {what} {v}")); what != "nonsense" }
    fn input(&self, line: &str) { self.add(format!("input {line}")); }
    fn set_clipboard(&self, text: &str) { self.add(format!("clip {text}")); }
    fn phone_changed(&self, p: &About) { self.add(format!("online {}", p.online)); }
    fn files_changed(&self, count: usize) { self.add(format!("files {count}")); }
    fn notice(&self, n: &Value) { self.add(format!("notice {n}")); }
    fn arrived(&self, f: &Path, photo: bool) { self.add(format!("arrived {} {photo}", f.file_name().unwrap().to_string_lossy())); }
    fn search(&self, _: &str) -> Vec<PathBuf> { vec![] }
    fn open(&self, a: &str) { self.add(format!("open {a}")); }
}

fn call(r: &mut Reader<impl Read + Write>, first: &str, body: &[u8]) -> (u16, Vec<u8>) {
    Head { first: format!("{first} HTTP/1.1"), fields: vec![("Content-Length".into(), body.len().to_string())] }.write(&mut r.from).unwrap();
    r.from.write_all(body).unwrap();
    r.from.flush().unwrap();
    let a = r.head().unwrap().unwrap();
    let b = r.all(a.length().unwrap(), 1 << 30).unwrap();
    (a.status(), b)
}

/// A phone with one long file, that hangs up in the middle of it, and once in the middle of taking one.
fn phone(store: Arc<Store>, pc: String, data: Arc<Vec<u8>>, took: Arc<Mutex<Vec<u8>>>) {
    let (l, config) = (TcpListener::bind("127.0.0.1:47812").unwrap(), tls::server(&store).unwrap());
    let breaks = Arc::new(AtomicU32::new(2));
    std::thread::spawn(move || for tcp in l.incoming() {
        let (config, data, took, breaks, pc) = (config.clone(), data.clone(), took.clone(), breaks.clone(), pc.clone());
        std::thread::spawn(move || {
            let (s, print) = tls::accept(&config, tcp.unwrap()).ok()?;
            assert_eq!(print, pc);
            let mut r = Reader::new(s);
            while let Ok(Some(h)) = r.head() {
                assert!(h.get("Authorization").is_none(), "the password of the PC stays there");
                match h.method() {
                    "GET" if h.path() == "/_serene/index" => match h.query("was").as_deref() {
                        Some("7") => reply(&mut r.from, 204, "", b"").ok()?,
                        _ => reply(&mut r.from, 200, "text/plain", b"7\ni\t5\t10\t9\t/DCIM/a.jpg\n").ok()?,
                    },
                    "GET" => {
                        let (from, n) = h.get("Range").and_then(|g| serene_link::http::range(g, data.len() as u64)).unwrap_or((0, data.len() as u64));
                        let mut a = Head { first: if from == 0 { "HTTP/1.1 200 OK".into() } else { "HTTP/1.1 206 Partial Content".into() }, fields: vec![] };
                        a.set("Content-Length", n);
                        a.set("Last-Modified", "x");
                        a.write(&mut r.from).ok()?;
                        let part = &data[from as usize..];
                        if breaks.load(SeqCst) > 0 && breaks.fetch_sub(1, SeqCst) > 0 { r.from.write_all(&part[..part.len() / 3]).ok()?; r.from.flush().ok()?; return None; }
                        r.from.write_all(part).ok()?;
                        r.from.flush().ok()?;
                    }
                    "PUT" => {
                        let (at, n): (usize, u64) = (h.get("X-Serene-Offset")?.parse().ok()?, h.length()?);
                        let b = r.all(n, 1 << 30).ok()?;
                        if at > 0 && breaks.swap(0, SeqCst) == 9 { return None; } // taken, but the PC never hears of it
                        let mut t = took.lock().unwrap();
                        let first = t.is_empty();
                        if t.len() < at { return None; } // a hole: the app does not take that either
                        t.truncate(at);
                        t.extend(b);
                        drop(t);
                        reply(&mut r.from, 201, "", b"").ok()?;
                        if first { breaks.store(9, SeqCst); }
                    }
                    _ => { let n = h.length().unwrap_or(0); r.all(n, 1 << 20).ok()?; reply(&mut r.from, 207, "text/xml", h.first.as_bytes()).ok()?; }
                }
            }
            Some(())
        });
    });
}

#[test]
fn a_phone_and_a_computer() {
    let root = std::env::temp_dir().join(format!("serene-link-both-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let (pc, mine) = (Arc::new(Store::open(&root.join("pc")).unwrap()), Arc::new(Store::open(&root.join("phone")).unwrap()));
    let (files, notes) = (root.join("files"), Arc::new(Mutex::new(vec![])));
    fs::create_dir_all(files.join("sub")).unwrap();
    fs::write(files.join("a b.txt"), "0123456789").unwrap();
    let link = Link::new(pc.clone(), Box::new(Notes(files.clone(), notes.clone())));
    link.listen().unwrap();
    tunnel::listen(link.clone()).unwrap();
    let at = ([127, 0, 0, 1], serene_link::PORT).into();
    let connect = || Reader::new(tls::connect(&mine, at, &pc.print).unwrap());

    // a stranger gets nothing, and pairs only with the secret
    assert_eq!(call(&mut connect(), "GET /state", b"").0, 403);
    assert_eq!(call(&mut connect(), "POST /pair", br#"{"secret":"x","name":"P"}"#).0, 403);
    let secret = link.pairing.begin();
    let mut c = connect();
    let (s, b) = call(&mut c, "POST /pair", json!({ "secret": secret, "name": "Pixel" }).to_string().as_bytes());
    assert_eq!((s, serde_json::from_slice::<Value>(&b).unwrap()["name"].as_str()), (200, Some("PC")));

    // the files of the computer
    let q = |p: &Path| serene_link::http::encode(&p.to_string_lossy());
    let (_, b) = call(&mut c, &format!("GET /list?path={}", q(&files)), b"");
    let l: Value = serde_json::from_slice(&b).unwrap();
    assert_eq!((l[0]["n"].as_str(), l[0]["d"].as_bool(), l[1]["n"].as_str(), l[1]["s"].as_u64()), (Some("sub"), Some(true), Some("a b.txt"), Some(10)));
    assert_eq!(call(&mut c, &format!("GET /file?path={}", q(&files.join("a b.txt"))), b"").1, b"0123456789");
    assert_eq!(call(&mut c, "PUT /file?to=inbox&name=..%2Fx.txt&offset=0&total=5", b"abc").0, 201);
    assert_eq!(call(&mut c, "GET /have?to=inbox&name=..%2Fx.txt&total=5", b"").1, br#"{"have":3,"whole":false}"#);
    assert_eq!(call(&mut c, "PUT /file?to=inbox&name=..%2Fx.txt&offset=3&total=5", b"de").0, 201);
    assert_eq!(fs::read(files.join("inbox").join(".._x.txt")).unwrap(), b"abcde");
    assert_eq!(call(&mut c, "POST /clip", br#"{"text":"hello"}"#).0, 200);
    assert_eq!(call(&mut c, "POST /do", br#"{"what":"nonsense"}"#).0, 404);

    // the connection that stays, and the way back
    let sent = |what: &str, v: Value| tunnel::ask(&pc.password, what, &v).unwrap();
    assert_eq!(sent("ring", json!({})), 503);
    let mut e = connect();
    Head { first: "GET /events HTTP/1.1".into(), fields: vec![] }.write(&mut e.from).unwrap();
    e.from.flush().unwrap();
    assert_eq!(e.head().unwrap().unwrap().status(), 200);
    assert!(e.line().unwrap().unwrap().contains("volume"));
    assert_eq!(sent("ring", json!({})), 200);
    assert_eq!(e.line().unwrap().unwrap(), r#"{"t":"ring"}"#);
    assert_eq!(tunnel::ask("wrong", "ring", &json!({})).unwrap(), 401);

    // the files of the phone, through breaks
    let data: Arc<Vec<u8>> = Arc::new((0..9_000_000u32).map(|i| (i % 251) as u8).collect());
    let took = Arc::new(Mutex::new(vec![]));
    phone(mine.clone(), pc.print.clone(), data.clone(), took.clone());
    let mut near = Reader::new(TcpStream::connect(("127.0.0.1", serene_link::LOCAL_PORT)).unwrap());
    near.from.set_read_timeout(Some(Duration::from_secs(20))).unwrap();
    let auth = ("Authorization".to_string(), tunnel::sign_in(&pc.password));
    let mut ask = |first: &str, body: &[u8]| {
        Head { first: format!("{first} HTTP/1.1"), fields: vec![auth.clone(), ("Content-Length".into(), body.len().to_string()), ("Destination".into(), "http://127.0.0.1:47813/DCIM/b.jpg".into())] }.write(&mut near.from).unwrap();
        near.from.write_all(body).unwrap();
        let a = near.head().unwrap().unwrap();
        (a.status(), near.all(a.length().unwrap(), 1 << 30).unwrap())
    };
    let (s, b) = ask("GET /DCIM/a.jpg", b"");
    assert!(s == 200 && b == **data, "whole, though it broke twice");
    assert_eq!(ask("MOVE /DCIM/a.jpg", b""), (207, b"MOVE /DCIM/a.jpg HTTP/1.1".to_vec()));
    assert_eq!(ask("PUT /DCIM/c.jpg", &data).0, 201);
    assert!(*took.lock().unwrap() == **data, "whole, though the answer to a piece was lost");

    // for Serene Files, which only says which file: it is told how far it is, also through a break
    let (mine_, body) = (root.join("big.bin"), |f: &std::path::Path| json!({ "from": f, "to": "/DCIM/d e.bin" }).to_string());
    fs::write(&mine_, &**data).unwrap();
    took.lock().unwrap().clear();
    let mut one = Reader::new(TcpStream::connect(("127.0.0.1", serene_link::LOCAL_PORT)).unwrap());
    let mut say = |f: &std::path::Path| {
        Head { first: "POST /_serene/put HTTP/1.1".into(), fields: vec![("Authorization".into(), tunnel::sign_in(&pc.password)), ("Content-Length".into(), body(f).len().to_string())] }.write(&mut one.from).unwrap();
        one.from.write_all(body(f).as_bytes()).unwrap();
        assert_eq!(one.head().unwrap().unwrap().status(), 200);
        // a byte for each line, or no more comes
        std::iter::from_fn(|| { let l = one.line().unwrap()?; if !l.starts_with('=') { one.from.write_all(b".").unwrap(); } Some(l) }).collect::<Vec<_>>()
    };
    let lines = say(&mine_);
    assert!(*took.lock().unwrap() == **data && lines.last().unwrap() == "=201" && lines.iter().any(|l| l == "wait"), "{lines:?}");
    let far: Vec<usize> = lines.iter().filter_map(|l| l.parse().ok()).collect();
    assert!(far.is_sorted() && far.len() == 9 && *far.last().unwrap() == data.len(), "{far:?}");

    // the list of its files is asked for when it says that they changed, and goes with the phone
    let mut c = connect();
    for _ in 0..2 { assert_eq!(call(&mut c, "POST /about", br#"{"battery":50,"files":"7"}"#).0, 200); }
    let kept = root.join("pc").join(serene_link::index::FILE);
    for _ in 0..100 { if kept.is_file() { break; } std::thread::sleep(Duration::from_millis(50)); }
    assert_eq!(fs::read_to_string(&kept).unwrap(), "7\ni\t5\t10\t9\t/DCIM/a.jpg\n");

    // the connection that stays breaks off, which the phone does not notice: its files are there all the same
    drop(e);
    for _ in 0..100 { if link.phone.at().is_none() { break; } sent("ring", json!({})); std::thread::sleep(Duration::from_millis(50)); }
    assert!(link.phone.at().is_none(), "gone");
    assert_eq!(ask("PROPFIND /DCIM", b""), (207, b"PROPFIND /DCIM HTTP/1.1".to_vec()));
    assert_eq!(pc.paired().unwrap().address.as_deref(), Some("127.0.0.1"), "where to knock after a restart");
    let mut e = connect();
    Head { first: "GET /events HTTP/1.1".into(), fields: vec![] }.write(&mut e.from).unwrap();
    e.from.flush().unwrap();
    assert!(e.head().unwrap().unwrap().status() == 200 && e.line().unwrap().unwrap().contains("volume"));

    // over
    link.unpair();
    assert!(!kept.exists());
    let mut last = e.line().unwrap().unwrap();
    while last.contains("ring") { last = e.line().unwrap().unwrap(); } // what the broken connection may have lost is said again
    assert_eq!(last, r#"{"t":"unpaired"}"#);
    assert_eq!(call(&mut connect(), "GET /state", b"").0, 403);
    let n = notes.lock().unwrap().clone();
    assert!(["files 1", "online false", "clip hello", "online true"].iter().all(|w| n.iter().any(|l| l == w)) && n.iter().any(|l| l == "arrived .._x.txt false"), "{n:?}");
    fs::remove_dir_all(&root).unwrap();
}
