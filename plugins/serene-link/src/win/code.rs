//! The window with the code for the phone's camera. Two of them: first the app, for who does not have it yet, then the phone itself.
use super::{code_closed, link, on_window, wide};
use qrcodegen::{QrCode, QrCodeEcc};
use serene_common::{style::{pal, style, ui_face}, t};
use serene_link::pair;
use std::{cell::{Cell, RefCell}, mem::zeroed, ptr::{null, null_mut}};
use windows_sys::Win32::{Foundation::*, Graphics::{Dwm::DwmSetWindowAttribute, Gdi::*}, System::LibraryLoader::GetModuleHandleW, UI::{HiDpi::GetDpiForWindow, Input::KeyboardAndMouse::VK_ESCAPE, WindowsAndMessaging::*}};

/// Where the app is: the file of the newest release.
const APP: &str = "https://github.com/Serenity-MIST/serene-rust/releases/latest/download/Serene.apk";
const WIDE: i32 = 420;
const TALL: i32 = 560;
/// The button at the bottom that changes between the two codes.
const BUTTON: i32 = 40;

thread_local! {
    static WINDOW: Cell<isize> = const { Cell::new(0) };
    static CODE: RefCell<Option<QrCode>> = const { RefCell::new(None) };
    static APP_CODE: Cell<bool> = const { Cell::new(false) };
    static DONE: Cell<bool> = const { Cell::new(false) };
}

pub(super) fn dpi(h: HWND, n: i32) -> i32 { n * unsafe { GetDpiForWindow(h) }.max(96) as i32 / 96 }

fn make(app: bool) {
    APP_CODE.set(app);
    let text = if app { APP.to_string() } else {
        let (Some(l), Some(at)) = (link(), pair::address()) else { return CODE.set(None) };
        pair::link(&l.store, &l.computer.name(), &at.to_string(), &l.pairing.begin())
    };
    CODE.set(QrCode::encode_text(&text, QrCodeEcc::Medium).ok());
}

pub fn show() {
    unsafe {
        let old = WINDOW.get() as HWND;
        if !old.is_null() { serene_common::fg::force(old); return; }
        DONE.set(false);
        make(false);
        let (class, inst) = (wide("SereneLinkCode"), GetModuleHandleW(null()));
        RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(proc), hInstance: inst, lpszClassName: class.as_ptr(), hCursor: LoadCursorW(null_mut(), IDC_ARROW), hIcon: LoadIconW(inst, 1 as _), ..zeroed() });
        let h = CreateWindowExW(0, class.as_ptr(), wide(t!("Подключить телефон", "Connect a phone", de: "Handy verbinden", fr: "Connecter un téléphone", es: "Conectar un teléfono")).as_ptr(), WS_POPUP | WS_CAPTION | WS_SYSMENU, 0, 0, 10, 10, null_mut(), null_mut(), inst, null());
        if h.is_null() { return code_closed(); }
        WINDOW.set(h as isize);
        serene_common::style::set_dark_title_bar(h, !style().light());
        let ground = pal().bg;
        DwmSetWindowAttribute(h, 35, &ground as *const u32 as _, 4); // the caption in the colour of the window
        let mut r = RECT { left: 0, top: 0, right: dpi(h, WIDE), bottom: dpi(h, TALL) };
        AdjustWindowRectEx(&mut r, WS_POPUP | WS_CAPTION | WS_SYSMENU, 0, 0);
        let (w, t, mut work) = (r.right - r.left, r.bottom - r.top, zeroed::<RECT>());
        SystemParametersInfoW(SPI_GETWORKAREA, 0, &mut work as *mut _ as _, 0);
        SetWindowPos(h, null_mut(), (work.left + work.right - w) / 2, (work.top + work.bottom - t) / 2, w, t, SWP_NOZORDER);
        ShowWindow(h, SW_SHOW);
        serene_common::fg::force(h);
    }
}

/// A phone was paired: the window says so and goes.
pub fn paired() {
    if link().is_none_or(|l| l.store.paired().is_none()) { return; }
    super::STAYS.store(true, std::sync::atomic::Ordering::SeqCst);
    on_window(|| unsafe {
        let h = WINDOW.get() as HWND;
        if h.is_null() || DONE.replace(true) { return; }
        InvalidateRect(h, null(), 1);
        SetTimer(h, 1, 2500, None);
    });
}

fn button(h: HWND) -> RECT {
    let mut r: RECT = unsafe { zeroed() };
    unsafe { GetClientRect(h, &mut r) };
    let p = |n| dpi(h, n);
    RECT { left: p(24), right: r.right - p(24), bottom: r.bottom - p(20), top: r.bottom - p(20 + BUTTON) }
}

