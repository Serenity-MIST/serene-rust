//! Extracted window-message and message-loop helpers for `wndproc`.
#![allow(unsafe_op_in_unsafe_fn)]
use super::*;

pub(crate) unsafe fn dispatch_loop_key(msg: &MSG, list: HWND) -> bool {
    if desk::context_key(msg) { return true; }
    // Shift+F10 arrives as WM_SYSKEYDOWN, which the list never reports as LVN_KEYDOWN: open the same menu as VK_APPS.
    // Only the list or the window itself: while an edit has focus its own menu must stay untouched (#670).
    if (msg.message == WM_KEYDOWN || msg.message == WM_SYSKEYDOWN) && msg.hwnd == list {
        let mods = serene_common::shortcuts::current_mods();
        if handlers::handle_list_key(GetAncestor(msg.hwnd, GA_ROOT), msg.wParam as u32, mods) {
            return true;
        }
    }
    false
}

pub(super) unsafe fn on_timer(h: HWND, wp: WPARAM) -> Option<LRESULT> {
    match wp {
        // waits out a drag or an open name box
        8 => {
            if !RENAMING.load(Relaxed) && !desk::dragging() && put(ST.with_borrow(|st| st.list), LVM_GETEDITCONTROL, 0, 0) == 0 {
                KillTimer(h, 8);
                if listing::desk_rows_changed() { reload(); }
            }
            return Some(0);
        }
        9 => { KillTimer(h, 9); desk::check_live(h, ST.with_borrow(|st| st.list)); return Some(0); }
        w if w == classic::TIMER => { if !classic::tick() { KillTimer(h, classic::TIMER); } return Some(0); }
        7 => {
            static LOOKS: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
            // during a game every fifth look is enough: the desktop can still be seen on another monitor
            if !LOOKS.fetch_add(1, Relaxed).is_multiple_of(5) && serene_common::gaming::on() { return Some(0); }
            follow_wallpaper(h);
            let list = ST.with_borrow(|st| st.list);
            if set_desktop_spacing(list) { reload(); }
            desk::check_work_area(list);
            desk::check_live(h, list);
            follow_bin(list); fences::refresh_look();
            follow_sysicons(h); // the desktop icon checkboxes of Personalization -> Themes drive our rows
            return Some(0);
        }
        _ => {}
    }
    None
}
