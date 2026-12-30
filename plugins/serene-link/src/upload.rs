//! A file on its way to the phone. It goes in pieces, each of which can be said again after a break, and the next ones are on their way
//! before the phone has answered to the first: up to 0.1.5 the Wi-Fi rested after every piece.
use serde_json::{Value, json};
use std::{collections::VecDeque, io::{self, Read, Write}, net::TcpStream, path::Path, sync::Arc, time::{Duration, Instant}};
use crate::{http::{Head, Reader, encode}, serve::Link, tunnel::Far};

const PIECE: usize = 1 << 20;
/// Pieces the phone has not answered to yet; they are kept until it does.
const AHEAD: usize = 8;
/// How long a copy waits for a phone that went.
pub const PATIENCE: Duration = Duration::from_secs(600);
/// The phone's name for a file that is not whole yet (`Computer.PART` in the app).
const PART: &str = ".serene-part";

pub enum News { /** So many bytes are there. */ Sent(u64), /** The phone went; it goes on when it is back. */ Waiting }

/// Sends what `read` gives, `total` bytes, as the request `h`. `news` is told how it goes; false from it ends the copy. The phone's status.
pub fn upload(far: &mut Far, h: &Head, total: u64, read: &mut dyn FnMut(&mut [u8]) -> io::Result<()>, news: &mut dyn FnMut(News) -> bool) -> io::Result<u16> {
    let stopped = || io::Error::new(io::ErrorKind::ConnectionAborted, "the copy was stopped");
    let (begun, mut disk, mut breaks) = (Instant::now(), Duration::ZERO, 0u32);
    let (mut told, mut free): (VecDeque<(u64, Vec<u8>)>, Vec<Vec<u8>>) = Default::default();
    // `next` of the pieces kept is the first this connection has not carried
    let (mut at, mut next, mut whole, mut gone) = (0u64, 0usize, false, None::<Instant>);
    loop {
        if !whole && told.len() < AHEAD && next == told.len() {
            let n = (PIECE as u64).min(total - at) as usize;
            let mut b = free.pop().unwrap_or_default();
            b.resize(n, 0);
            let now = Instant::now();
            read(&mut b)?;
            disk += now.elapsed();
            told.push_back((at, b));
            at += n as u64;
            whole = at >= total;
        }
        let done = (|| {
            let r = far.get()?;
            if let Some((at, b)) = told.get(next) {
                let mut p = h.clone();
                p.drop("Expect");
                p.set("Content-Length", b.len());
                p.set("X-Serene-Offset", at);
                p.set("X-Serene-Total", total);
                p.write(&mut r.from)?;
                r.from.write_all(b)?;
                r.from.flush()?;
                next += 1;
            }
            if next < told.len() || !whole && told.len() < AHEAD { return Ok(None); }
            let a = r.head()?.ok_or(io::ErrorKind::UnexpectedEof)?;
            r.all(a.length().unwrap_or(0), 1 << 20)?;
            Ok(Some(a.status()))
        })();
        match done {
            Ok(None) => {}
            Ok(Some(s)) if s < 300 => {
                (gone, next) = (None, next - 1);
                let Some((from, b)) = told.pop_front() else { continue };
                let there = from + b.len() as u64;
                free.push(b);
                if !news(News::Sent(there)) { drop_part(far, h); return Err(stopped()); }
                if whole && told.is_empty() { far.link.computer.tell(&pace("sent to", total, begun.elapsed(), Some(disk), breaks)); return Ok(s); }
            }
            Ok(Some(s)) => { far.to = None; return Ok(s); } // more of it is on its way: that connection is over
            Err(e) => {
                let e: io::Error = e;
                (far.to, next) = (None, 0);
                if gone.is_none() { breaks += 1; }
                if gone.get_or_insert_with(Instant::now).elapsed() > PATIENCE { return Err(e); }
                if !news(News::Waiting) { drop_part(far, h); return Err(stopped()); }
                std::thread::sleep(Duration::from_millis(400));
            }
        }
    }
}

/// Half a file that nobody wants any more; when the phone is away it stays there, unseen, until the same file is sent again.
fn drop_part(far: &mut Far, h: &Head) {
    far.to = None;
    let _ = far.once(&Head { first: format!("DELETE {}{PART} HTTP/1.1", h.path()), fields: vec![("Content-Length".into(), "0".into())] }, b"");
    far.to = None;
}

