//! serene-desktop: keyboard shortcuts and list key handling.

use crate::*;

/// Resolves a key press in the file list to a configurable Explorer action.
fn resolve_explorer_shortcut(table: &serene_common::shortcuts::Table, vk: u32, mods: u32) -> Option<serene_common::shortcuts::Action> {
    use serene_common::shortcuts::{ALL, Action, Tool, MOD_CONTROL};
    let is = |a: Action| table[a as usize].matches(mods, vk);
    for a in [
        Action::ExplorerProperties,
        Action::ExplorerRename,
        Action::ExplorerDelete,
        Action::ExplorerCopyPath,
        Action::ExplorerPasteShortcut,
        Action::ExplorerNewFolder,
        Action::ExplorerRefresh,
    ] {
        if is(a) { return Some(a); }
    }
    // Ctrl+N: a new folder (unless an Explorer shortcut overrides Ctrl+N).
    let free = |m: u32, k: u32| !ALL.iter().any(|&a| a.tool() == Tool::Explorer && table[a as usize].matches(m, k));
    if mods == MOD_CONTROL && vk == 0x44 && !table[Action::ExplorerDelete as usize].is_none() && free(MOD_CONTROL, 0x44) {
        return Some(Action::ExplorerDelete);
    }
    if mods == MOD_CONTROL && vk == 0x4E && free(MOD_CONTROL, 0x4E) {
        return Some(Action::ExplorerNewFolder);
    }
    None
}

/// Handles configurable shortcuts and fixed list keys for the file list. Returns true when consumed.
pub(crate) unsafe fn handle_list_key(h: HWND, vk: u32, mods: u32) -> bool {
    use serene_common::shortcuts::{self as sc, Action};
    if sc::is_modifier_vk(vk) {
        return false;
    }
    if vk == 0x1B && jobs::busy() {
        jobs::cancel();
        return true;
    }
    let (list, dir, paths) = selected();
    if let Some(act) = resolve_explorer_shortcut(&sc::snapshot(), vk, mods) {
        match act {
            Action::ExplorerProperties => properties_of(h, &dir, &paths),
            Action::ExplorerRename => { batch_rename::start(h); }
            Action::ExplorerDelete => if !paths.is_empty() {
                delete_in_background(h, &paths);
            }
            Action::ExplorerCopyPath => if !paths.is_empty() {
                let _ = sh::clip_text(h, &path_text(&paths));
            }
            Action::ExplorerPasteShortcut => {
                paste_shortcuts(h, &dir);
                reload();
            }
            Action::ExplorerNewFolder => {
                create_entry(h, &dir, true);
            }
            Action::ExplorerRefresh => reload(),
            _ => return false,
        }
        return true;
    }
    if mods == sc::MOD_SHIFT && vk == 0x2E && !paths.is_empty() {
        delete_permanently(h, &paths);
        return true;
    }
    if mods == (sc::MOD_CONTROL | sc::MOD_SHIFT) {
        if matches!(vk, 0x32..=0x34) {
            set_desktop_scale([125, 100, 75][vk as usize - 0x32]);
            reload();
            return true;
        }
    }
    if mods == sc::MOD_SHIFT && vk == 0x2D {
        paste_here(h, &dir);
        return true;
    }
    if mods == sc::MOD_CONTROL {
        match vk {
            0x2D if !paths.is_empty() => {
                copy_paths(h, &paths, false);
                return true;
            }
            0x43 | 0x58 if !paths.is_empty() => {
                copy_paths(h, &paths, vk == 0x58);
                return true;
            }
            0x41 => {
                let mut all: LVITEMW = unsafe { std::mem::zeroed() };
                (all.stateMask, all.state) = (LVIS_SELECTED, LVIS_SELECTED);
                put(list, LVM_SETITEMSTATE, usize::MAX, &all as *const _ as isize);
                // without a row in focus, as in a folder just opened, the list does not report Enter
                if put(list, LVM_GETNEXTITEM, usize::MAX, LVNI_FOCUSED as isize) < 0 {
                    let mut it: LVITEMW = unsafe { std::mem::zeroed() };
                    (it.stateMask, it.state) = (LVIS_FOCUSED, LVIS_FOCUSED);
                    if let Some(i) = rename_row(list) { put(list, LVM_SETITEMSTATE, i, &it as *const _ as isize); }
                }
                return true;
            }
            0x56 => {
                paste_here(h, &dir);
                return true;
            }
            _ => {}
        }
    }
    false
}

/// The properties of what is selected, else of the desktop folder.
pub(crate) fn properties_of(h: HWND, dir: &PathBuf, paths: &[PathBuf]) {
    if paths.is_empty() { properties(dir) } else { properties_many(h, paths) }
}
