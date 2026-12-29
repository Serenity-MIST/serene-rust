//! One reading of the Apps folder for every part: Start, the search and "Open with" need the same list, and asking the shell for it
//! takes a good part of a second. Who reads it leaves it in a file with a stamp of what it depends on; while the stamp is the same the
//! others take the file.
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Path, PathBuf};
use std::time::{Duration, UNIX_EPOCH};

const FILE: &str = r"Serene\apps.txt";
const PACKAGES: &str = r"Software\Classes\Local Settings\Software\Microsoft\Windows\CurrentVersion\AppModel\Repository\Packages";
/// What the stamp does not show is noticed after this long.
const OLD: Duration = Duration::from_secs(24 * 3600);

fn file() -> Option<PathBuf> { Some(PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join(FILE)) }

/// The shortcuts of a Start Menu folder, by name and date.
fn shortcuts(dir: &Path, depth: u8, sum: &mut u64) {
    for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let Ok(m) = e.metadata() else { continue };
        if m.is_dir() {
            if depth < 6 { shortcuts(&e.path(), depth + 1, sum); }
            continue;
        }
        let mut h = DefaultHasher::new();
        (e.path(), m.modified().ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()), m.len()).hash(&mut h);
        *sum = sum.wrapping_add(h.finish()); // whatever order they come in
    }
}

/// When a Store app was last installed, updated or removed.
fn packages() -> u64 {
    use windows_sys::Win32::{Foundation::FILETIME, System::Registry::{HKEY_CURRENT_USER, KEY_READ, RegCloseKey, RegOpenKeyExW, RegQueryInfoKeyW}};
    let name: Vec<u16> = PACKAGES.encode_utf16().chain([0]).collect();
    let (mut key, mut at, n) = (std::ptr::null_mut(), FILETIME { dwLowDateTime: 0, dwHighDateTime: 0 }, std::ptr::null_mut());
    unsafe {
        if RegOpenKeyExW(HKEY_CURRENT_USER, name.as_ptr(), 0, KEY_READ, &mut key) != 0 { return 0; }
        RegQueryInfoKeyW(key, std::ptr::null_mut(), n, std::ptr::null(), n, n, n, n, n, n, n, &mut at);
        RegCloseKey(key);
    }
    u64::from(at.dwHighDateTime) << 32 | u64::from(at.dwLowDateTime)
}

/// Another one when an app came, went or changed its name.
pub(super) fn stamp() -> String {
    let mut links = 0;
    for dir in super::own_start_menus() { shortcuts(Path::new(&dir), 0, &mut links); }
    let language = unsafe { windows_sys::Win32::Globalization::GetUserDefaultUILanguage() };
    format!("1 {links:x} {:x} {language:x}", packages())
}

fn parse(text: &str, stamp: &str) -> Option<Vec<(String, String)>> {
    let mut lines = text.lines();
    if lines.next()? != stamp { return None; }
    let list: Vec<_> = lines.filter_map(|l| l.split_once('\t')).map(|(id, name)| (name.to_string(), id.to_string())).collect();
    (!list.is_empty()).then_some(list)
}

fn text(list: &[(String, String)], stamp: &str) -> String {
    let mut s = format!("{stamp}\n");
    for (name, id) in list.iter().filter(|(n, id)| !n.contains(['\n', '\r']) && !id.contains(['\n', '\t', '\r'])) { s += &format!("{id}\t{name}\n"); }
    s
}

/// (name, app id) of everything, from the file when nothing changed since, else from `read`.
pub(super) fn get(read: impl FnOnce() -> Vec<(String, String)>) -> Vec<(String, String)> {
    let Some(file) = file() else { return read() };
    let stamp = stamp(); // before the reading: what comes in between makes the next one read again
    let fresh = file.metadata().and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok()).is_some_and(|age| age < OLD);
    if fresh && let Some(list) = std::fs::read_to_string(&file).ok().and_then(|t| parse(&t, &stamp)) { return list; }
    let list = read();
    if !list.is_empty() {
        let _ = file.parent().map(std::fs::create_dir_all);
        let _ = crate::files::save(&file, text(&list, &stamp));
    }
    list
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_file_counts_only_for_its_stamp() {
        let list = vec![("Почта".to_string(), "Mail_x!App".to_string()), ("A\tB".into(), r"C:\a.exe".into())];
        let t = text(&list, "1 a b");
        assert_eq!(parse(&t, "1 a b"), Some(list));
        assert_eq!(parse(&t, "1 a c"), None);
        assert_eq!(parse("1 a b\n", "1 a b"), None, "an empty list is no answer");
    }

    #[test]
    fn a_new_shortcut_makes_another_stamp() {
        let d = std::env::temp_dir().join(format!("serene-apps-{}", std::process::id()));
        std::fs::create_dir_all(d.join("Tools")).unwrap();
        let sum = || { let mut n = 0; shortcuts(&d, 0, &mut n); n };
        std::fs::write(d.join("a.lnk"), "1").unwrap();
        let one = sum();
        assert_eq!(sum(), one);
        std::fs::write(d.join(r"Tools\b.lnk"), "1").unwrap();
        assert_ne!(sum(), one);
        std::fs::remove_dir_all(&d).unwrap();
    }
}
