//! serene-desktop: small helpers: wide strings, the list, and the name and icon a row shows.

use super::*;
use std::os::windows::ffi::OsStrExt;
use windows_sys::Win32::Globalization::{CSTR_EQUAL, CompareStringOrdinal};

pub(super) fn w(s: &str) -> Vec<u16> { s.encode_utf16().chain([0]).collect() }

pub(super) fn put(h: HWND, msg: u32, wp: usize, lp: isize) -> isize { unsafe { SendMessageW(h, msg, wp, lp) } }

pub(super) fn wstr(p: *const u16) -> String {
    let mut n = 0;
    while unsafe { *p.add(n) } != 0 { n += 1; }
    String::from_utf16_lossy(unsafe { std::slice::from_raw_parts(p, n) })
}

pub fn cur_dir() -> PathBuf { ST.with_borrow(|st| st.dir.clone()) }

/// Files of these types carry their own icon.
pub(crate) fn own_icon_type(ext: &str) -> bool {
    ext.eq_ignore_ascii_case("exe") || ext.eq_ignore_ascii_case("lnk") || ext.eq_ignore_ascii_case("ico")
        || ext.eq_ignore_ascii_case("url") || ext.eq_ignore_ascii_case("scr")
}

/// The icon of a type of file, or of a plain folder: only the name is looked at.
pub(super) fn general_icon(name: &str, dir: bool) -> i32 {
    let mut fi: SHFILEINFOW = unsafe { std::mem::zeroed() };
    let attr = if dir { 0x10 } else { 0x80 }; // DIRECTORY / NORMAL
    unsafe { SHGetFileInfoW(w(name).as_ptr(), attr, &mut fi, size_of::<SHFILEINFOW>() as u32, SHGFI_SYSICONINDEX | SHGFI_SMALLICON | SHGFI_USEFILEATTRIBUTES) };
    fi.iIcon
}

/// System image-list index. Extension-based (no disk access) except for files that carry their own icon.
pub(super) fn icon_of(p: &PathBuf, dir: bool) -> i32 {
    if is_bin(p) {
        use windows_sys::Win32::UI::Shell::{SHGSI_SYSICONINDEX, SHSTOCKICONINFO, SIID_RECYCLER, SIID_RECYCLERFULL, SHGetStockIconInfo};
        let mut si: SHSTOCKICONINFO = unsafe { std::mem::zeroed() };
        si.cbSize = size_of::<SHSTOCKICONINFO>() as u32;
        // the stock empty / full bin by what follow_bin last saw; not known yet: empty
        let id = if BIN_FULL.load(Relaxed) == 2 { SIID_RECYCLERFULL } else { SIID_RECYCLER };
        unsafe { SHGetStockIconInfo(id, SHGSI_SYSICONINDEX, &mut si) };
        return si.iSysImageIndex;
    }
    if let Some(i) = crate::namespace_icon(p) { return i; } // desktop namespace rows (desk_sys.rs)
    let ext = p.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
    // a folder customized by desktop.ini is marked read-only or system: only those need the disk (#629)
    let custom = dir && {
        let a = unsafe { windows_sys::Win32::Storage::FileSystem::GetFileAttributesW(w(&p.to_string_lossy()).as_ptr()) };
        a != u32::MAX && a & 0x5 != 0 // READONLY | SYSTEM
    };
    let path = p.to_string_lossy();
    if custom || (!dir && own_icon_type(&ext)) {
        let mut fi: SHFILEINFOW = unsafe { std::mem::zeroed() };
        // it fails for what is not on the disk as a file (an entry of a ZIP): the general icon then
        if unsafe { SHGetFileInfoW(w(&path).as_ptr(), 0, &mut fi, size_of::<SHFILEINFOW>() as u32, SHGFI_SYSICONINDEX | SHGFI_SMALLICON) } != 0 { return fi.iIcon; }
    }
    general_icon(&path, dir)
}

fn apply_row_icon(st: &mut State, dir: &std::path::Path, i: usize, name: &str, is_dir: bool, icon: i32) {
    if st.dir != dir { return; }
    if let Some(r) = st.rows.get_mut(i).filter(|r| r.name == name && r.dir == is_dir && r.icon < 0) {
        r.icon = icon;
    }
}

/// Writes a resolved icon index back to row `i` only if the folder and row identity still match (#722).
pub(super) fn store_row_icon(dir: &std::path::Path, i: usize, name: &str, is_dir: bool, icon: i32) {
    ST.with(|c| if let Ok(mut st) = c.try_borrow_mut() {
        apply_row_icon(&mut st, dir, i, name, is_dir, icon);
    });
}

fn row_icon_with(cell: &RefCell<State>, i: usize, resolve: impl FnOnce(&PathBuf, bool) -> i32) -> i32 {
    let snap = cell.try_borrow().ok().and_then(|st| {
        let r = st.rows.get(i)?;
        if r.icon >= 0 { return Some(Err(r.icon)); }
        Some(Ok((st.dir.clone(), r.name.clone(), r.dir)))
    });
    let (dir, name, is_dir) = match snap {
        Some(Ok(v)) => v,
        Some(Err(idx)) => return idx,
        None => return -1,
    };
    let idx = resolve(&dir.join(&name), is_dir);
    if let Ok(mut st) = cell.try_borrow_mut() {
        apply_row_icon(&mut st, &dir, i, &name, is_dir, idx);
    }
    idx
}

