// SPDX-License-Identifier: AGPL-3.0-only

//! The phone of Serene Link as a place under This PC, like one on a cable: open it, copy and paste both ways. It is there while the
//! phone is in the home network, and comes back by itself.

use std::path::{Path, PathBuf};

use crate::shell::{Place, PlaceKind};

/// Where Serene Link shows its storage (`common/src/phone.rs` in the shell).
pub(crate) const FILES: &str = "http://serene@127.0.0.1:47813/";

/// The phone's name; the last one stays for tabs on a phone that went.
static NAME: parking_lot::Mutex<Option<String>> = parking_lot::Mutex::new(None);

/// The phone, while it is connected.
pub(crate) fn place() -> Option<Place> {
    let label = connected()?;
    *NAME.lock() = Some(label.clone());
    Some(Place {
        label,
        path: PathBuf::from(FILES),
        kind: PlaceKind::Phone,
    })
}

/// A folder or a file on the phone, as the taskbar, the search and Settings ask for it on the command line.
pub(crate) fn is_on_it(path: &Path) -> bool {
    path.to_str().is_some_and(|path| {
        // Its storage itself is also written without the slash.
        path.starts_with(FILES) || path == FILES.trim_end_matches('/')
    })
}

/// What to call `path` when it is the phone's storage itself.
pub(crate) fn name(path: &Path) -> Option<String> {
    let path = path.to_str()?.trim_end_matches(['/', '\\']);
    (path == FILES.trim_end_matches('/')).then(|| {
        NAME.lock()
            .clone()
            .unwrap_or_else(|| t!("suite.phone").into_owned())
    })
}

/// The Gallery's place above the drives.
pub(crate) fn gallery() -> Place {
    Place {
        label: t!("suite.gallery").into_owned(),
        path: PathBuf::from(crate::explorer::gallery::PLACE),
        kind: PlaceKind::Gallery,
    }
}

/// The small picture the phone makes of a file of its own; `None` for a path that isn't on it. Background thread.
pub(crate) fn small_picture(path: &Path) -> Option<std::io::Result<Option<Vec<u8>>>> {
    let _on_it = arke_core::site::canonical(path.to_path_buf()).to_str()?.strip_prefix(FILES.trim_end_matches('/'))?.to_owned();
    #[cfg(windows)]
    return Some(arke_platform::windows::suite_phone::small_picture(&_on_it));
    #[cfg(not(windows))]
    None
}

/// Whether the phone is connected now.
pub(crate) fn is_there() -> bool {
    connected().is_some()
}

fn connected() -> Option<String> {
    #[cfg(windows)]
    return arke_platform::windows::suite_phone::connected();
    #[cfg(not(windows))]
    None
}

/// Copies these to the phone's Download folder. Serene Link does it, and says when it is done.
pub(crate) fn send(targets: &[(PathBuf, bool)]) {
    #[cfg(windows)]
    {
        let Some(link) = std::env::var_os("ProgramFiles").map(|p| PathBuf::from(p).join(r"serenebar\serene-link.exe")) else {
            return;
        };
        let started = std::process::Command::new(link)
            .arg("--send")
            .args(targets.iter().map(|t| &t.0))
            .spawn();
        if let Err(err) = started {
            log::warn!("serene-link --send: {err}");
        }
    }
    #[cfg(not(windows))]
    let _ = targets;
}

/// Lists the places again when the phone comes or goes.
#[cfg(windows)]
pub(crate) fn follow(cx: &gpui::App) {
    let (tx, rx) = flume::bounded(1);
    let Some(watch) = arke_platform::windows::suite_phone::watch(move || {
        let _ = tx.try_send(());
    }) else {
        return;
    };
    cx.spawn(async move |cx| {
        let _watch = watch;
        let mut was = connected();
        let read = || cx.background_executor().spawn(async { crate::phone_files::read_again() });
        read().await;
        cx.update(crate::workspace::phone_pictures_changed_everywhere);
        let mut list = arke_platform::windows::suite_phone::index_turn();
        while rx.recv_async().await.is_ok() {
            let now = connected();
            if now != was {
                was = now;
                cx.update(crate::workspace::reload_places_everywhere);
            }
            let turn = arke_platform::windows::suite_phone::index_turn();
            if turn != list {
                list = turn;
                read().await;
                cx.update(crate::workspace::phone_pictures_changed_everywhere);
            }
        }
    })
    .detach();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_storage_itself_has_the_phones_name() {
        *NAME.lock() = Some("Pixel".into());
        assert!(is_on_it(Path::new("http://serene@127.0.0.1:47813")));
        assert!(is_on_it(Path::new("http://serene@127.0.0.1:47813/DCIM")));
        assert!(!is_on_it(Path::new("http://serene@127.0.0.1:478130/DCIM")));
        assert_eq!(name(Path::new("http://serene@127.0.0.1:47813/")).as_deref(), Some("Pixel"));
        assert_eq!(name(Path::new("http://serene@127.0.0.1:47813/DCIM")), None);
        assert_eq!(name(Path::new("http://nas/")), None);
        assert!(is_on_it(Path::new("http://serene@127.0.0.1:47813/DCIM")) && !is_on_it(Path::new("http://nas/")));
        let url = arke_core::remote::RemoteUrl::from_path(Path::new(FILES)).unwrap();
        assert_eq!(url.to_path(), PathBuf::from(FILES), "as the app writes it itself");
    }
}
