use super::*;

/// Where a released file lives once installed. Names are the ones in payload.txt.
/// Not view-bar-spotify.exe: it lives in the user's profile (`update_widget`).
pub(super) fn targets(name: &str) -> Vec<PathBuf> {
    let pf = program_files();
    match name {
        "Serene.exe" => vec![self_exe()],
        "serene-dev-dl.exe" => vec![i18n::install::dev_dl_exe()],
        "serene-index.exe" | "serene-launcher.exe" => vec![prog_dir().join(name)],
        "Task manager.exe" => vec![tm_dir().join("serene-tasks.exe")],
        "serene-clean.exe" => vec![tm_dir().join(name)],
        "debloat.exe" => vec![tm_dir().join(name)],
        "serenebar.exe" | "serenekeys.exe" | "serene-link.exe" | "oxid-settings.exe" | "rusty-lyrics.exe" => vec![bar_dir().join(name)],
        "serene-desktop.exe" => vec![rx_dir().join(name)],
        FILES_EXE | FILES_INDEXD => vec![files_dir().join(name)],
        "serene-session.exe" => vec![rx_dir().join(name)],
        "serene-wallpaper.exe" => vec![st_dir().join(name)],
        "serene-settings.exe" => vec![pf.join(name.trim_end_matches(".exe")).join(name)],
        _ => vec![],
    }
}

/// The payload exes each updatable (non-cleanup) plugin installs, with the paths they live at.
/// Used to tell whether an installed component differs from the copy this installer carries (the Update page).
pub(super) fn plugin_files(plugin: &str) -> Vec<(&'static str, PathBuf)> {
    match plugin {
        "serene-search" => vec![("serene-index.exe", prog_dir().join("serene-index.exe")), ("serene-launcher.exe", prog_dir().join("serene-launcher.exe"))],
        "serene-tasks" => vec![("Task manager.exe", tm_dir().join("serene-tasks.exe")), ("serene-clean.exe", tm_dir().join("serene-clean.exe")), ("debloat.exe", tm_dir().join("debloat.exe"))],
        "serenebar" => {
            let mut v = vec![("serenebar.exe", bar_dir().join("serenebar.exe")), ("serenekeys.exe", bar_dir().join("serenekeys.exe")), ("serene-link.exe", bar_dir().join("serene-link.exe")), ("oxid-settings.exe", bar_dir().join("oxid-settings.exe")), ("rusty-lyrics.exe", bar_dir().join("rusty-lyrics.exe")), ("serene-clean.exe", tm_dir().join("serene-clean.exe"))];
            v.extend(crate::install::vbs_exe().map(|p| ("view-bar-spotify.exe", p)));
            v
        }
        "serene-desktop" => vec![("serene-desktop.exe", rx_dir().join("serene-desktop.exe")), ("serene-session.exe", rx_dir().join("serene-session.exe"))],
        "serene-files" => vec![(FILES_EXE, files_dir().join(FILES_EXE)), (FILES_INDEXD, files_dir().join(FILES_INDEXD))],
        "serene-settings" => vec![("serene-settings.exe", st_dir().join("serene-settings.exe")), ("serene-wallpaper.exe", st_dir().join("serene-wallpaper.exe"))],
        _ => vec![],
    }
}

pub(super) fn embedded_hashes() -> &'static std::collections::HashMap<&'static str, String> {
    static CACHE: std::sync::OnceLock<std::collections::HashMap<&'static str, String>> = std::sync::OnceLock::new();
    CACHE.get_or_init(|| payload::PAYLOAD.iter().map(|(n, p)| (*n, p.sha.to_string())).collect())
}

/// Per-refresh staleness checker: reads `version.txt` and `disk_payload()` once, caches embedded payload digests
/// across the process, and caches on-disk file hashes within a single `refresh()` pass (e.g. shared `serene-clean.exe`).
pub(crate) struct StaleCheck {
    outdated: bool,
    disk_dir: Option<PathBuf>,
    expected_cache: std::collections::HashMap<String, Option<String>>,
    installed_cache: std::collections::HashMap<PathBuf, Option<String>>,
}

