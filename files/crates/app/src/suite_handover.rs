// SPDX-License-Identifier: AGPL-3.0-only

//! Files of a phone or a server that go to Serene's desktop. The desktop could only read them as another program's, with Windows'
//! own window for it, and stands still for as long. Instead it says where they are to go (`plugins/serene-desktop/src/sh/handover.rs`),
//! and they are copied here like any others: with our progress, Cancel, and going on after a break.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

/// The format in which the desktop puts the folder on the data object.
pub(crate) const FORMAT: &str = "Serene Copy Into";

/// `serene-files.exe --set paste_into <folder>`: what is on the clipboard is pasted there.
pub(crate) const PASTE: &str = "paste_into";

/// Files to copy or move, and where to.
pub(crate) struct Handover {
    pub(crate) sources: Vec<PathBuf>,
    pub(crate) into: PathBuf,
    pub(crate) is_move: bool,
}

static TO_APP: OnceLock<flume::Sender<Handover>> = OnceLock::new();

/// A folder on this computer, written out: nothing relative, no server.
fn is_place(into: &Path) -> bool {
    into.is_absolute() && !arke_core::site::off_disk(into) && into.is_dir()
}

/// From any thread. False: nobody here can do it, so the other side has to do it itself.
pub(crate) fn take(handover: Handover) -> bool {
    !handover.sources.is_empty()
        && is_place(&handover.into)
        && TO_APP.get().is_some_and(|app| app.send(handover).is_ok())
}

/// Copies what is handed over, in the pane that is in front.
pub(crate) fn follow(cx: &gpui::App) {
    let (tx, rx) = flume::unbounded();
    if TO_APP.set(tx).is_err() {
        return;
    }
    cx.spawn(async move |cx| {
        while let Ok(Handover { sources, into, is_move }) = rx.recv_async().await {
            cx.update(|cx| {
                let front = cx.active_window();
                let mut windows: Vec<_> = front.into_iter().chain(cx.windows()).collect();
                let Some(pane) = windows
                    .drain(..)
                    .filter_map(|window| window.downcast::<crate::workspace::Workspace>())
                    .find_map(|window| window.update(cx, |ws, _, _| ws.active_view().clone()).ok())
                else {
                    log::warn!("files for {} but no window to copy them", into.display());
                    return;
                };
                pane.update(cx, |pane, cx| pane.run_transfer(sources, into, is_move, cx));
            });
        }
    })
    .detach();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_command_of_the_desktop_is_taken() {
        let ask = |into: &str| {
            let text = serde_json::json!({"v": 1, "cmd": "set", "setting": PASTE, "value": into});
            crate::api::parse(text.to_string().as_bytes()).is_ok()
        };
        assert!(ask(&std::env::temp_dir().to_string_lossy()));
        assert!(!ask("Desktop") && !ask(""));
    }

    #[test]
    fn only_a_folder_that_is_here_is_a_place() {
        assert!(is_place(&std::env::temp_dir()));
        assert!(!is_place(Path::new("Desktop")) && !is_place(Path::new("")));
        assert!(!is_place(&std::env::temp_dir().join("serene-no-such-folder")));
        assert!(!is_place(Path::new("http://serene@127.0.0.1:47813/DCIM")));
    }
}
