//! "Something is full screen": the taskbar says it, background work waits on it.
//!
//! The sign is a named event that the taskbar holds while a full screen window is up. It goes with the process, so a
//! taskbar that ends during a game leaves nothing on. `Global\` because the file index runs in session 0.
use std::sync::atomic::{AtomicIsize, Ordering::Relaxed};
use std::time::Duration;
use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
use windows_sys::Win32::System::Threading::{CreateEventW, OpenEventW, SYNCHRONIZATION_SYNCHRONIZE};

const NAME: &str = "Global\\SereneFullScreen";
static HELD: AtomicIsize = AtomicIsize::new(0);

fn wide(s: &str) -> Vec<u16> { s.encode_utf16().chain([0]).collect() }

/// The taskbar's side: a full screen window came or went.
pub fn set(on: bool) { hold(&HELD, NAME, on) }

/// Whether something is full screen now. Asked by programs of any session.
pub fn on() -> bool { there(NAME) }

/// Returns once nothing is full screen.
pub fn wait_over() {
    while on() { std::thread::sleep(Duration::from_secs(10)); }
}

/// How long background work rests between two rounds: `usual`, and much longer while something is full screen.
pub fn rest(usual: Duration) -> Duration { rest_of(usual, on()) }

fn rest_of(usual: Duration, full: bool) -> Duration { if full { usual.max(Duration::from_secs(10)) } else { usual } }

fn hold(slot: &AtomicIsize, name: &str, on: bool) {
    let new = if on { unsafe { CreateEventW(std::ptr::null(), 1, 0, wide(name).as_ptr()) as isize } } else { 0 };
    let old = slot.swap(new, Relaxed);
    if old != 0 { unsafe { CloseHandle(old as HANDLE) }; }
}

fn there(name: &str) -> bool {
    let h = unsafe { OpenEventW(SYNCHRONIZATION_SYNCHRONIZE, 0, wide(name).as_ptr()) };
    if h.is_null() { return false; }
    unsafe { CloseHandle(h) };
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sign_is_there_only_while_it_is_held() {
        let (slot, name) = (AtomicIsize::new(0), format!("Local\\SereneFullScreenTest{}", std::process::id()));
        assert!(!there(&name));
        hold(&slot, &name, true);
        hold(&slot, &name, true); // twice leaves one
        assert!(there(&name));
        hold(&slot, &name, false);
        assert!(!there(&name));
    }

    #[test]
    fn background_work_rests_longer_in_a_game() {
        let usual = Duration::from_millis(200);
        assert_eq!(rest_of(usual, false), usual);
        assert_eq!(rest_of(usual, true), Duration::from_secs(10));
        assert_eq!(rest_of(Duration::from_secs(600), true), Duration::from_secs(600));
    }
}
