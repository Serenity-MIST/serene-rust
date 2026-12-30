#![allow(unsafe_op_in_unsafe_fn)]
use super::*;

/// Named shell locations arrive as `::{GUID}` or `shell:...`, not file-system paths.
pub(crate) fn namespace_target() -> Option<String> {
    serene_common::launch::args().skip(1).find_map(|a| {
        let t = a.trim_matches('"').rsplit(',').next().unwrap_or("").to_string(); // `/e,::{...}`
        let l = t.to_lowercase();
        (l.starts_with("::{") || l.starts_with("shell:")).then_some(t)
    })
}

/// `--bin`, or the Recycle Bin's own address (`::{645FF040-...}`, `shell:RecycleBinFolder`) from Start, search or a shortcut.
pub(crate) fn bin_wanted() -> bool {
    serene_common::launch::args().any(|a| a == "--bin") || namespace_target().is_some_and(|t| { let l = t.to_lowercase(); l.contains("645ff040-5081-101b-9f08-00aa002f954e") || l.ends_with("recyclebinfolder") })
}

pub(crate) fn focus_is_text_input(root: HWND) -> bool {
    unsafe {
        let focus = windows_sys::Win32::UI::Input::KeyboardAndMouse::GetFocus();
        if focus.is_null() || (focus != root && IsChild(root, focus) == 0) { return false; }
        let mut class = [0u16; 64];
        let n = GetClassNameW(focus, class.as_mut_ptr(), class.len() as i32).max(0) as usize;
        let cls = String::from_utf16_lossy(&class[..n.min(class.len())]).to_ascii_lowercase();
        cls == "edit" || cls.starts_with("richedit") || cls == "scintilla"
    }
}

const HOME: &str = "::{F874310E-B6B7-47DC-BC84-B9E6B38F5903}";

/// Network and Home by their shell addresses: Serene Files has pages of its own for them.
pub(crate) fn is_files_address(address: &str) -> bool {
    let a = address.trim();
    let a = a.get(..6).filter(|s| s.eq_ignore_ascii_case("shell:")).map_or(a, |_| &a[6..]);
    [NETWORK, "NetworkPlacesFolder", HOME, "HomeFolder", "QuickAccess"].iter().any(|k| a.eq_ignore_ascii_case(k))
}

/// Ctrl and the mouse wheel over the desktop: bigger or smaller icons, as in Explorer. True when the message is done with.
pub(crate) unsafe fn icon_size_wheel(msg: &MSG) -> bool { unsafe {
    let list = ST.with_borrow(|st| st.list);
    if msg.wParam & 0x0008 == 0 || msg.hwnd != list { return false; } // MK_CONTROL
    thread_local!(static REST: std::cell::Cell<i32> = const { std::cell::Cell::new(0) });
    let (steps, rest) = wheel_steps(REST.get(), (msg.wParam >> 16) as u16 as i16 as i32);
    REST.set(rest);
    let size = (0..steps.abs()).fold(desktop_scale(), |s, _| desktop_size_step(s, steps > 0));
    if size != desktop_scale() { set_desktop_scale(size); reload(); }
    true
}}

/// Wheel `delta` on top of the `rest` of earlier ones -> (whole notches of 120, new rest). Fine wheels and touchpads send
/// parts of a notch; turning the other way starts again from zero.
pub(crate) fn wheel_steps(rest: i32, delta: i32) -> (i32, i32) {
    let sum = if rest.signum() == delta.signum() { rest + delta } else { delta };
    (sum / 120, sum % 120)
}
