//! The icons that programs, shortcuts and customised folders bring with them, asked for away from the thread that draws the
//! desktop. After a sign-in each of them has to come from a disk that everything else reads from as well: asked for one
//! after the other while drawing, the desktop stood still for seconds. It waits for them a moment, so that nothing
//! flickers when they are quick, and shows the icon of the type of file until the rest is there.
use super::*;
use std::{collections::{HashMap, HashSet}, sync::{Condvar, Mutex, OnceLock, atomic::AtomicIsize, mpsc::{Sender, channel}}, time::{Duration, Instant}};

/// How long drawing waits for icons, and how long after it began to wait it does not do so again: a fence asks for one after the other.
const MOMENT: Duration = Duration::from_millis(200);
const REST: Duration = Duration::from_secs(5);
static BEGAN: Mutex<Option<Instant>> = Mutex::new(None);

/// Until when to wait now.
fn patience(began: &mut Option<Instant>, now: Instant) -> Instant {
    if began.is_none_or(|b| now.duration_since(b) >= REST) { *began = Some(now); }
    began.unwrap_or(now) + MOMENT
}

#[derive(Default)]
struct Asked { waiting: HashSet<PathBuf>, found: HashMap<PathBuf, i32> }

impl Asked {
    /// Answers what is known and says which are to be asked for. An answer is given once: a later question is a new one, as
    /// the icon may have changed.
    fn take(&mut self, wanted: &[(PathBuf, bool)]) -> (Vec<Option<i32>>, Vec<(PathBuf, bool)>) {
        let mut ask = vec![];
        let now = wanted.iter().map(|(p, dir)| {
            let found = self.found.remove(p);
            if found.is_none() && self.waiting.insert(p.clone()) { ask.push((p.clone(), *dir)); }
            found
        }).collect();
        (now, ask)
    }

    fn answer(&mut self, p: PathBuf, icon: i32) {
        self.waiting.remove(&p);
        if self.found.len() > 4096 { self.found.clear(); } // answers nobody came back for
        self.found.insert(p, icon);
    }
}

static ASKED: Mutex<Option<Asked>> = Mutex::new(None);
static CAME: Condvar = Condvar::new();
static DESKTOP: AtomicIsize = AtomicIsize::new(0);

fn asked<T>(f: impl FnOnce(&mut Asked) -> T) -> T { f(ASKED.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_default()) }

/// The window that hears when icons came (`WM_OWN_ICONS`).
pub(crate) fn tell(desktop: HWND) { DESKTOP.store(desktop as isize, Relaxed); }

fn worker() -> &'static Sender<(PathBuf, bool)> {
    static TX: OnceLock<Sender<(PathBuf, bool)>> = OnceLock::new();
    TX.get_or_init(|| {
        let (tx, rx) = channel::<(PathBuf, bool)>();
        std::thread::spawn(move || {
            // icon handlers of programs expect an apartment of their own
            unsafe { let _ = windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_APARTMENTTHREADED); }
            while let Ok((p, dir)) = rx.recv() {
                let icon = icon_of(&p, dir);
                asked(|a| a.answer(p, icon));
                CAME.notify_all();
                // a full queue only means that the desktop is told already
                unsafe { PostMessageW(DESKTOP.load(Relaxed) as HWND, wm::WM_OWN_ICONS, 0, 0); }
            }
        });
        tx
    })
}

/// Only these need the disk: the rest is known by the name.
fn needs_disk(p: &std::path::Path, dir: bool) -> bool {
    !is_bin(p) && (dir || p.extension().is_some_and(|e| own_icon_type(&e.to_string_lossy())))
}

/// The icons of these files and folders; None: it comes later, with `WM_OWN_ICONS`.
pub(crate) fn of(files: &[(PathBuf, bool)]) -> Vec<Option<i32>> {
    let hard: Vec<(PathBuf, bool)> = files.iter().filter(|(p, dir)| needs_disk(p, *dir)).cloned().collect();
    let (mut known, ask) = asked(|a| a.take(&hard));
    if !ask.is_empty() {
        for q in ask { let _ = worker().send(q); }
        let until = patience(&mut BEGAN.lock().unwrap_or_else(|e| e.into_inner()), Instant::now());
        let mut a = ASKED.lock().unwrap_or_else(|e| e.into_inner());
        loop {
            if let Some(a) = a.as_mut() { for (k, (p, _)) in known.iter_mut().zip(&hard) { if k.is_none() { *k = a.found.remove(p); } } }
            let left = until.saturating_duration_since(Instant::now());
            if left.is_zero() || known.iter().all(Option::is_some) { break; }
            a = CAME.wait_timeout(a, left).unwrap_or_else(|e| e.into_inner()).0;
        }
    }
    let mut known = known.into_iter();
    files.iter().map(|(p, dir)| if needs_disk(p, *dir) { known.next().flatten() } else { Some(icon_of(p, *dir)) }).collect()
}

/// One icon to draw, and whether it is the right one already.
pub(crate) fn one(p: PathBuf, dir: bool) -> (i32, bool) {
    let file = [(p, dir)];
    match of(&file)[0] { Some(i) => (i, true), None => (general_icon(&file[0].0.to_string_lossy(), dir), false) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_icon_is_asked_for_once_and_given_once() {
        let mut a = Asked::default();
        let q = [(PathBuf::from("a.lnk"), false), (PathBuf::from("b.exe"), false)];
        assert_eq!(a.take(&q), (vec![None, None], q.to_vec()));
        assert_eq!(a.take(&q), (vec![None, None], vec![]), "on its way");
        a.answer(q[0].0.clone(), 7);
        assert_eq!(a.take(&q), (vec![Some(7), None], vec![]));
        assert_eq!(a.take(&q), (vec![None, None], vec![q[0].clone()]), "asked again later: it may have changed");
    }

    #[test]
    fn many_questions_wait_a_moment_together() {
        let (mut began, t) = (None, Instant::now());
        assert_eq!(patience(&mut began, t), t + MOMENT);
        assert_eq!(patience(&mut began, t + MOMENT * 2), t + MOMENT, "over already: no more waiting");
        assert_eq!(patience(&mut began, t + REST), t + REST + MOMENT);
    }

    #[test]
    fn only_files_with_an_icon_of_their_own_and_folders_wait() {
        let hard = |p: &str, dir| needs_disk(std::path::Path::new(p), dir);
        assert!(hard("x.LNK", false) && hard("x.exe", false) && hard("folder", true));
        assert!(!hard("x.txt", false) && !hard("x", false));
    }

    #[test]
    fn an_answer_that_is_quick_is_there_at_once() {
        let exe = std::env::current_exe().unwrap();
        let began = Instant::now();
        let mut got = of(&[(exe.clone(), false)])[0];
        while got.is_none() && began.elapsed().as_secs() < 20 { std::thread::sleep(Duration::from_millis(50)); got = of(&[(exe.clone(), false)])[0]; }
        assert!(got.is_some_and(|i| i >= 0));
    }
}
