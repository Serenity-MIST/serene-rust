//! The list of all files of the phone, kept on this computer: the search and the gallery have it at once, and while the phone is away.
//! The app writes it (`Index.kt`, also the form of a line); it is asked for again when the phone says that its files changed.
use std::{io, sync::{Arc, Mutex}, time::{Duration, Instant}};
use crate::{serve::Link, tunnel};

/// The file with it, beside the certificate.
pub const FILE: &str = "phone-files.txt";
/// A messenger that is busy changes the list all the time.
const EACH: Duration = Duration::from_secs(20);

#[derive(Default)]
pub struct Index(Mutex<State>);
#[derive(Default)]
struct State { busy: bool, last: Option<Instant>, wanted: Option<String> }

/// The stamp of a list: its first line.
pub fn stamp(list: &str) -> &str { list.lines().next().unwrap_or("") }

impl Index {
    /// The phone's files are at `stamp` now. Asks for the list on a thread of its own if ours is another one.
    pub fn changed(&self, link: &Arc<Link>, stamp: &str) {
        let mut s = self.0.lock().unwrap();
        s.wanted = Some(stamp.into());
        if std::mem::replace(&mut s.busy, true) { return; }
        drop(s);
        let link = link.clone();
        std::thread::spawn(move || while let Some(wait) = link.index.next(&link) { std::thread::sleep(wait); });
    }

    /// One round; how long to wait for the next one, None: there is nothing more to do.
    fn next(&self, link: &Arc<Link>) -> Option<Duration> {
        let mut s = self.0.lock().unwrap();
        let have = link.store.read(FILE).map(|l| stamp(&l).to_string()).unwrap_or_default();
        if s.wanted.as_ref().is_none_or(|w| *w == have) || link.phone.at().is_none() { s.busy = false; return None; }
        if let Some(left) = s.last.and_then(|t| EACH.checked_sub(t.elapsed())) { return Some(left); }
        s.last = Some(Instant::now());
        drop(s);
        let got = fetch(link, &have);
        let mut s = self.0.lock().unwrap();
        // the list may be newer than what was said: then that is said soon, too
        if let Ok(Some(new)) = &got { s.wanted = Some(new.clone()); }
        if got.is_err() || matches!(got, Ok(None)) { s.busy = false; return None; }
        Some(Duration::ZERO)
    }
}

/// The new list's stamp; None: the phone says ours is right.
fn fetch(link: &Arc<Link>, have: &str) -> io::Result<Option<String>> {
    let Some(list) = tunnel::phone_text(link, &format!("/_serene/index?was={have}"))? else { return Ok(None) };
    if !list.ends_with('\n') || stamp(&list).is_empty() { return Err(io::ErrorKind::InvalidData.into()); }
    link.store.write(FILE, list.as_bytes())?;
    link.computer.files_changed(list.lines().count().saturating_sub(1));
    Ok(Some(stamp(&list).into()))
}
