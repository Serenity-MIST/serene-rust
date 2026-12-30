//! Tooltip, volume OSD, and screenshot notice window procedure.

use super::*;
use super::notice::{notice_btn_at, tip_xy};
use super::notice_draw::paint_notice_bar;
use super::vol_osd::paint_vol_osd;

pub(crate) unsafe extern "system" fn tip_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if TIP_OSD.get().is_some() {
        match msg {
            WM_NCHITTEST => return HTTRANSPARENT as LRESULT,
            WM_MOUSEACTIVATE => return MA_NOACTIVATE as LRESULT,
            WM_ERASEBKGND => return 1,
            _ => {}
        }
    }
    if shot::notice_on() {
        // the notice of a screenshot: a click on its text opens the picture for editing, a button acts
        match msg {
            WM_MOUSEACTIVATE => return MA_NOACTIVATE as isize,
            WM_SETCURSOR => {
                // WM_SETCURSOR's lParam is a hit-test code, not a point: ask the cursor where it is
                let mut p: POINT = zeroed();
                GetCursorPos(&mut p);
                ScreenToClient(hwnd, &mut p);
                let can_click_body = !matches!(shot::notice_auto(), Some((_, false)));
                SetCursor(LoadCursorW(null_mut(), if notice_btn_at(p.x, p.y).is_some() || !can_click_body { IDC_ARROW } else { IDC_HAND }));
                return 1;
            }
            WM_LBUTTONUP => {
                let bar = BAR.load(Relaxed) as HWND;
                let (x, y) = tip_xy(lp);
                match notice_btn_at(x, y) {
                    Some(b) => shot::notice_btn(bar, b),
                    None => shot::notice_click(bar),
                }
                return 0;
            }
            _ => {}
        }
    }
    if msg == WM_ERASEBKGND {
        return 1; // the paint below covers every pixel: an erase between the fade's frames would flash
    }
    if msg != WM_PAINT {
        return DefWindowProcW(hwnd, msg, wp, lp);
    }
    let mut ps: PAINTSTRUCT = zeroed();
    let wdc = BeginPaint(hwnd, &mut ps);
    let mut r: RECT = zeroed();
    GetClientRect(hwnd, &mut r);
    if let Some(kind) = TIP_OSD.get() {
        paint_vol_osd(hwnd, wdc, r, kind);
        EndPaint(hwnd, &ps);
        return 0;
    }
    // the paint lands on a memory picture and goes to the screen as one Blt: the fade line and the hover
    // states move several times a second, and painting their steps straight onto the window would flicker
    let (bmp, _) = art::dib(wdc, r.right, r.bottom);
    let mdc = CreateCompatibleDC(wdc);
    let old = SelectObject(mdc, bmp);
    if shot::notice_on() {
        paint_notice_bar(mdc, r);
    } else {
        fill(mdc, r, pal().line, sc(8));
        fill(mdc, RECT { left: 1, top: 1, right: r.right - 1, bottom: r.bottom - 1 }, pal().bg, sc(8));
        let f = tip_font();
        let of = SelectObject(mdc, f);
        SetBkMode(mdc, TRANSPARENT as i32);
        let tr = RECT { left: sc(8), top: sc(5), right: r.right - sc(8), bottom: r.bottom - sc(5) };
        TIP.with_borrow(|s| serene_common::dwrite::draw_text(mdc, s, tr, pal().text, DT_LEFT | DT_NOPREFIX | DT_WORDBREAK));
        SelectObject(mdc, of);
        DeleteObject(f);
    }
    BitBlt(wdc, 0, 0, r.right, r.bottom, mdc, 0, 0, SRCCOPY);
    SelectObject(mdc, old);
    DeleteObject(bmp);
    DeleteDC(mdc);
    EndPaint(hwnd, &ps);
    0
}

