//! The keys of a shortcut, changed on its own row: a click waits for the new keys, the next click, Esc or another page
//! gives up. Backspace turns the shortcut off, Delete puts Serene's own keys back.

use super::*;
use serene_common::shortcuts::{self as sc, Action, Shortcut};
use std::cell::Cell;

thread_local! {
    static WAITING: Cell<Option<Action>> = const { Cell::new(None) };
    static RESET: Cell<bool> = const { Cell::new(false) }; // "Reset" was clicked once
}

fn say(hwnd: HWND, m: String) {
    APP.with_borrow_mut(|a| a.msg = Some(m));
    unsafe {
        SetTimer(hwnd, MSG_TIMER, MSG_MS, None);
        refresh_page(hwnd);
    }
}

pub(super) fn waiting() -> bool { WAITING.get().is_some() }

/// What stands at the right of the row.
pub(super) fn shown(act: Action) -> String {
    if WAITING.get() == Some(act) {
        return t!("Нажмите клавиши…", "Press the new keys…", ar: "اضغط المفاتيح الجديدة…", ja: "新しいキーを押す…", pt: "Pressione as teclas…", zh: "请按新按键…", es: "Pulsa las teclas…", tw: "請按新按鍵…", uk: "Натисніть клавіші…", fr: "Appuyez sur les touches…", de: "Neue Tasten drücken…", tr: "Yeni tuşlara basın…", pl: "Naciśnij klawisze…").into();
    }
    sc::get(act).display()
}

/// A click on the row.
pub(super) unsafe fn click(hwnd: HWND, act: Action) {
    RESET.set(false);
    WAITING.set(if WAITING.get() == Some(act) { None } else { Some(act) });
    unsafe {
        SetFocus(hwnd);
        refresh_page(hwnd);
    }
}

/// "Reset": the first click asks.
pub(super) unsafe fn reset(hwnd: HWND) {
    WAITING.set(None);
    if !RESET.replace(true) {
        return say(hwnd, t!("Нажмите ещё раз, чтобы вернуть все клавиши Serene", "Click again to put all of Serene's keys back", de: "Zum Zurücksetzen erneut klicken", fr: "Cliquez encore pour tout réinitialiser", es: "Haz clic otra vez para restablecer todo", pt: "Clique de novo para redefinir tudo", uk: "Натисніть ще раз, щоб скинути все", pl: "Kliknij ponownie, aby przywrócić wszystko", tr: "Hepsini sıfırlamak için yeniden tıklayın", ja: "もう一度クリックするとすべて既定に戻ります", zh: "再次点击以全部恢复默认", tw: "再按一次以全部還原預設", ar: "انقر مرة أخرى لإعادة تعيين الكل").into());
    }
    RESET.set(false);
    let done = sc::reset_all();
    sc::reload();
    say(hwnd, match done {
        Ok(()) => t!("Горячие клавиши сброшены", "Shortcuts reset to defaults", ar: "أُعيد تعيين الاختصارات إلى الافتراضيات", ja: "ショートカットを既定に戻しました", pt: "Atalhos restaurados para o padrão", zh: "已恢复默认快捷键", es: "Atajos restablecidos a los valores predeterminados", tw: "已將快速鍵重設為預設值", uk: "Гарячі клавіші скинуто", fr: "Raccourcis par défaut rétablis", de: "Tastenkürzel zurückgesetzt", tr: "Kısayollar varsayılana döndürüldü", pl: "Przywrócono domyślne skróty").into(),
        Err(e) => e,
    });
}

