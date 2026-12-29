// SPDX-License-Identifier: AGPL-3.0-only

//! Serene Files as a part of Serene Shell. The shell has parts of its own for what Serene Files does by itself elsewhere: its
//! desktop opens the folders of every program here, and its search service has the names of all files. So nothing has to stay
//! in memory after the last window, no second index is made, and Settings and the welcome page don't offer either.

use std::path::PathBuf;

/// The same word as `serene_common::launch::ONLY_STARTS`.
pub(crate) const ONLY_STARTS_ARG: &str = "--only-starts";

/// `%ProgramFiles%\<rel>`, while this is the copy that the shell's installer put there.
fn beside(rel: &str) -> bool {
    if cfg!(any(test, not(windows))) {
        return false;
    }
    let Some(programs) = std::env::var_os("ProgramFiles").map(PathBuf::from) else {
        return false;
    };
    let ours = programs.join("serene-files");
    std::env::current_exe().is_ok_and(|exe| exe.parent() == Some(ours.as_path()))
        && programs.join(rel).is_file()
}

/// Whether the shell's desktop is installed, which opens folders here.
pub(crate) fn shell() -> bool {
    static THERE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *THERE.get_or_init(|| beside(r"serene-desktop\serene-desktop.exe"))
}

/// Set for a start in the background that has a request to answer (`api_host.rs`).
pub(crate) const ASKED: &str = "SERENE_FILES_ASKED";

/// A start in the background at sign-in, from a shortcut an earlier version made: the shell needs none, so the shortcut goes
/// and nothing stays in memory. False: go on as asked.
#[cfg(windows)]
pub(crate) fn not_at_sign_in() -> bool {
    if !shell() || std::env::var_os(ASKED).is_some() {
        return false;
    }
    if let Some(appdata) = std::env::var_os("APPDATA").map(PathBuf::from) {
        let _ = std::fs::remove_file(crate::platform::windows::autostart_shortcut(&appdata));
    }
    true
}

/// Asks with the shell's own window which program is to open `path`. False: ask Windows. Its window (`OpenWith.exe`) is
/// started but stays invisible while Explorer isn't the shell.
#[cfg(windows)]
pub(crate) fn choose_app(path: &std::path::Path) -> bool {
    let Some(programs) = std::env::var_os("ProgramFiles").filter(|_| shell()) else {
        return false;
    };
    let desktop = PathBuf::from(programs).join(r"serene-desktop\serene-desktop.exe");
    std::process::Command::new(desktop).arg("--choose-app").arg(path).spawn().is_ok()
}

/// Whether the shell's search service is installed ([`crate::suite_index`]).
pub(crate) fn search() -> bool {
    static THERE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *THERE.get_or_init(|| beside(r"serene-index\serene-index.exe"))
}

/// What Serene Shell's Settings starts: `--set <name> <value>` changes an option, `--settings` opens all of them.
pub(crate) fn from_settings(args: &[String]) -> Option<std::process::ExitCode> {
    use std::process::ExitCode;
    let mut args = args.iter().skip(1).map(String::as_str);
    match (args.next()?, args.next(), args.next()) {
        ("--settings", ..) => {
            Some(crate::run_api_cli(r#"{"v":1,"cmd":"run","id":"open_settings"}"#))
        }
        ("--set", Some(name), Some(value)) => {
            let value = value.parse().map_or_else(|_| value.into(), serde_json::Value::Bool);
            let ask = serde_json::json!({"v": 1, "cmd": "set", "setting": name, "value": value});
            let done = match crate::instance::ask(&ask.to_string(), crate::instance::CLIENT_TIMEOUT) {
                crate::instance::Asked::Replied(reply) => !crate::api::is_error(&reply),
                crate::instance::Asked::Failed => false,
                crate::instance::Asked::NoServer => crate::settings::default_path()
                    .is_some_and(|path| crate::settings::set_in_file(&path, name, value)),
            };
            Some(if done { ExitCode::SUCCESS } else { ExitCode::FAILURE })
        }
        _ => None,
    }
}
