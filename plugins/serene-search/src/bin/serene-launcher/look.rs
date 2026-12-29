//! Ctrl+Space or "Look at it" in the menu: what is in the selected file, beside the card, without opening it. A picture as Windows
//! shows it in folders (photos, videos, PDF), else the first lines of the text, else the file's icon. It follows the selection;
//! a click opens the file, Esc takes the look away first.
use crate::*;
use std::sync::{Mutex, atomic::{AtomicU64, Ordering::SeqCst}};
use windows::{Win32::{Foundation::SIZE as Size, Graphics::Gdi as gdi, UI::Shell::{IShellItemImageFactory, SHCreateItemFromParsingName, SIIGBF_ICONONLY, SIIGBF_THUMBNAILONLY}}, core::PCWSTR};

const WIDE: i32 = 440;
const TALL: i32 = 480;
const NARROW: i32 = 240;
const GAP: i32 = 10;
const HEAD: i32 = 44;
const EDGE: i32 = 14;
const LINES: usize = 80;
const WM_SEEN: u32 = WM_APP + 1;

struct Picture { w: i32, h: i32, dots: Vec<u8> }
enum Seen { Waiting, Picture(Picture), Text(String), Nothing }
struct Look { window: isize, path: String, seen: Seen }

thread_local!(static LOOK: RefCell<Option<Look>> = const { RefCell::new(None) });
static ASKED: AtomicU64 = AtomicU64::new(0);
static SEEN: Mutex<Option<(u64, Seen)>> = Mutex::new(None);

/// The file or folder of the selected row; an app or an instant answer has nothing to look at.
fn selected() -> Option<String> {
    st(|s| if s.run || s.rename.is_some() || s.purge.is_some() || s.ta == 0.0 { None } else { s.results.get(s.sel).cloned() })
        .filter(|p| quick::split(p).is_none() && serene_common::apps::id_of(p).is_none())
}

pub(crate) unsafe fn toggle(h: HWND) {
    if close() { return; }
    let Some(path) = selected() else { return };
    let (class, inst) = (wide("SereneLook"), GetModuleHandleW(null()));
    RegisterClassW(&WNDCLASSW { style: CS_DROPSHADOW, lpfnWndProc: Some(proc), hInstance: inst, lpszClassName: class.as_ptr(), hCursor: LoadCursorW(null_mut(), IDC_HAND), ..zeroed() });
    let (mut card, mut mi): (RECT, MONITORINFO) = (zeroed(), zeroed());
    GetWindowRect(h, &mut card);
    mi.cbSize = size_of::<MONITORINFO>() as u32;
    GetMonitorInfoW(MonitorFromWindow(h, MONITOR_DEFAULTTONEAREST), &mut mi);
    let r = place(card, mi.rcWork, st(|s| s.scale));
    let window = CreateWindowExW(WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE, class.as_ptr(), null(), WS_POPUP, r.left, r.top, r.right - r.left, r.bottom - r.top, h, null_mut(), inst, null());
    if window.is_null() { return; }
    let (round, dark, border) = (if style().square() { 1i32 } else { 2 }, !style().light() as i32, rgb(c_border()) as i32);
    for (what, v) in [(33, &round), (20, &dark), (34, &border)] { DwmSetWindowAttribute(window, what, v as *const _ as _, 4); }
    LOOK.set(Some(Look { window: window as isize, path: path.clone(), seen: Seen::Waiting }));
    ask(window, path);
    ShowWindow(window, SW_SHOWNOACTIVATE);
}

/// Beside the card, on the side with more room; over its edge where there is hardly any.
fn place(card: RECT, work: RECT, scale: f32) -> RECT {
    let p = |v: i32| (v as f32 * scale).round() as i32;
    let (right, left) = (work.right - card.right - 2 * p(GAP), card.left - work.left - 2 * p(GAP));
    let w = right.max(left).clamp(p(NARROW), p(WIDE));
    let x = if right >= left { (card.right + p(GAP)).min(work.right - p(GAP) - w) } else { (card.left - p(GAP) - w).max(work.left + p(GAP)) };
    RECT { left: x, top: card.top, right: x + w, bottom: (card.top + p(TALL)).min(work.bottom - p(GAP)) }
}

