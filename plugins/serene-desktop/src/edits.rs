//! serene-desktop: the name box of an icon.
//! (split out of main.rs; shares its items through `super::*`).

use super::*;
use serene_common::edits::{CTRL_BACKSPACE, delete_word};

/// Trace of the icon drags (%TEMP%\rx-drag.log), to find out where one stops working. Cheap: a few lines per drag.
pub(super) fn drag_log(s: &str) {
    use std::io::Write;
    let p = std::env::temp_dir().join("rx-drag.log");
    if let Ok(mut f) = fs::OpenOptions::new().create(true).append(true).open(p) { let _ = writeln!(f, "{s}"); }
}

/// Rename box subclass: Ctrl+Backspace plus layered-desktop refresh while typing.
pub(super) unsafe extern "system" fn label_proc(h: HWND, m: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        if m == WM_WINDOWPOSCHANGING {
            ui::clamp_rename_pos(lp);
        }
        if m == WM_CHAR && wp == CTRL_BACKSPACE {
            delete_word(h);
            desk_alpha::request_render(ST.with_borrow(|st| st.list));
            return 0;
        }
        if m == WM_LABEL_FULL {
            // a refused rename opens again with what was typed
            let (name, sel) = wm::LABEL_FULL.take(wp);
            SetWindowTextW(h, name.as_ptr());
            SendMessageW(h, EM_SETSEL, 0, sel as isize);
            return 1;
        }
        let r = CallWindowProcW(std::mem::transmute::<isize, WNDPROC>(LABEL_OLD.load(std::sync::atomic::Ordering::Relaxed)), h, m, wp, lp);
        if matches!(m, WM_CHAR | WM_KEYDOWN | WM_KEYUP | WM_PASTE | WM_CUT | WM_LBUTTONDOWN | WM_LBUTTONUP | WM_LBUTTONDBLCLK | WM_MOUSEMOVE) || m == 0x00B1 /* EM_SETSEL */ {
            HideCaret(h);
            desk_alpha::reset_blink();
            desk_alpha::request_render(ST.with_borrow(|st| st.list));
        }
        r
    }
}
