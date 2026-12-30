//! Pasting onto the desktop.

use super::*;

/// Ctrl+V and the menus: pastes into `dir`, then shows it.
pub(crate) fn paste_here(h: HWND, dir: &PathBuf) {
    if paste(h, dir) { return; } // on its way: WM_JOB / WM_SHELL_TRANSFER shows it
    reload();
}
