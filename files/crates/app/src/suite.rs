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

/// Whether the shell's search service is installed ([`crate::suite_index`]).
pub(crate) fn search() -> bool {
    static THERE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *THERE.get_or_init(|| beside(r"serene-index\serene-index.exe"))
}
