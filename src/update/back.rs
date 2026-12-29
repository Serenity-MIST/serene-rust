//! Back to the version before an update that does not start. The old Serene.exe carries every part of its version, so
//! keeping that one file for a week is enough: put back in place, it installs its own parts again.
use super::*;
use i18n::install::previous_dir as dir;
use std::time::Duration;

const KEPT: Duration = Duration::from_secs(7 * 24 * 3600);
/// The programs that must start before a new version replaces anything. Each ends at once when asked (`launch::only_starts`).
const MUST_START: [&str; 8] =
    ["serenebar.exe", "serene-session.exe", "serene-desktop.exe", "serene-settings.exe", "serene-files.exe", "Task manager.exe", "serenekeys.exe", "serene-index.exe"];

fn read(p: PathBuf) -> String { fs::read_to_string(p).unwrap_or_default().trim().to_string() }

/// Whether there is a version to go back to. Without one a new version is put in place untried, as is the one gone back to.
pub(super) fn can() -> bool { dir().join("version.txt").is_file() }

/// After an update replaced Serene.exe: keeps the one it moved aside, of version `was`.
pub(super) fn keep(was: &str) {
    let Some(old) = swap::newest_backup(&self_exe()).filter(|_| ver(was).is_some()) else { return };
    let _ = fs::create_dir_all(dir());
    let _ = fs::remove_file(dir().join("version.txt")); // without it the copy counts for nothing: written last
    if let Err(e) = fs::copy(&old, dir().join("Serene.exe")).and_then(|_| fs::write(dir().join("version.txt"), was.trim())) {
        log(&format!("previous version not kept: {e}"));
    }
}

/// After a week without trouble the previous version goes.
pub(super) fn forget_old() {
    let age = fs::metadata(dir().join("version.txt")).and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok());
    if age.is_none_or(|a| a > KEPT) && dir().is_dir() { let _ = fs::remove_dir_all(dir()); }
}

/// Puts the previous Serene.exe back in place of `bad`, which is not installed by itself again. Its parts follow with `run_self_apply`.
pub(super) fn launcher(bad: &str) -> Result<String, String> {
    let (was, exe) = (read(dir().join("version.txt")), dir().join("Serene.exe"));
    if ver(&was).is_none() || !exe.is_file() || was == bad { return Err("no previous version to go back to".into()); }
    swap::swap_all(&exe, &[self_exe()])?;
    serene_common::files::save(i18n::install::skipped_file(), bad).map_err(|e| format!("skipped.txt: {e}"))?;
    serene_common::files::save(version_file(), &was).map_err(|e| format!("version.txt: {e}"))?;
    sync_arp_version(&was);
    let _ = fs::remove_dir_all(dir());
    let note = tf!("{bad} не запустилась, возвращена {was}", "{bad} did not start: back to {was}", ar: "لم يبدأ {bad}: عودة إلى {was}", ja: "{bad} が起動しないため {was} に戻しました", pt: "{bad} não iniciou: de volta à {was}", zh: "{bad} 无法启动：已恢复到 {was}", cs: "{bad} se nespustila: zpět na {was}", es: "{bad} no se inició: se volvió a {was}", de: "{bad} startet nicht: zurück zu {was}", fr: "{bad} ne démarre pas : retour à {was}", tr: "{bad} başlamadı: {was} sürümüne dönüldü", tw: "{bad} 無法啟動：已還原至 {was}", ko: "{bad}이(가) 시작되지 않아 {was}(으)로 되돌렸습니다", uk: "{bad} не запустилася, повернуто {was}", pl: "{bad} nie uruchamia się: powrót do {was}");
    log(&format!("autoupdate: {note}"));
    save_state(None, &note);
    Ok(note)
}

/// `autoupdate back`: what serene-session asks for when the taskbar or the desktop of a new version keeps dying.
pub(crate) fn autoupdate_back() -> Result<String, String> {
    forget_old();
    let note = {
        let Some(_lock) = UpdateLock::acquire() else { return Err(already_running()) };
        launcher(&read(version_file()))?
    }; // the child takes the lock itself
    run_self_apply()?;
    Ok(note)
}

/// Whether an exit code is one of a program that ran (0 to 2), and not of one Windows ended or could not load.
pub(super) fn ran(code: Option<i32>) -> bool { matches!(code, Some(0..=2)) }

/// Starts the programs this copy carries, from `work`, before they replace the installed ones. The first that does not start is an error.
pub(super) fn all_start(work: &Path) -> Result<(), String> {
    let folder = work.join("starts");
    fs::create_dir_all(&folder).map_err(|e| format!("{}: {e}", folder.display()))?;
    let tries: Vec<_> = payload::PAYLOAD.iter().filter(|(n, _)| MUST_START.contains(n)).map(|(name, _)| {
        let exe = folder.join(name);
        payload::unpack(name, &exe)?;
        // a full disk is not the program's fault: only what happens from here on counts
        Ok((name, Command::new(&exe).arg(i18n::launch::ONLY_STARTS).creation_flags(0x0800_0000).spawn()))
    }).collect::<Result<_, String>>()?;
    let until = std::time::Instant::now() + Duration::from_secs(60);
    let mut bad = vec![];
    for (name, child) in tries {
        let why = match child {
            Err(e) => Some(e.to_string()),
            Ok(mut c) => loop {
                match c.try_wait() {
                    Ok(Some(s)) if s.success() => break None,
                    Ok(Some(s)) => break Some(s.to_string()),
                    Err(e) => break Some(e.to_string()),
                    Ok(None) if std::time::Instant::now() > until => { let _ = c.kill(); break Some("no answer".into()); }
                    Ok(None) => std::thread::sleep(Duration::from_millis(50)),
                }
            },
        };
        bad.extend(why.map(|w| format!("{name}: {w}")));
    }
    let _ = fs::remove_dir_all(&folder);
    if bad.is_empty() { Ok(()) } else { Err(format!("does not start: {}", bad.join("; "))) }
}
