#![allow(unsafe_op_in_unsafe_fn)]
use super::*;

#[cfg(test)]
mod tests {
    use crate::listing::date_text;
    #[test]
    fn copy_as_path_quotes_each_on_its_own_line() {
        assert_eq!(super::path_text(&[r"C:\a b\x.txt".into(), r"C:\y".into()]), "\"C:\\a b\\x.txt\"\r\n\"C:\\y\"");
    }

    #[test]
    fn start_args_selects_files_and_folders_from_any_explorer_syntax() {
        let parse = |items: &[&str]| {
            let (p, select) = crate::startup::parse_start_path(items.iter().map(|s| s.to_string()));
            (p.to_string_lossy().into_owned(), select)
        };
        let file = |p: &str| (p.to_string(), true);
        let folder = |p: &str| (p.to_string(), false);
        assert_eq!(parse(&["/select,C:\\Users\\Alice\\file.txt"]), file("C:\\Users\\Alice\\file.txt"));
        assert_eq!(parse(&["/select", "C:\\Users\\Alice\\My Folder"]), file("C:\\Users\\Alice\\My Folder"));
        assert_eq!(parse(&["/n", "/select,\"D:\\Media\\clip.mp4\""]), file("D:\\Media\\clip.mp4"));
        assert_eq!(parse(&["/e,/select,D:\\Projects\\Serene\\"]), file("D:\\Projects\\Serene"));
        assert_eq!(parse(&["--new-window", "D:\\Folder\\"]), folder("D:\\Folder"));
        assert_eq!(parse(&["C:\\"]), folder("C:\\"));
        assert_eq!(parse(&["D:"]), folder("D:\\"));
        assert_eq!(parse(&[]), folder(""));
    }

    #[test]
    fn desktop_grid_reaches_the_bottom_row() {
        let cy = super::desktop_row_spacing(1038, 82);
        assert_eq!(cy, 79);
        assert_eq!(1038 / cy, 13);
        assert_eq!(super::desktop_row_spacing(120, 96), 96); // do not squeeze short views excessively
    }

    #[test]
    fn ctrl_wheel_steps_through_the_desktop_sizes() {
        use super::desktop_size_step as step;
        assert_eq!(step(100, true), 125);
        assert_eq!(step(125, true), 125); // stays at the ends
        assert_eq!(step(85, false), 75);
        assert_eq!(step(75, false), 75);
        assert_eq!(step(42, true), 125); // an unknown size counts as 100
    }

    #[test]
    fn a_wheel_step_needs_a_whole_notch() {
        use super::wheel_steps as steps;
        assert_eq!(steps(0, 120), (1, 0));
        assert_eq!(steps(0, -240), (-2, 0));
        assert_eq!(steps(0, 40), (0, 40)); // touchpad: a third of a notch
        assert_eq!(steps(80, 40), (1, 0));
        assert_eq!(steps(80, -40), (0, -40)); // the other way starts again
    }

    #[test]
    fn desktop_icons_render_in_a_custom_size_list() {
        unsafe {
            let _ = super::InitCommonControlsEx(&super::INITCOMMONCONTROLSEX {
                dwSize: std::mem::size_of::<super::INITCOMMONCONTROLSEX>() as u32,
                dwICC: super::ICC_LISTVIEW_CLASSES,
            });
            let list = super::ImageList_Create(27, 27, super::ILC_COLOR32 | super::ILC_MASK, 1, 1);
            assert_ne!(list, 0);
            super::DESK_IL.set(list as isize);
            let index = super::desktop_icon(0);
            assert!(index >= 0);
            let icon = super::ImageList_GetIcon(list, index, super::ILD_NORMAL);
            assert!(!icon.is_null());
            super::DestroyIcon(icon);
            super::ImageList_Destroy(list);
            super::DESK_IL.set(0);
        }
    }

