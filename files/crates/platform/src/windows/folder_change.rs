// Copyright (C) 2026 Koimsurai
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under section 7 of the license: see NOTICE.

//! Hears that a file in one folder changed: the thread sleeps until Windows says so, no timer.

use std::path::Path;

use arke_core::wide;
use windows::Win32::Foundation::{HANDLE, WAIT_OBJECT_0};
use windows::Win32::Storage::FileSystem::{
    FILE_NOTIFY_CHANGE_FILE_NAME, FILE_NOTIFY_CHANGE_LAST_WRITE, FindCloseChangeNotification,
    FindFirstChangeNotificationW, FindNextChangeNotification,
};
use windows::Win32::System::Threading::{INFINITE, WaitForSingleObject};
use windows::core::PCWSTR;

/// The request for notices, closed when dropped.
struct Notice(HANDLE);

impl Drop for Notice {
    fn drop(&mut self) {
        // SAFETY: the handle came from FindFirstChangeNotificationW and is closed only here.
        let _ = unsafe { FindCloseChangeNotification(self.0) };
    }
}

/// Calls `changed` at the start and after each change of a file directly in `folder`, until it answers
/// `false` or the folder is gone. Blocks: for a thread of its own.
pub fn watch(folder: &Path, mut changed: impl FnMut() -> bool) {
    let path = wide(folder);
    let what = FILE_NOTIFY_CHANGE_FILE_NAME | FILE_NOTIFY_CHANGE_LAST_WRITE;
    // SAFETY: the path is NUL-terminated and outlives the call.
    let Ok(handle) = (unsafe { FindFirstChangeNotificationW(PCWSTR(path.as_ptr()), false, what) })
    else {
        return;
    };
    let notice = Notice(handle);
    while changed() {
        // SAFETY: the handle is open as long as `notice`.
        let woke = unsafe { WaitForSingleObject(notice.0, INFINITE) };
        // Asked again before the file is read, so a change after that read is heard too.
        // SAFETY: as above.
        if woke != WAIT_OBJECT_0 || unsafe { FindNextChangeNotification(notice.0) }.is_err() {
            return;
        }
    }
}
