//! The periodic refresh, and the end of a drag.

use crate::*;
use std::ptr::null;

/// Whether the 4 s refresh timer should trigger a periodic Wi-Fi scan.
/// Only on the Network page, about every 32 s.
pub(crate) fn should_periodic_wifi_scan(page: usize, tick: u32) -> bool {
    page == NET_PAGE && tick.is_multiple_of(8)
}

/// Every 4 s: what changes by itself is read again.
pub(crate) unsafe fn on_refresh_timer(hwnd: HWND) -> LRESULT {
    unsafe {
        let (page, n) = APP.with_borrow_mut(|a| {
            a.ticks += 1;
            (a.page, a.ticks)
        });
        if should_periodic_wifi_scan(page, n) {
            wifi::scan(); // about every 32 s; the result arrives as an event
        }
        if page == BT_PAGE || n % 8 == 0 {
            bt::poll(ping);
        }
        if page == NET_PAGE && n % 2 == 0 {
            hotspot::poll(ping);
        }
        if display::internal() {
            bright::refresh(ping); // the keys and the bar change it too; a monitor on a cable is not polled
        }
        if page != APPS_PAGE {
            refresh_page(hwnd); // the pages whose values change by themselves
        }
        SetTimer(hwnd, 2, 4000, None);
        0
    }
}

/// Lets go of a slider or a display of the arrangement picture.
pub(crate) unsafe fn on_lbuttonup(hwnd: HWND) -> LRESULT {
    unsafe {
        let dropped = APP.with_borrow_mut(|a| {
            a.arr.take().map(|d| (d, a.layout.clone()))
        });
        ReleaseCapture(); // sends WM_CAPTURECHANGED at once: what is dropped is taken before it
        if let Some((d, mons)) = dropped {
            let m = mons[d.idx];
            if d.moved {
                // flush against the nearest edge of another display; Windows refuses gaps and overlaps
                let others: Vec<_> = mons.iter().enumerate().filter(|(j, _)| *j != d.idx).map(|(_, m)| *m).collect();
                let (x, y) = display::snap(d.cur.0, d.cur.1, m.w, m.h, &others);
                if (x, y) != (m.x, m.y) && !display::move_monitor(d.idx, x, y) {
                    APP.with_borrow_mut(|a| a.msg = Some(t!("Windows не приняла такое расположение", "Windows did not accept that arrangement", ar: "لم يقبل Windows هذا الترتيب", ja: "Windows がその配置を受け付けませんでした", pt: "O Windows não aceitou essa disposição", zh: "Windows 未接受该排列", es: "Windows no aceptó esa disposición", de: "Windows hat diese Anordnung nicht akzeptiert", fr: "Windows n’a pas accepté cette disposition", tr: "Windows bu ekran düzenini kabul etmedi", tw: "Windows 未接受該排列方式", uk: "Windows не прийняла таке розташування", pl: "Windows nie zaakceptował tego układu").into()));
                }
            } else {
                if APP.with_borrow(|a| a.pending == 0) { display::select_monitor(d.idx); bright::refresh(ping); } // a click picks the display the rows below act on
            }
            refresh_page(hwnd);
        }
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn periodic_wifi_scan_only_when_visible_on_net_page_every_eighth_tick() {
        assert!(should_periodic_wifi_scan(false, false, NET_PAGE, 8));
        assert!(should_periodic_wifi_scan(false, false, NET_PAGE, 16));
        assert!(should_periodic_wifi_scan(false, false, NET_PAGE, 0));

        // Minimized window must not scan.
        assert!(!should_periodic_wifi_scan(true, false, NET_PAGE, 8));
        // Home/overview screen must not scan even when last visited page was Network.
        assert!(!should_periodic_wifi_scan(false, true, NET_PAGE, 8));
        assert!(!should_periodic_wifi_scan(true, true, NET_PAGE, 8));
        // Other pages must not scan.
        assert!(!should_periodic_wifi_scan(false, false, 0, 8));
        assert!(!should_periodic_wifi_scan(false, false, BT_PAGE, 8));
        assert!(!should_periodic_wifi_scan(false, false, APPS_PAGE, 8));
        // Non-multiple-of-8 ticks must not scan.
        for tick in [1, 2, 3, 4, 7, 9, 15, 17] {
            assert!(!should_periodic_wifi_scan(false, false, NET_PAGE, tick));
        }
    }
}
