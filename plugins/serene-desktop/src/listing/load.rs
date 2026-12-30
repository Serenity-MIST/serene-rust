//! serene-desktop: the desktop's rows, read and shown.

use super::{folder_path, rows::rows_of};
use crate::*;
#[cfg(test)]
use super::rows::{rows_changed_from, rows_differ};

/// Reads the desktop here and now and shows it. An unreadable folder leaves what is shown.
/// Never call with ST borrowed: the list sends GETDISPINFO back into the window proc.
pub(crate) fn load(dir: PathBuf) {
    let dir = folder_path::normalize(dir);
    let Some(rows) = rows_of(&dir) else { return };
    // before the rows change: anything below may repaint the list and ask for a picture
    wm::LISTING.bump();
    desk_thumbs::reset();
    let (list, n) = ST.with_borrow_mut(|st| {
        st.dir = dir;
        st.rows = rows;
        (st.list, st.rows.len())
    });
    put(list, LVM_DELETEALLITEMS, 0, 0);
    desk::fill(list, n);
    desk::autosort::after_reload(list);
    unsafe { InvalidateRect(list, ptr::null(), 0) }; // one full repaint
}

/// Shows the desktop's rows as they are now.
pub(crate) fn reload() { load(cur_dir()); }

#[cfg(test)]
mod tests {
    use super::*;

    fn row(name: &str, size: u64, time: u64) -> Row { Row { name: name.into(), dir: false, size, time, icon: -1 } }

    #[test]
    fn identical_desktop_rows_do_not_need_a_reload() {
        let old = [row("one.txt", 10, 5), row("two.txt", 10, 6)];
        let shown: Vec<&Row> = old.iter().collect();
        assert!(!rows_differ(&shown, &[row("one.txt", 10, 5), row("two.txt", 10, 6)]));
        assert!(rows_differ(&shown, &[row("one.txt", 10, 5), row("two.txt", 10, 7)]));
        assert!(rows_differ(&shown, &[row("one.txt", 10, 5)]));
        assert!(rows_differ(&shown, &[row("one.txt", 10, 5), row("three.txt", 10, 6)]));
    }

    #[test]
    fn a_changed_size_or_another_folder_is_a_change() {
        let dir = PathBuf::from(r"C:\__rx_test_dir__");
        let old = ST.with_borrow_mut(|st| {
            (std::mem::replace(&mut st.dir, dir.clone()), std::mem::replace(&mut st.rows, vec![row("a.txt", 10, 5)]))
        });
        assert!(!rows_changed_from(&dir, &[row("a.txt", 10, 5)]));
        assert!(rows_changed_from(&dir, &[row("a.txt", 11, 5)]));
        assert!(rows_changed_from(&PathBuf::from(r"C:\__other__"), &[row("a.txt", 10, 5)]));
        ST.with_borrow_mut(|st| { st.dir = old.0; st.rows = old.1; });
    }
}
