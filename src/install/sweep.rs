//! What the plugins leave in the folders of the user after the last of them is gone. A test target, `std` only.
use std::{fs, io, os::windows::fs::MetadataExt, path::{Path, PathBuf}, time::SystemTime};

/// `AppData\Roaming`, `AppData\Local` and the temp folder of the signed-in user.
pub(crate) struct Folders {
    pub roaming: PathBuf,
    pub local: PathBuf,
    pub temp: PathBuf,
}

/// In `Serene` and `serene-index`: made by the user, or the only way back from something. Never deleted:
/// text not saved in Notepad, copies of registry keys, mods, programs from the store.
const KEEP: [&str; 5] = ["notepad-session", "regedit-backups", "registry-backups", "mods", "store"];

/// Caches and logs: every program makes them again, nobody has set anything in them.
pub(crate) fn traces(d: &Folders) -> Vec<PathBuf> {
    let mut v = children(&d.local.join("Serene"), |n| n.ends_with(".log"));
    v.extend(children(&d.local.join("serene-index"), |n| n.ends_with(".bin")));
    v.extend([d.local.join(r"serene-session\wallpaper.bmp"), d.local.join(r"serene-session\log.txt"), d.local.join(r"serenekeys\log.txt")]);
    let zip = d.temp.join("Serene-zip");
    if fs::symlink_metadata(&zip).is_ok_and(|m| m.is_dir() && !reparse(&m)) {
        v.extend(children(&zip, zip_marker));
    }
    v
}

/// Settings, reminders and histories: only when the user says so.
pub(crate) fn settings(d: &Folders) -> Vec<PathBuf> {
    let mine = |n: &str| n.starts_with("serenebar-") && n.ends_with(".txt") || ["bar-clock.txt", "launcher-hotkey.txt", "serene-desktop-primary.txt", "winserene-settings-native.txt"].contains(&n);
    let mut v = children(&d.roaming, mine);
    for dir in [d.roaming.join("Serene"), d.local.join("Serene")] {
        v.extend(children(&dir, |n| !KEEP.contains(&n)));
    }
    v.extend([d.roaming.join("serene-desktop"), d.local.join("serene-session"), d.local.join("serenekeys")]);
    v
}

/// Deletes them, then our own folders if nothing is left in them. Returns what could not be deleted.
pub(crate) fn delete(d: &Folders, paths: &[PathBuf]) -> Vec<String> {
    let zip = d.temp.join("Serene-zip");
    let failed = paths.iter().filter_map(|p| {
        let result = if p.parent() == Some(zip.as_path()) { remove_extraction(p) } else { remove(p) };
        result.err().map(|e| format!("{}: {e}", p.display()))
    }).collect();
    if fs::symlink_metadata(&zip).is_ok_and(|m| m.is_dir() && !reparse(&m)) {
        let _ = fs::remove_dir(zip); // only if empty
    }
    for dir in [d.roaming.join("Serene"), d.local.join("Serene"), d.local.join("serene-index"), d.local.join("serene-session"), d.local.join("serenekeys")] {
        let _ = fs::remove_dir(dir); // fails when something is in it
    }
    failed
}

fn reparse(m: &fs::Metadata) -> bool {
    m.file_attributes() & 0x400 != 0 // FILE_ATTRIBUTE_REPARSE_POINT
}

// serene-desktop/actions/from_zip.rs writes an empty <pid>-<counter>.done after extraction.
fn zip_marker(name: &str) -> bool {
    let Some((pid, counter)) = name.strip_suffix(".done").and_then(|s| s.split_once('-')) else { return false };
    pid.parse::<u32>().is_ok_and(|n| n != 0 && n.to_string() == pid)
        && counter.parse::<usize>().is_ok_and(|n| n.to_string() == counter)
}

