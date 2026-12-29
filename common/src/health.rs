//! How the parts of Serene Shell are: which run, what memory they have, when one last crashed; and the switch that lets them rest.
use crate::t;
use std::{path::PathBuf, time::SystemTime};

/// A part that stays in memory, by its exe without ".exe", and the task that starts it. Without one the session brings it back.
pub const PARTS: [(&str, Option<&str>); 6] = [
    ("serenebar", Some("serenebar")),
    ("serene-desktop", None),
    ("serene-index", Some("serene-index-")), // two tasks, one for each of its services
    ("serene-launcher", Some("serene-launcher")),
    ("serenekeys", Some("serenekeys")),
    ("serene-session", Some("serene-overlay")),
];

pub fn label(part: &str) -> String {
    match part {
        "serenebar" => t!("Панель задач и Пуск", "Taskbar and Start", ar: "شريط المهام وابدأ", ja: "タスクバーとスタート", pt: "Barra de tarefas e Iniciar", zh: "任务栏和开始", es: "Barra de tareas e Inicio", de: "Taskleiste und Start", fr: "Barre des tâches et Démarrer", tr: "Görev çubuğu ve Başlat", tw: "工作列和開始", ko: "작업 표시줄과 시작", uk: "Панель завдань і Пуск", pl: "Pasek zadań i Start"),
        "serene-desktop" => t!("Рабочий стол", "Desktop", ar: "سطح المكتب", ja: "デスクトップ", pt: "Área de trabalho", zh: "桌面", es: "Escritorio", de: "Desktop", fr: "Bureau", tr: "Masaüstü", tw: "桌面", ko: "바탕 화면", uk: "Робочий стіл", pl: "Pulpit"),
        "serene-index" => t!("Поиск файлов", "File search", ar: "البحث عن الملفات", ja: "ファイル検索", pt: "Pesquisa de arquivos", zh: "文件搜索", es: "Búsqueda de archivos", de: "Dateisuche", fr: "Recherche de fichiers", tr: "Dosya arama", tw: "檔案搜尋", ko: "파일 검색", uk: "Пошук файлів", pl: "Wyszukiwanie plików"),
        "serene-launcher" => t!("Окно поиска", "Search window", ar: "نافذة البحث", ja: "検索ウィンドウ", pt: "Janela de pesquisa", zh: "搜索窗口", es: "Ventana de búsqueda", de: "Suchfenster", fr: "Fenêtre de recherche", tr: "Arama penceresi", tw: "搜尋視窗", ko: "검색 창", uk: "Вікно пошуку", pl: "Okno wyszukiwania"),
        "serenekeys" => t!("Сочетания клавиш", "Shortcuts", ar: "الاختصارات", ja: "ショートカット", pt: "Atalhos", zh: "快捷键", es: "Atajos", de: "Tastenkürzel", fr: "Raccourcis", tr: "Kısayollar", tw: "快速鍵", ko: "바로 가기 키", uk: "Сполучення клавіш", pl: "Skróty"),
        _ => t!("Присмотр за остальными", "Watches over the others", ar: "يراقب الأجزاء الأخرى", ja: "ほかの部分の見守り", pt: "Cuida das outras partes", zh: "照看其他部分", es: "Cuida de las demás partes", de: "Wacht über die anderen", fr: "Veille sur les autres", tr: "Diğerlerini gözetir", tw: "照看其他部分", ko: "다른 부분을 지켜봄", uk: "Наглядає за рештою", pl: "Czuwa nad pozostałymi"),
    }.into()
}

/// Whether a part's file is on this PC.
pub fn installed(part: &str) -> bool { file(part).is_file() }

fn file(part: &str) -> PathBuf {
    let folder = if matches!(part, "serene-launcher" | "serene-index") { "serene-index" } else if part == "serenekeys" { "serenebar" } else if part == "serene-session" { "serene-desktop" } else { part };
    PathBuf::from(crate::launch::program_files_dir()).join(folder).join(format!("{part}.exe"))
}

/// The memory each running program has of its own, by the name of its exe in small letters: every process of every user, which
/// needs no rights.
pub fn memory() -> std::collections::HashMap<String, u64> {
    use windows_sys::Win32::System::RemoteDesktop::{WTS_PROCESS_INFO_EXW, WTSEnumerateProcessesExW, WTSFreeMemoryExW, WTSTypeProcessInfoLevel1};
    const ANY_SESSION: u32 = -2i32 as u32;
    let mut out = std::collections::HashMap::new();
    let (mut level, mut list, mut n) = (1u32, std::ptr::null_mut::<u16>(), 0u32);
    unsafe {
        if WTSEnumerateProcessesExW(std::ptr::null_mut(), &mut level, ANY_SESSION, &mut list, &mut n) == 0 || list.is_null() { return out; }
        for p in std::slice::from_raw_parts(list as *const WTS_PROCESS_INFO_EXW, n as usize) {
            if p.pProcessName.is_null() { continue; }
            let len = (0..260).take_while(|&i| *p.pProcessName.add(i) != 0).count();
            *out.entry(String::from_utf16_lossy(std::slice::from_raw_parts(p.pProcessName, len)).to_lowercase()).or_default() += u64::from(p.PagefileUsage);
        }
        WTSFreeMemoryExW(WTSTypeProcessInfoLevel1, list as *const _, n);
    }
    out
}

/// When a part last crashed, by its log.
pub fn trouble(part: &str) -> Option<SystemTime> {
    let folder = PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join("Serene");
    folder.join(format!("{part}-crash.log")).metadata().ok()?.modified().ok()
}

const REST: &str = r"HKCU\Software\Serene\Rest";

/// Whether the user let Serene rest: until it is switched off or the PC starts anew, however long that is.
pub fn resting() -> bool { crate::reg::exists(REST, None) }

/// The taskbar hears of it by the broadcast and tells the others (`gaming`).
pub fn rest(on: bool) -> bool {
    use windows_sys::Win32::System::Registry::{HKEY_CURRENT_USER, KEY_WRITE, REG_OPTION_VOLATILE, RegCloseKey, RegCreateKeyExW, RegDeleteKeyW};
    let name = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
    let rc = unsafe {
        if on {
            let mut key = std::ptr::null_mut();
            // a volatile key lives until Windows ends: nobody finds a search months behind because of a switch they forgot
            let rc = RegCreateKeyExW(HKEY_CURRENT_USER, name(&REST[5..]).as_ptr(), 0, std::ptr::null(), REG_OPTION_VOLATILE, KEY_WRITE, std::ptr::null(), &mut key, std::ptr::null_mut());
            if rc == 0 { RegCloseKey(key); }
            rc
        } else {
            RegDeleteKeyW(HKEY_CURRENT_USER, name(&REST[5..]).as_ptr())
        }
    };
    crate::style::broadcast();
    rc == 0
}

#[cfg(test)]
mod tests {
    #[test]
    fn this_program_is_among_those_with_memory() {
        let me = std::env::current_exe().unwrap().file_name().unwrap().to_string_lossy().to_lowercase();
        assert!(super::memory().get(&me).is_some_and(|b| *b > 100_000));
    }

    #[test]
    fn every_part_has_a_name_of_its_own() {
        let names: std::collections::HashSet<_> = super::PARTS.iter().map(|p| super::label(p.0)).collect();
        assert_eq!(names.len(), super::PARTS.len());
        assert!(super::file("serenekeys").ends_with(r"serenebar\serenekeys.exe") && super::file("serene-session").ends_with(r"serene-desktop\serene-session.exe"));
    }
}
