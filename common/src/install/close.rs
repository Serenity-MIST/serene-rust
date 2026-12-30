//! Which windows a program has open: asked before it is started again after an update.
use windows_sys::{Win32::{Foundation::{HWND, LPARAM}, UI::WindowsAndMessaging::{EnumWindows, GetWindowThreadProcessId, IsWindowVisible}}, core::BOOL};

/// The visible top windows of these processes, with the process of each.
pub(super) fn windows_of(pids: &[u32]) -> Vec<(isize, u32)> {
    unsafe extern "system" fn collect(h: HWND, lp: LPARAM) -> BOOL {
        let mut pid = 0;
        unsafe {
            GetWindowThreadProcessId(h, &mut pid);
            if IsWindowVisible(h) != 0 {
                (*(lp as *mut Vec<(isize, u32)>)).push((h as isize, pid));
            }
        }
        1
    }
    let mut v: Vec<(isize, u32)> = vec![];
    unsafe { EnumWindows(Some(collect), &mut v as *mut _ as LPARAM) };
    v.retain(|(_, pid)| pids.contains(pid));
    v
}

