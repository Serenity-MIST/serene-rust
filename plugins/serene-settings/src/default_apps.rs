//! serene-settings: the Default apps page. What opens each kind of file or link now. Windows lets only the user change a
//! default, so a click opens its own page for that.

use super::*;

/// The kinds shown, by what stands for them: a type of file, or the scheme of a link.
const KINDS: [&str; 7] = ["https", "mailto", ".jpg", ".mp3", ".mp4", ".pdf", ".txt"];

fn kind_name(what: &str) -> &'static str {
    match what {
        "https" => t!("Веб-страницы", "Web pages", ar: "صفحات الويب", ja: "Web ページ", pt: "Páginas da Web", zh: "网页", es: "Páginas web", de: "Webseiten", fr: "Pages web", tr: "Web sayfaları", tw: "網頁", ko: "웹 페이지", uk: "Вебсторінки", pl: "Strony internetowe"),
        "mailto" => t!("Почта", "Email", ar: "البريد", ja: "メール", pt: "E-mail", zh: "电子邮件", es: "Correo", de: "E-Mail", fr: "E-mail", tr: "E-posta", tw: "電子郵件", ko: "메일", uk: "Пошта", pl: "Poczta"),
        ".jpg" => t!("Картинки", "Pictures", ar: "الصور", ja: "画像", pt: "Imagens", zh: "图片", es: "Imágenes", de: "Bilder", fr: "Images", tr: "Resimler", tw: "圖片", ko: "사진", uk: "Зображення", pl: "Obrazy"),
        ".mp3" => t!("Музыка", "Music", ar: "الموسيقى", ja: "音楽", pt: "Música", zh: "音乐", es: "Música", de: "Musik", fr: "Musique", tr: "Müzik", tw: "音樂", ko: "음악", uk: "Музика", pl: "Muzyka"),
        ".mp4" => t!("Видео", "Video", ar: "الفيديو", ja: "ビデオ", pt: "Vídeo", zh: "视频", es: "Vídeo", de: "Video", fr: "Vidéo", tr: "Video", tw: "影片", ko: "비디오", uk: "Відео", pl: "Wideo"),
        ".pdf" => "PDF",
        _ => t!("Текст", "Text", ar: "النص", ja: "テキスト", pt: "Texto", zh: "文本", es: "Texto", de: "Text", fr: "Texte", tr: "Metin", tw: "文字", ko: "텍스트", uk: "Текст", pl: "Tekst"),
    }
}

/// The name of the program that opens `what`, `None` when nothing is chosen.
fn opens_with(what: &str) -> Option<String> {
    use windows_sys::Win32::UI::Shell::{ASSOCF_INIT_IGNOREUNKNOWN, ASSOCSTR_FRIENDLYAPPNAME, AssocQueryStringW};
    let (what, mut name, mut len) = (wide(what), [0u16; 260], 260u32);
    let hr = unsafe { AssocQueryStringW(ASSOCF_INIT_IGNOREUNKNOWN, ASSOCSTR_FRIENDLYAPPNAME, what.as_ptr(), null(), name.as_mut_ptr(), &mut len) };
    if hr != 0 { return None; }
    let name = String::from_utf16_lossy(&name[..name.iter().position(|&c| c == 0).unwrap_or(name.len())]);
    (!name.trim().is_empty()).then_some(name)
}

/// Opens Windows' own Default apps page. Direct: common::settings::open swaps serene-desktop's desktop for Explorer, and
/// security::open_uri only lets Defender links through.
pub(super) unsafe fn open(hwnd: HWND) {
    use windows_sys::Win32::UI::Shell::ShellExecuteW;
    let (op, uri) = (wide("open"), wide("ms-settings:defaultapps"));
    unsafe { ShellExecuteW(hwnd, op.as_ptr(), uri.as_ptr(), null(), null(), SW_SHOWNORMAL) };
}

fn item(what: &str, app: Option<String>) -> Row {
    let none = || t!("Не выбрано", "Not chosen", ar: "غير محدد", ja: "未選択", pt: "Não escolhido", zh: "未选择", es: "Sin elegir", de: "Nicht gewählt", fr: "Non choisi", tr: "Seçilmedi", tw: "未選擇", ko: "선택 안 됨", uk: "Не вибрано", pl: "Nie wybrano").to_string();
    Row::Item(kind_name(what).into(), app.unwrap_or_else(none), Cmd::DefaultApps)
}

pub(super) fn rows() -> Vec<Row> {
    let mut rows = vec![Row::Header(t!("Чем открываются файлы и ссылки. Нажмите, чтобы сменить в параметрах Windows.", "What opens your files and links. Click one to change it in Windows Settings.", ar: "ما الذي يفتح ملفاتك وروابطك. انقر لتغييره في إعدادات Windows.", ja: "ファイルとリンクを開くアプリ。クリックすると Windows の設定で変更できます。", pt: "O que abre seus arquivos e links. Clique para mudar nas Configurações do Windows.", zh: "打开文件和链接的应用。点击可在 Windows 设置中更改。", es: "Con qué se abren tus archivos y enlaces. Haz clic para cambiarlo en Configuración de Windows.", de: "Womit Dateien und Links geöffnet werden. Zum Ändern in den Windows-Einstellungen anklicken.", fr: "Ce qui ouvre vos fichiers et liens. Cliquez pour changer dans les paramètres Windows.", tr: "Dosya ve bağlantılarınızı ne açar. Windows Ayarları'nda değiştirmek için tıklayın.", tw: "開啟檔案和連結的應用程式。按一下即可在 Windows 設定中變更。", ko: "파일과 링크를 여는 앱입니다. 클릭하면 Windows 설정에서 바꿀 수 있습니다.", uk: "Чим відкриваються файли та посилання. Натисніть, щоб змінити в параметрах Windows.", pl: "Czym otwierane są pliki i łącza. Kliknij, aby zmienić w Ustawieniach Windows.").into())];
    rows.extend(KINDS.iter().map(|what| item(what, opens_with(what))));
    rows
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_kind_has_its_own_name() {
        let names: std::collections::HashSet<_> = KINDS.iter().map(|k| kind_name(k)).collect();
        assert_eq!(names.len(), KINDS.len());
    }

    #[test]
    fn a_kind_without_a_program_says_so() {
        assert!(matches!(item(".pdf", None), Row::Item(name, v, _) if name == "PDF" && v == "Не выбрано"));
        assert!(matches!(item(".pdf", Some("Reader".into())), Row::Item(_, v, _) if v == "Reader"));
        assert!(opens_with(".no-such-type-serene").is_none());
    }
}
