//! What PC care changed, one by one with its time, each with what it takes to put it back. Written down for the user, so that it can be
//! undone after Settings was closed, too.
use super::*;
use crate::when;
use std::sync::Mutex;
use windows_sys::Win32::Foundation::HANDLE;

/// A process as it was before: its start, so that another one with its number is left alone, and its priority class.
#[derive(Clone, Debug, PartialEq)]
pub struct Was { pub pid: u32, pub born: u64, pub class: u32 }

#[derive(Clone, Debug, PartialEq)]
pub enum Fix {
    /// A program that steps back for the others.
    Calmed { name: String, was: Vec<Was> },
    /// Balanced instead of saving power.
    FullSpeed,
    /// Files are gone for good; what was said about them.
    Cleaned(String),
}

impl Fix {
    fn write(&self) -> String {
        match self {
            Fix::Calmed { name, was } => format!("calmed\t{name}\t{}", was.iter().map(|w| format!("{}:{}:{}", w.pid, w.born, w.class)).collect::<Vec<_>>().join(" ")),
            Fix::FullSpeed => "full speed".into(),
            Fix::Cleaned(said) => format!("cleaned\t{}", said.replace(['\t', '\r', '\n'], " ")),
        }
    }

    fn read(line: &str) -> Option<Fix> {
        let mut p = line.split('\t');
        match (p.next()?, p.next(), p.next()) {
            ("calmed", Some(name), Some(all)) => {
                let one = |s: &str| { let mut n = s.split(':'); Some(Was { pid: n.next()?.parse().ok()?, born: n.next()?.parse().ok()?, class: n.next()?.parse().ok()? }) };
                Some(Fix::Calmed { name: name.into(), was: all.split(' ').filter_map(one).collect() })
            }
            ("full speed", None, None) => Some(Fix::FullSpeed),
            ("cleaned", Some(said), None) => Some(Fix::Cleaned(said.into())),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum State {
    /// Still so, and can be undone.
    Holds,
    /// Over by itself: a program that was started again is as it was, or another power mode was chosen since. Files are gone for good.
    Gone,
    /// Taken back, at this time.
    Undone(i64),
}

/// A line of the history. `at`: as `when::now`.
#[derive(Clone, Debug, PartialEq)]
pub struct Entry { pub at: i64, pub fix: Fix, pub state: State }

impl Entry {
    fn write(&self) -> String { format!("{}\t{}\t{}\n", self.at, if let State::Undone(t) = self.state { t } else { 0 }, self.fix.write()) }

    fn read(line: &str) -> Option<Entry> {
        let mut p = line.splitn(3, '\t');
        let (at, undone) = (p.next()?.parse().ok()?, p.next()?.parse::<i64>().ok()?);
        Some(Entry { at, fix: Fix::read(p.next()?)?, state: if undone > 0 { State::Undone(undone) } else { State::Holds } })
    }
}

static FILE: Mutex<()> = Mutex::new(());
/// The list keeps this many, the newest.
const MOST: usize = 100;

fn path() -> Option<PathBuf> { Some(PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join(r"Serene\care.txt")) }

fn load() -> Vec<Entry> { path().and_then(|p| std::fs::read_to_string(p).ok()).map(|t| t.lines().filter_map(Entry::read).collect()).unwrap_or_default() }

fn change(f: impl FnOnce(&mut Vec<Entry>)) {
    let _one = FILE.lock().unwrap_or_else(|e| e.into_inner());
    let Some(p) = path() else { return };
    let mut all = load();
    f(&mut all);
    let _ = p.parent().map(std::fs::create_dir_all);
    let _ = std::fs::write(p, all.iter().map(Entry::write).collect::<String>());
}

/// The newest first.
fn add(all: &mut Vec<Entry>, at: i64, fix: Fix) {
    all.insert(0, Entry { at, fix, state: State::Holds });
    all.truncate(MOST);
}

pub fn cleaned(said: &str) { change(|all| add(all, when::now(), Fix::Cleaned(said.into()))); }

/// The newest first, each with how it is now.
pub fn history() -> Vec<Entry> {
    let mut all = { let _one = FILE.lock().unwrap_or_else(|e| e.into_inner()); load() };
    // of the same setting only the last change is there to undo
    let mut power = false;
    for e in all.iter_mut().filter(|e| e.state == State::Holds) {
        let holds = match &e.fix {
            Fix::Calmed { was, .. } => was.iter().any(|w| with(w, |_| ()).is_some()),
            Fix::FullSpeed => !std::mem::replace(&mut power, true) && power_mode::chosen() == Some(power_mode::Mode::Balanced),
            Fix::Cleaned(_) => false,
        };
        if !holds { e.state = State::Gone; }
    }
    all
}

/// What is still so.
pub fn holding() -> Vec<Fix> { history().into_iter().filter(|e| e.state == State::Holds).map(|e| e.fix).collect() }

fn with<R>(w: &Was, f: impl FnOnce(HANDLE) -> R) -> Option<R> {
    let h = eco::open(w.pid)?;
    let r = unsafe { eco::times(h) }.is_some_and(|t| t.0 == w.born).then(|| f(h));
    unsafe { CloseHandle(h) };
    r
}

/// Puts right this one thing. None: it could not be, or it is not for us to do.
pub fn fix(found: &Finding) -> Option<Fix> {
    let done = match found {
        Finding::Busy { name, calm: true, .. } => {
            let windows = calm::windows();
            let of: Vec<u32> = health::processes().into_iter().filter(|p| bare(&p.name).eq_ignore_ascii_case(name)).map(|p| p.pid).collect();
            // somebody opened its window since
            if of.iter().any(|p| windows.contains_key(p)) { return None; }
            let was: Vec<Was> = of.into_iter().filter_map(step_back).collect();
            if was.is_empty() { return None; }
            Fix::Calmed { name: name.clone(), was }
        }
        Finding::Saving => power_mode::set(power_mode::Mode::Balanced).then_some(Fix::FullSpeed)?,
        _ => return None,
    };
    change(|all| add(all, when::now(), done.clone()));
    Some(done)
}

/// None: Windows did not let us, or somebody slowed it already.
fn step_back(pid: u32) -> Option<Was> {
    let h = eco::open(pid)?;
    let was = unsafe { eco::times(h) }.and_then(|t| {
        let class = unsafe { GetPriorityClass(h) };
        // below the others, not the last of all: what it does still ends
        if class == 0 || class == IDLE_PRIORITY_CLASS || unsafe { SetPriorityClass(h, BELOW_NORMAL_PRIORITY_CLASS) } == 0 { return None; }
        eco::throttle(h, true);
        Some(Was { pid, born: t.0, class })
    });
    unsafe { CloseHandle(h) };
    was
}

/// Puts this one back as it was, and writes down when.
pub fn undo(e: &Entry) -> bool {
    let ok = put_back(&e.fix);
    if ok { change(|all| if let Some(x) = all.iter_mut().find(|x| x.at == e.at && x.fix == e.fix) { x.state = State::Undone(when::now()); }); }
    ok
}

fn put_back(f: &Fix) -> bool {
    match f {
        Fix::Calmed { was, .. } => was.iter().filter_map(|w| with(w, |h| { eco::throttle(h, false); unsafe { SetPriorityClass(h, w.class) != 0 } })).all(|ok| ok),
        Fix::FullSpeed => power_mode::set(power_mode::Mode::Efficiency),
        Fix::Cleaned(_) => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_was_done_is_read_as_it_was_written() {
        for f in [Fix::Calmed { name: "My updater".into(), was: vec![Was { pid: 4, born: 133_000_000_000_000_000, class: 32 }, Was { pid: 8, born: 5, class: 16384 }] }, Fix::FullSpeed] {
            assert_eq!(Fix::read(&f.write()).as_ref(), Some(&f));
            for state in [State::Holds, State::Undone(9)] {
                let e = Entry { at: 7, fix: f.clone(), state };
                assert_eq!(Entry::read(e.write().trim_end()), Some(e));
            }
        }
        assert_eq!(Fix::read(&Fix::Cleaned("a\tb\nc".into()).write()), Some(Fix::Cleaned("a b c".into())));
        assert_eq!(Fix::read("something newer\tx"), None);
    }

    #[test]
    fn the_list_has_the_newest_first_and_an_end() {
        let mut all = vec![];
        for i in 0..120 { add(&mut all, i, Fix::Cleaned(i.to_string())); }
        assert_eq!((all.len(), all[0].at), (MOST, 119));
    }

    #[test]
    fn a_process_is_slowed_and_put_back() {
        let mut c = std::process::Command::new("ping").args(["-n", "30", "127.0.0.1"]).stdout(std::process::Stdio::null()).spawn().unwrap();
        let class = |w: &Was| with(w, |h| unsafe { GetPriorityClass(h) });
        let was = step_back(c.id()).unwrap();
        assert_eq!(class(&was), Some(BELOW_NORMAL_PRIORITY_CLASS));
        assert_eq!(class(&Was { born: was.born + 1, ..was.clone() }), None, "another process with its number");
        assert!(put_back(&Fix::Calmed { name: "ping".into(), was: vec![was.clone()] }));
        assert_eq!(class(&was), Some(was.class));
        let _ = (c.kill(), c.wait());
    }
}
