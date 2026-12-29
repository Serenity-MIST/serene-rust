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
    let about = format!("Serene {}\r\nWindows build {}\r\n", env!("CARGO_PKG_VERSION"), crate::windows_build());
    let _ = std::fs::write(folder.join("about.txt"), about);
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
