//! The one list of recent files: the shortcuts Windows keeps in the user's Recent folder. The desktop, Serene Files and the search
//! read it, and what each of them opens goes into it (`files::add_to_recent`).
use std::{fs, os::windows::fs::MetadataExt, path::{Path, PathBuf}};
use windows::{core::{Interface, PCWSTR}, Win32::{System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance, CoTaskMemFree, IPersistFile, STGM_READ}, UI::Shell::{FOLDERID_Recent, IShellLinkW, KF_FLAG_DEFAULT, SHGetKnownFolderPath, ShellLink}}};
use crate::reg;

/// Windows may show recent items: its privacy switch ("Show recently opened items in Start, Jump Lists and File Explorer"),
/// File Explorer's own "Show recently used files" and the policy against keeping them.
pub fn allowed() -> bool {
    const EXPLORER: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer";
    let policy = |root: &str| reg::get_dword(&format!(r"{root}\Software\Microsoft\Windows\CurrentVersion\Policies\Explorer"), "NoRecentDocsHistory");
    allowed_by(reg::get_dword(&format!(r"{EXPLORER}\Advanced"), "Start_TrackDocs"), reg::get_dword(EXPLORER, "ShowRecent"), [policy("HKCU"), policy("HKLM")])
}

fn allowed_by(track: Option<u32>, show: Option<u32>, no_history: [Option<u32>; 2]) -> bool {
    track != Some(0) && show != Some(0) && no_history.iter().all(|p| p.unwrap_or(0) == 0)
}

/// Where the shortcuts of the Recent folder point and when each was written (a FILETIME, Windows writes it at every opening), newest
/// first. A worker's job, on a thread with COM.
pub fn targets() -> Vec<(PathBuf, u64)> {
    let Some(entries) = folder().and_then(|d| fs::read_dir(d).ok()) else { return vec![] };
    newest_of_each(entries.flatten().filter_map(|e| Some((link_path(&e.path())?, e.metadata().ok()?.last_write_time()))).collect())
}

fn folder() -> Option<PathBuf> {
    unsafe {
        let p = SHGetKnownFolderPath(&FOLDERID_Recent, KF_FLAG_DEFAULT, None).ok()?;
        let s = p.to_string().ok();
        CoTaskMemFree(Some(p.0 as _));
        s.map(PathBuf::from)
    }
}

/// Each file once, by its latest opening; the newest first.
fn newest_of_each(mut found: Vec<(PathBuf, u64)>) -> Vec<(PathBuf, u64)> {
    let mut seen = std::collections::HashSet::new();
    found.sort_by_key(|f| std::cmp::Reverse(f.1));
    found.retain(|(p, _)| seen.insert(p.to_string_lossy().to_lowercase()));
    found
}

/// Where a shortcut points, there or not. No resolve: a dead one must not make anyone wait.
pub fn link_path(lnk: &Path) -> Option<PathBuf> {
    if !lnk.extension().is_some_and(|e| e.eq_ignore_ascii_case("lnk")) { return None; }
    let name: Vec<u16> = lnk.to_string_lossy().encode_utf16().chain([0]).collect();
    unsafe {
        let l: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).ok()?;
        l.cast::<IPersistFile>().ok()?.Load(PCWSTR(name.as_ptr()), STGM_READ).ok()?;
        let mut b = [0u16; 1024];
        l.GetPath(&mut b, std::ptr::null_mut(), 0).ok()?;
        let n = b.iter().position(|&c| c == 0).unwrap_or(b.len());
        (n > 0).then(|| PathBuf::from(String::from_utf16_lossy(&b[..n])))
    }
}

/// `p` is on another computer: asking Windows about it can wait for minutes when that one is offline.
pub fn remote(p: &Path) -> bool {
    let root: PathBuf = p.components().take(2).collect();
    let wide: Vec<u16> = root.to_string_lossy().encode_utf16().chain([0]).collect();
    p.to_string_lossy().starts_with(r"\\") || unsafe { windows_sys::Win32::Storage::FileSystem::GetDriveTypeW(wide.as_ptr()) } == 4 // DRIVE_REMOTE
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_windows_switch_can_turn_recent_files_off() {
        assert!(allowed_by(None, None, [None, None])); // a fresh Windows has none of them
        assert!(allowed_by(Some(1), Some(1), [Some(0), None]));
        assert!(!allowed_by(Some(0), None, [None, None]));
        assert!(!allowed_by(None, Some(0), [None, None]));
        assert!(!allowed_by(None, None, [Some(1), None]));
        assert!(!allowed_by(None, None, [None, Some(1)]));
    }

    #[test]
    fn a_file_comes_once_by_its_latest_opening() {
        let f = |p: &str, t: u64| (PathBuf::from(p), t);
        let got = newest_of_each(vec![f(r"C:\a.txt", 5), f(r"C:\b.txt", 7), f(r"c:\A.TXT", 9)]);
        assert_eq!(got, vec![f(r"c:\A.TXT", 9), f(r"C:\b.txt", 7)]);
    }
}