impl StaleCheck {
    pub(crate) fn new() -> Self {
        let outdated = fs::read_to_string(version_file()).is_ok_and(|s| marker_outdated(current(), &s));
        Self {
            outdated,
            disk_dir: disk_payload(),
            expected_cache: std::collections::HashMap::new(),
            installed_cache: std::collections::HashMap::new(),
        }
    }

    /// Whether a component's installed files are missing, unreadable, or differ from the copies this installer
    /// carries (#1411). A downloaded installer older than the installed release offers nothing (#836).
    pub(crate) fn is_stale(&mut self, plugin: &str) -> bool {
        if self.outdated {
            return false;
        }
        let disk_dir = &self.disk_dir;
        let expected_cache = &mut self.expected_cache;
        let installed_cache = &mut self.installed_cache;
        let mut expected = |name: &str| {
            expected_cache
                .entry(name.to_string())
                .or_insert_with(|| {
                    if let Some(bytes) = disk_dir.as_ref().and_then(|d| fs::read(d.join(name)).ok()) {
                        return Some(sha256_hex(&bytes));
                    }
                    embedded_hashes().get(name).cloned()
                })
                .clone()
        };
        let mut installed = |path: &Path| {
            installed_cache
                .entry(path.to_path_buf())
                .or_insert_with(|| fs::read(path).ok().map(|b| sha256_hex(&b)))
                .clone()
        };
        engine::plugin_stale(&plugin_files(plugin), &mut expected, &mut installed)
    }
}

/// curl.exe ships with Windows 10 1803+ and Windows 11 (schannel TLS, the system's certificates).
pub(super) struct CurlTransport;

impl ReleaseTransport for CurlTransport {
    fn fetch(&self, url: &str, dst: &Path) -> Result<(), String> {
        use i18n::install::progress::{Step, say, size_from};
        let head = dst.with_extension("head");
        let _ = fs::remove_file(&head);
        let mut child = Command::new(i18n::launch::system_program("curl.exe"))
            // -q first: the .curlrc of the user would be read with our rights, and it can name a file to write
            .args(["-q", "-sSL", "--proto", "=https", "--proto-redir", "=https", "--retry", "2", "--max-time", "600", "-w", "%{http_code}", "-D", &head.to_string_lossy(), "-o", &dst.to_string_lossy(), url])
            .args(i18n::proxy::curl_args())
            .creation_flags(0x0800_0000)
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .map_err(|e| i18n::install::friendly_update_error(&e.to_string()))?;
        // the small files (the manifest) are here before the bar would show them
        let shown = dst.extension().is_some_and(|e| e.eq_ignore_ascii_case("exe"));
        while child.try_wait().is_ok_and(|s| s.is_none()) {
            if shown { say(Step::Download(fs::metadata(dst).map_or(0, |m| m.len()), size_from(&head))); }
            std::thread::sleep(std::time::Duration::from_millis(250));
        }
        let o = child.wait_with_output().map_err(|e| i18n::install::friendly_update_error(&e.to_string()))?;
        let _ = fs::remove_file(&head);
        let code = String::from_utf8_lossy(&o.stdout).trim().parse::<u16>().unwrap_or(0);
        let stderr = String::from_utf8_lossy(&o.stderr);
        if code == 429 || code == 403 {
            let _ = fs::remove_file(dst);
            return Err(i18n::install::friendly_update_error(&format!("GitHub HTTP {code} rate limit")));
        }
        if code == 404 {
            let _ = fs::remove_file(dst);
            return Err(i18n::install::friendly_update_error("HTTP 404"));
        }
        if code >= 500 {
            let _ = fs::remove_file(dst);
            return Err(i18n::install::friendly_update_error(&format!("HTTP {code}")));
        }
        if !o.status.success() || (code != 0 && code >= 400) {
            let _ = fs::remove_file(dst);
            let raw = if !stderr.trim().is_empty() { stderr.trim().to_string() } else { format!("HTTP {code}") };
            return Err(i18n::install::friendly_update_error(&raw));
        }
        Ok(())
    }
}

