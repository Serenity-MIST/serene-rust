//! serene-desktop: WM_NOTIFY dispatch and list context menus.

use super::{EDITING, RETRY, utf16_prefix_len};
use crate::*;

pub(crate) unsafe fn on_notify(h: HWND, lp: LPARAM) -> LRESULT {
        let nm = &*(lp as *const NMHDR);
        let list = ST.with_borrow(|st| st.list);
        match nm.code {
            LVN_ITEMCHANGED | LVN_ODSTATECHANGED => desk_alpha::request_render(list),
            LVN_GETDISPINFOW if nm.hwndFrom == list => {
                let it = &mut (*(lp as *mut NMLVDISPINFOW)).item;
                // a request that arrives while ST is borrowed is skipped; the icon is read outside the borrow (#722)
                let row = ST.with(|c| {
                    let st = c.try_borrow().ok()?;
                    let r = st.rows.get(usize::try_from(it.iItem).ok()?)?;
                    Some((st.dir.clone(), r.clone()))
                });
                let Some((dir, r)) = row else { return 0 };
                if it.mask & LVIF_TEXT != 0 && it.cchTextMax > 0 {
                    let s = shown_name(&r.name);
                    let u: Vec<u16> = s.encode_utf16().take(utf16_prefix_len(&s, it.cchTextMax as usize - 1)).collect();
                    ptr::copy_nonoverlapping(u.as_ptr(), it.pszText, u.len());
                    *it.pszText.add(u.len()) = 0;
                }
                if it.mask & LVIF_STATE != 0 && it.stateMask & LVIS_CUT != 0 && clipcue::state(&exact::row_path(&dir, &r.name)) == clipcue::CUT { it.state |= LVIS_CUT; }
                if it.mask & LVIF_IMAGE != 0 {
                    let mut icon = r.icon;
                    if icon < 0 {
                        let ready;
                        (icon, ready) = own_icons::one(dir.join(&r.name), r.dir);
                        if ready { store_row_icon(&dir, it.iItem as usize, &r.name, r.dir, icon); }
                    }
                    it.iImage = desktop_icon(icon);
                }
            }
            LVN_ITEMACTIVATE => {
                let a = &*(lp as *const NMITEMACTIVATE);
                open_row(h, a.iItem, a.uKeyFlags);
            }
            LVN_BEGINDRAG => {
                let (_, _, paths) = selected();
                if drag_taken_by_job(h, &paths) { return 0; }
                let paths = match real_paths(&paths) { Ok(p) => p, Err(e) => { warn(h, &e); return 0; } }; // out of a zip: real files first
                drag_log(&format!("BEGINDRAG selected={}", paths.len()));
                let p = (*(lp as *const NMLISTVIEW)).ptAction;
                desk::drag_start((p.x, p.y));
                if paths.is_empty() { desk::drag_icon(h, list); return 0; } // only the Recycle Bin: no file for OLE (#261)
                desk::drag_preview_begin(list);
                // the desktop marks the place itself; at the pointer hang the icons, no bigger than they are there
                let r = sh::drag(h, sh::Floating::Icons(desk::picture()), &paths);
                drag_log(&format!("drag finished: {r:?}"));
                desk::forget_if_cancelled();
                // dropped on the desktop itself: the icons were moved (or went into a folder icon), no reload needed
                let handled = desk::drag_end(h, list);
                drag_log(&format!("moved on the desktop: {handled}"));
                if !handled { reload(); }
            }
            LVN_BEGINLABELEDITW => {
                EDITING.take();
                let idx = usize::try_from((*(lp as *const NMLVDISPINFOW)).item.iItem).ok();
                let row = idx.and_then(|i| ST.with_borrow(|st| st.rows.get(i).map(|r| (r.dir, r.name.clone()))));
                if row.as_ref().is_some_and(|(_, name)| is_special_row(name)) { return 1; } // a namespace row or the home folder cannot be renamed
                let orig = row.as_ref().map(|r| r.1.clone());
                EDITING.set(orig.clone().map(|name| (cur_dir(), name)));
                let e = SendMessageW(list, LVM_GETEDITCONTROL, 0, 0) as HWND;
                if e != 0 as HWND {
                    LABEL_OLD.store(SetWindowLongPtrW(e, GWLP_WNDPROC, label_proc as *const () as isize), std::sync::atomic::Ordering::Relaxed);
                    if let (Some(i), Some((is_dir, name))) = (idx, row) {
                        desk_alpha::begin_rename(list, e, i, is_dir, &name);
                    }
                    if let Some((at, for_name, typed)) = RETRY.with_borrow_mut(|r| r.take()) {
                        if idx == Some(at) && orig.as_deref() == Some(for_name.as_str()) {
                            // a refused rename reopening (#683): the typed text back in, selected to fix; posted so it lands after begin_rename's own label and selection
                            let _ = wm::LABEL_FULL.post(e as isize, (w(&typed), usize::MAX)); // usize::MAX: select it all
                        }
                    }
                }
                desk_alpha::request_render(list);
            }
            LVN_ENDLABELEDITW => {
                ui::end_rename();
                let it = &(*(lp as *const NMLVDISPINFOW)).item;
                // the rows may have shifted under the name box (a reload): go by the name it opened on, never by the index
                let row = EDITING.take().and_then(|(dir, old)| ST.with_borrow(|st| {
                    if st.dir != dir { return None; }
                    let i = st.rows.iter().position(|r| r.name == old)?;
                    Some((i, dir, old))
                }));
                if !it.pszText.is_null() {
                    let new = wstr(it.pszText);
                    if !new.is_empty() && ui::has_invalid_name_chars(&new) {
                        // refused (#683): returning FALSE ends this editor, so retry_rename reopens it on the typed text with an explanation; separators alone would also move the item
                        if let Some((i, _, orig)) = row {
                            RETRY.with_borrow_mut(|r| *r = Some((i, orig, new)));
                            PostMessageW(h, WM_RETRY, 0, 0);
                        }
                    } else if !new.is_empty() {
                        if let Some((_, dir, old)) = row {
                            let from = exact::row_path(&dir, &old);
                            let new = ui::keep_link_ext(&from, new);
                            let old_file = from.file_name().map(exact::show_name).unwrap_or_default();
                            if new != old_file {
                                RENAMING.store(true, Relaxed);
                                let (outcome, name) = desk::rename_file(h, &from, &new);
                                RENAMING.store(false, Relaxed);
                                match outcome {
                                    sh::Outcome::Done => {
                                        record_rename(&from, name.as_deref());
                                        PostMessageW(h, WM_APP, 0, 0); // the desktop maps its saved cells by name: reload
                                    }
                                    sh::Outcome::Failed(e) if exact::beyond_shell(&from) => warn(h, &e),
                                    _ => {} // shell reports failures itself; cancelled does nothing
                                }
                            }
                        }
                    }
                }
                desk_alpha::request_render(list);
            }
            _ => {}
        }
        0
}

/// The focused selected row and the screen point under its name; -1 and the list's corner when nothing is selected.
pub(crate) unsafe fn under_selected(list: HWND) -> (isize, POINT) {
    use windows_sys::Win32::Graphics::Gdi::ClientToScreen;
    let i = put(list, LVM_GETNEXTITEM, usize::MAX, (LVNI_FOCUSED | LVNI_SELECTED) as isize);
    let mut r = RECT { left: LVIR_LABEL as i32, ..std::mem::zeroed() };
    let mut at = if i >= 0 && put(list, LVM_GETITEMRECT, i as usize, &mut r as *mut _ as isize) != 0 { POINT { x: r.left, y: r.bottom } } else { POINT { x: ui::sc(8), y: ui::sc(8) } };
    ClientToScreen(list, &mut at);
    (i, at)
}
