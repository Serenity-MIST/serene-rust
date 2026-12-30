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

#[link(name = "ntdll")]
unsafe extern "system" {
    fn NtQuerySystemInformation(class: u32, info: *mut core::ffi::c_void, len: u32, ret: *mut u32) -> i32;
}

/// A running process of any user.
#[derive(Clone, Debug)]
pub struct Process {
    pub pid: u32,
    pub name: String,
    /// The time the processor worked for it, in 100 ns.
    pub cpu: u64,
    /// The memory it has of its own, as the Task Manager shows it.
    pub memory: u64,
}

/// Every process of every user, which needs no rights.
pub fn processes() -> Vec<Process> {
    let mut out = vec![];
    let mut buf = vec![0u64; 1 << 16];
    let mut need = 0u32;
    // class 5: one entry for each process; the list can grow between two calls
    while unsafe { NtQuerySystemInformation(5, buf.as_mut_ptr().cast(), (buf.len() * 8) as u32, &mut need) } != 0 {
        if buf.len() > 1 << 23 { return out; }
        buf = vec![0u64; buf.len() * 2];
    }
    let mut at = buf.as_ptr().cast::<u8>();
    loop {
        // SYSTEM_PROCESS_INFORMATION on 64-bit Windows: the next entry at 0, the memory of its own at 8, the time in programs at 40 and in
        // Windows at 48, the name's length at 56, its text at 64, the process' number at 80
        let (next, memory, cpu, len, text, pid) = unsafe {
            (*at.cast::<u32>(), *at.add(8).cast::<u64>(), *at.add(40).cast::<u64>() + *at.add(48).cast::<u64>(), *at.add(56).cast::<u16>(), *at.add(64).cast::<*const u16>(), *at.add(80).cast::<usize>() as u32)
        };
        if !text.is_null() {
            out.push(Process { pid, name: String::from_utf16_lossy(unsafe { std::slice::from_raw_parts(text, len as usize / 2) }), cpu, memory });
        }
        if next == 0 { return out; }
        at = unsafe { at.add(next as usize) };
    }
}

/// The memory each running program has of its own, by the name of its exe in small letters.
pub fn memory() -> std::collections::HashMap<String, u64> {
    let mut out = std::collections::HashMap::new();
    for p in processes() { *out.entry(p.name.to_lowercase()).or_default() += p.memory; }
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
    fn this_program_has_a_sensible_amount_of_memory() {
        let me = std::env::current_exe().unwrap().file_name().unwrap().to_string_lossy().to_lowercase();
        let own = super::memory()[&me];
        assert!((100_000..500_000_000).contains(&own), "{own}");
    }

    #[test]
    fn this_process_is_found_with_its_time() {
        let me = super::processes().into_iter().find(|p| p.pid == std::process::id()).unwrap();
        let (_, total) = unsafe { crate::eco::times(windows_sys::Win32::System::Threading::GetCurrentProcess()) }.unwrap();
        assert!(me.cpu <= total && total - me.cpu < 50_000_000, "{} of {total}", me.cpu);
    }

    #[test]
    fn every_part_has_a_name_of_its_own() {
        let names: std::collections::HashSet<_> = super::PARTS.iter().map(|p| super::label(p.0)).collect();
        assert_eq!(names.len(), super::PARTS.len());
        assert!(super::file("serenekeys").ends_with(r"serenebar\serenekeys.exe") && super::file("serene-session").ends_with(r"serene-desktop\serene-session.exe"));
    }
}
