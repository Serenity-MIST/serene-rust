//! Open windows as rows of the search: a click goes to the window instead of starting the program again.
use crate::*;
use serene_common::{apps::{Query, rank_level, score_query}, window_list};
use windows_sys::Win32::Graphics::Dwm::{DWMWA_CLOAKED, DwmGetWindowAttribute};

/// The action of such a row, with the window after it.
pub(crate) const ACT: &str = "window:";
/// One typed letter must not push the files off the card.
const MOST: usize = 4;

struct Open { window: isize, title: String, program: String }

/// Every window that has a button on the taskbar, the one used last first.
fn all() -> Vec<Open> {
    unsafe extern "system" fn each(w: HWND, out: LPARAM) -> i32 {
        unsafe {
            if IsWindowVisible(w) == 0 { return 1; }
            let (ex, style) = (GetWindowLongW(w, GWL_EXSTYLE) as u32, GetWindowLongW(w, GWL_STYLE) as u32);
            let mut title = [0u16; 256];
            let n = GetWindowTextW(w, title.as_mut_ptr(), 256).max(0) as usize;
            // one without a title has nothing to be found by
            if n == 0 || !window_list::app_style(ex) || !window_list::owner_allows(!GetWindow(w, GW_OWNER).is_null(), ex) || !window_list::listed(true, ex, style) { return 1; }
            let mut cloaked = 0u32; // a Store app that is asleep; one on another desktop counts, a click goes there
            DwmGetWindowAttribute(w, DWMWA_CLOAKED as u32, (&raw mut cloaked).cast(), 4);
            if cloaked & 1 != 0 { return 1; }
            let mut pid = 0;
            GetWindowThreadProcessId(w, &mut pid);
            if pid == std::process::id() { return 1; }
            let program = serene_common::proc::exe_path(pid).unwrap_or_default();
            (*(out as *mut Vec<Open>)).push(Open { window: w as isize, title: String::from_utf16_lossy(&title[..n]), program: program_name(&program) });
        }
        1
    }
    let mut out: Vec<Open> = vec![];
    unsafe { EnumWindows(Some(each), &raw mut out as LPARAM) };
    out
}

/// "chrome" of `C:\...\chrome.exe`; nothing for the host that all Store apps have in common.
fn program_name(path: &str) -> String {
    let file = path.rsplit('\\').next().unwrap_or(path);
    let name = file.strip_suffix(".exe").or_else(|| file.strip_suffix(".EXE")).unwrap_or(file);
    if name.eq_ignore_ascii_case("ApplicationFrameHost") { String::new() } else { name.to_string() }
}

fn pick(open: Vec<Open>, q: &str) -> Vec<Open> {
    let lower = q.trim().to_lowercase();
    if lower.chars().count() < 2 { return vec![]; }
    let query = Query::new(&lower);
    let score = |o: &Open| {
        let of = |s: &str| { let l = s.to_lowercase(); score_query(&l, &serene_common::apps::initials(&l), &query) };
        of(&o.title).into_iter().chain(of(&o.program)).min().map(rank_level)
    };
    let mut found: Vec<(u8, Open)> = open.into_iter().filter_map(|o| score(&o).map(|s| (s, o))).collect();
    found.sort_by_key(|f| f.0); // stable: the one used last stays first among equals
    found.into_iter().take(MOST).map(|f| f.1).collect()
}

pub(crate) fn rows(q: &str) -> Vec<String> {
    let here = serene_common::t!("Открытое окно", "Open window", ar: "نافذة مفتوحة", ja: "開いているウィンドウ", pt: "Janela aberta", zh: "已打开的窗口", es: "Ventana abierta", de: "Offenes Fenster", fr: "Fenêtre ouverte", tr: "Açık pencere", tw: "已開啟的視窗", ko: "열린 창", uk: "Відкрите вікно", pl: "Otwarte okno");
    pick(all(), q).into_iter().map(|o| {
        let sub = if o.program.is_empty() { here.to_string() } else { format!("{here} · {}", o.program) };
        quick::row(&o.title, &sub, "\u{E737}", &format!("{ACT}{}", o.window))
    }).collect()
}

pub(crate) unsafe fn go(window: isize) {
    let w = window as HWND;
    unsafe {
        if IsWindow(w) == 0 { return; }
        if IsIconic(w) != 0 { ShowWindowAsync(w, SW_RESTORE); }
        SetForegroundWindow(w);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn open(titles: &[(&str, &str)]) -> Vec<Open> { titles.iter().enumerate().map(|(i, t)| Open { window: i as isize, title: t.0.into(), program: t.1.into() }).collect() }
    fn found(titles: &[(&str, &str)], q: &str) -> Vec<isize> { pick(open(titles), q).iter().map(|o| o.window).collect() }

    #[test]
    fn a_window_is_found_by_its_title_or_its_program() {
        let all = [("Invoice March - Word", "WINWORD"), ("GitHub - Chrome", "chrome"), ("Untitled", "notepad")];
        assert_eq!(found(&all, "invoice"), [0]);
        assert_eq!(found(&all, "march inv"), [0]);
        assert_eq!(found(&all, "NOTE"), [2]);
        assert!(found(&all, "z").is_empty() && found(&all, "").is_empty() && found(&all, "g").is_empty());
    }

    #[test]
    fn the_last_used_leads_among_equals_and_there_are_few() {
        let all = [("a chrome", "chrome"), ("b chrome", "chrome"), ("c", "chrome"), ("d", "chrome"), ("e", "chrome")];
        assert_eq!(found(&all, "chr"), [0, 1, 2, 3]);
    }

    #[test]
    fn the_host_of_store_apps_is_no_name() {
        assert_eq!(program_name(r"C:\Windows\System32\ApplicationFrameHost.exe"), "");
        assert_eq!(program_name(r"C:\Apps\Code.exe"), "Code");
    }
}
