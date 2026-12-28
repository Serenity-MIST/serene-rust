//! The switches for Windows' own parts (`Serene.exe windows <part> on|off`, `windows restore`): "off" keeps the part from
//! running, "on" gives it back. Only values that are ours are ever removed.
use crate::*;
use i18n::{parts::{PARTS, Part, REPLY, REQUEST, REQUEST_KEY, TASK}, shell_block};

fn block(exe: &str, off: bool) -> Result<(), String> {
    let (key, now) = (shell_block::ifeo_key(exe), shell_block::debugger(exe));
    let ours = now.as_deref().is_some_and(shell_block::is_noop_debugger);
    match (off, now.is_some()) {
        (true, true) => Ok(()), // ours already, or another program's: not ours to replace
        (true, false) => {
            reg_add_str(&key, "Debugger", &shell_block::noop_debugger())?;
            let _ = run("taskkill", &["/f", "/im", exe]);
            Ok(())
        }
        (false, _) if ours => reg_del_val(&key, "Debugger"),
        (false, _) => Ok(()),
    }
}

pub(crate) fn windows_part(part: Part, off: bool) -> Result<(), String> {
    match part {
        Part::Explorer => {
            let sid = &init()?.sid;
            reg_add_dword(&i18n::reg::for_user(i18n::parts::REPLACE_KEY, sid), "ReplaceExplorer", u32::from(off))
        }
        Part::Search => set_keep_windows_search(!off),
        Part::TaskManager => tm_replace(off),
        _ => {
            let was_off = part.is_off();
            part.exes().iter().try_for_each(|exe| block(exe, off))?;
            // with our own shell in its place there is no Explorer that waits for it
            if part == Part::Start && was_off && !off && !i18n::proc::pids("explorer.exe").is_empty() { fresh_shell_host(); }
            Ok(())
        }
    }
}

/// Every part of Windows back on, with our programs left installed. Each is tried: one failure must not keep the rest off.
pub(crate) fn windows_restore() -> Result<(), String> {
    let errors: Vec<String> = PARTS.into_iter().filter(|p| p.is_off()).filter_map(|p| windows_part(p, false).err().map(|e| format!("{}: {e}", p.name()))).collect();
    if errors.is_empty() { Ok(()) } else { Err(errors.join("; ")) }
}

/// The task that lets our own programs turn these switches without a UAC prompt.
pub(crate) fn admin_task() -> Result<(), String> {
    user_task(TASK, &i18n::install::self_exe(), "admin-request", true, crate::task::When::OnDemand)
}

/// What the task runs: the one command a program of ours left, if it is an allowed one.
pub(crate) fn admin_request() -> i32 {
    let Ok(session) = init() else { return 1 };
    let key = i18n::reg::for_user(REQUEST_KEY, &session.sid);
    let line = i18n::reg::get_text(&key, REQUEST);
    let _ = reg_del_val(&key, REQUEST);
    let code = match line.as_deref().filter(|l| i18n::parts::allowed(l)) {
        Some(line) => cli(&line.split(' ').map(String::from).collect::<Vec<_>>()),
        None => 2,
    };
    let _ = reg_add_str(&key, REPLY, &code.to_string());
    code
}