    #[test]
    fn desktop_follows_the_bars_current_edge() {
        use serene_common::style::Side;
        let top = super::RECT { left: 0, top: 0, right: 1920, bottom: 34 };
        let top_hidden = super::RECT { left: 0, top: -34, right: 1920, bottom: 0 };
        let bottom = super::RECT { left: 0, top: 1046, right: 1920, bottom: 1080 };
        let bottom_hidden = super::RECT { left: 0, top: 1080, right: 1920, bottom: 1114 };
        assert_eq!(super::bar_strips(Side::Top, false, top, 1080), (34, 0));
        assert_eq!(super::bar_strips(Side::Top, false, top_hidden, 1080), (34, 0));
        assert_eq!(super::bar_strips(Side::Bottom, false, bottom, 1080), (0, 34));
        assert_eq!(super::bar_strips(Side::Bottom, false, bottom_hidden, 1080), (0, 34));
        assert_eq!(super::bar_strips(Side::Top, false, top, 1080), (34, 0));
        assert_eq!(super::bar_strips(Side::Bottom, false, bottom, 1080), (0, 34));
        assert_eq!(super::bar_strips(Side::Top, true, top, 1080), (0, 0));

        // Side bar strips (visible, mid-slide, fullscreen-slid-off, autohide, and secondary monitors).
        let left = super::RECT { left: 0, top: 0, right: 90, bottom: 2160 };
        let left_mid = super::RECT { left: -45, top: 0, right: 45, bottom: 2160 };
        let left_hidden = super::RECT { left: -90, top: 0, right: 0, bottom: 2160 };
        let right = super::RECT { left: 5030, top: 0, right: 5120, bottom: 2160 };
        let right_hidden = super::RECT { left: 5120, top: 0, right: 5210, bottom: 2160 };
        let sec_right = super::RECT { left: 5120, top: 0, right: 5210, bottom: 2160 };
        let sec_left = super::RECT { left: -1920, top: 0, right: -1830, bottom: 1080 };
        assert_eq!(super::bar_side_strips(Side::Left, false, left, (5120, 2160)), (90, 0));
        assert_eq!(super::bar_side_strips(Side::Left, false, left_mid, (5120, 2160)), (90, 0));
        assert_eq!(super::bar_side_strips(Side::Left, false, left_hidden, (5120, 2160)), (90, 0));
        assert_eq!(super::bar_side_strips(Side::Right, false, right, (5120, 2160)), (0, 90));
        assert_eq!(super::bar_side_strips(Side::Right, false, right_hidden, (5120, 2160)), (0, 90));
        assert_eq!(super::bar_side_strips(Side::Left, true, left, (5120, 2160)), (0, 0));
        assert_eq!(super::bar_side_strips(Side::Left, false, sec_right, (5120, 2160)), (0, 0));
        assert_eq!(super::bar_side_strips(Side::Left, false, sec_left, (5120, 2160)), (0, 0));

        // A narrower monitor stacked above or below overlaps the primary's x range (#3630).
        let above = super::RECT { left: 440, top: -1080, right: 500, bottom: 0 };
        let below = super::RECT { left: 2940, top: 1440, right: 3000, bottom: 2520 };
        assert_eq!(super::bar_side_strips(Side::Left, false, above, (3440, 1440)), (0, 0));
        assert_eq!(super::bar_side_strips(Side::Right, false, below, (3440, 1440)), (0, 0));
    }