/// Takes the keyboard while a row waits for its keys. True: the message is used up.
pub(super) unsafe fn takes(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> bool {
    let Some(act) = WAITING.get() else { return false };
    let vk = wp as u32;
    match msg {
        // the row is gone from the screen, or the window is not in front any more
        WM_KILLFOCUS | WM_LBUTTONDOWN if msg == WM_KILLFOCUS || APP.with_borrow(|a| a.page != SHORTCUTS_PAGE) => {
            WAITING.set(None);
            unsafe { InvalidateRect(hwnd, null(), 0) };
            false
        }
        WM_CHAR | WM_SYSCHAR => true,
        // Windows says only that PrintScreen was let go
        WM_KEYUP if vk == VK_SNAPSHOT as u32 => { unsafe { pressed(hwnd, act, vk) }; true }
        // not the Enter that started it, still held
        WM_KEYDOWN | WM_SYSKEYDOWN => {
            if lp & (1 << 30) == 0 && !sc::is_modifier_vk(vk) { unsafe { pressed(hwnd, act, vk) }; }
            true
        }
        _ => false,
    }
}

#[derive(Debug, PartialEq, Eq)]
enum Pressed { GiveUp, Set(Shortcut), NeedsModifier }

fn meaning(act: Action, mods: u32, vk: u32) -> Pressed {
    match (mods, vk as u16) {
        (0, VK_ESCAPE) => Pressed::GiveUp,
        (0, VK_BACK) => Pressed::Set(sc::NONE),
        (0, VK_DELETE) => Pressed::Set(act.default()),
        _ => {
            let s = Shortcut::new(mods, vk);
            if act.global() && !s.valid_global() { Pressed::NeedsModifier } else { Pressed::Set(s) }
        }
    }
}

unsafe fn pressed(hwnd: HWND, act: Action, vk: u32) {
    let s = match meaning(act, sc::current_mods(), vk) {
        Pressed::NeedsModifier => return say(hwnd, t!("Глобальной клавише нужен модификатор (Win / Ctrl / Alt / Shift)", "A global shortcut needs Win, Ctrl, Alt or Shift", ar: "يحتاج الاختصار العام إلى Win أو Ctrl أو Alt أو Shift", ja: "グローバルショートカットには Win / Ctrl / Alt / Shift が必要です", pt: "Um atalho global precisa de Win, Ctrl, Alt ou Shift", zh: "全局快捷键需要包含 Win / Ctrl / Alt / Shift 修饰键", es: "Un atajo global necesita Win, Ctrl, Alt o Shift", tw: "全域快速鍵必須包含修飾鍵（Win / Ctrl / Alt / Shift）", uk: "Глобальній клавіші потрібен модифікатор (Win / Ctrl / Alt / Shift)", fr: "Un raccourci global doit contenir Win, Ctrl, Alt ou Shift", de: "Ein globales Tastenkürzel braucht Win, Strg, Alt oder Umschalt", tr: "Genel bir kısayolda Win, Ctrl, Alt veya Shift olmalı", pl: "Globalny skrót wymaga klawisza Win, Ctrl, Alt lub Shift").into()),
        Pressed::GiveUp => {
            WAITING.set(None);
            return unsafe { refresh_page(hwnd) };
        }
        Pressed::Set(s) => s,
    };
    WAITING.set(None);
    if let Some(other) = sc::conflict_for(act, s, &sc::snapshot(), act.tool().is_installed()) {
        return say(hwnd, tf!("Конфликт: уже занято действием «{}» ({})", "Conflict: already used by \"{}\" ({})", ar: "تعارض: مستخدم بالفعل بواسطة \"{}\" ({})", ja: "競合: 「{}」({}) で使用中", pt: "Conflito: já usado por \"{}\" ({})", zh: "冲突：已被「{}」({}) 占用", es: "Conflicto: ya lo usa «{}» ({})", tw: "衝突：已被「{}」({}) 使用", uk: "Конфлікт: уже зайнято дією «{}» ({})", fr: "Conflit : déjà utilisé par « {} » ({})", de: "Konflikt: bereits von „{}“ ({}) verwendet", tr: "Çakışma: \"{}\" ({}) zaten kullanıyor", pl: "Konflikt: już używany przez „{}” ({})", other.label(), other.tool().name()));
    }
    let done = sc::set(act, s);
    sc::reload();
    say(hwnd, match done {
        Ok(()) => tf!("Сохранено: {} -> {}", "Saved: {} -> {}", ar: "تم الحفظ: {} -> {}", ja: "保存しました: {} -> {}", pt: "Salvo: {} -> {}", zh: "已保存：{} -> {}", es: "Guardado: {} -> {}", tw: "已儲存：{} -> {}", uk: "Збережено: {} -> {}", fr: "Enregistré : {} -> {}", de: "Gespeichert: {} -> {}", tr: "Kaydedildi: {} -> {}", pl: "Zapisano: {} -> {}", act.label(), s.display() ),
        Err(e) => e,
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_keys_mean_something_to_a_waiting_row() {
        let act = Action::BarTile;
        assert_eq!(meaning(act, 0, VK_ESCAPE as u32), Pressed::GiveUp);
        assert_eq!(meaning(act, 0, VK_BACK as u32), Pressed::Set(sc::NONE));
        assert_eq!(meaning(act, 0, VK_DELETE as u32), Pressed::Set(act.default()));
        assert_eq!(meaning(act, 0, b'T' as u32), Pressed::NeedsModifier, "a letter alone would be taken from every program");
        let s = Shortcut::parse("Win+Alt+Y", true).unwrap();
        assert_eq!(meaning(act, s.mods, s.vk), Pressed::Set(s));
        assert_eq!(meaning(act, sc::MOD_CONTROL, VK_DELETE as u32), Pressed::Set(Shortcut::new(sc::MOD_CONTROL, VK_DELETE as u32)));
    }

    #[test]
    fn nothing_is_taken_while_no_row_waits() {
        assert!(!unsafe { takes(null_mut(), WM_KEYDOWN, VK_ESCAPE as usize, 0) });
    }
}
