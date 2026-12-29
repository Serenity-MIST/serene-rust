//! The parts of Windows that Serene Shell stands in for, each with a switch (Settings, "Windows parts"), and how a program
//! without administrator rights asks the installed `Serene.exe` to turn one: through a scheduled task made at install, so no
//! UAC prompt comes up. Only the commands of [`allowed`] go that way.
use crate::{reg, shell_block};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Part {
    /// Explorer as the shell: Windows' taskbar and desktop.
    Explorer,
    Start,
    Search,
    TaskManager,
    Widgets,
    PhoneLink,
}

pub const PARTS: [Part; 6] = [Part::Explorer, Part::Start, Part::Search, Part::TaskManager, Part::Widgets, Part::PhoneLink];
pub const REPLACE_KEY: &str = r"HKCU\Software\serene-session";
pub const TASKMGR: &str = "taskmgr.exe";

impl Part {
    pub fn name(self) -> &'static str {
        match self {
            Part::Explorer => "explorer",
            Part::Start => "start",
            Part::Search => "search",
            Part::TaskManager => "taskmanager",
            Part::Widgets => "widgets",
            Part::PhoneLink => "phonelink",
        }
    }
    pub fn parse(s: &str) -> Option<Part> { PARTS.into_iter().find(|p| p.name() == s) }

    /// The programs that are kept from starting while the part is off.
    pub fn exes(self) -> &'static [&'static str] {
        match self {
            Part::Start => &["StartMenuExperienceHost.exe"],
            Part::Widgets => &["Widgets.exe", "WidgetService.exe"],
            Part::PhoneLink => &["PhoneExperienceHost.exe"],
            Part::Explorer | Part::Search | Part::TaskManager => &[],
        }
    }

    /// Whether Windows' own part is switched off now.
    pub fn is_off(self) -> bool {
        match self {
            Part::Explorer => reg::get_dword(REPLACE_KEY, "ReplaceExplorer") == Some(1),
            Part::Search => shell_block::debugger(shell_block::search_host_exe(crate::windows_build())).is_some_and(|d| shell_block::is_search_block_debugger(&d)),
            Part::TaskManager => shell_block::debugger(TASKMGR).is_some_and(|d| d.to_lowercase().contains("serene-tasks")),
            _ => self.exes().iter().all(|e| shell_block::debugger(e).is_some_and(|d| shell_block::is_noop_debugger(&d))),
        }
    }
}

pub const TASK: &str = "Serene-admin";
pub const REQUEST_KEY: &str = r"HKCU\Software\Serene";
pub const REQUEST: &str = "AdminRequest";
pub const REPLY: &str = "AdminReply";

/// The command lines of `Serene.exe` that may run without a prompt: switches that can be turned back, and a check for or the
/// install of a release that the updater verifies itself. Nothing here takes a path or a program.
pub fn allowed(line: &str) -> bool {
    let words: Vec<&str> = line.split(' ').collect();
    match words.as_slice() {
        ["windows", "restore"] | ["autoupdate"] | ["autoupdate", "back"] | ["autoupdate", "on" | "off"] | ["autoupdate", "notify", "on" | "off"] => true,
        ["windows", part, "on" | "off"] => Part::parse(part).is_some_and(|p| p != Part::Explorer),
        ["part", "restart", name] => crate::health::PARTS.iter().any(|p| p.0 == *name),
        ["autoupdate", "approved", v] => crate::install::parse_ver(v).is_some(),
        _ => false,
    }
}

/// Runs an allowed command line of `Serene.exe` as administrator through the task and waits for its exit code. None: it could
/// not go that way (not allowed, no task), so the caller asks through UAC.
pub fn run_silently(line: &str) -> Option<u32> {
    use std::{os::windows::process::CommandExt, process::Command, time::{Duration, Instant}};
    if !allowed(line) { return None; }
    let _ = reg::delete_value(REQUEST_KEY, REPLY);
    if !reg::set_text(REQUEST_KEY, REQUEST, line) { return None; }
    let started = Command::new(crate::launch::system_program("schtasks.exe")).args(["/Run", "/TN", TASK]).creation_flags(0x0800_0000).output().is_ok_and(|o| o.status.success());
    if !started {
        let _ = reg::delete_value(REQUEST_KEY, REQUEST);
        return None;
    }
    let begun = Instant::now();
    // an update downloads the whole installer; the others take a second or two
    let limit = Duration::from_secs(if line.starts_with("autoupdate a") || matches!(line, "autoupdate" | "autoupdate back") { 900 } else { 60 });
    while begun.elapsed() < limit {
        std::thread::sleep(Duration::from_millis(120));
        if let Some(code) = reg::get_text(REQUEST_KEY, REPLY) { return Some(code.trim().parse().unwrap_or(1)); }
        // the task never came to read it
        if begun.elapsed() > Duration::from_secs(12) && reg::get_text(REQUEST_KEY, REQUEST).is_some() {
            let _ = reg::delete_value(REQUEST_KEY, REQUEST);
            return None;
        }
    }
    Some(1)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_switches_and_verified_updates_go_without_a_prompt() {
        for ok in ["windows start off", "windows widgets on", "windows restore", "autoupdate", "autoupdate off", "autoupdate notify on", "autoupdate approved v0.2.0"] {
            assert!(allowed(ok), "{ok}");
        }
        for bad in ["", "windows", "windows start", "windows explorer off", "windows cmd.exe off", "install all", "rollback --yes", "autoupdate approved v1 --lang=en", "autoupdate approved ../x", "windows  start off", "windows start off & calc"] {
            assert!(!allowed(bad), "{bad}");
        }
    }
    #[test]
    fn names_go_there_and_back() {
        for p in PARTS { assert_eq!(Part::parse(p.name()), Some(p)); }
    }
}
