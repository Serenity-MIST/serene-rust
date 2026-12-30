//! serene-desktop: the desktop window's message handlers
//! (one function per arm of `proc`; shares the parent's items through `super::*`).
#![allow(unsafe_op_in_unsafe_fn)] // the arms sat inside an unsafe block

mod keys;
mod notify;

use super::*;
pub(super) use keys::{handle_list_key, properties_of};
pub(super) use notify::{on_notify, under_selected};

thread_local! { static RETRY: std::cell::RefCell<Option<(usize, String, String)>> = const { std::cell::RefCell::new(None) }; } // a rename refused for bad characters: (row, name it was for, typed text) to reopen the editor on (#683)

pub(super) unsafe fn on_create(h: HWND) -> LRESULT {
        ui::set_dpi(GetDpiForWindow(h));
        let inst = GetModuleHandleW(ptr::null());
        desk_arrow::allow_broadcast(h);
        let list = CreateWindowExW(0, w("SysListView32").as_ptr(), ptr::null(), WS_CHILD | WS_VISIBLE | desk::LIST_VIEW | LVS_EDITLABELS | LVS_SHOWSELALWAYS | LVS_SHAREIMAGELISTS, 0, 0, 0, 0, h, 0 as _, inst, ptr::null());
        put(list, LVM_SETEXTENDEDLISTVIEWSTYLE, 0, (LVS_EX_FULLROWSELECT | LVS_EX_DOUBLEBUFFER) as isize);
        let mut fi: SHFILEINFOW = std::mem::zeroed();
        let il = SHGetFileInfoW(w("C:\\").as_ptr(), 0, &mut fi, size_of::<SHFILEINFOW>() as u32, SHGFI_SYSICONINDEX | SHGFI_SMALLICON);
        put(list, LVM_SETIMAGELIST, LVSIL_SMALL as usize, il as isize);
        SetWindowTheme(list, w("Explorer").as_ptr(), ptr::null()); // modern translucent selection instead of classic solid blue
        apply_icon_size(list);
        desktop::shadow::init();
        // transparent background (the desktop paints it) and optional shadowed labels (ListviewShadow)
        put(list, LVM_SETEXTENDEDLISTVIEWSTYLE, LVS_EX_TRANSPARENTBKGND as usize, LVS_EX_TRANSPARENTBKGND as isize);
        desktop::shadow::apply_desktop_shadow_style(list);
        for msg in [LVM_SETBKCOLOR, LVM_SETTEXTBKCOLOR] { put(list, msg, 0, CLR_NONE); }
        put(list, LVM_SETTEXTCOLOR, 0, 0x00FF_FFFF);
        desk_alpha::attach(list);
        reload_wall();
        // like explorer's desktop: wallpaper apps look for a SHELLDLL_DefView under Progman
        CreateWindowExW(WS_EX_LAYERED, w("SHELLDLL_DefView").as_ptr(), ptr::null(), WS_CHILD, 0, 0, 0, 0, h, 0 as _, inst, ptr::null());
        watch_desktop(h as isize);
        own_icons::tell(h);
        fences::start_hang_watchdog(h as isize); // dumps the process if the UI thread ever hangs
        fences::load_and_show(h); // the saved fences appear with the desktop
        slideshow::start();
        SetTimer(h, 7, 2000, None); // live wallpaper on / off (desk::check_live)
        ST.with_borrow_mut(|st| st.list = list);
        clipcue::listen(h); // cut / copied files wait with a cue (#681)
        let _ = sh::register_drop(list as _, h as isize);
        if icons_hidden() { ShowWindow(list, SW_HIDE); }
        // OLE finds the parent through transparent list margins or the live desktop wallpaper.
        let _ = sh::register_drop(h as _, h as isize);
        load(sh::desktop_dirs().into_iter().next().unwrap_or_default());
        use windows::Win32::UI::Shell::{FOLDERID_Desktop, FOLDERID_Documents, FOLDERID_Downloads, FOLDERID_Music, FOLDERID_Pictures, FOLDERID_Videos};
        let dirs: Vec<PathBuf> = [&FOLDERID_Desktop, &FOLDERID_Downloads, &FOLDERID_Documents, &FOLDERID_Pictures, &FOLDERID_Music, &FOLDERID_Videos].iter().filter_map(|id| sh::known_dir(id)).collect();
        shellwin::register_resident(&dirs);
        classic::start(h);
        0
}

/// A rename typed with bad characters was refused: say why (as Explorer does), then reopen the editor on the same row;
/// LVN_BEGINLABELEDIT puts the typed text back and selects it (#683).
pub(super) unsafe fn retry_rename(h: HWND) {
    let Some((i, _, _)) = RETRY.with_borrow(|r| r.clone()) else { return };
    warn(h, ui::bad_name_text());
    let list = ST.with_borrow(|st| st.list);
    SetFocus(list);
    put(list, LVM_EDITLABELW, i, 0); // LVN_BEGINLABELEDIT consumes RETRY and restores the text
    RETRY.with_borrow_mut(|r| *r = None); // still there: the editor never opened, do not restore it on a later rename
}

thread_local! {
    /// The folder and name the open name box belongs to.
    static EDITING: std::cell::RefCell<Option<(PathBuf, String)>> = const { std::cell::RefCell::new(None) };
}

/// Number of UTF-16 code units of `s` that fit in `limit` without splitting a surrogate pair.
fn utf16_prefix_len(s: &str, limit: usize) -> usize {
    let mut n = 0;
    for ch in s.chars() {
        let need = ch.len_utf16();
        if n + need > limit { break; }
        n += need;
    }
    n
}
