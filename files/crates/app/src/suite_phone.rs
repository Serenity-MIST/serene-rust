// SPDX-License-Identifier: AGPL-3.0-only

//! The phone of Serene Link as a place under This PC, like one on a cable: open it, copy and paste both ways. It is there while the
//! phone is in the home network, and comes back by itself.

use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;

use arke_core::remote::RemoteUrl;
use arke_remote::RemoteError;

use crate::shell::{OpProgress, Place, PlaceKind};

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

/// How long a copy waits for a phone that went (`PATIENCE` in Serene Link).
#[cfg(windows)]
const PATIENCE: std::time::Duration = std::time::Duration::from_secs(600);

/// Waits for the phone when one of `paths` is on it and it is away; the copy's card says so. It goes on without it when it was cancelled
/// or the phone stayed away: what comes next says why it failed. Background thread.
pub(crate) fn wait<'a>(mut paths: impl Iterator<Item = &'a Path>, progress: &OpProgress) {
    #[cfg(windows)]
    if paths.any(is_on_it) && !is_there() {
        let begun = std::time::Instant::now();
        progress.phone_away.store(true, Ordering::Relaxed);
        while !is_there() && begun.elapsed() < PATIENCE && !progress.cancel.load(Ordering::Relaxed) {
            std::thread::sleep(std::time::Duration::from_millis(200));
        }
        progress.phone_away.store(false, Ordering::Relaxed);
        log::info!("waited {:?} for the phone, there: {}", begun.elapsed(), is_there());
    }
    #[cfg(not(windows))]
    let _ = (paths.next(), progress);
}

/// Copies the file `from` to `url` when that is on the phone: Serene Link does it, and waits when the phone goes. `None`: it isn't.
/// `step` is told of more bytes that are there, and says whether to go on. Background thread.
pub(crate) fn put(from: &Path, url: &RemoteUrl, progress: &OpProgress, step: &mut dyn FnMut(u64) -> bool) -> Option<Result<(), RemoteError>> {
    if !is_on_it(&url.to_path()) {
        return None;
    }
    #[cfg(windows)]
    {
        use arke_platform::suite_put::Step;
        let mut had = 0;
        let sent = arke_platform::windows::suite_phone::send_file(&from.to_string_lossy(), &url.path, &mut |now| {
            if now != Step::Still {
                progress.phone_away.store(now == Step::Waiting, Ordering::Relaxed);
            }
            let there = if let Step::There(there) = now { there } else { had };
            let more = there.saturating_sub(had);
            had = had.max(there);
            step(more)
        });
        progress.phone_away.store(false, Ordering::Relaxed);
        Some(match sent {
            Ok(None) => Err(RemoteError::Cancelled),
            Ok(Some(200..300)) => Ok(()),
            Ok(Some(403)) => Err(RemoteError::Denied),
            Ok(Some(404 | 409)) => Err(RemoteError::NotFound),
            Ok(Some(507)) => Err(RemoteError::NoSpace),
            Ok(Some(503)) => Err(RemoteError::Away),
            Ok(Some(status)) => Err(RemoteError::Server(format!("HTTP {status}"))),
            Err(err) => {
                log::warn!("a file for the phone: {err}");
                Err(RemoteError::Away)
            }
        })
    }
    #[cfg(not(windows))]
    {
        let _ = (from, progress, step);
        None
    }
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