// Edits to files opened from a ZIP may exist only here. Keep the whole extraction on any
// uncertainty. Collect entries before deleting so newly added files aren't swept up recursively.
fn unchanged(dir: &Path, since: SystemTime, entries: &mut Vec<(PathBuf, bool)>) -> io::Result<bool> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let m = entry.metadata()?;
        if reparse(&m) || m.modified()? > since { return Ok(false); }
        if m.is_dir() && !unchanged(&entry.path(), since, entries)? { return Ok(false); }
        entries.push((entry.path(), m.is_dir()));
    }
    Ok(true)
}

fn remove_extraction(marker: &Path) -> io::Result<()> {
    let m = fs::symlink_metadata(marker)?;
    if !m.is_file() || reparse(&m) || m.len() != 0 { return Ok(()); }
    let dir = marker.with_extension("");
    match fs::symlink_metadata(&dir) {
        Ok(meta) if meta.is_dir() && !reparse(&meta) => {
            let since = m.modified()?;
            let mut entries = Vec::new();
            if meta.modified()? > since || !unchanged(&dir, since, &mut entries)? { return Ok(()); }
            for (path, folder) in entries {
                if folder {
                    fs::remove_dir(path)?;
                } else {
                    // An editor may have saved while we scanned the other entries.
                    let current = fs::symlink_metadata(&path)?;
                    if reparse(&current) || current.modified()? > since { return Ok(()); }
                    fs::remove_file(path)?;
                }
            }
            fs::remove_dir(dir)?;
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => {}
        Err(e) => return Err(e),
        _ => return Ok(()),
    }
    fs::remove_file(marker)
}

fn children(dir: &Path, want: impl Fn(&str) -> bool) -> Vec<PathBuf> {
    fs::read_dir(dir).into_iter().flatten().flatten().filter(|e| e.file_name().to_str().is_some_and(|n| want(&n.to_lowercase()))).map(|e| e.path()).collect()
}

/// A link goes itself, not what it leads to.
pub(crate) fn remove(p: &Path) -> io::Result<()> {
    let r = match fs::symlink_metadata(p) {
        Ok(m) if m.file_type().is_symlink() => fs::remove_dir(p).or_else(|_| fs::remove_file(p)),
        Ok(m) if m.is_dir() => fs::remove_dir_all(p),
        Ok(_) => fs::remove_file(p),
        Err(e) => Err(e),
    };
    r.or_else(|e| if e.kind() == io::ErrorKind::NotFound { Ok(()) } else { Err(e) })
}

#[cfg(test)]
mod tests {
    use super::*;

    const TRACES: [&str; 7] = [
        r"local\Serene\serenebar-crash.log", r"local\serene-index\content.bin", r"local\serene-index\index-C.bin", r"local\serene-session\wallpaper.bmp", r"local\serene-session\log.txt",
        r"local\serenekeys\log.txt", r"temp\Serene-zip\1-0.done",
    ];
    const SET: [&str; 7] = [
        r"roaming\serenebar-island.txt", r"roaming\launcher-hotkey.txt", r"roaming\Serene\shortcuts.txt", r"roaming\serene-desktop\window.txt", r"local\Serene\search-history.tsv",
        r"local\Serene\widgets.txt", r"local\serenekeys\saver_hz.txt",
    ];
    const OTHERS: [&str; 9] = [
        r"local\Other\x.log", r"local\Serene\notepad-session\1.txt", r"local\Serene\regedit-backups\a.reg", r"local\Serene\store\app\a.exe", r"local\serene-index\registry-backups\a.reg",
        r"roaming\Other\serenebar-island.txt", r"roaming\Serene\mods\own.rhai", r"roaming\notes.txt", r"temp\x.log",
    ];

    /// What is left of all of these after `act`.
    fn after(name: &str, act: impl Fn(&Folders) -> Vec<String>) -> (Vec<String>, Vec<&'static str>, Vec<bool>) {
        let root = std::env::temp_dir().join(format!("serene-sweep-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let d = Folders { roaming: root.join("roaming"), local: root.join("local"), temp: root.join("temp") };
        let all: Vec<&str> = TRACES.into_iter().chain(SET).chain(OTHERS).collect();
        for f in &all {
            fs::create_dir_all(root.join(f).parent().unwrap()).unwrap();
            fs::write(root.join(f), if f.ends_with(".done") { "" } else { "x" }).unwrap();
        }
        let failed = act(&d);
        let left = all.into_iter().filter(|f| root.join(f).exists()).collect();
        let dirs = [r"temp\Serene-zip", r"local\serene-session", r"local\serenekeys", r"roaming\serene-desktop"].map(|p| root.join(p).exists()).to_vec();
        let _ = fs::remove_dir_all(&root);
        (failed, left, dirs)
    }

    #[test]
    fn traces_go_and_settings_stay() {
        let (failed, left, dirs) = after("traces", |d| delete(d, &traces(d)));
        assert_eq!((failed, left), (vec![], SET.into_iter().chain(OTHERS).collect()));
        assert_eq!(dirs, [false, false, true, true]);
    }

    #[test]
    fn what_the_user_made_and_what_others_made_stays() {
        let (failed, left, dirs) = after("settings", |d| [delete(d, &traces(d)), delete(d, &settings(d))].concat());
        assert_eq!((failed, left), (vec![], OTHERS.to_vec()));
        assert_eq!(dirs, [false; 4]);
    }

    #[test]
    fn rollback_keeps_edited_zip_documents_even_when_settings_are_deleted() {
        let root = std::env::temp_dir().join(format!("serene-zip-sweep-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        let d = Folders { roaming: root.join("roaming"), local: root.join("local"), temp: root.join("temp") };
        let zip = d.temp.join("Serene-zip");
        let edited = zip.join(r"123-0\docs\draft.txt");
        let untouched = zip.join(r"123-1\docs\original.txt");
        for file in [&edited, &untouched] {
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(file, "original").unwrap();
        }
        fs::write(zip.join("123-0.done"), "").unwrap();
        fs::write(zip.join("123-1.done"), "").unwrap();
        fs::write(&edited, "only copy of edits").unwrap();
        let later = std::time::SystemTime::now() + std::time::Duration::from_secs(60);
        fs::File::options().write(true).open(&edited).unwrap().set_modified(later).unwrap();

        assert!(delete(&d, &traces(&d)).is_empty());
        assert!(edited.exists(), "automatic cleanup deleted the edited document");
        assert!(delete(&d, &settings(&d)).is_empty());
        assert_eq!(fs::read_to_string(&edited).unwrap(), "only copy of edits");
        assert!(zip.join("123-0.done").is_file());
        assert!(!untouched.exists() && !zip.join("123-1.done").exists());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn zip_cleanup_skips_unfinished_extractions_and_unrelated_files() {
        let root = std::env::temp_dir().join(format!("serene-zip-unknown-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        let d = Folders { roaming: root.join("roaming"), local: root.join("local"), temp: root.join("temp") };
        let zip = d.temp.join("Serene-zip");
        let keep = [r"42-0\draft.txt", r"42-1\other.txt", "42-1.done", "notes.txt", r"notes\file.txt"];
        for name in keep {
            fs::create_dir_all(zip.join(name).parent().unwrap()).unwrap();
            fs::write(zip.join(name), "keep").unwrap();
        }
        fs::write(zip.join("notes.done"), "").unwrap();
        assert!(delete(&d, &traces(&d)).is_empty());
        for name in keep { assert_eq!(fs::read_to_string(zip.join(name)).unwrap(), "keep"); }
        assert!(zip.join("notes.done").exists());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn nothing_there_is_no_failure() {
        let d = Folders { roaming: r"C:\no\such\a".into(), local: r"C:\no\such\b".into(), temp: r"C:\no\such\c".into() };
        assert_eq!((delete(&d, &traces(&d)), delete(&d, &settings(&d))), (vec![], vec![]));
    }
}
