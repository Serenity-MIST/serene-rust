use super::*;

pub(crate) fn st_install() -> Result<(), String> {
    let r = tool_install("serene-settings.exe", &st_dir(), Some("Serene Settings")).and_then(|_| tool_install("serene-wallpaper.exe", &st_dir(), None));
    // the update ended a playing video wallpaper: start it again (it exits at once when none is chosen)
    let player = st_dir().join("serene-wallpaper.exe");
    if player.is_file() {
        let _ = serene_common::launch::executable_args(&player, &[]);
    }
    // replacing the exe ended the night-light helper (same exe), and the filter then went away for good at the next game or
    // sleep. Only while it is on: a helper started with the filter off puts neutral colours over a calibrated screen.
    let exe = st_dir().join("serene-settings.exe");
    if exe.is_file() && reg_dword(r"HKCU\Software\Serene\NightLight", "Kelvin").is_some_and(|k| k > 0) {
        let _ = serene_common::launch::executable_args(&exe, &["--nightlight"]);
    }
    r
}

pub(crate) fn st_uninstall() -> Result<(), String> {
    soft("Windows Terminal", i18n::terminal::disable().map_err(|e| e.to_string()));
    let _ = reg_del_val(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run", "SereneWallpaper");
    let removed = tool_remove("serene-settings"); // also ends the night-light helper (same exe)
    // what the night-light switch left for the user: its autostart value and its setting
    let _ = reg_del_val(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run", "SereneNightLight");
    let _ = reg_del_tree(r"HKCU\Software\Serene\NightLight");
    i18n::adaptive_brightness::restore();
    i18n::ipv4_backup::restore();
    // right-click menu entries turned off in Settings (data "Serene") come back; the user's own blocks stay
    let blocked = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Shell Extensions\Blocked";
    for (id, ty, data) in i18n::reg::values(blocked) {
        if id.starts_with('{') && i18n::reg::text(ty, &data).as_deref() == Some("Serene") {
            let _ = reg_del_val(blocked, &id);
        }
    }
    removed
}

/// serene-desktop as a plain file manager next to the Windows taskbar (#196): nothing replaced, no serenebar needed.
/// The copy has its own name: installing or removing it must not end the serene-desktop that is the shell.
pub(crate) fn files_dir() -> PathBuf {
    program_files().join("serene-files")
}

pub(crate) const FILES_EXE: &str = "serene-files.exe";

/// The file manager's optional search service (Settings, Search, Live updates), next to it.
pub(crate) const FILES_INDEXD: &str = "serene-files-indexd.exe";

pub(crate) fn files_install() -> Result<(), String> {
    with_payload(&[FILES_EXE, FILES_INDEXD], |d| {
        let (dst, indexd) = (files_dir().join(FILES_EXE), files_dir().join(FILES_INDEXD));
        i18n::proc::kill_exe(&dst);
        i18n::proc::kill_exe(&indexd); // its service starts again on demand
        fs::create_dir_all(files_dir()).map_err(|e| e.to_string())?;
        put(&d.join(FILES_EXE), &dst)?;
        put(&d.join(FILES_INDEXD), &indexd)?;
        soft("Serene Files", shortcut(&start_lnk("Serene Files"), &dst, ""));
        Ok(())
    })
}

pub(crate) fn files_uninstall() -> Result<(), String> {
    let exe = files_dir().join(FILES_EXE);
    if exe.is_file() {
        // Its own settings can have made it the program that opens folders: without it they would open in nothing. The choice
        // is in the user's part of the registry, so it runs as they do.
        i18n::proc::kill_exe(&exe);
        if serene_common::launch::executable_args(&exe, &["--restore-explorer"]) {
            for _ in 0..50 {
                std::thread::sleep(std::time::Duration::from_millis(100));
                if i18n::proc::pids(FILES_EXE).is_empty() { break; }
            }
        }
        // and its search service, when it was turned on there
        if i18n::reg::exists(r"HKLM\SYSTEM\CurrentControlSet\Services\SereneFilesIndex", Some("ImagePath")) {
            soft("Serene Files Index", run(&exe.display().to_string(), &["--indexd", "uninstall"]));
        }
    }
    tool_remove("serene-files")
}
