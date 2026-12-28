//! Other shells: a second program that hides Windows' taskbar and puts its own there would fight with ours for the same
//! place, the same keys and the same registry values. They have to go first; only the user can decide that.

/// Their names in the list of installed programs, and the programs that show they are running.
const INSTALLED: [&str; 1] = ["WinRust"];
const RUNNING: [(&str, &str); 2] = [("seelen-ui.exe", "Seelen UI"), ("winbar.exe", "WinRust")];

/// The other shells among the names of `installed` and `running` programs. `taskbar`: the program whose window calls itself
/// the taskbar.
pub(crate) fn found(installed: impl IntoIterator<Item = String>, running: impl Fn(&str) -> bool, taskbar: Option<String>) -> Vec<String> {
    let begins = |name: &str, with: &str| name.trim().to_lowercase().strip_prefix(&with.to_lowercase()).is_some_and(|rest| !rest.starts_with(char::is_alphanumeric));
    let mut out = Vec::new();
    for name in installed {
        if let Some(w) = INSTALLED.iter().find(|w| begins(&name, w)) { out.push((*w).into()); }
    }
    out.extend(RUNNING.iter().filter(|(exe, _)| running(exe)).map(|(_, name)| (*name).to_string()));
    if let Some(exe) = taskbar.filter(|e| !["explorer.exe", "serenebar.exe"].iter().any(|k| e.eq_ignore_ascii_case(k)) && !RUNNING.iter().any(|(r, _)| e.eq_ignore_ascii_case(r))) {
        out.push(exe);
    }
    out.sort();
    out.dedup();
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(n: &[&str]) -> Vec<String> { n.iter().map(|s| s.to_string()).collect() }

    #[test]
    fn other_shells_are_named_once() {
        assert!(found(names(&["7-Zip", "Serene", "WinRustic Tools"]), |_| false, Some("explorer.exe".into())).is_empty());
        assert_eq!(found(names(&["WinRust 0.9.1"]), |e| e == "winbar.exe", Some("winbar.exe".into())), ["WinRust"]);
        assert_eq!(found(names(&[]), |e| e == "seelen-ui.exe", None), ["Seelen UI"]);
        assert_eq!(found(names(&[]), |_| false, Some("OtherBar.exe".into())), ["OtherBar.exe"]);
        assert!(found(names(&[]), |_| false, Some("serenebar.exe".into())).is_empty());
    }
}
