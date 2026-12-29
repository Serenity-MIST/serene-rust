//! How often a program that keeps dying is started again.
use std::time::{Duration, Instant};

/// So many starts are allowed within `WINDOW`; rare crashes do not add up.
const MAX: u32 = 3;
const WINDOW: Duration = Duration::from_secs(120);
/// How long the desktop is left alone after that.
pub(crate) const PAUSE: Duration = Duration::from_secs(300);

pub(crate) struct Restarts { starts: u32, since: Instant }

impl Restarts {
    pub(crate) fn new(now: Instant) -> Self { Self { starts: 0, since: now } }

    /// Counts one more start, failed ones too; false = it keeps dying, do not start it.
    pub(crate) fn allow(&mut self, now: Instant) -> bool {
        if now.duration_since(self.since) > WINDOW { *self = Self::new(now); }
        self.starts += 1;
        self.starts <= MAX
    }

    pub(crate) fn spent(&self) -> bool { self.starts > MAX }
}

/// Something of a version installed in the last week keeps dying: true when the version before it is back in place.
pub(crate) fn previous_version(what: &str) -> bool {
    if !serene_common::install::previous_dir().join("version.txt").is_file() { return false; }
    crate::shell::log(&format!("{what} keeps dying after an update: going back to the previous version"));
    let code = serene_common::parts::run_silently("autoupdate back");
    crate::shell::log(&format!("previous version -> {code:?}"));
    code == Some(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn three_starts_in_two_minutes_and_then_no_more() {
        let t = Instant::now();
        let at = |s| t + Duration::from_secs(s);
        let mut r = Restarts::new(t);
        assert!([6, 12, 18].into_iter().all(|s| r.allow(at(s))));
        assert!(!r.spent() && !r.allow(at(24)) && r.spent());
        assert!(r.allow(at(121)), "a new window: counted from the start");
    }

    #[test]
    fn rare_crashes_never_stop_it() {
        let t = Instant::now();
        let mut r = Restarts::new(t);
        assert!((1..20).all(|i| r.allow(t + Duration::from_secs(i * 60 * 10))));
    }
}
