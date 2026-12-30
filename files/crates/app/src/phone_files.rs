// SPDX-License-Identifier: AGPL-3.0-only

//! The pictures and videos of the owner's phone, from the list that Serene Link keeps on this computer: for the Gallery, and for the
//! phone's folders above Pictures and Videos. Nothing is copied here but the small pictures shown.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use arke_core::{Entry, EntryKind};

/// A picture or a video on the phone.
#[derive(Clone, Debug)]
pub(crate) struct Shot {
    /// Where Serene Files opens it.
    pub(crate) path: Arc<str>,
    pub(crate) video: bool,
    /// Created: when it was taken.
    pub(crate) entry: Entry,
}

/// A folder of the phone with pictures or videos right in it.
#[derive(Clone, Debug)]
pub(crate) struct Album {
    pub(crate) path: PathBuf,
    pub(crate) name: String,
    pub(crate) items: usize,
    /// The newest one, for its cover.
    pub(crate) newest: Entry,
}

/// What is known of the phone's pictures.
#[derive(Default, Debug)]
pub(crate) struct Shots {
    pub(crate) all: Vec<Shot>,
    pub(crate) pictures: Vec<Album>,
    pub(crate) videos: Vec<Album>,
}

static KEPT: parking_lot::RwLock<Option<Arc<Shots>>> = parking_lot::RwLock::new(None);

/// What was read last. Memory only.
pub(crate) fn shots() -> Option<Arc<Shots>> {
    KEPT.read().clone()
}

/// Reads the list again. Background thread.
pub(crate) fn read_again() {
    #[cfg(windows)]
    let text = std::fs::read_to_string(arke_platform::windows::suite_phone::index_file()).unwrap_or_default();
    #[cfg(not(windows))]
    let text = String::new();
    let shots = read(&text, crate::suite_phone::FILES);
    *KEPT.write() = (!shots.all.is_empty()).then(|| Arc::new(shots));
}

/// The lines are the app's (`Index.kt`): kind, size, changed, taken, path. The first one is not a file.
fn read(text: &str, root: &str) -> Shots {
    let root = root.trim_end_matches('/');
    let time = |secs: &str| secs.parse().ok().filter(|s| *s > 0).map(|s| UNIX_EPOCH + Duration::from_secs(s));
    let all: Vec<Shot> = text
        .lines()
        .skip(1)
        .filter_map(|line| {
            let mut parts = line.splitn(5, '\t');
            let video = match parts.next()? {
                "i" => false,
                "v" => true,
                _ => return None,
            };
            let size = parts.next()?.parse().ok()?;
            let changed: Option<SystemTime> = time(parts.next()?);
            let taken = time(parts.next()?);
            let path = parts.next().filter(|p| p.starts_with('/'))?;
            let mut entry = Entry::new(path.rsplit('/').next()?, EntryKind::File, size, changed, 0);
            entry.created = taken.or(changed);
            Some(Shot { path: format!("{root}{path}").into(), video, entry })
        })
        .collect();
    let (pictures, videos) = (albums(&all, false), albums(&all, true));
    Shots { all, pictures, videos }
}

/// The folders with pictures, or with videos, the one with the newest first.
fn albums(all: &[Shot], video: bool) -> Vec<Album> {
    let mut by_folder: HashMap<&str, Album> = HashMap::new();
    for shot in all.iter().filter(|s| s.video == video) {
        let Some((folder, _)) = shot.path.rsplit_once('/') else {
            continue;
        };
        let album = by_folder.entry(folder).or_insert_with(|| Album {
            path: PathBuf::from(folder),
            name: folder.rsplit('/').next().unwrap_or_default().to_owned(),
            items: 0,
            newest: shot.entry.clone(),
        });
        album.items += 1;
        if shot.entry.created > album.newest.created {
            album.newest = shot.entry.clone();
        }
    }
    let mut albums: Vec<Album> = by_folder.into_values().collect();
    albums.sort_by(|a, b| b.newest.created.cmp(&a.newest.created).then_with(|| a.path.cmp(&b.path)));
    albums
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_phones_folders_come_with_the_newest_first() {
        let text = "7.1\ni\t5\t100\t90\t/DCIM/Camera/a.jpg\ni\t5\t100\t95\t/DCIM/Camera/b c.jpg\nv\t9\t300\t0\t/DCIM/Camera/s.mp4\ni\t5\t200\t0\t/Pictures/Screenshots/x.png\n-\t5\t500\t0\t/Download/y.pdf\ni\tbroken\n";
        let shots = read(text, "http://serene@127.0.0.1:47813/");
        assert_eq!(shots.all.len(), 4);
        assert_eq!(&*shots.all[1].path, "http://serene@127.0.0.1:47813/DCIM/Camera/b c.jpg");
        let named: Vec<_> = shots.pictures.iter().map(|a| (a.name.as_str(), a.items, &*a.newest.name)).collect();
        assert_eq!(named, [("Screenshots", 1, "x.png"), ("Camera", 2, "b c.jpg")]);
        assert_eq!(shots.videos.len(), 1);
        assert!(read("", "http://x/").all.is_empty());
    }
}
