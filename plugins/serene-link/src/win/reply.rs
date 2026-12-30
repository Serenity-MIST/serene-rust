//! A small window to answer a message of the phone: who wrote what, one line to type in, Enter sends.
use super::{notices, wide};
use serene_common::{style::{pal, style, ui_face}, t};
use std::{cell::{Cell, RefCell}, mem::zeroed, ptr::{null, null_mut}};
use windows_sys::Win32::{Foundation::*, Graphics::{Dwm::DwmSetWindowAttribute, Gdi::*}, System::LibraryLoader::GetModuleHandleW, UI::{HiDpi::GetDpiForWindow, Input::KeyboardAndMouse::{SetFocus, VK_ESCAPE, VK_RETURN}, WindowsAndMessaging::*}};

thread_local! {
    static WINDOW: Cell<isize> = const { Cell::new(0) };
    static EDIT: Cell<isize> = const { Cell::new(0) };
    static BRUSH: Cell<isize> = const { Cell::new(0) };
    static TO: RefCell<(String, String)> = const { RefCell::new((String::new(), String::new())) }; // the message's key, its text
}

pub fn show(key: String, who: String, text: String) {
    unsafe {
        let old = WINDOW.get() as HWND;
        if !old.is_null() { DestroyWindow(old); }
        TO.set((key, text));
        let (class, inst) = (wide("SereneLinkReply"), GetModuleHandleW(null()));
        RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(proc), hInstance: inst, lpszClassName: class.as_ptr(), hCursor: LoadCursorW(null_mut(), IDC_ARROW), hIcon: LoadIconW(inst, 1 as _), ..zeroed() });
        let h = CreateWindowExW(WS_EX_TOPMOST, class.as_ptr(), wide(&who).as_ptr(), WS_POPUP | WS_CAPTION | WS_SYSMENU | WS_CLIPCHILDREN, 0, 0, 10, 10, null_mut(), null_mut(), inst, null());
        if h.is_null() { return; }
        WINDOW.set(h as isize);
        serene_common::style::set_dark_title_bar(h, !style().light());
        let ground = pal().bg;
        DwmSetWindowAttribute(h, 35, &ground as *const u32 as _, 4);
        let p = |n: i32| n * GetDpiForWindow(h).max(96) as i32 / 96;
        let mut r = RECT { left: 0, top: 0, right: p(400), bottom: p(150) };
        AdjustWindowRectEx(&mut r, WS_POPUP | WS_CAPTION | WS_SYSMENU, 0, 0);
        let (w, tall, mut work) = (r.right - r.left, r.bottom - r.top, zeroed::<RECT>());
        SystemParametersInfoW(SPI_GETWORKAREA, 0, &mut work as *mut _ as _, 0);
        SetWindowPos(h, null_mut(), work.right - w - p(12), work.bottom - tall - p(12), w, tall, SWP_NOZORDER);
        BRUSH.set(CreateSolidBrush(pal().hover) as isize);
        let e = CreateWindowExW(0, wide("EDIT").as_ptr(), null(), WS_CHILD | WS_VISIBLE | ES_AUTOHSCROLL as u32, p(20), p(106), p(360), p(26), h, null_mut(), inst, null());
        let f = CreateFontW(-p(15), 0, 0, 0, 400, 0, 0, 0, DEFAULT_CHARSET as _, 0, 0, CLEARTYPE_QUALITY as _, 0, wide(ui_face()).as_ptr());
        SendMessageW(e, WM_SETFONT, f as usize, 1);
        SendMessageW(e, 0x1501, 1, wide(t!("Ответить…", "Answer…")).as_ptr() as isize); // EM_SETCUEBANNER
        EDIT.set(e as isize);
        ShowWindow(h, SW_SHOW);
        serene_common::fg::force(h);
        SetFocus(e);
    }
}

/// Enter and Esc of the line; true: the key is dealt with.
pub fn key(m: &MSG) -> bool {
    if m.message != WM_KEYDOWN || m.hwnd as isize != EDIT.get() || EDIT.get() == 0 { return false; }
    if m.wParam == VK_RETURN as usize {
        let mut b = vec![0u16; 4000];
        let n = unsafe { GetWindowTextW(m.hwnd, b.as_mut_ptr(), b.len() as i32) }.max(0) as usize;
        let text = String::from_utf16_lossy(&b[..n]);
        if text.trim().is_empty() { return true; }
        TO.with_borrow(|t| notices::answer(&t.0, text.trim()));
    } else if m.wParam != VK_ESCAPE as usize { return false; }
    unsafe { DestroyWindow(WINDOW.get() as HWND) };
    true
}

unsafe extern "system" fn proc(h: HWND, m: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        match m {
            WM_CTLCOLOREDIT => {
                SetTextColor(wp as HDC, pal().text);
                SetBkColor(wp as HDC, pal().hover);
                BRUSH.get()
            }
            WM_ERASEBKGND => 1,
            WM_PAINT => {
                let (mut ps, mut r): (PAINTSTRUCT, RECT) = (zeroed(), zeroed());
                let dc = BeginPaint(h, &mut ps);
                GetClientRect(h, &mut r);
                let p = |n: i32| n * GetDpiForWindow(h).max(96) as i32 / 96;
                let ground = CreateSolidBrush(pal().bg);
                FillRect(dc, &r, ground);
                DeleteObject(ground);
                FillRect(dc, &RECT { left: p(12), top: p(98), right: r.right - p(12), bottom: p(138) }, BRUSH.get() as HBRUSH);
                let f = CreateFontW(-p(14), 0, 0, 0, 400, 0, 0, 0, DEFAULT_CHARSET as _, 0, 0, CLEARTYPE_QUALITY as _, 0, wide(ui_face()).as_ptr());
                let old = SelectObject(dc, f);
                SetTextColor(dc, pal().text);
                SetBkMode(dc, TRANSPARENT as i32);
                let mut t = RECT { left: p(16), top: p(8), right: r.right - p(16), bottom: p(90) };
                TO.with_borrow(|to| DrawTextW(dc, wide(&to.1).as_ptr(), -1, &mut t, DT_WORDBREAK | DT_NOPREFIX | DT_END_ELLIPSIS));
                SelectObject(dc, old);
                DeleteObject(f);
                EndPaint(h, &ps);
                0
            }
            WM_DESTROY => {
                DeleteObject(SendMessageW(EDIT.get() as HWND, WM_GETFONT, 0, 0) as _);
                DeleteObject(BRUSH.replace(0) as _);
                WINDOW.set(0);
                EDIT.set(0);
                0
            }
            _ => DefWindowProcW(h, m, wp, lp),
        }
    }
}