/// A line for the log: how fast it was, and what took the time.
pub fn pace(what: &str, bytes: u64, took: Duration, disk: Option<Duration>, breaks: u32) -> String {
    let (mb, s) = (bytes as f64 / 1e6, took.as_secs_f64().max(0.001));
    let disk = disk.map_or(String::new(), |d| format!(", {:.1} s of it for this computer's disk", d.as_secs_f64()));
    format!("a file {what} the phone: {mb:.1} MB in {s:.1} s, {:.1} MB/s{disk}, {breaks} breaks", mb / s)
}

fn ask(method: &str, path: &str) -> Head { Head { first: format!("{method} {} HTTP/1.1", encode(path)), fields: vec![("Content-Length".into(), "0".into())] } }

fn seconds(m: &std::fs::Metadata) -> Option<u64> { m.modified().ok()?.duration_since(std::time::UNIX_EPOCH).ok().map(|d| d.as_secs()) }

fn file(far: &mut Far, from: &Path, there: &str, beside: bool, news: &mut dyn FnMut(News) -> bool) -> io::Result<u16> {
    let (mut f, total) = crate::files::open(from)?;
    let mut h = ask("PUT", there);
    if beside { h.set("X-Serene-Free", 1); } // a file of that name stays: this one becomes "(2)"
    if let Some(s) = f.metadata().ok().as_ref().and_then(seconds) { h.set("X-Serene-Modified", s); }
    upload(far, &h, total, &mut |b| f.read_exact(b), news)
}

/// `/_serene/put`, for Serene Files: this program reads the file itself, so that it goes through one program only. The answer is a line for
/// each piece that is there (how much of the file is), "wait" while the phone is away, and at the end "=" with the phone's status.
/// Whoever asked says one byte to each line but the last before more is sent, which is how a copy pauses, and closes the connection to stop it.
pub fn answer(far: &mut Far, near: &mut Reader<TcpStream>, v: &Value) -> io::Result<()> {
    let (Some(from), Some(to)) = (v["from"].as_str(), v["to"].as_str()) else { return crate::http::reply(&mut near.from, 400, "", b"") };
    Head { first: "HTTP/1.1 200 OK".into(), fields: vec![("Content-Type".into(), "text/plain".into()), ("Connection".into(), "close".into())] }.write(&mut near.from)?;
    near.from.set_read_timeout(None)?;
    let done = file(far, Path::new(from), to, false, &mut |n| {
        let line = match n { News::Sent(n) => format!("{n}\n"), News::Waiting => "wait\n".into() };
        near.from.write_all(line.as_bytes()).and_then(|()| near.all(1, 1)).is_ok_and(|b| b.len() == 1)
    });
    if let Err(e) = &done { far.link.computer.tell(&format!("a file did not get to the phone (connected: {}): {e}", far.link.phone.at().is_some())); }
    near.from.write_all(format!("={}\n", done.unwrap_or(503)).as_bytes())
}

/// Copies a file or a folder into a folder of the phone, whose name for its storage is the first part of a path.
fn tree(far: &mut Far, from: &Path, to: &str) -> io::Result<()> {
    let name = from.file_name().ok_or(io::ErrorKind::InvalidInput)?.to_string_lossy().into_owned();
    let there = format!("{to}/{name}");
    if from.is_dir() {
        let a = far.ask(&ask("MKCOL", &there), b"", Instant::now() + PATIENCE)?;
        far.rest(&a)?;
        for e in std::fs::read_dir(from)?.flatten() { tree(far, &e.path(), &there)?; }
        return Ok(());
    }
    match file(far, from, &there, true, &mut |_| true)? { s if s < 300 => Ok(()), s => Err(io::Error::other(format!("the phone said {s}"))) }
}

/// Sends files and folders to the phone's Download folder, on a thread of its own, and says when they are there.
pub fn all(link: &Arc<Link>, files: Vec<String>) {
    let link = link.clone();
    std::thread::spawn(move || {
        let mut far = Far { link: link.clone(), to: None };
        let (all, sent) = (files.len(), files.iter().filter(|f| tree(&mut far, Path::new(f), "/Download").is_ok()).count());
        link.computer.notice(&json!({ "kind": "sent", "sent": sent, "of": all }));
    });
}

#[cfg(test)]
#[test]
fn the_log_says_how_fast_it_was() {
    assert_eq!(pace("sent to", 700_000_000, Duration::from_secs(50), Some(Duration::from_millis(1500)), 1),
        "a file sent to the phone: 700.0 MB in 50.0 s, 14.0 MB/s, 1.5 s of it for this computer's disk, 1 breaks");
}