/// Takes the look away; false if there was none.
pub(crate) unsafe fn close() -> bool {
    let Some(l) = LOOK.take() else { return false };
    ASKED.fetch_add(1, SeqCst);
    DestroyWindow(l.window as HWND);
    true
}

/// With every step of the card: another row may be selected now, or the card may be closing.
pub(crate) unsafe fn follow() {
    if LOOK.with_borrow(Option::is_none) { return; }
    let Some(path) = selected() else { close(); return };
    let window = LOOK.with_borrow_mut(|l| l.as_mut().filter(|l| l.path != path).map(|l| { l.path.clone_from(&path); l.seen = Seen::Waiting; l.window }));
    if let Some(w) = window {
        ask(w as HWND, path);
        InvalidateRect(w as HWND, null(), 0);
    }
}

unsafe fn ask(window: HWND, path: String) {
    let mut r: RECT = zeroed();
    GetClientRect(window, &mut r);
    let p = |v: i32| (v as f32 * st(|s| s.scale)).round() as i32;
    let (room, icon) = ((r.right - 2 * p(EDGE), r.bottom - p(HEAD) - p(EDGE)), p(96));
    let (mine, window) = (ASKED.fetch_add(1, SeqCst) + 1, window as isize);
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(60)); // a held arrow key passes many files
        if ASKED.load(SeqCst) != mine { return; }
        let _com = ComStaGuard::enter();
        let seen = see(&path, room, icon);
        if ASKED.load(SeqCst) == mine {
            *SEEN.lock().unwrap() = Some((mine, seen));
            PostMessageW(window as HWND, WM_SEEN, 0, 0);
        }
    });
}

unsafe fn see(path: &str, room: (i32, i32), icon: i32) -> Seen {
    if let Some(p) = picture(path, room, true) { return Seen::Picture(p); }
    if let Some(t) = serene_common::extract::beginning(path).map(|t| lines(&t)).filter(|t| !t.is_empty()) { return Seen::Text(t); }
    picture(path, (icon, icon), false).map_or(Seen::Nothing, Seen::Picture)
}

/// The first lines, tabs as spaces, nothing that is no text.
fn lines(t: &str) -> String {
    let all: Vec<String> = t.trim_start_matches(['\u{feff}', '\r', '\n']).lines().take(LINES)
        .map(|l| l.replace('\t', "    ").chars().filter(|c| !c.is_control()).take(400).collect::<String>().trim_end().to_string()).collect();
    all.join("\n").trim_end().to_string()
}

unsafe fn picture(path: &str, room: (i32, i32), thumbnail: bool) -> Option<Picture> {
    let item: IShellItemImageFactory = SHCreateItemFromParsingName(PCWSTR(wide(path).as_ptr()), None).ok()?;
    let bmp = item.GetImage(Size { cx: room.0, cy: room.1 }, if thumbnail { SIIGBF_THUMBNAILONLY } else { SIIGBF_ICONONLY }).ok()?;
    let mut b: gdi::BITMAP = std::mem::zeroed();
    gdi::GetObjectW(bmp.into(), size_of::<gdi::BITMAP>() as i32, Some((&raw mut b).cast()));
    let (w, h) = (b.bmWidth, b.bmHeight.abs());
    let mut dots = vec![0u8; (w.max(0) as usize) * (h as usize) * 4];
    let mut info = header(w, h);
    let dc = GetDC(null_mut());
    let read = GetDIBits(dc, bmp.0, 0, h as u32, dots.as_mut_ptr().cast(), &mut info, DIB_RGB_COLORS);
    ReleaseDC(null_mut(), dc);
    let _ = gdi::DeleteObject(bmp.into());
    if read == 0 || dots.is_empty() { return None; }
    over(&mut dots, c_bg());
    Some(Picture { w, h, dots })
}

/// Puts the picture (premultiplied) on the ground it stands on. One without any alpha at all is a whole picture.
fn over(dots: &mut [u8], ground: Rgb) {
    if dots.chunks_exact(4).all(|d| d[3] == 0) { return; }
    let ground = [ground.2, ground.1, ground.0].map(u32::from);
    for d in dots.chunks_exact_mut(4) {
        let rest = 255 - u32::from(d[3]);
        for (c, g) in d.iter_mut().zip(ground) { *c = (u32::from(*c) + g * rest / 255).min(255) as u8; }
    }
}

