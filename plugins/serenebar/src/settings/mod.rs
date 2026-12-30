//! What the bar does when a setting of it changed. The settings themselves are in Serene Settings.
use super::*;

pub(crate) mod clock_format;
mod pick;
pub(crate) use pick::{ask_color, pick_file};

/// Puts the bar where it belongs and draws it again; `moved` = its place or size may have changed too.
pub(crate) unsafe fn relook(moved: bool) {
    let bar = BAR.load(Relaxed) as HWND;
    if bar.is_null() { return; } // `--preview`: no bar to move, and no work area of anyone else's to reserve
    place(bar);
    if moved {
        fs_update(bar); bar_anim(bar);
    }
    crate::system_theme::sync(); apply_opacity(bar); crate::island::update(); crate::always_on_top::sync_borders();
    InvalidateRect(bar, null(), 0);
}

/// Only the background of the bar fades: it is drawn with per-pixel alpha (see `present`).
pub(crate) unsafe fn apply_opacity(hwnd: HWND) {
    layer(hwnd, crate::paint::bar_alpha() < 255);
}
