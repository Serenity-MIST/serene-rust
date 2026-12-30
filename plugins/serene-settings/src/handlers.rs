//! serene-settings: the window's message handlers
//! (one function per arm of `proc`; shares the parent's items through `super::*`).
#![allow(unsafe_op_in_unsafe_fn)] // the arms sat inside an unsafe block

use super::*;

/// A display of the arrangement follows the pointer.
pub(super) unsafe fn on_mousemove(hwnd: HWND, lp: LPARAM) -> LRESULT {
        let (x, y) = ((lp & 0xFFFF) as i16 as i32, (lp >> 16) as i16 as i32);
        let mut rc: RECT = std::mem::zeroed();
        GetClientRect(hwnd, &mut rc);
        APP.with_borrow_mut(|a| {
            let Some(bx) = arr_box(a, rc.right) else { return };
            let (px, py) = arr_map(&a.layout, bx).desk(x, y);
            if let Some(d) = a.arr.as_mut() {
                d.cur = (px - d.grab.0, py - d.grab.1);
                let m = a.layout[d.idx];
                d.moved |= (d.cur.0 - m.x).abs() + (d.cur.1 - m.y).abs() > 60;
            }
        });
        0
}

pub(super) unsafe fn on_lbuttondown(hwnd: HWND, lp: LPARAM) -> LRESULT {
        let mut rc: RECT = std::mem::zeroed();
        GetClientRect(hwnd, &mut rc);
        let (x, y) = ((lp & 0xFFFF) as i16 as i32, (lp >> 16) as i16 as i32);
        // a finished Wi-Fi message goes with the next click; a prompt, a running connection or a pairing keeps its own
        APP.with_borrow_mut(|a| {
            if a.prompt.is_none() && a.connecting.is_none() && !bt::pin_shown() && a.msg.take().is_some() {
                KillTimer(hwnd, MSG_TIMER);
            }
        });
        let act = click(x, y, rc.right);
        // anything that is not a command row (a header, a blank margin) disarms a pending delete
        if !matches!(&act, Some(Act::Cmd(_))) {
            APP.with_borrow_mut(|a| a.armed = None);
        }
        match act {
            Some(Act::Do(Op::Radio)) => {
                wifi::set_radio(!RADIO.get().is_some_and(|r| r.0));
                SetTimer(hwnd, 2, 1500, None);
            }
            Some(Act::Do(Op::Hidden)) => open_prompt(hwnd, Prompt::Ssid),
            Some(Act::Do(op)) => display_or_mute(hwnd, op),
            Some(Act::Cmd(cmd)) => {
                let label = APP.with_borrow(|a| row_at_scrolled(a, rc.right, (lp & 0xFFFF) as i16 as i32, (lp >> 16) as i16 as i32).and_then(|i| match a.pages.get(a.page)?.rows.get(i)? {
                    Row::Item(l, ..) => Some(l.clone()),
                    Row::Hint(inner, _) => match inner.as_ref() { Row::Item(l, ..) => Some(l.clone()), _ => None },
                    _ => None,
                }));
                run_cmd(hwnd, &label.unwrap_or_default(), cmd);
            }
            Some(Act::Swatch) => look::pick_color(hwnd),
            Some(Act::BarPos(x)) => { let dpi = APP.with_borrow(|a| a.dpi); let (l, r) = col(rc.right, dpi); serenebar_opts::position_ui::pick_position(x, l, r, dpi); }
            Some(Act::PowerPill(x)) => { let dpi = APP.with_borrow(|a| a.dpi); let (l, r) = col(rc.right, dpi); serenebar_opts::position_ui::click_power_order(x, l, r, dpi); }
            Some(Act::BarMenuChip(ci, first, x)) => { let dpi = APP.with_borrow(|a| a.dpi); if serenebar_opts::barmenu_ui::click_row(x, col(rc.right, dpi).1, dpi, ci, first) { refresh_page(hwnd); } }
            Some(Act::Arr(x, y)) => {
                let started = APP.with_borrow_mut(|a| {
                    let bx = arr_box(a, rc.right)?;
                    let (px, py) = arr_map(&a.layout, bx).desk(x, y);
                    let i = a.layout.iter().position(|m| px >= m.x && px < m.x + m.w && py >= m.y && py < m.y + m.h)?;
                    let m = a.layout[i];
                    a.arr = Some(ArrDrag { idx: i, grab: (px - m.x, py - m.y), cur: (m.x, m.y), moved: false });
                    Some(())
                });
                if started.is_some() {
                    SetCapture(hwnd);
                }
            }
            Some(Act::Flip(k, n, v)) => {
                if sys::set_hkcu_dword(k, n, v) {
                    if k == PERSONALIZE {
                        sys::announce_theme();
                    } else if k == ext::INET {
                        ext::proxy_changed();
                    }
                }
            }
            Some(Act::Menu(clsid, on)) => {
                menu::set(&clsid, on);
                refresh_page(hwnd);
            }
            Some(Act::MenuToggle(clsid)) => {
                menu::toggle_open(&clsid);
                refresh_page(hwnd);
            }
            Some(Act::Wifi(n)) => wifi_click(hwnd, n),
            Some(Act::Adapter(name)) => {
                EXPANDED.with_borrow_mut(|e| *e = if e.as_deref() == Some(name.as_str()) { None } else { Some(name) });
                refresh_page(hwnd);
            }
            None => {}
        }
        0
}