    /// By hand (needs the real shell): `cargo test -p serene-desktop shell_menu_dump -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn shell_menu_dump() {
        sh::init();
        let f = std::env::temp_dir().join("rx-menu-dump.txt");
        std::fs::write(&f, "x").unwrap();
        let menu = sh::menu_dump(std::slice::from_ref(&f));
        let _ = std::fs::remove_file(f);
        println!("{}", menu.join("
"));
        assert!(menu.iter().any(|l| l.contains("Se&nd to") || l.contains("Send to") || l.contains("&Delete") || l.contains("Delete")), "the menu is there");
    }

    use super::*;

    fn r(name: &str, dir: bool, size: u64, time: u64) -> Row { Row { name: name.into(), dir, size, time, icon: -1 } }
    fn names(v: &[Row]) -> Vec<&str> { v.iter().map(|r| r.name.as_str()).collect() }

    /// A folder name full of what cmd and PowerShell treat as code: both consoles must land in it and run nothing else.
    #[test]
    fn admin_consoles_take_any_folder_name_literally() {
        use std::os::windows::process::CommandExt;
        assert_eq!(ps_cd("a’b'c"), "Set-Location -LiteralPath 'a’’b''c'"); // the console output below is ASCII only
        // the long form: CI's temp folder is a short name (RUNNER~1), which PowerShell prints expanded
        let tmp = fs::canonicalize(env::temp_dir()).unwrap().to_string_lossy().trim_start_matches(r"\\?\").to_string();
        let d = PathBuf::from(tmp).join(format!("rx {} a&b'c;d%PATH%e (f)^g!h$i`j", std::process::id()));
        fs::create_dir_all(&d).unwrap();
        let sys = PathBuf::from(env::var_os("SystemRoot").unwrap()).join("System32");
        let ds = d.to_string_lossy().into_owned();
        let out = std::process::Command::new(sys.join("cmd.exe")).creation_flags(0x0800_0000).raw_arg(format!("{} && cd", cmd_args(&ds))).stdin(std::process::Stdio::null()).output().unwrap();
        assert_eq!(String::from_utf8_lossy(&out.stdout).lines().find(|l| !l.trim().is_empty()).map(str::trim), Some(ds.as_str()));
        let out = std::process::Command::new(sys.join(r"WindowsPowerShell\v1.0\powershell.exe")).creation_flags(0x0800_0000)
            .raw_arg(format!("-NoProfile -Command \"{}; (Get-Location).Path\"", ps_cd(&ds)))
            .stdin(std::process::Stdio::null()).output().unwrap();
        let _ = fs::remove_dir(&d);
        assert_eq!(String::from_utf8_lossy(&out.stdout).trim(), ds);
        assert!(!console_dir(Path::new(r"Portable devices\Phone")) && !console_dir(&d.join(super::BIN)));
    }

    /// serene-session starts us with NUL as standard input: a console opened from here must not get it, or it closes at once (#1890).
    #[test]
    fn consoles_stay_open_when_our_own_input_is_nul() {
        use std::os::windows::io::AsRawHandle;
        use windows_sys::Win32::System::{Console::{GetStdHandle, STD_INPUT_HANDLE, SetStdHandle}, Threading::{TerminateProcess, WaitForSingleObject}};
        let sys = PathBuf::from(env::var_os("SystemRoot").unwrap()).join("System32");
        let nul = fs::File::open("NUL").unwrap();
        let old = unsafe { GetStdHandle(STD_INPUT_HANDLE) };
        unsafe { SetStdHandle(STD_INPUT_HANDLE, nul.as_raw_handle() as _) };
        let started = spawn_console(&sys.join("cmd.exe"), "", &env::temp_dir(), SW_HIDE);
        unsafe { SetStdHandle(STD_INPUT_HANDLE, old) };
        let p = started.unwrap();
        let waited = unsafe { WaitForSingleObject(p.as_raw_handle() as _, 2000) };
        unsafe { TerminateProcess(p.as_raw_handle() as _, 0) };
        assert_eq!(waited, WAIT_TIMEOUT, "cmd closed by itself");
        assert!(spawn_console(&sys.join("no such console.exe"), "", &env::temp_dir(), SW_HIDE).is_err());
    }

    #[test]
    fn copy_as_path_quotes_every_selection_and_joins_with_crlf() {
        assert_eq!(path_text(&[]), "");
        assert_eq!(path_text(&[PathBuf::from(r"C:\Users\me\note.txt")]), r#""C:\Users\me\note.txt""#);
        assert_eq!(
            path_text(&[
                PathBuf::from(r"C:\Program Files\Serene\serenebar.exe"),
                PathBuf::from(r"D:\日本語\doc 1.pdf"),
            ]),
            "\"C:\\Program Files\\Serene\\serenebar.exe\"\r\n\"D:\\日本語\\doc 1.pdf\"",
        );
    }

    #[test]
    fn the_desktop_shows_names_without_paths_and_shortcut_extensions() {
        assert_eq!(shown_name(r"C:\Users\Public\Desktop\Steam.lnk"), "Steam");
        assert_eq!(shown_name("Notes.txt"), "Notes.txt");
        assert_eq!(shown_name(super::BIN), "Корзина");
        assert_eq!(shown_name(r"C:\x\Game.URL"), "Game");
    }

    #[test]
    fn folders_first_then_by_the_chosen_column() {
        let mut v = vec![r("b.txt", false, 5, 1), r("A", true, 0, 2), r("a.txt", false, 9, 3)];
        sort_rows(&mut v, 0, true);
        assert_eq!(names(&v), ["A", "a.txt", "b.txt"]);
        sort_rows(&mut v, 3, false); // biggest first, the folder still on top
        assert_eq!(names(&v), ["A", "a.txt", "b.txt"]);
        sort_rows(&mut v, 1, true); // oldest first
        assert_eq!(names(&v), ["A", "b.txt", "a.txt"]);
    }

    #[test]
    fn type_key_orders_by_kind_extension_and_name() {
        let kind = |n: &str, d: bool| { let (t, e, _) = type_key(n, d); (t, e) };
        assert_eq!(kind(r"C:\d\b.tar.gz", false), ("Файл GZ".into(), "GZ".into()));
        assert_eq!(kind("notes.TXT", false), ("Файл TXT".into(), "TXT".into()));
        assert_eq!(kind(".gitignore", false), ("Файл".into(), String::new()));
        assert_eq!(kind("Makefile", false), ("Файл".into(), String::new()));
        assert_eq!(kind("folder", true), ("Папка с файлами".into(), String::new()));
        assert!(type_key("a.png", false) < type_key("b.txt", false), "the type and its extension come before the name");
        assert!(type_key("a.txt", false) < type_key("b.txt", false), "same type: the name decides");
        assert!(type_key("file 2.txt", false) < type_key("file 10.txt", false), "names in Windows' logical order");
    }

    #[test]
    fn type_sort_groups_files_by_type_then_name() {
        let mut v = vec![
            r("z.txt", false, 0, 0), r("a.TXT", false, 0, 0), r("b.png", false, 0, 0),
            r("Makefile", false, 0, 0), r("c.txt", false, 0, 0), r("Docs", true, 0, 0),
        ];
        sort_rows(&mut v, 2, true);
        // folders first; plain files ("Файл") before typed ones; then by extension, same type by name
        assert_eq!(names(&v), ["Docs", "Makefile", "b.png", "a.TXT", "c.txt", "z.txt"]);
        sort_rows(&mut v, 2, false);
        assert_eq!(names(&v), ["Docs", "z.txt", "c.txt", "a.TXT", "b.png", "Makefile"]);
    }

    #[test]
    fn desktop_sort_menu_maps_every_item_to_its_column() {
        assert_eq!(desk_sort_col(8), Some(0)); // name
        assert_eq!(desk_sort_col(9), Some(1)); // date
        assert_eq!(desk_sort_col(10), Some(3)); // size
        assert_eq!(desk_sort_col(12), Some(2)); // type
        assert_eq!(desk_sort_col(11), None); // arrange icons: keeps the current order
        assert_eq!(desk_sort_col(20), None); // the folder menu's own sort ids
    }

    #[test]
    fn search_hit_paths_sort_by_file_name() {
        let mut v = vec![r("C:\\z\\b.txt", false, 1, 1), r("D:\\a\\a.txt", false, 1, 1)];
        sort_rows(&mut v, 0, true);
        assert_eq!(names(&v), ["D:\\a\\a.txt", "C:\\z\\b.txt"]);
    }

    #[test]
    fn numbers_in_names_sort_by_value_like_explorer() {
        let mut v: Vec<Row> = ["10", "2", "1", "100", "11", "01", "1-10", "1-2", "a10", "a2", "a1", "b", "A", "img10", "img2", "file 10", "file 2", "x.txt", "x (1).txt"].iter().map(|n| r(n, false, 0, 0)).collect();
        sort_rows(&mut v, 0, true);
        assert_eq!(names(&v), ["01", "1", "1-2", "1-10", "2", "10", "11", "100", "A", "a1", "a2", "a10", "b", "file 2", "file 10", "img2", "img10", "x (1).txt", "x.txt"]);
        sort_rows(&mut v, 0, false); // newest first: the same order reversed
        assert_eq!(names(&v), ["x.txt", "x (1).txt", "img10", "img2", "file 10", "file 2", "b", "a10", "a2", "a1", "A", "100", "11", "10", "2", "1-10", "1-2", "1", "01"]);
    }

    /// `StrCmpLogicalW` answers in a circle for these ("11" < "²" < "9" < "11"): the order depended on where the rows started, or the sort panicked.
    #[test]
    fn names_with_superscript_digits_have_one_order() {
        let all: Vec<String> = (0..40).flat_map(|i| [format!("{i}.txt"), format!("{i} m².txt"), format!("²{i}.txt"), format!("{i}²{}.txt", 40 - i)]).collect();
        let sorted = |by: usize| {
            let mut v: Vec<Row> = (0..all.len()).map(|i| r(&all[(i * by + by) % all.len()], false, 0, 0)).collect();
            sort_rows(&mut v, 0, true);
            v.into_iter().map(|r| r.name).collect::<Vec<_>>()
        };
        let one = sorted(1);
        assert_eq!(one.len(), 160);
        for by in [3, 7, 11, 13, 17, 19, 23, 159] { assert_eq!(sorted(by), one); } // none shares a factor with 160: every name once
        let mut v: Vec<Row> = ["zoo", "\u{e9}t\u{e9} 10", "eta", "\u{e9}t\u{e9} 2", ""].iter().map(|n| r(n, false, 0, 0)).collect();
        sort_rows(&mut v, 0, true);
        assert_eq!(names(&v), ["", "eta", "\u{e9}t\u{e9} 2", "\u{e9}t\u{e9} 10", "zoo"]);
        let (a, b) = ("a".repeat(5000) + "2", "a".repeat(5000) + "10"); // longer than the first buffer
        assert!(name_key(&a) < name_key(&b) && !name_key(&a).is_empty());
    }

    #[test]
    fn type_and_size_read_like_explorers() {
        // the tests run in Russian (lang!() in a test build), like Explorer's own Type column
        assert_eq!(type_text("x", true), "Папка с файлами");
        assert_eq!(type_text("a.txt", false), "Файл TXT");
        assert_eq!(type_text("C:\\d\\b.tar.gz", false), "Файл GZ");
        assert_eq!(type_text(".gitignore", false), "Файл"); // a dot file has no extension
        assert_eq!(type_text("Makefile", false), "Файл");
        assert_eq!(size_text(1), "1 KB");
        assert_eq!(size_text(2048), "2 KB");
        assert_eq!(size_text(5 << 20), "5.0 MB");
        assert_eq!(size_text(3 << 30), "3.00 GB");
        assert_eq!(size_text(1023 << 30), "1023.00 GB");
        assert_eq!(size_text(7 << 38), "1.75 TB");
    }

    #[test]
    fn dates_are_formatted_and_zero_is_blank() {
        assert_eq!(date_text(0), "");
        let t = date_text(132_000_000_000_000_000); // some day in 2019, local time zone
        assert!(t.len() == 16 && t.starts_with("20"), "{t}");
    }

}

#[cfg(test)]
mod search_tests {

}

#[cfg(test)]
mod folder_change_tests {
}
