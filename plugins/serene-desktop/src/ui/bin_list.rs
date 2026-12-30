#![allow(unsafe_op_in_unsafe_fn)]
//! The Recycle Bin's list: its look, its painted column header and the row under the pointer.
use super::*;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{TME_LEAVE, TRACKMOUSEEVENT, TrackMouseEvent};

const WM_MOUSELEAVE: u32 = 0x02A3; // not exported under the enabled features
const ROW_H: i32 = 36;

thread_local! {
    static ROWHOT: Cell<isize> = const { Cell::new(-1) };
    static BRUSH: Cell<isize> = const { Cell::new(0) }; // the search box's background
}

/// The list row under the pointer (-1: none).
pub fn row_hot() -> isize { ROWHOT.get() }

/// The colours changed: the brush is made again when it is next asked for.
pub(super) unsafe fn forget_brush() {
    let old = BRUSH.replace(0);
    if old != 0 { DeleteObject(old as HGDIOBJ); }
}

/// Themed scrollbars and header, own colours and font, taller rows through an empty 1 px wide state image list (a row is as
/// tall as its tallest image).
pub fn style_list(list: HWND) {
    unsafe {
        let light = serene_common::style::light(); // the dark scrollbar theme on a light list was #547
        SetWindowTheme(list, w(if light { "Explorer" } else { "DarkMode_Explorer" }).as_ptr(), ptr::null());
        let hdr = SendMessageW(list, LVM_GETHEADER, 0, 0) as HWND;
        SetWindowTheme(hdr, w(if light { "ItemsView" } else { "DarkMode_ItemsView" }).as_ptr(), ptr::null());
        for (m, c) in [(LVM_SETBKCOLOR, listbg()), (LVM_SETTEXTBKCOLOR, listbg()), (LVM_SETTEXTCOLOR, pal().text)] { SendMessageW(list, m, 0, c as isize); }
        SendMessageW(list, WM_SETFONT, kept_font(14, 400, ui_face()) as usize, 1);
        let rows = ImageList_Create(1, sc(ROW_H), ILC_COLOR32, 1, 1) as isize;
        let old = SendMessageW(list, LVM_SETIMAGELIST, LVSIL_STATE as usize, rows);
        if old != 0 { ImageList_Destroy(old as _); }
        SetWindowSubclass(list, Some(list_sub), 1, 0); // paints the column header (the theme alone leaves it dim)
    }
}

unsafe fn redraw_row(list: HWND, i: isize) {
    if i < 0 { return; }
    let mut r = RECT { left: LVIR_BOUNDS as i32, ..std::mem::zeroed() };
    if SendMessageW(list, LVM_GETITEMRECT, i as usize, &mut r as *mut _ as isize) == 0 { return; }
    let mut cr: RECT = std::mem::zeroed();
    GetClientRect(list, &mut cr);
    InvalidateRect(list, &rc(0, r.top, cr.right, r.bottom), 0);
}

fn header_fill(dc: HDC, r: &RECT) { unsafe { fill_rect_solid(dc, r, pal().bg) } }

