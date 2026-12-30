//! What Enter and a double click open, as in Explorer: Enter everything that is selected,
//! with Alt the properties.

use super::*;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetKeyState, VK_RETURN};

pub(crate) const MOST: usize = 15; // Windows does not open more at once either

/// Row `i` was activated; `keys` is LVKF_*.
pub(crate) unsafe fn open_row(h: HWND, i: i32, keys: u32) {
    // single-click mode: Ctrl / Shift clicks only extend the selection
    let enter = unsafe { GetKeyState(VK_RETURN as i32) } < 0;
    let row = ST.with_borrow(|st| usize::try_from(i).ok().and_then(|i| st.rows.get(i)).map(|r| (exact::row_path(&st.dir, &r.name), r.dir)));
    let Some(row) = row else { return };
    if keys & LVKF_ALT != 0 { return crate::handlers::properties_of(h, &cur_dir(), &selected().2); }
    // with the mouse only the row under it: a click with Ctrl has just changed the selection
    let paths = if enter { selected().2 } else { Vec::new() };
    let all = if (2..=MOST).contains(&paths.len()) && paths.contains(&row.0) { with_kind(paths) } else { vec![row] };
    for (p, dir) in all { unsafe { activate(h, p, dir) }; }
}

/// Each path with whether its row is a folder.
fn with_kind(paths: Vec<PathBuf>) -> Vec<(PathBuf, bool)> {
    let folders: std::collections::HashSet<PathBuf> = ST.with_borrow(|st| st.rows.iter().filter(|r| r.dir).map(|r| exact::row_path(&st.dir, &r.name)).collect());
    paths.into_iter().map(|p| { let dir = folders.contains(&p); (p, dir) }).collect()
}
