//! serene-desktop: what is selected on the desktop.

use crate::*;

/// (list, the desktop folder, full paths of the selected rows). Namespace rows and the home folder are not files to
/// delete, copy or rename, so they are left out.
pub(crate) fn selected() -> (HWND, PathBuf, Vec<PathBuf>) {
    ST.with_borrow(|st| {
        let (mut sel, mut i) = (vec![], -1isize);
        loop {
            i = put(st.list, LVM_GETNEXTITEM, i as usize, LVNI_SELECTED as isize);
            let Some(r) = usize::try_from(i).ok().and_then(|i| st.rows.get(i)) else { break };
            if !is_special_row(&r.name) { sel.push(crate::exact::row_path(&st.dir, &r.name)); }
        }
        (st.list, st.dir.clone(), sel)
    })
}

/// The first selected row.
pub(crate) fn rename_row(list: HWND) -> Option<usize> {
    usize::try_from(put(list, LVM_GETNEXTITEM, usize::MAX, LVNI_SELECTED as isize)).ok()
}

/// Selects the row called `name` alone, and shows it.
pub(crate) fn select_row(name: &str) {
    let (list, i) = ST.with_borrow(|st| (st.list, st.rows.iter().position(|r| r.name.eq_ignore_ascii_case(name))));
    let Some(i) = i else { return };
    let mut it: LVITEMW = unsafe { std::mem::zeroed() };
    it.stateMask = LVIS_SELECTED | LVIS_FOCUSED;
    put(list, LVM_SETITEMSTATE, usize::MAX, &it as *const _ as isize);
    it.state = LVIS_SELECTED | LVIS_FOCUSED;
    put(list, LVM_SETITEMSTATE, i, &it as *const _ as isize);
    put(list, LVM_ENSUREVISIBLE, i, 0);
}
