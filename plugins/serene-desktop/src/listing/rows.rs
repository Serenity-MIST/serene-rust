//! serene-desktop: the desktop's rows: its own items, the public desktop's and the pinned system rows.

use super::sort_rows;
use crate::*;

/// Rows of the desktop folder `dir`, folders first, with the public desktop (absolute names) merged in. None = unreadable.
pub(crate) fn rows_of(dir: &Path) -> Option<Vec<Row>> {
    let mut dirs = vec![dir.to_path_buf()];
    dirs.extend(sh::desktop_dirs().into_iter().skip(1));
    let mut rows = vec![];
    for (n, d) in dirs.iter().enumerate() {
        let rd = match exact::read_dir(d) {
            Ok(rd) => rd,
            Err(_) if n == 0 => return None,
            Err(_) => continue,
        };
        for e in rd.flatten() {
            let m = e.metadata().ok();
            // a link's own marks count, not its target's: "Documents and Settings" is hidden, Users is not
            if m.as_ref().is_some_and(|m| m.file_attributes() & 2 != 0) { continue; } // FILE_ATTRIBUTE_HIDDEN
            let m = if m.as_ref().is_none_or(|m| m.is_symlink() || (m.file_attributes() & 0x400 != 0)) {
                fs::metadata(e.path()).ok().or(m)
            } else {
                m
            };
            let name = if n == 0 { exact::show_name(&e.file_name()) } else { exact::show_name(e.path().as_os_str()) };
            rows.push(row(name, m.as_ref()));
        }
    }
    let fenced = fences::fenced_names(); rows.retain(|r| !fenced.contains(&r.name) && !Path::new(&r.name).file_name().is_some_and(|n| fenced.contains(&*n.to_string_lossy()))); // a fence hides the names it holds (public-desktop rows carry their full path)
    sort_rows(&mut rows, SORT_COL.load(Relaxed), SORT_ASC.load(Relaxed));
    // The desktop's system rows (user folder, This PC, Network, Recycle Bin, Control Panel) are pinned on top in a
    // fixed order, separate from the desktop's own rows; desk_sys gathers them from Windows' desktop-icon settings.
    rows.splice(0..0, special_desktop_rows());
    Some(rows)
}

fn row_eq(a: &Row, b: &Row) -> bool { a.name == b.name && a.dir == b.dir && a.size == b.size && a.time == b.time }

pub(super) fn rows_differ(shown: &[&Row], fresh: &[Row]) -> bool {
    shown.len() != fresh.len() || shown.iter().zip(fresh).any(|(a, b)| !row_eq(a, b))
}

pub(super) fn rows_changed_from(dir: &Path, fresh: &[Row]) -> bool {
    ST.with_borrow(|st| st.dir != *dir || rows_differ(&st.rows.iter().collect::<Vec<_>>(), fresh))
}

/// True when the desktop listing differs from what is on screen. Folder notifications that change no visible item (for
/// example synced temporary files under Parallels Desktop) must not redraw the desktop in a loop (#1064).
pub(crate) fn desk_rows_changed() -> bool {
    let dir = cur_dir();
    let Some(fresh) = rows_of(&dir) else { return true };
    rows_changed_from(&dir, &fresh)
}