unsafe extern "system" fn proc(h: HWND, m: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        match m {
            WM_PAINT => {
                let mut ps: PAINTSTRUCT = zeroed();
                let dc = BeginPaint(h, &mut ps);
                paint(h, dc);
                EndPaint(h, &ps);
                0
            }
            WM_ERASEBKGND => 1,
            WM_LBUTTONUP => {
                let (r, p) = (button(h), POINT { x: lp as i16 as i32, y: (lp >> 16) as i16 as i32 });
                if PtInRect(&r, p) != 0 && !DONE.get() { make(!APP_CODE.get()); InvalidateRect(h, null(), 1); }
                0
            }
            WM_KEYDOWN if wp == VK_ESCAPE as usize => { DestroyWindow(h); 0 }
            WM_TIMER => { DestroyWindow(h); 0 }
            WM_DESTROY => { WINDOW.set(0); CODE.set(None); code_closed(); 0 }
            _ => DefWindowProcW(h, m, wp, lp),
        }
    }
}

pub(super) unsafe fn text(h: HWND, dc: HDC, s: &str, mut r: RECT, size: i32, bold: bool, colour: u32, flags: u32) {
    unsafe {
        let f = CreateFontW(-dpi(h, size), 0, 0, 0, if bold { 600 } else { 400 }, 0, 0, 0, DEFAULT_CHARSET as _, 0, 0, CLEARTYPE_QUALITY as _, 0, wide(ui_face()).as_ptr());
        let old = SelectObject(dc, f);
        SetTextColor(dc, colour);
        SetBkMode(dc, TRANSPARENT as i32);
        DrawTextW(dc, wide(s).as_ptr(), -1, &mut r, flags | DT_NOPREFIX);
        SelectObject(dc, old);
        DeleteObject(f);
    }
}

pub(super) unsafe fn fill(dc: HDC, r: RECT, c: u32) { unsafe { let b = CreateSolidBrush(c); FillRect(dc, &r, b); DeleteObject(b); } }

unsafe fn paint(h: HWND, dc: HDC) {
    unsafe {
        let mut r: RECT = zeroed();
        GetClientRect(h, &mut r);
        let (p, c) = (|n| dpi(h, n), pal());
        fill(dc, r, c.bg);
        let line = |top: i32, tall: i32| RECT { left: p(24), right: r.right - p(24), top: p(top), bottom: p(top + tall) };
        if DONE.get() {
            text(h, dc, t!("Подключено", "Connected", de: "Verbunden", fr: "Connecté", es: "Conectado"), RECT { top: 0, ..r }, 22, true, c.text, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
            return;
        }
        let app = APP_CODE.get();
        let (title, how) = if app {
            (t!("Приложение Serene", "The Serene app"), t!("Наведите камеру телефона на код, чтобы скачать приложение. Затем вернитесь к подключению.", "Point your phone's camera at the code to download the app. Then go back to connecting."))
        } else {
            (t!("Подключите телефон", "Connect your phone"), t!("Откройте Serene на телефоне и нажмите «Сканировать код». Телефон и компьютер должны быть в одной сети Wi-Fi.", "Open Serene on your phone and tap \"Scan the code\". Phone and computer have to be in the same Wi-Fi."))
        };
        text(h, dc, title, line(16, 32), 20, true, c.text, DT_SINGLELINE | DT_VCENTER);
        text(h, dc, how, line(52, 60), 13, false, c.dim, DT_WORDBREAK);
        CODE.with_borrow(|code| {
            let Some(code) = code else {
                return text(h, dc, t!("Этот компьютер сейчас не в сети.", "This computer is in no network right now."), line(240, 60), 14, false, c.text, DT_CENTER | DT_WORDBREAK);
            };
            // black on white with its margin in every look: cameras do not read the reverse well
            let (n, most) = (code.size() + 6, p(340));
            let dot = (most / n).max(1);
            let side = dot * n;
            let (x, y) = ((r.right - side) / 2, p(120) + (most - side) / 2);
            fill(dc, RECT { left: x, top: y, right: x + side, bottom: y + side }, 0x00FF_FFFF);
            for j in 0..code.size() { for i in 0..code.size() { if code.get_module(i, j) {
                let (l, t) = (x + (i + 3) * dot, y + (j + 3) * dot);
                fill(dc, RECT { left: l, top: t, right: l + dot, bottom: t + dot }, 0);
            } } }
        });
        let b = button(h);
        fill(dc, b, c.hover);
        text(h, dc, if app { t!("К подключению", "Back to connecting") } else { t!("У меня ещё нет приложения", "I don't have the app yet") }, b, 14, false, c.text, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
    }
}
