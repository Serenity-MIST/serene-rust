//! Sleeps until something changes in a folder: Windows says so, nothing is looked at meanwhile.
use std::{path::Path, time::{Duration, Instant}};
use windows_sys::Win32::Foundation::{HANDLE, INVALID_HANDLE_VALUE, WAIT_OBJECT_0};
use windows_sys::Win32::Storage::FileSystem::{FILE_NOTIFY_CHANGE_FILE_NAME, FILE_NOTIFY_CHANGE_LAST_WRITE, FindCloseChangeNotification, FindFirstChangeNotificationW, FindNextChangeNotification};
use windows_sys::Win32::System::Threading::WaitForMultipleObjects;

pub struct Folders(Vec<HANDLE>);

impl Folders {
    /// Folders that are not there are left out.
    pub fn new<P: AsRef<Path>>(folders: impl IntoIterator<Item = P>) -> Self {
        use std::os::windows::ffi::OsStrExt;
        Self(folders.into_iter().filter_map(|f| {
            let name: Vec<u16> = f.as_ref().as_os_str().encode_wide().chain([0]).collect();
            let h = unsafe { FindFirstChangeNotificationW(name.as_ptr(), 0, FILE_NOTIFY_CHANGE_FILE_NAME | FILE_NOTIFY_CHANGE_LAST_WRITE) };
            (h != INVALID_HANDLE_VALUE && !h.is_null()).then_some(h)
        }).collect())
    }

    /// True once a file was made, changed, renamed or deleted in one of them, since the last call too; false after `most`.
    pub fn wait(&mut self, most: Duration) -> bool {
        let ms = most.as_millis().min(u32::MAX as u128 - 1) as u32;
        if self.0.is_empty() { std::thread::sleep(most); return false; }
        let from = Instant::now();
        let n = unsafe { WaitForMultipleObjects(self.0.len() as u32, self.0.as_ptr(), 0, ms) }.wrapping_sub(WAIT_OBJECT_0) as usize;
        let Some(&h) = self.0.get(n) else {
            std::thread::sleep(most.saturating_sub(from.elapsed())); // a wait that failed must not turn into a loop
            return false;
        };
        if unsafe { FindNextChangeNotification(h) } == 0 { unsafe { FindCloseChangeNotification(self.0.remove(n)) }; } // the folder went
        true
    }
}

impl Drop for Folders {
    fn drop(&mut self) { for &h in &self.0 { unsafe { FindCloseChangeNotification(h) }; } }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_file_ends_the_wait_and_nothing_else_does() {
        let d = std::env::temp_dir().join(format!("serene-changes-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let mut w = Folders::new([d.clone(), d.join("not there")]);
        assert!(!w.wait(Duration::from_millis(50)));
        std::fs::write(d.join("a.txt"), "1").unwrap();
        assert!(w.wait(Duration::from_secs(5)));
        drop(w);
        std::fs::remove_dir_all(&d).unwrap();
        assert!(!Folders::new([d]).wait(Duration::from_millis(20)));
    }
}