/// The column header: bar colour, bright / dim title, a sort arrow on the sorted column. The header reports its custom draw
/// to its parent, the list.
unsafe fn draw_header(list: HWND, hdr: HWND, nm: &NMCUSTOMDRAW) -> LRESULT {
    match nm.dwDrawStage {
        CDDS_PREPAINT => {
            header_fill(nm.hdc, &nm.rc); // the bar behind the columns too
            (CDRF_NOTIFYITEMDRAW | CDRF_NOTIFYPOSTPAINT) as isize
        }
        CDDS_POSTPAINT => { // the theme has painted its own colour right of the last column
            let mut r: RECT = std::mem::zeroed();
            GetClientRect(hdr, &mut r);
            r.left = (0..4).map(|k| SendMessageW(list, LVM_GETCOLUMNWIDTH, k, 0) as i32).sum();
            header_fill(nm.hdc, &r);
            CDRF_DODEFAULT as isize
        }
        CDDS_ITEMPREPAINT => {
            let (dc, r, i) = (nm.hdc, nm.rc, nm.dwItemSpec);
            header_fill(dc, &r);
            let mut client = RECT::default();
            GetClientRect(list, &mut client);
            if r.right < client.right && r.right > r.left {
                fill(dc, rc(r.right - 1, r.top + sc(8), r.right, r.bottom - sc(8)), pal().line, 0);
            }
            let mut buf = [0u16; 128];
            let mut it: HDITEMW = std::mem::zeroed();
            it.mask = HDI_TEXT;
            it.pszText = buf.as_mut_ptr();
            it.cchTextMax = 128;
            SendMessageW(hdr, HDM_GETITEMW, i, &mut it as *mut _ as isize);
            let sorted = SORT_COL.load(Relaxed) == i;
            let arrow = if !sorted { "" } else if SORT_ASC.load(Relaxed) { "  \u{2191}" } else { "  \u{2193}" };
            let of = SelectObject(dc, kept_font(13, if sorted { 600 } else { 400 }, ui_face()) as HGDIOBJ);
            SetBkMode(dc, TRANSPARENT as i32);
            let (colour, side) = (if sorted { pal().text } else { pal().dim }, if i == 3 { DT_RIGHT } else { DT_LEFT });
            text(dc, &format!("{}{arrow}", wstr(buf.as_ptr())), rc(r.left + sc(10), r.top, r.right - sc(if i == 3 { 14 } else { 8 }), r.bottom), colour, side);
            SelectObject(dc, of);
            CDRF_SKIPDEFAULT as isize
        }
        _ => 0,
    }
}

unsafe extern "system" fn list_sub(h: HWND, m: u32, wp: WPARAM, lp: LPARAM, _id: usize, _data: usize) -> LRESULT {
    match m {
        WM_CTLCOLOREDIT => {
            let dc = wp as HDC;
            SetTextColor(dc, pal().text);
            SetBkColor(dc, pill());
            if BRUSH.get() == 0 { BRUSH.set(CreateSolidBrush(pill()) as isize); }
            return BRUSH.get();
        }
        WM_MOUSEMOVE => {
            let mut ht: LVHITTESTINFO = std::mem::zeroed();
            ht.pt = POINT { x: lp as i16 as i32, y: (lp >> 16) as i16 as i32 };
            let i = SendMessageW(h, LVM_HITTEST, 0, &mut ht as *mut _ as isize);
            let old = ROWHOT.replace(i);
            if old != i {
                redraw_row(h, old);
                redraw_row(h, i);
                let mut tme = TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: h, dwHoverTime: 0 };
                TrackMouseEvent(&mut tme);
            }
        }
        WM_MOUSELEAVE => redraw_row(h, ROWHOT.replace(-1)),
        WM_SETFOCUS | WM_KILLFOCUS => { InvalidateRect(h, ptr::null(), 0); } // the selection is accent-coloured only while the list has the focus
        WM_NOTIFY => {
            let nm = &*(lp as *const NMCUSTOMDRAW);
            let hdr = SendMessageW(h, LVM_GETHEADER, 0, 0) as HWND;
            if nm.hdr.hwndFrom == hdr && nm.hdr.code == NM_CUSTOMDRAW { return draw_header(h, hdr, nm); }
        }
        _ => {}
    }
    DefSubclassProc(h, m, wp, lp)
}

/// Paints over comctl32's themed `LVP_COLUMNDETAIL` divider lines below the last row in Details view.
pub(crate) unsafe fn clear_below_rows(list: HWND, dc: HDC, cr: RECT, count: isize) {
    let hdr = SendMessageW(list, LVM_GETHEADER, 0, 0) as HWND;
    let mut hr: RECT = std::mem::zeroed();
    let hdr_h = if !hdr.is_null() && GetWindowRect(hdr, &mut hr) != 0 { hr.bottom - hr.top } else { 0 };
    let last_bottom = if count > 0 {
        let mut r = RECT { left: LVIR_BOUNDS as i32, ..std::mem::zeroed() };
        if SendMessageW(list, LVM_GETITEMRECT, (count - 1) as usize, &mut r as *mut _ as isize) != 0 { Some(r.bottom) } else { Some(cr.bottom) }
    } else {
        None
    };
    let top = last_bottom.unwrap_or(hdr_h).max(hdr_h);
    if top < cr.bottom { fill_rect_solid(dc, &rc(0, top, cr.right, cr.bottom), listbg()); }
}
