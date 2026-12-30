//! Every log of Serene Shell in one file on the desktop, to send to whoever looks into a problem.
use std::path::{Path, PathBuf};

/// Whether a file is a log: `*.log`, and the `log.txt` of the session and the keys.
fn is_log(name: &str) -> bool {
    let name = name.to_lowercase();
    name.ends_with(".log") || name == "log.txt"
}

/// The logs in the folders of Serene (`serene*`) right in `root`, two levels deep.
fn logs_in(root: &Path) -> Vec<PathBuf> {
    let list = |dir: &Path| std::fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path()).collect::<Vec<_>>();
    let name = |p: &Path| p.file_name().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default();
    let ours = list(root).into_iter().filter(|p| p.is_dir() && name(p).starts_with("serene"));
    ours.flat_map(|dir| {
        let (folders, mut files): (Vec<_>, Vec<_>) = list(&dir).into_iter().partition(|p| p.is_dir());
        files.extend(folders.iter().flat_map(|d| list(d)).filter(|p| p.is_file()));
        files
    }).filter(|p| is_log(&name(p))).collect()
}

/// How things stand when the logs are saved: what of ours runs, our files with their times, Windows' pins and our tasks.
fn now(roots: &[PathBuf]) -> String {
    use std::os::windows::process::CommandExt;
    let mut out = String::from("== running\r\n");
    for (pid, name) in crate::proc::list().into_iter().filter(|p| p.1.to_lowercase().starts_with("serene") || p.1.eq_ignore_ascii_case("explorer.exe")) {
        out += &format!("{pid} {name} {}\r\n", crate::proc::exe_path(pid).unwrap_or_default());
    }
    let mut places: Vec<PathBuf> = roots.iter().flat_map(|r| [r.clone(), r.join("Serene")]).collect();
    places.extend(roots.iter().flat_map(|r| [r"serenebar-taskband", r"serenebar-taskband\pinned", r"serenebar-taskband\backup", r"Microsoft\Internet Explorer\Quick Launch\User Pinned\TaskBar"].map(|d| r.join(d))));
    for place in &places {
        let ours = roots.contains(place); // of a folder everybody uses, only what is ours
        let mut lines: Vec<String> = std::fs::read_dir(place).into_iter().flatten().flatten().filter_map(|e| {
            let (name, m) = (e.file_name().to_string_lossy().into_owned(), e.metadata().ok()?);
            if ours && !name.to_lowercase().starts_with("serene") { return None; }
            let at = m.modified().ok()?.duration_since(std::time::UNIX_EPOCH).ok()?.as_secs();
            Some(format!("[{at}] {} {name}\r\n", if m.is_dir() { "folder".into() } else { m.len().to_string() }))
        }).collect();
        lines.sort();
        if !lines.is_empty() { out += &format!("== {}\r\n{}", place.display(), lines.concat()); }
    }
    for f in [r"serenebar-pin-order.txt", r"serenebar-taskband\unpinned.txt", r"Serene\style.txt"] {
        for text in roots.iter().filter_map(|r| std::fs::read_to_string(r.join(f)).ok()) { out += &format!("== {f}\r\n{text}\r\n"); }
    }
    let tasks = std::process::Command::new(crate::launch::system_program("schtasks.exe")).args(["/query", "/fo", "csv", "/nh"]).creation_flags(0x0800_0000).output();
    let tasks = tasks.map(|o| String::from_utf8_lossy(&o.stdout).into_owned()).unwrap_or_default();
    out + "== tasks\r\n" + &tasks.lines().filter(|l| l.to_lowercase().contains("serene")).map(|l| format!("{l}\r\n")).collect::<String>()
}

/// Puts them into `Serene logs.zip` on the desktop and returns where that is. Some seconds, so not from a window's thread.
pub fn collect(desktop: &Path) -> Result<PathBuf, String> {
    use std::os::windows::process::CommandExt;
    let roots: Vec<PathBuf> = ["LOCALAPPDATA", "APPDATA", "ProgramData", "ProgramFiles"].iter().filter_map(std::env::var_os).map(PathBuf::from).collect();
    let folder = std::env::temp_dir().join(format!("serene-logs-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
    for root in &roots {
        for log in logs_in(root) {
            let flat = log.strip_prefix(root).unwrap_or(&log).to_string_lossy().replace('\\', "_");
            let _ = std::fs::copy(&log, folder.join(flat)); // one that is locked is left out
        }
    }
    let about = format!("Serene {}\r\nWindows build {}\r\n", env!("SERENE_VERSION"), crate::windows_build());
    let _ = std::fs::write(folder.join("about.txt"), about);
    let _ = std::fs::write(folder.join("now.txt"), now(&roots));
    if let Some(log) = crate::phone::log() { let _ = std::fs::write(folder.join("phone.log"), log); }
    let to = desktop.join("Serene logs.zip");
    let _ = std::fs::remove_file(&to);
    // Windows' own tar writes a zip when the name says so
    let made = std::process::Command::new(crate::launch::system_program("tar.exe")).arg("-a").arg("-cf").arg(&to).arg("-C").arg(&folder).arg(".")
        .creation_flags(0x0800_0000).output().map_err(|e| e.to_string());
    let _ = std::fs::remove_dir_all(&folder);
    let made = made?;
    if made.status.success() && to.is_file() { Ok(to) } else { Err(String::from_utf8_lossy(&made.stderr).trim().to_string()) }
}

#[cfg(test)]
#[test]
fn logs_are_found_in_our_folders_only() {
    let root = std::env::temp_dir().join(format!("serene-logs-test-{}", std::process::id()));
    for f in [r"Serene\serenebar-crash.log", r"serene-session\log.txt", r"Serene\deep\x.log", r"Serene\settings.txt", r"Other\y.log"] {
        let f = root.join(f);
        std::fs::create_dir_all(f.parent().unwrap()).unwrap();
        std::fs::write(f, "x").unwrap();
    }
    let mut found: Vec<String> = logs_in(&root).iter().map(|p| p.file_name().unwrap().to_string_lossy().into_owned()).collect();
    found.sort();
    assert_eq!(found, ["log.txt", "serenebar-crash.log", "x.log"]);
    std::fs::remove_dir_all(&root).unwrap();
}
