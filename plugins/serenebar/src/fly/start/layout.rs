//! Start menu geometry and scroll math.

use super::*;
use super::catalog::group_of;

pub(in crate::fly) fn list_y() -> i32 { start_top() + if store_on() { 62 } else { 0 } }

pub(super) fn search_visible(hide_empty: bool, empty: bool, composing: bool) -> bool {
    !hide_empty || !empty || composing
}

pub(in crate::fly) fn show_start_search() -> bool {
    search_visible(opt(Opt::NoStartSearch) != 0, QUERY.with_borrow(|s| s.is_empty()), ime::composing())
}

thread_local! {
    static PHYS_KBD: Cell<bool> = const { Cell::new(true) };
}

/// Whether a raw-input keyboard device path looks like a physical keyboard rather than a virtual/TabTip device.
pub(in crate::fly) fn is_physical_kbd_name(name: &str) -> bool {
    let low = name.to_ascii_lowercase();
    !low.is_empty() && !low.contains("tabtip") && !low.contains("virtual")
}


/// Evaluates whether a physical keyboard is attached (called when Start opens, not per paint).
pub(in crate::fly) fn refresh_phys_kbd() {
    PHYS_KBD.set(unsafe { has_physical_keyboard() });
}

unsafe fn has_physical_keyboard() -> bool {
    use windows_sys::Win32::UI::Input::{GetRawInputDeviceInfoW, GetRawInputDeviceList, RAWINPUTDEVICELIST, RIDI_DEVICENAME, RIM_TYPEKEYBOARD};
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_CONVERTIBLESLATEMODE};
    if GetSystemMetrics(SM_CONVERTIBLESLATEMODE) == 0 {
        return false; // 2-in-1 in tablet/slate mode
    }
    let sz = std::mem::size_of::<RAWINPUTDEVICELIST>() as u32;
    let mut count = 0u32;
    if GetRawInputDeviceList(null_mut(), &mut count, sz) == u32::MAX || count == 0 {
        return false;
    }
    let mut list = vec![RAWINPUTDEVICELIST { hDevice: null_mut(), dwType: 0 }; count as usize];
    if GetRawInputDeviceList(list.as_mut_ptr(), &mut count, sz) == u32::MAX {
        return false;
    }
    for d in &list[..count as usize] {
        if d.dwType != RIM_TYPEKEYBOARD {
            continue;
        }
        let mut chars = 0u32;
        if GetRawInputDeviceInfoW(d.hDevice, RIDI_DEVICENAME, null_mut(), &mut chars) == u32::MAX || chars == 0 {
            return true;
        }
        let mut buf = vec![0u16; chars as usize];
        if GetRawInputDeviceInfoW(d.hDevice, RIDI_DEVICENAME, buf.as_mut_ptr().cast(), &mut chars) == u32::MAX {
            return true;
        }
        let name = String::from_utf16_lossy(&buf[..chars as usize]).trim_end_matches('\0').to_string();
        if is_physical_kbd_name(&name) {
            return true;
        }
    }
    false
}

pub(in crate::fly) fn show_start_kbd() -> bool {
    show_start_search() && !PHYS_KBD.get()
}

pub(in crate::fly) fn start_kbd_rect(w: i32) -> RECT {
    r(w - 58, 24, w - 26, 52)
}

pub(in crate::fly) fn start_top() -> i32 { if show_start_search() { 66 } else { 14 } }

pub(in crate::fly) fn store_on() -> bool {
    crate::store_shown()
}

/// Start's width in logical px.
pub(in crate::fly) fn start_w() -> i32 { 560 }
/// One row of the list.
pub(super) fn row_h() -> i32 { 40 }
/// Start's height below its app list.
pub(in crate::fly) fn foot() -> i32 { START_FOOT }

/// Where the app list ends at the right.
pub(in crate::fly) fn list_right(w: i32) -> i32 { w - 12 }

/// Where the recent apps are in Start's list: `n` rows from row `at` on.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(in crate::fly) struct Seg {
    pub(in crate::fly) at: usize,
    pub(in crate::fly) n: usize,
}

pub(in crate::fly) fn start_h() -> i32 {
    let px = match BAR_ROOM.get() { 0 => unsafe { pop_room() }, other => other }; // next to the bar of another monitor: its room
    let room = (px as f32 / SCALE.get()) as i32;
    room.min(640).max(list_y() + 40 * 3 + START_FOOT)
}

/// App rows that fit in Start; in the grid, the tiles that fit.
pub(in crate::fly) fn start_rows() -> usize {
    if grid() {
        return GRID_COLS * ((start_h() - list_y() - foot()) / GRID_H).max(1) as usize;
    }
    rows_in(start_h(), list_y())
}

/// Start as a grid of tiles, like Windows 11's (Settings), while nothing is typed: search results stay a list.
pub(in crate::fly) fn grid() -> bool {
    crate::start_prefs::grid() && QUERY.with_borrow(|q| q.is_empty())
}

/// Apps per step of the arrow keys and the wheel: a row of tiles in the grid, one row of the list.
pub(in crate::fly) fn start_step() -> usize {
    if grid() { GRID_COLS } else { 1 }
}

/// Whether `app` is listed under the expanded Start folder `open`.
pub(in crate::fly) fn is_open_folder_child(app: &AppEntry, open: &str) -> bool {
    !app.is_group && !open.is_empty() && group_of(&app.path_str) == Some(open)
}

/// Apps under an expanded Start folder shift right by half an icon.
pub(in crate::fly) const FOLDER_HALF_ICON: i32 = 12;

/// Where the `i`th row of Start's list sits.
pub(in crate::fly) fn app_rect(w: i32, i: usize) -> RECT {
    if grid() {
        let (c, row, cw) = ((i % GRID_COLS) as i32, (i / GRID_COLS) as i32, (w - 24) / GRID_COLS as i32);
        return r(12 + c * cw, list_y() + row * GRID_H, 12 + (c + 1) * cw, list_y() + (row + 1) * GRID_H);
    }
    r(12, list_y() + row_h() * i as i32, list_right(w), list_y() + row_h() * (i as i32 + 1))
}

/// The furthest Start can scroll: whole rows of tiles in the grid.
pub(in crate::fly) fn scroll_max() -> usize {
    let st = start_step();
    filtered().len().saturating_sub(start_rows()).div_ceil(st) * st
}

pub(in crate::fly) fn rows_in(h: i32, top: i32) -> usize {
    ((h - top - foot()) / row_h()).clamp(0, ROWS as i32) as usize
}

// Search results include folders and documents. The last four bytes may start inside a UTF-8 character.
pub(in crate::fly) fn has_exe_suffix(path: &str) -> bool {
    path.as_bytes().last_chunk::<4>().is_some_and(|tail| tail.eq_ignore_ascii_case(b".exe"))
}

// Shell objects stay on the thread that created them, including on early returns.
