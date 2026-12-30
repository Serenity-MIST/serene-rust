#![allow(unsafe_op_in_unsafe_fn)]
use super::*;
use windows_sys::Win32::Graphics::Dwm::{DWMWA_CLOAK, DwmSetWindowAttribute};

// ---------- window frame ----------

/// Dark title bar in the bar's colours, rounded corners.
pub fn dark_title(h: HWND) {
    unsafe {
        let set = |attr: u32, v: i32| { DwmSetWindowAttribute(h, attr, &v as *const _ as _, 4); };
        serene_common::style::set_dark_title_bar(h, !serene_common::style::light()); // immersive dark mode, except on the light style
        set(33, 2); // round corners
        set(35, pal().bg as i32); // caption
        set(36, pal().text as i32); // caption text
        set(34, pal().line as i32); // border
    }
}

/// Shows a new window with `show`, but on screen only once it is painted: Windows puts a window up at once, and until its
/// first WM_PAINT what it had at its first size is plain white (#2552). Painting right after `show` is still too late now and
/// then; a cloaked window counts as visible, so it can paint before anyone sees it. The price is Windows' opening animation.
pub fn show_painted(h: HWND, show: impl FnOnce()) {
    unsafe {
        let cloak = |on: i32| { DwmSetWindowAttribute(h, DWMWA_CLOAK as u32, &on as *const _ as _, 4); };
        cloak(1);
        show();
        RedrawWindow(h, ptr::null(), ptr::null_mut(), RDW_INVALIDATE | RDW_ERASE | RDW_FRAME | RDW_ALLCHILDREN | RDW_UPDATENOW);
        cloak(0);
    }
}

/// Dark context menus / scrollbars for the whole process (uxtheme's unnamed exports 135 and 136). Missing = stays light.
pub fn dark_mode() {
    serene_common::style::menus();
}

/// The Serene style changed (the serenebar's broadcast): the Recycle Bin's list takes the new colours and font.
pub unsafe fn restyle(h: HWND) {
    unsafe extern "system" fn each(c: HWND, _: LPARAM) -> i32 {
        let mut cls = [0u16; 32];
        let n = GetClassNameW(c, cls.as_mut_ptr(), 32).max(0) as usize;
        if String::from_utf16_lossy(&cls[..n]) == "SysListView32" { style_list(c); }
        1
    }
    forget_brush();
    EnumChildWindows(h, Some(each), 0);
    dark_title(h);
    dark_mode();
    // the window class was registered with the old background brush
    let old = SetClassLongPtrW(h, GCLP_HBRBACKGROUND, CreateSolidBrush(pal().bg) as isize);
    DeleteObject(old as HGDIOBJ);
    RedrawWindow(h, ptr::null(), ptr::null_mut(), RDW_INVALIDATE | RDW_ERASE | RDW_ALLCHILDREN | RDW_FRAME);
}
