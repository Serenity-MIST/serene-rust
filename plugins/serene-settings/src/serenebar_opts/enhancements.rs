//! Shared with the bar and serene-desktop. Keep the existing DWORDs and defaults.
use super::sections::sw;
use crate::*;
use serene_common::reg;

const KEY: &str = r"HKCU\Software\Serene\Enhancements";
const SWITCHES: [(&str, bool); 7] = [
    ("BlockF1", false),
    ("DragPreviews", false),
    ("SkipExtensionWarning", false),
    ("PasteText", false),
    ("PasteImage", false),
    ("DetectFormat", true),
    ("RenamePasted", true),
];

pub(crate) fn title() -> &'static str {
    t!("Модификации", "Enhancements", es: "Mejoras", ar: "التحسينات", zh: "增强功能", tw: "增強功能", fr: "Améliorations", de: "Erweiterungen", tr: "İyileştirmeler", pl: "Ulepszenia")
}

fn save(key: &str, value: u32) {
    if !reg::set_dword(KEY, key, value) {
        let msg = t!("Не удалось сохранить параметр", "Could not save setting", es: "No se pudo guardar el ajuste", ar: "تعذّر حفظ الإعداد", zh: "无法保存设置", tw: "無法儲存設定", fr: "Impossible d’enregistrer le réglage", de: "Einstellung konnte nicht gespeichert werden", tr: "Ayar kaydedilemedi", pl: "Nie udało się zapisać ustawienia");
        unsafe { MessageBoxW(std::ptr::null_mut(), wide(msg).as_ptr(), wide(title()).as_ptr(), MB_ICONERROR); }
    }
}

pub(super) fn flag(id: u8) -> Option<bool> {
    let &(key, default) = SWITCHES.get(id.checked_sub(70)? as usize)?;
    Some(reg::get_dword(KEY, key).map_or(default, |v| v != 0))
}

pub(super) fn toggle(id: u8) {
    if let Some(on) = flag(id) { save(SWITCHES[(id - 70) as usize].0, u32::from(!on)); }
}

fn keys() -> impl Iterator<Item = &'static str> {
    SWITCHES.iter().map(|s| s.0)
}

pub(super) fn reset() -> bool {
    let mut ok = true;
    for key in keys() { ok &= reg::delete_value(KEY, key); }
    ok
}

pub(crate) fn rows() -> Vec<Row> {
    vec![
        Row::Header(t!("Клавиатура и окна", "Keyboard and windows", es: "Teclado y ventanas", ar: "لوحة المفاتيح والنوافذ", zh: "键盘与窗口", tw: "鍵盤與視窗", fr: "Clavier et fenêtres", de: "Tastatur und Fenster", tr: "Klavye ve pencereler", pl: "Klawiatura i okna").into()),
        sw::<70>(t!("Блокировать одиночную F1", "Block F1 pressed alone", es: "Bloquear F1 pulsada sola", ar: "حظر الضغط على F1 وحده", zh: "屏蔽单独按下的 F1", tw: "封鎖單獨按下的 F1", fr: "Bloquer F1 seule", de: "F1 allein blockieren", tr: "Tek başına F1'i engelle", pl: "Blokuj samo naciśnięcie F1")),
        sw::<71>(t!("Перетаскивать миниатюры окон в группе", "Drag to reorder window previews", es: "Arrastrar para reordenar las vistas previas de ventanas", ar: "اسحب لإعادة ترتيب معاينات النوافذ", zh: "拖动以重新排列窗口预览", tw: "拖曳以重新排列視窗預覽", fr: "Réorganiser les aperçus de fenêtres en les faisant glisser", de: "Fenstervorschauen durch Ziehen anordnen", tr: "Pencere önizlemelerini sürükleyerek sırala", pl: "Zmieniaj kolejność podglądów okien przeciąganiem")),
        Row::Header(t!("Переименование", "Rename", es: "Cambiar nombre", ar: "إعادة تسمية", zh: "重命名", tw: "重新命名", fr: "Renommer", de: "Umbenennen", tr: "Yeniden adlandır", pl: "Zmiana nazwy").into()),
        sw::<72>(t!("Менять расширение без предупреждения", "Skip the file extension warning", es: "Omitir el aviso al cambiar la extensión", ar: "تخطّي تحذير ملحق الملف", zh: "跳过更改扩展名的警告", tw: "略過變更副檔名的警告", fr: "Ne pas avertir au changement d’extension", de: "Warnung zur Dateierweiterung überspringen", tr: "Dosya uzantısı uyarısını atla", pl: "Pomijaj ostrzeżenie o rozszerzeniu pliku")),
        Row::Header(t!("Вставка из буфера", "Paste from clipboard", es: "Pegar desde el portapapeles", ar: "اللصق من الحافظة", zh: "从剪贴板粘贴", tw: "從剪貼簿貼上", fr: "Coller depuis le presse-papiers", de: "Aus der Zwischenablage einfügen", tr: "Panodan yapıştır", pl: "Wklejanie ze schowka").into()),
        sw::<73>(t!("Вставлять текст как файл UTF-8", "Paste text as a UTF-8 file", es: "Pegar texto como archivo UTF-8", ar: "لصق النص كملف UTF-8", zh: "将文本粘贴为 UTF-8 文件", tw: "將文字貼上為 UTF-8 檔案", fr: "Coller le texte dans un fichier UTF-8", de: "Text als UTF-8-Datei einfügen", tr: "Metni UTF-8 dosyası olarak yapıştır", pl: "Wklejaj tekst jako plik UTF-8")),
        sw::<74>(t!("Вставлять изображения как PNG", "Paste images as PNG", es: "Pegar imágenes como PNG", ar: "لصق الصور بصيغة PNG", zh: "将图片粘贴为 PNG", tw: "將圖片貼上為 PNG", fr: "Coller les images en PNG", de: "Bilder als PNG einfügen", tr: "Resimleri PNG olarak yapıştır", pl: "Wklejaj obrazy jako PNG")),
        sw::<75>(t!("Определять формат вставленного текста", "Detect pasted text format", es: "Detectar el formato del texto pegado", ar: "اكتشاف تنسيق النص الملصق", zh: "检测粘贴文本的格式", tw: "偵測貼上文字的格式", fr: "Détecter le format du texte collé", de: "Format des eingefügten Texts erkennen", tr: "Yapıştırılan metnin biçimini algıla", pl: "Wykrywaj format wklejanego tekstu")),
        sw::<76>(t!("Переименовывать файл сразу после вставки", "Rename after pasting", es: "Cambiar el nombre después de pegar", ar: "إعادة التسمية بعد اللصق", zh: "粘贴后重命名", tw: "貼上後重新命名", fr: "Renommer après le collage", de: "Nach dem Einfügen umbenennen", tr: "Yapıştırdıktan sonra yeniden adlandır", pl: "Zmieniaj nazwę po wklejeniu")),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn card_covers_each_setting_once() {
        let mut ids = Vec::new();
        for row in rows() {
            let item = if let Row::Hint(inner, _) = row { *inner } else { row };
            match item {
                Row::Switch(_, _, Op::BarFlag(id)) => ids.push(id),
                Row::Header(_) => {}
                _ => panic!("unexpected row"),
            }
        }
        ids.sort_unstable();
        assert_eq!(ids, (70..=76).collect::<Vec<_>>());
        assert_eq!(keys().collect::<std::collections::HashSet<_>>().len(), ids.len());
    }
}
