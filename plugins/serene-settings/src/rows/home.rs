//! The first page: what is changed most, taken from the pages it lives on. The same rows, so both do the same.
use super::*;
use super::devices::{display_rows, power_rows, sound_rows};

/// The rows of `from` that `want` picks, whatever hint they have.
fn pick(from: Vec<Row>, want: impl Fn(&Row) -> bool) -> impl Iterator<Item = Row> {
    from.into_iter().filter(move |r| want(if let Row::Hint(inner, _) = r { inner } else { r }))
}

/// `title`: the title of a page, which heads the rows from there.
pub(super) fn rows(title: impl Fn(usize) -> String) -> Vec<Row> {
    let mut out = vec![
        hinted(Row::Item(care::title().into(), String::new(), Cmd::OpenPage(CARE_PAGE)), t!("Что замедляет компьютер или занимает диск, и кнопка, чтобы это исправить", "What makes the PC slow or fills its disk, and a button to fix it", de: "Was den PC bremst oder die Platte füllt, und ein Knopf dagegen", es: "Qué frena el PC o llena el disco, y un botón para arreglarlo", fr: "Ce qui ralentit le PC ou remplit le disque, et un bouton pour y remédier", pt: "O que deixa o PC lento ou enche o disco, e um botão para corrigir", uk: "Що сповільнює ПК або займає диск, і кнопка, щоб виправити", pl: "Co spowalnia komputer lub zapełnia dysk i przycisk, by to naprawić")),
        Row::Header(title(PERSONAL_PAGE)),
    ];
    out.push(Row::Item(t!("Выбрать картинку…", "Choose a wallpaper…", ar: "اختيار خلفية…", ja: "壁紙を選択…", pt: "Escolher papel de parede…", zh: "选择壁纸…", es: "Elegir fondo…", de: "Hintergrundbild wählen …", fr: "Choisir un fond d’écran…", tr: "Duvar kâğıdı seç…", tw: "選擇桌布…", uk: "Вибрати шпалери…", pl: "Wybierz tapetę…").into(), String::new(), Cmd::Wallpaper));
    out.extend(pick(look::personal_rows(), |r| matches!(r, Row::Switch(_, _, Op::AccentWallpaper))));
    out.extend(pick(pages::personalization_rows(), |r| matches!(r, Row::Toggle { name, .. } if matches!(*name, "AppsUseLightTheme" | "SystemUsesLightTheme"))));
    out.push(Row::Header(title(0)));
    out.extend(pick(display_rows(), |r| matches!(r, Row::Slider(_, Dial::Bright, _) | Row::Cycle(_, _, Op::Res | Op::Scale | Op::Night))));
    out.push(Row::Header(title(1)));
    out.extend(pick(sound_rows(), |r| matches!(r, Row::Slider(_, Dial::Sound(audio::Src::Out), _) | Row::Cycle(_, _, Op::OutDev | Op::InDev))));
    out.push(Row::Header(title(2)));
    out.extend(pick(power_rows(), |r| matches!(r, Row::Cycle(_, _, Op::PowerMode | Op::Screen | Op::Sleep))));
    out
}

/// Puts every log of Serene into one file on the desktop.
pub(super) fn logs_row() -> Row {
    hinted(Row::Item(t!("Сохранить журналы", "Save logs", ar: "حفظ السجلات", ja: "ログを保存", pt: "Salvar logs", zh: "保存日志", es: "Guardar registros", de: "Protokolle speichern", fr: "Enregistrer les journaux", tr: "Günlükleri kaydet", tw: "儲存記錄檔", uk: "Зберегти журнали", pl: "Zapisz dzienniki").into(), String::new(), Cmd::SaveLogs),
        t!("Один файл на рабочем столе, чтобы отправить его, если что-то сломалось", "One file on the desktop, to send when something goes wrong", ar: "ملف واحد على سطح المكتب لإرساله عند حدوث مشكلة", ja: "問題が起きたときに送る 1 つのファイルをデスクトップに作成", pt: "Um arquivo na área de trabalho, para enviar quando algo der errado", zh: "在桌面生成一个文件，出问题时可发送", es: "Un archivo en el escritorio, para enviarlo si algo falla", de: "Eine Datei auf dem Desktop, zum Senden, wenn etwas nicht klappt", fr: "Un fichier sur le bureau, à envoyer en cas de problème", tr: "Bir sorun olduğunda göndermek için masaüstünde tek dosya", tw: "在桌面產生一個檔案，出問題時可傳送", uk: "Один файл на робочому столі, щоб надіслати, якщо щось зламалося", pl: "Jeden plik na pulpicie, do wysłania, gdy coś nie działa"))
}

#[cfg(test)]
#[test]
fn the_first_page_has_the_controls_used_most() {
    let rows = rows(|i| format!("Page {i}"));
    let has = |want: fn(&Row) -> bool| rows.iter().any(|r| want(if let Row::Hint(inner, _) = r { inner } else { r }));
    assert!(has(|r| matches!(r, Row::Slider(_, Dial::Sound(audio::Src::Out), _))));
    assert!(has(|r| matches!(r, Row::Cycle(_, _, Op::Night))));
    assert_eq!(has(|r| matches!(r, Row::Cycle(_, _, Op::PowerMode))), power_mode::choosable(), "not on a PC whose power plan has no modes");
    assert!(has(|r| matches!(r, Row::Switch(_, _, Op::AccentWallpaper))));
    assert_eq!(rows.iter().filter(|r| matches!(r, Row::Toggle { .. }) || matches!(r, Row::Hint(i, _) if matches!(**i, Row::Toggle { .. }))).count(), 2, "dark for programs and for Windows");
    assert!(rows.len() < 24, "a page to look over, not another list");
}
