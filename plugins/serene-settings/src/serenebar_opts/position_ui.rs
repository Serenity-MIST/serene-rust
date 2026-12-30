//! Clickable 4-card Taskbar position picker (Bottom, Top, Left, Right).

use crate::*;
use serene_common::style as st;

fn pos_card_x(i: usize, left: i32, right: i32, dpi: i32) -> (i32, i32) {
    let p = |v: i32| v * dpi / 96;
    let gap = p(14);
    let cw = ((right - left - p(32) - gap * 3) / 4).clamp(p(64), p(132));
    let x = left + p(16) + i as i32 * (cw + gap);
    (x, x + cw)
}

pub(crate) fn pick_position(x: i32, left: i32, right: i32, dpi: i32) {
    if let Some(i) = (0..4).find(|&i| { let (a, b) = pos_card_x(i, left, right, dpi); x >= a && x < b }) {
        look::choose(0, i);
    }
}

/// Where the taskbar is: bottom, top, left, right.
pub(crate) fn current() -> usize {
    [st::Side::Bottom, st::Side::Top, st::Side::Left, st::Side::Right]
        .iter().position(|&s| s == st::side()).unwrap_or(0)
}

pub(crate) fn names() -> [&'static str; 4] {
    [
        t!("Снизу", "Bottom", ar: "الأسفل", ja: "下", pt: "Embaixo", zh: "底部", es: "Abajo", de: "Unten", fr: "Bas", tr: "Alt", tw: "底部", ko: "아래", uk: "Знизу", pl: "Dół"),
        t!("Сверху", "Top", ar: "الأعلى", ja: "上", pt: "Em cima", zh: "顶部", es: "Arriba", de: "Oben", fr: "Haut", tr: "Üst", tw: "頂端", ko: "위", uk: "Зверху", pl: "Góra"),
        t!("Слева", "Left", ar: "اليسار", ja: "左", pt: "Esquerda", zh: "左侧", es: "Izquierda", de: "Links", fr: "Gauche", tr: "Sol", tw: "左側", ko: "왼쪽", uk: "Ліворуч", pl: "Lewo"),
        t!("Справа", "Right", ar: "اليمين", ja: "右", pt: "Direita", zh: "右侧", es: "Derecha", de: "Rechts", fr: "Droite", tr: "Sağ", tw: "右側", ko: "오른쪽", uk: "Праворуч", pl: "Prawo"),
    ]
}

/// The middle of a place's card in a page of that width at 100 %.
pub(crate) fn middle(i: usize, wide: i32) -> i32 { let (a, b) = pos_card_x(i, 0, wide, 96); (a + b) / 2 }

/// The same of a power button.
pub(crate) fn pill_middle(i: usize, wide: i32) -> i32 { let r = power_pill_rect(i, wide - 18, RECT { left: 0, top: 0, right: 0, bottom: ROW_H }, 96); (r.left + r.right) / 2 }

/// 0 Restart, 1 Hibernate, 2 Shut down, by the number the bar reads (`pill_keys` in serenebar's power/actions.rs).
pub(super) const POWER_ORDERS: [[u8; 3]; 6] = [[0, 1, 2], [0, 2, 1], [1, 0, 2], [1, 2, 0], [2, 1, 0], [2, 0, 1]];

pub(super) fn shift_power_order(order_id: u32, slot: usize) -> u32 {
    let mut seq = POWER_ORDERS[order_id.min(5) as usize];
    let s = slot.min(2);
    seq.swap(s, (s + 1) % 3);
    POWER_ORDERS.iter().position(|o| *o == seq).unwrap_or(0) as u32
}

fn power_pill_rect(i: usize, inner_right: i32, r: RECT, dpi: i32) -> RECT {
    let p = |v: i32| v * dpi / 96;
    let (pw, gap) = (p(96), p(8));
    let start = inner_right - (pw * 3 + gap * 2);
    let left = start + i as i32 * (pw + gap);
    RECT { left, top: r.top + p(10), right: left + pw, bottom: r.bottom - p(10) }
}

pub(crate) fn click_power_order(x: i32, left: i32, right: i32, dpi: i32) {
    let p = |v: i32| v * dpi / 96;
    let r = RECT { left: 0, top: 0, right: 0, bottom: p(ROW_H) };
    if let Some(slot) = (0..3).find(|&i| { let pr = power_pill_rect(i, right - p(18), r, dpi); x >= pr.left && x < pr.right }) {
        let next = shift_power_order(super::read_opt("serenebar-power-order.txt"), slot);
        super::write_opt("serenebar-power-order.txt", next, 0);
    }
    let _ = left;
}

pub(crate) fn power_title() -> &'static str {
    t!("Порядок кнопок питания", "Power button order", tw: "電源按鈕順序", zh: "电源按钮顺序", es: "Orden de los botones de energía", uk: "Порядок кнопок живлення", ar: "ترتيب أزرار الطاقة", fr: "Ordre des boutons d’alimentation", de: "Reihenfolge der Ein/Aus-Schaltflächen", tr: "Güç düğmelerinin sırası", pl: "Kolejność przycisków zasilania")
}

fn power_labels() -> [&'static str; 3] {
    [
        t!("Перезагр.", "Restart", ar: "إعادة التشغيل", zh: "重启", tw: "重新啟動", es: "Reiniciar", ja: "再起動", pt: "Reiniciar", uk: "Перезагр.", fr: "Redémarrer", de: "Neu starten", tr: "Y. başlat", pl: "Uruchom ponownie"),
        t!("Гибернац.", "Hibernate", ar: "الإسبات", zh: "休眠", tw: "休眠", es: "Hibernar", ja: "休止状態", pt: "Hibernar", uk: "Гібернац.", fr: "Hiberner", de: "Ruhezustand", tr: "Beklet", pl: "Hibernuj"),
        t!("Выключ.", "Shut down", ar: "إيقاف التشغيل", zh: "关机", tw: "關機", es: "Apagar", ja: "終了", pt: "Desligar", uk: "Вимкнути", fr: "Arrêter", de: "Herunterfahren", tr: "Kapat", pl: "Zamknij system"),
    ]
}

/// The three in the order they have.
pub(crate) fn power_names() -> [&'static str; 3] {
    let names = power_labels();
    POWER_ORDERS[super::read_opt("serenebar-power-order.txt").min(5) as usize].map(|i| names[i as usize])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn power_order_pills_cycle_cleanly() {
        assert_eq!(shift_power_order(0, 0), 2); // [R,H,S] -> [H,R,S]
        assert_eq!(shift_power_order(0, 1), 1); // [R,H,S] -> [R,S,H]
        assert_eq!(shift_power_order(0, 2), 4); // [R,H,S] -> [S,H,R]
        assert_eq!(shift_power_order(4, 1), 5); // [S,H,R] -> [S,R,H]
    }
}
