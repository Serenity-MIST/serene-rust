//! serene-desktop: the desktop's items as rows: read, sorted, shown and selected.
//! (split out of main.rs; shares its items through `super::*`).

mod folder_path;
mod format;
mod load;
mod rows;
mod select;

use super::*;
pub(crate) use format::{friendly_date, size_text, type_text};
#[cfg(test)]
pub(crate) use format::date_text;
pub(super) use load::{load, reload};
pub(super) use rows::desk_rows_changed;
pub(super) use select::{rename_row, select_row, selected};
pub(super) use serene_common::files::name_key;

/// Sorts by a key made once per item; equal ones keep their order, both ways.
pub(super) fn sort_by<T, K: Ord>(v: &mut [T], asc: bool, key: impl Fn(&T) -> K) {
    if asc { v.sort_by_cached_key(key) } else { v.sort_by_cached_key(|x| std::cmp::Reverse(key(x))) }
}

/// Key of the Type column, as Explorer orders it: the localized type name ("Папка с файлами", "Файл TXT"), then
/// the extension (case-blind, so .txt and .TXT are one type), then the name in Windows' logical order.
pub(super) fn type_key(name: &str, dir: bool) -> (String, String, Vec<u8>) {
    let file = name.rsplit('\\').next().unwrap_or(name);
    let ext = match file.rsplit_once('.') {
        Some((stem, e)) if !stem.is_empty() && !e.is_empty() => e.to_uppercase(),
        _ => String::new(),
    };
    (type_text(name, dir), ext, name_key(file))
}

/// Column of `sort_rows` for the desktop "Sort icons by" menu item: 8 name, 9 date, 10 size, 12 type.
/// 11 ("Arrange icons") has none: it keeps the order the icons have now.
pub(super) fn desk_sort_col(id: i32) -> Option<usize> {
    match id {
        8 => Some(0),
        9 => Some(1),
        10 => Some(3),
        12 => Some(2),
        _ => None,
    }
}

/// Folders first; inside each group by the column (0 name, 1 modified, 2 type, 3 size), ties by name.
pub(crate) fn sort_rows(rows: &mut [Row], col: usize, asc: bool) {
    fn key(r: &Row) -> &str { r.name.rsplit('\\').next().unwrap_or("") }
    // by name first: each later sort keeps the order of the rows that are equal for it
    if col != 2 { sort_by(rows, asc || (1..=3).contains(&col), |r| name_key(key(r))); } // the type key has the name in it
    match col {
        1 => sort_by(rows, asc, |r| r.time),
        2 => sort_by(rows, asc, |r| type_key(&r.name, r.dir)),
        3 => sort_by(rows, asc, |r| if r.size == SIZE_UNKNOWN { 0 } else { r.size }),
        _ => {}
    }
    rows.sort_by_key(|r| !r.dir);
}

/// The file is there = the option is on.
pub(super) fn flip_marker(k: &Path) {
    if k.exists() { let _ = fs::remove_file(k); } else { if let Some(d) = k.parent() { let _ = fs::create_dir_all(d); } let _ = fs::write(k, "1"); }
}

/// Where the desktop keeps its switches (one marker file each).
pub(super) fn settings_dir() -> PathBuf { PathBuf::from(env::var_os("APPDATA").unwrap_or_default()).join("serene-desktop") }

/// "Show the full Windows menu on right-click" (#1425): the marker is absent by default, so the short menu comes first.
pub(super) fn full_menu_marker() -> PathBuf { settings_dir().join("full-menu") }