/// Returns the cached system icon index for row `i`, resolving it outside `ST`'s borrow so Shell COM re-entrancy cannot panic (#722).
pub(super) fn row_icon(i: usize) -> i32 {
    ST.with(|c| row_icon_with(c, i, icon_of))
}

pub(crate) fn pc_label() -> &'static str { t!("Этот компьютер", "This PC", ar: "هذا الكمبيوتر", ja: "PC", pt: "Este Computador", zh: "此电脑", es: "Este equipo", de: "Dieser PC", fr: "Ce PC", tr: "Bu Bilgisayar", tw: "本機", ko: "내 PC", uk: "Цей ПК", pl: "Ten komputer") }

/// Strips a Windows shortcut extension (`.lnk` / `.url` / `.pif`) when a non-empty stem precedes it.
fn strip_link_ext(name: &str) -> &str {
    let Some(i) = name.len().checked_sub(4).filter(|&i| i > 0 && name.is_char_boundary(i)) else { return name };
    let (stem, ext) = name.split_at(i);
    if !stem.ends_with(['\\', '/']) && [".lnk", ".url", ".pif"].iter().any(|x| ext.eq_ignore_ascii_case(x)) { stem } else { name }
}

/// The text of a row: the file name alone (a row of the public desktop carries its whole path) without a shortcut's
/// extension, as in Explorer; the namespace rows by their localized names.
pub(super) fn shown_name(name: &str) -> String {
    if name == BIN { return t!("Корзина", "Recycle Bin", ar: "سلة المحذوفات", ja: "ごみ箱", pt: "Lixeira", zh: "回收站", es: "Papelera de reciclaje", de: "Papierkorb", fr: "Corbeille", tr: "Geri Dönüşüm Kutusu", tw: "資源回收筒", ko: "휴지통", uk: "Кошик", pl: "Kosz").to_string(); }
    if let Some(n) = crate::display_name(name) { return n; } // the other namespace rows (desk_sys.rs)
    // the file name of a `&str` path is a part of it, so `to_str` cannot fail: one copy, made after the extension is cut
    strip_link_ext(Path::new(name).file_name().and_then(|n| n.to_str()).unwrap_or(name)).to_string()
}

/// Compare paths that have already been normalized at input.
pub(crate) fn same_path(a: &Path, b: &Path) -> bool {
    let (a, b): (Vec<u16>, Vec<u16>) = (a.as_os_str().encode_wide().collect(), b.as_os_str().encode_wide().collect());
    unsafe { CompareStringOrdinal(a.as_ptr(), a.len() as i32, b.as_ptr(), b.len() as i32, 1) == CSTR_EQUAL }
}

#[cfg(test)]
pub(super) fn sample_state(dir: &str, names: &[&str]) -> RefCell<State> {
    RefCell::new(State {
        list: ptr::null_mut(),
        dir: PathBuf::from(dir),
        rows: names.iter().map(|&n| Row { name: n.into(), dir: false, size: 0, time: 0, icon: -1 }).collect(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
use std::os::windows::ffi::OsStrExt;
use windows_sys::Win32::Globalization::{CSTR_EQUAL, CompareStringOrdinal};

    #[test]
    fn row_icon_drops_borrow_before_resolving() {
        let cell = sample_state(r"C:\Desktop", &["app.lnk"]);
        let idx = row_icon_with(&cell, 0, |_, _| {
            // Simulates a Shell COM message pump re-entering the window proc and borrowing ST mutably.
            assert_eq!(cell.borrow_mut().rows.len(), 1);
            42
        });
        assert_eq!(idx, 42);
        assert_eq!(cell.borrow().rows[0].icon, 42);
        // Subsequent lookup hits cache without invoking resolve again.
        assert_eq!(row_icon_with(&cell, 0, |_, _| panic!("must use cached icon")), 42);
    }

    #[test]
    fn row_icon_ignores_stale_write_after_reentrant_reload() {
        let cell = sample_state(r"C:\Desktop", &["old.lnk"]);
        let idx = row_icon_with(&cell, 0, |_, _| {
            cell.borrow_mut().rows[0].name = "new.lnk".into();
            7
        });
        assert_eq!(idx, 7);
        assert_eq!(cell.borrow().rows[0].icon, -1, "renamed/replaced row must not get stale icon");

        let moved = sample_state(r"C:\Desktop", &["app.lnk"]);
        row_icon_with(&moved, 0, |_, _| {
            moved.borrow_mut().dir = PathBuf::from(r"C:\Other");
            9
        });
        assert_eq!(moved.borrow().rows[0].icon, -1, "different folder must not get stale icon");
    }
}
