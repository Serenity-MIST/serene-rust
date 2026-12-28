//! The switches of one component, over the page: where they are, hit testing and clicks.
use super::*;

pub(crate) fn settings_panel_rect(w: f32, i: usize) -> Box4 {
    settings_boxes_for(w, PLUGINS[i].name == "serenebar" && feeds_policy_supported()).0
}

pub(crate) unsafe fn close_settings_if_outside(hwnd: HWND, lp: isize) {
    let Some(i) = SETTINGS.get() else { return };
    let (x, y) = ((lp & 0xFFFF) as i16 as f32, ((lp >> 16) & 0xFFFF) as i16 as f32);
    let mut rc: RECT = zeroed();
    let s = scale();
    GetClientRect(hwnd, &mut rc);
    let b = settings_panel_rect(rc.right as f32 / s, i);
    if x < b[0] * s || x > b[2] * s || y < b[1] * s || y > b[3] * s {
        SETTINGS.set(None);
        HOVER.set(None);
        InvalidateRect(hwnd, null(), 0);
    }
}

pub(crate) fn hit_settings_panel(w: f32, i: usize, inside: impl Fn(Box4) -> bool) -> Option<usize> {
    let two_rows = PLUGINS[i].name == "serenebar" && feeds_policy_supported();
    let (_, _, closeb) = settings_boxes_for(w, two_rows);
    if inside(switch_box_row(w, two_rows, 0)) {
        Some(ID_SWITCH)
    } else if two_rows && inside(switch_box_row(w, true, 1)) {
        Some(ID_SWITCH2)
    } else if inside(closeb) {
        Some(ID_CANCEL)
    } else {
        None
    }
}

pub(crate) unsafe fn click_settings_panel(hwnd: HWND, i: usize, id: usize) {
    if id == ID_SWITCH && PLUGINS[i].name == "serene-search" {
        switch_windows_search(hwnd);
    } else if id == ID_SWITCH {
        if let Err(e) = set_od_hidden(!od_hidden()) {
            *MSG.lock().unwrap() = (tf!("Ошибка: {e}", "Error: {e}", ja: "エラー: {e}", pt: "Erro: {e}", zh: "错误：{e}", es: "Error: {e}", de: "Fehler: {e}", fr: "Erreur\u{00a0}: {e}", tr: "Hata: {e}", tw: "錯誤：{e}", uk: "Помилка: {e}", pl: "Błąd: {e}"), false);
        }
    } else if id == ID_SWITCH2 && PLUGINS[i].name == "serenebar" {
        if let Err(e) = set_feeds_hidden(!feeds_hidden()) {
            *MSG.lock().unwrap() = (tf!("Ошибка: {e}", "Error: {e}", ja: "エラー: {e}", pt: "Erro: {e}", zh: "错误：{e}", es: "Error: {e}", de: "Fehler: {e}", fr: "Erreur\u{00a0}: {e}", tr: "Hata: {e}", tw: "錯誤：{e}", uk: "Помилка: {e}", pl: "Błąd: {e}"), false);
        }
    } else if id == ID_CANCEL {
        SETTINGS.set(None);
    }
    HOVER.set(None);
    InvalidateRect(hwnd, null(), 0);
}
