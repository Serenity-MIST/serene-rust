//! Reading and opening pages.

use super::*;

/// Reads the rows of the page on screen again (not while a display is dragged). The rows are read
/// outside the borrow of the state: the Win32/COM calls that read them can run the window procedure (STA message pumping).
pub(crate) unsafe fn refresh_page(hwnd: HWND) {
    if APP.with_borrow(|a| a.page == NET_PAGE) {
        netdata::read(); // `net_arrived` shows what it found
    }
    unsafe { show_page(hwnd) }
}

/// Builds the rows of a page that does not have them yet (the start skips what is not on screen).
pub(crate) fn fill(i: usize) {
    if APP.with_borrow(|a| a.pages.get(i).is_none_or(|p| !p.rows.is_empty())) {
        return;
    }
    if i == NET_PAGE {
        netdata::read();
    }
    let rows = pages_for(|j| j == i).swap_remove(i).rows; // outside the borrow, as in show_page
    APP.with_borrow_mut(|a| a.pages[i].rows = rows);
}

/// The network was read in its thread.
pub(crate) unsafe fn net_arrived(hwnd: HWND) {
    if APP.with_borrow(|a| a.page == NET_PAGE) {
        let offline = netdata::get().is_some_and(|d| wifi_offline(&d.adapters, &d.networks));
        serene_common::portal::update(offline);
        unsafe { show_page(hwnd) }
    } else {
        let rows = network_rows();
        APP.with_borrow_mut(|a| if let Some(p) = a.pages.get_mut(NET_PAGE) { p.rows = rows });
    }
}

unsafe fn show_page(hwnd: HWND) {
    unsafe {
        let (page, busy, mut apps) = APP.with_borrow_mut(|a| (a.page, a.arr.is_some(), a.apps.take()));
        let (rows, layout) = if busy { (None, None) } else { (dynamic(page, &mut apps), (page == 0).then(display::layout)) };
        APP.with_borrow_mut(|a| {
            a.apps = apps;
            if let Some(l) = layout {
                a.layout = l;
            }
            if let Some(rows) = rows {
                if let Some(p) = a.pages.get_mut(page) {
                    p.rows = rows;
                }
            }
        });
    }
}

/// Opens page `i` (the pages that change by themselves are read fresh).
pub(crate) unsafe fn goto(hwnd: HWND, i: usize) {
    unsafe {
        close_prompt(hwnd);
        APP.with_borrow_mut(|a| {
            (a.armed, a.found) = (None, None);
            (a.page, a.scroll) = (i, 0);
            a.app_query.clear();
            if i == APPS_PAGE {
                a.apps = None; // read the programs again
            }
            if i == SECURITY_PAGE {
                security::close_view();
                security::forget();
            }
            if i == SERENEBAR_PAGE {
                serenebar_opts::go_cards();
            }
        });
        if i != BT_PAGE {
            bt::fold();
        }
        fill(i);
        match i {
            APPS_PAGE => {
                ext::read_programs(ping);
            }
            0 => bright::refresh(ping),
            NET_PAGE => {
                wifi::scan();
                hotspot::refresh(ping);
            }
            BT_PAGE => bt::refresh(ping),
            WALL_PAGE => wall::lock::refresh(ping),
            SERENE_UPDATE_PAGE => maybe_auto_check_serene(),
            2 => {
                ext::measure_temp(ping);
                ext::measure_bin(ping);
            }
            _ => {}
        }
        refresh_page(hwnd);
    }
}

/// Closes a Security or Serenebar sub-page back to its card grid.
pub(crate) unsafe fn close_subview(hwnd: HWND) -> bool {
    let closed = APP.with_borrow(|a| {
        if a.page == SECURITY_PAGE && !security::is_home() {
            security::close_view();
            return true;
        }
        if a.page == SERENEBAR_PAGE && !serenebar_opts::is_home() {
            serenebar_opts::close_view();
            return true;
        }
        false
    });
    if closed {
        APP.with_borrow_mut(|a| { (a.scroll, a.armed) = (0, None); });
        unsafe {
            refresh_page(hwnd);
            }
    }
    closed
}