fn header(w: i32, h: i32) -> BITMAPINFO {
    let mut i: BITMAPINFO = unsafe { zeroed() };
    i.bmiHeader = BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: w, biHeight: -h, biPlanes: 1, biBitCount: 32, ..unsafe { zeroed() } };
    i
}

unsafe extern "system" fn proc(h: HWND, m: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match m {
        WM_SEEN => {
            let got = SEEN.lock().unwrap().take();
            if let Some((_, seen)) = got.filter(|g| g.0 == ASKED.load(SeqCst)) {
                LOOK.with_borrow_mut(|l| if let Some(l) = l { l.seen = seen });
                InvalidateRect(h, null(), 0);
            }
            0
        }
        WM_MOUSEACTIVATE => MA_NOACTIVATE as _,
        WM_LBUTTONUP => { open(GetWindow(h, GW_OWNER), false); 0 }
        WM_ERASEBKGND => 1,
        WM_PAINT => {
            let mut ps: PAINTSTRUCT = zeroed();
            let dc = BeginPaint(h, &mut ps);
            let mut r: RECT = zeroed();
            GetClientRect(h, &mut r);
            LOOK.with_borrow(|l| if let Some(l) = l { draw(dc, r, l) });
            EndPaint(h, &ps);
            0
        }
        _ => DefWindowProcW(h, m, wp, lp),
    }
}

unsafe fn draw(dc: HDC, r: RECT, l: &Look) {
    let (scale, fonts) = st(|s| (s.scale, s.fonts));
    let p = |v: i32| (v as f32 * scale).round() as i32;
    SetBkMode(dc, TRANSPARENT as i32);
    fill(dc, 0, 0, r.right, r.bottom, c_bg());
    let inner = RECT { left: p(EDGE), top: p(HEAD), right: r.right - p(EDGE), bottom: r.bottom - p(EDGE) };
    text(dc, fonts[1], c_text(), RECT { top: 0, bottom: p(HEAD), ..inner }, &labels(&l.path).0, DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS);
    match &l.seen {
        Seen::Waiting | Seen::Nothing => {}
        Seen::Text(t) => text(dc, fonts[2], c_dim(), inner, t, DT_WORDBREAK),
        Seen::Picture(i) => {
            let (x, y) = (inner.left + (inner.right - inner.left - i.w) / 2, inner.top + (inner.bottom - inner.top - i.h) / 2);
            SetDIBitsToDevice(dc, x, y, i.w as u32, i.h as u32, 0, 0, 0, i.h as u32, i.dots.as_ptr().cast(), &header(i.w, i.h), DIB_RGB_COLORS);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_stands_beside_the_card_and_on_the_screen() {
        let work = RECT { left: 0, top: 0, right: 1366, bottom: 728 };
        let r = place(RECT { left: 343, top: 145, right: 1023, bottom: 500 }, work, 1.0);
        assert!(r.left >= 1023 && r.right <= 1366 && r.bottom <= 728 && r.right - r.left > 300);
        let r = place(RECT { left: 700, top: 145, right: 1360, bottom: 500 }, work, 1.0);
        assert!(r.right <= 700 && r.left >= 0);
        let r = place(RECT { left: 172, top: 145, right: 1192, bottom: 500 }, work, 1.5); // no room on either side
        assert!(r.left >= 0 && r.right <= 1366 && r.right - r.left == 360);
    }

    #[test]
    fn a_text_is_its_first_lines() {
        assert_eq!(lines("\u{feff}\r\na\tb\r\n\u{7}c  \r\n\r\n"), "a    b\nc");
        assert_eq!(lines(&"x\n".repeat(900)).lines().count(), LINES);
        assert_eq!(lines(" \r\n"), "");
    }

    #[test]
    fn a_see_through_picture_gets_the_ground() {
        let mut d = [0, 0, 0, 0, 10, 20, 30, 255];
        over(&mut d, (1, 2, 3));
        assert_eq!(d, [3, 2, 1, 0, 10, 20, 30, 255]);
        let mut whole = [9, 9, 9, 0];
        over(&mut whole, (1, 2, 3));
        assert_eq!(whole, [9, 9, 9, 0]);
    }
}
