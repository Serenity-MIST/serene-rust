//! `clip:` and some words: the copied texts and files the taskbar keeps (Win+V), a click copies one again. Never without the prefix.
use crate::*;
use serene_common::{copied::{PREFIX, find}, t};

/// The action of such a row, with the number of the copy after it.
pub(crate) const ACT: &str = "copied:";

/// What is looked for, if the box asks for copied texts at all.
pub(crate) fn words(q: &str) -> Option<&str> {
    let q = q.trim_start();
    q.get(..PREFIX.len()).filter(|p| p.eq_ignore_ascii_case(PREFIX)).map(|_| q[PREFIX.len()..].trim())
}

/// Off the card's thread, as every query: the taskbar may be busy.
pub(crate) fn search(h: HWND, seq: u64, q: String) {
    use std::sync::atomic::Ordering::SeqCst;
    let hw = h as isize;
    std::thread::spawn(move || {
        let res = rows(words(&q).unwrap_or_default());
        if QUERY_SEQ.load(SeqCst) == seq {
            *ANSWER.lock().unwrap() = Some((seq, res));
            unsafe { PostMessageW(hw as HWND, WM_RESULTS, 0, 0) };
        }
    });
}

fn rows(words: &str) -> Vec<String> {
    let found = find(words);
    if found.is_empty() {
        return vec![quick::row(t!("Среди скопированного ничего нет", "Nothing copied matches", ar: "لا يوجد نص منسوخ مطابق", ja: "コピーした内容に一致なし", pt: "Nada copiado corresponde", zh: "复制内容中没有匹配项", es: "Nada de lo copiado coincide", de: "Nichts Kopiertes passt", fr: "Rien de copié ne correspond", tr: "Kopyalananlarda eşleşme yok", tw: "複製內容中沒有相符項目", ko: "복사한 항목 중 일치하는 것이 없습니다", uk: "Серед скопійованого нічого немає", pl: "Nic skopiowanego nie pasuje"), "", "\u{E77F}", "")];
    }
    let again = t!("Скопировано раньше · ↵ скопировать снова", "Copied earlier · ↵ copy again", ar: "نُسخ سابقًا · ↵ نسخ مجددًا", ja: "以前のコピー · ↵ もう一度コピー", pt: "Copiado antes · ↵ copiar de novo", zh: "之前复制 · ↵ 再次复制", es: "Copiado antes · ↵ copiar de nuevo", de: "Früher kopiert · ↵ erneut kopieren", fr: "Copié plus tôt · ↵ copier à nouveau", tr: "Daha önce kopyalandı · ↵ yeniden kopyala", tw: "先前複製 · ↵ 再次複製", ko: "이전에 복사함 · ↵ 다시 복사", uk: "Скопійовано раніше · ↵ скопіювати знову", pl: "Skopiowane wcześniej · ↵ kopiuj ponownie");
    found.iter().map(|c| quick::row(&c.text, again, if c.files { "\u{E8B7}" } else { "\u{E77F}" }, &format!("{ACT}{}", c.id))).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn copied_texts_need_the_prefix() {
        assert_eq!(words("clip:"), Some(""));
        assert_eq!(words(" Clip: two words "), Some("two words"));
        for q in ["clip", "clipboard", "a clip:b", "ключ", ""] { assert_eq!(words(q), None, "{q}"); }
    }
}
