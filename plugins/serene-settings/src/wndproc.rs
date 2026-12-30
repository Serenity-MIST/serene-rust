//! Main Win32 window procedure (`proc`) handling paint, timers, input, gestures, and async notifications.

use crate::*;
use std::ptr::null;
use windows_sys::Win32::{
    Foundation::*,
    Graphics::Gdi::*,
    NetworkManagement::WiFi::wlan_notification_acm_connection_complete,
    UI::{Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
};

pub(crate) unsafe extern "system" fn proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        if shortcut_keys::takes(hwnd, msg, wp, lp) { return 0; }
        let r = handle(hwnd, msg, wp, lp);
        if !quiet(msg, wp) { stale(); }
        r
    }
}

/// Messages that change nothing a page shows.
fn quiet(msg: u32, wp: WPARAM) -> bool {
    matches!(msg, WM_NULL | WM_GETTEXT | WM_GETTEXTLENGTH | WM_GETICON | WM_MOUSEMOVE | WM_SETCURSOR) || (msg == WM_TIMER && wp == FILL_TIMER)
}

unsafe fn handle(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        if msg == serene_common::style::msg() {
            serene_common::style::reload(); // the accent or the font changed
            sync_ui_font_row();
            return 0;
        }
        if msg == serene_common::phone::msg() {
            if APP.with_borrow(|a| a.page == PHONE_PAGE) { refresh_page(hwnd); }
            return 0;
        }
        if msg == serene_common::shortcuts::msg() {
            serene_common::shortcuts::reload();
            if APP.with_borrow(|a| a.page == SHORTCUTS_PAGE) { refresh_page(hwnd); }
            return 0;
        }
        match msg {
            WM_SETTINGCHANGE => {
                serene_common::style::refresh_light(); // white or black with Windows
                0
            }
            WM_EDIT_KEY => {
                if wp == VK_RETURN as usize {
                    submit_prompt(hwnd);
                } else {
                    close_prompt(hwnd);
                    APP.with_borrow_mut(|a| a.msg = None);
                }
                0
            }
            wifi::WM_WIFI => {
                if wp as i32 == wlan_notification_acm_connection_complete && lp != 0 {
                    let (reason, profile) = *Box::from_raw(lp as *mut (u32, String));
                    // only the connection this window started: Windows also reports its own automatic ones
                    if let Some((ssid, prof, new)) = APP.with_borrow_mut(|a| a.connecting.take_if(|c| c.1 == profile)) {
                        KillTimer(hwnd, 3);
                        let m = (reason != 0).then(|| {
                            if new {
                                wifi::forget(&prof); // a wrong password is not kept: the next click asks again
                            }
                            tf!("Не удалось подключиться к «{}»: {}", "Could not connect to \"{}\": {}", ar: "تعذّر الاتصال بـ\"{}\": {}", ja: "「{}」に接続できませんでした: {}", pt: "Não foi possível conectar a \"{}\": {}", zh: "无法连接到“{}”：{}", es: "No se pudo conectar a «{}»: {}", de: "Verbindung mit „{}“ nicht möglich: {}", fr: "Impossible de se connecter à « {} » : {}", tr: "\"{}\" ağına bağlanılamadı: {}", tw: "無法連線至「{}」：{}", uk: "Не вдалося підключитися до «{}»: {}", pl: "Nie udało się połączyć z „{}”: {}", ssid, wifi::reason_text(reason))
                        });
                        APP.with_borrow_mut(|a| a.msg = m);
                    }
                }
                if APP.with_borrow(|a| a.page == NET_PAGE) {
                    refresh_page(hwnd);
                }
                0
            }
            WM_NOTE => {
                let m = *Box::from_raw(lp as *mut String);
                APP.with_borrow_mut(|a| a.msg = Some(m));
                SetTimer(hwnd, MSG_TIMER, MSG_MS, None);
                wall::lock::sync_row();
                refresh_page(hwnd);
                0
            }
            netdata::WM_NET => {
                net_arrived(hwnd);
                0
            }
            // one page a tick: input and painting go on in between
            WM_TIMER if wp == FILL_TIMER => {
                let next = APP.with_borrow(|a| (0..a.pages.len()).find(|&i| a.pages[i].rows.is_empty() && !matches!(i, APPS_PAGE | DEFAULT_APPS_PAGE) && !a.filled.contains(&i)));
                match next {
                    Some(i) => {
                        APP.with_borrow_mut(|a| a.filled.push(i)); // one that stays empty is not asked again
                        fill(i);
                    }
                    None => _ = KillTimer(hwnd, FILL_TIMER),
                }
                0
            }
            WM_REFRESH => {
                if let Some(m) = bt::take_note() {
                    APP.with_borrow_mut(|a| a.msg = Some(m));
                    SetTimer(hwnd, MSG_TIMER, MSG_MS, None);
                }
                wall::lock::sync_row();
                refresh_page(hwnd);
                0
            }
            WM_TIMER if wp == MSG_TIMER => {
                if bt::pin_shown() {
                    return 0;
                }
                KillTimer(hwnd, MSG_TIMER);
                APP.with_borrow_mut(|a| if a.prompt.is_none() && a.connecting.is_none() { a.msg = None });
                0
            }
            WM_TIMER if wp == 3 => {
                KillTimer(hwnd, 3);
                if let Some((ssid, ..)) = APP.with_borrow_mut(|a| a.connecting.take()) {
                    APP.with_borrow_mut(|a| a.msg = Some(tf!("«{}» не ответила за 30 с", "\"{}\" did not answer in 30 s", ar: "لم يستجب \"{}\" خلال 30 ثانية", ja: "「{}」が 30 秒以内に応答しませんでした", pt: "\"{}\" não respondeu em 30 s", zh: "“{}”在 30 s 内未响应", es: "«{}» no respondió en 30 s", de: "„{}“ hat nicht innerhalb von 30 s geantwortet", fr: "« {} » n’a pas répondu en 30 s", tr: "\"{}\" 30 saniyede yanıt vermedi", tw: "「{}」在 30 秒內未回應", uk: "«{}» не відповіла за 30 с", pl: "„{}” nie odpowiada od 30 s", ssid)));
                }
                0
            }
            WM_TIMER if wp == 2 => on_refresh_timer(hwnd),
            WM_TIMER if wp == 1 => {
                // the countdown of an unconfirmed display change: at 0 it goes back by itself
                if APP.with_borrow_mut(|a| (a.pending > 0).then(|| a.pending -= 1).is_some_and(|_| a.pending == 0)) {
                    finish_confirm(hwnd, false);
                } else {
                }
                0
            }
            WM_MOUSEMOVE => on_mousemove(hwnd, lp),
            WM_LBUTTONUP => on_lbuttonup(hwnd),
            WM_LBUTTONDOWN => on_lbuttondown(hwnd, lp),
            WM_RBUTTONUP => {
                wifi_menu(hwnd, (lp & 0xFFFF) as i16 as i32, (lp >> 16) as i16 as i32);
                0
            }
            WM_ASK_DIALOG => {
                rows::handle_ask_dialog(hwnd);
                0
            }
            WM_DESTROY => {
                rows::drain_ask_dialogs();
                // closed during the countdown: nobody confirmed the new display settings
                if APP.with_borrow(|a| a.pending > 0) {
                    display::revert();
                }
                PostQuitMessage(0);
                0
            }
            _ => DefWindowProcW(hwnd, msg, wp, lp),
        }
    }
}
