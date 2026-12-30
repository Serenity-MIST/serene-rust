//! The text fields of the window: the search on the Apps page, and the key handling every field shares.

use super::*;

// Keep the search box in the fixed title area when the list scrolls.

pub(super) static EDIT_PROC: std::sync::atomic::AtomicIsize = std::sync::atomic::AtomicIsize::new(0);

thread_local! {
    static SETTING_APP_SEARCH: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

struct SearchGuard(bool);
impl Drop for SearchGuard {
    fn drop(&mut self) { SETTING_APP_SEARCH.set(self.0); }
}

/// The field's own procedure, which keeps Enter and Esc (a single-line edit only beeps at them) for the window.
pub(super) unsafe extern "system" fn edit_proc(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        match msg {
            WM_KEYDOWN if wp == VK_RETURN as usize || wp == VK_ESCAPE as usize => {
                PostMessageW(GetParent(h), WM_EDIT_KEY, wp, 0); // posted: the field is destroyed there
                0
            }
            WM_CHAR if wp == 13 || wp == 27 => 0,
            WM_CHAR if wp == 1 => { SendMessageW(h, EM_SETSEL, 0, -1); 0 } // Ctrl+A in a prompt
            WM_CHAR if wp == serene_common::edits::CTRL_BACKSPACE => { serene_common::edits::delete_word(h); 0 }
            _ => CallWindowProcW(std::mem::transmute::<isize, WNDPROC>(EDIT_PROC.load(std::sync::atomic::Ordering::Relaxed)), h, msg, wp, lp),
        }
    }
}

#[test]
fn ctrl_a_selects_the_custom_dns_text() {
    unsafe {
        open_prompt(HWND_MESSAGE, Prompt::Dns("192.0.2.1, 192.0.2.2".into()));
        let h = APP.with_borrow(|a| a.edit as HWND);
        assert!(!h.is_null());
        SendMessageW(h, EM_SETSEL, 4, 4); // move the caret off the initial selection
        SendMessageW(h, WM_CHAR, 1, 1); // Ctrl+A
        SendMessageW(h, WM_CHAR, b'9' as usize, 1);
        let text = edit_text(h as isize);
        close_prompt(HWND_MESSAGE);
        assert_eq!(text, "9");
    }
}
