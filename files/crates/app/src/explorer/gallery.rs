// SPDX-License-Identifier: AGPL-3.0-only

//! The Gallery: every picture and video of this computer's Pictures and Videos folders and of the owner's phone in one wall, the newest
//! first (`view/gallery.rs` draws it).
//!
//! It is a tab of its own as the shelf's list is (`shelf_ops.rs`): a pane's search results with files from many folders for hits, so
//! opening, selecting, dragging, the menus and Quick Look work on them, and the search box narrows them. The files of the phone are where
//! they are, on the phone: one is fetched when it is opened or copied.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, SystemTime};

use arke_core::filetype::{FileKind, file_kind};
use arke_core::{Entry, EntryKind, Fs, SearchHit, SearchResults};
use gpui::{Context, Pixels, Subscription, Task, px};

use super::search_select::Fresh;
use super::{Explorer, spawn_thread};
use crate::phone_files;
use crate::shell::{KnownFolder, PlaceKind, Shell};

/// The place in the sidebar that stands for it: no path on the disk, nor anywhere else (`arke_core::site`).
pub(crate) const PLACE: &str = "archive://gallery";

/// Whether `path` is the Gallery's place in the sidebar.
pub(crate) fn is_gallery(path: &Path) -> bool {
    path.as_os_str() == PLACE
}

/// More pictures than this are not looked for: something else is in that folder.
const MOST: usize = 200_000;
/// Pictures come in bunches: how long it stays quiet before the folders are looked through again.
const QUIET: Duration = Duration::from_millis(1500);

/// A pane's Gallery. Dropping it ends the thread that looks through the folders.
pub(crate) struct Gallery {
    /// All of it, the newest first.
    all: Arc<Vec<Arc<SearchHit>>>,
    looked: bool,
    again: flume::Sender<()>,
    stop: Arc<AtomicBool>,
    _task: Task<()>,
    /// As laid out last: tiles in a row, and how big one is.
    pub(super) cols: usize,
    pub(super) tile: Pixels,
    pub(super) shown_month: std::cell::Cell<Option<(u16, u8)>>,
}

impl Drop for Gallery {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        let _ = self.again.try_send(());
    }
}

/// When a picture is from: one on the phone knows when it was taken, for the others it is when they were changed last, which a copy
/// keeps.
pub(super) fn taken(hit: &SearchHit) -> Option<SystemTime> {
    if crate::suite_phone::is_on_it(Path::new(&*hit.rel)) {
        hit.entry.created.or(hit.entry.modified)
    } else {
        hit.entry.modified
    }
}

fn is_shot(entry: &Entry) -> bool {
    entry.kind == EntryKind::File && matches!(file_kind(entry), FileKind::Image | FileKind::Video) && entry.extension() != "ico" && entry.extension() != "svg"
}

/// The pictures and videos in `folders` and below them, less hidden ones. Background thread.
fn on_this_pc(fs: &dyn Fs, folders: &[PathBuf], stop: &AtomicBool) -> Vec<Arc<SearchHit>> {
    let (mut found, mut left, mut seen) = (Vec::new(), folders.to_vec(), HashSet::new());
    while let Some(folder) = left.pop() {
        if !seen.insert(arke_core::path::key(&folder)) {
            continue;
        }
        let Ok(items) = fs.read_dir(&folder) else {
            continue;
        };
        for entry in items.flatten() {
            if stop.load(Ordering::Relaxed) || found.len() >= MOST {
                return found;
            }
            if entry.is_hidden() {
                continue;
            }
            let path = folder.join(&*entry.name);
            if entry.kind == EntryKind::Dir {
                left.push(path);
            } else if is_shot(&entry) {
                found.push(Arc::new(SearchHit { rel: Arc::from(path.to_string_lossy()), entry, snippet: None }));
            }
        }
    }
    found
}

/// Both together, the newest first. A picture of the phone that was copied here is shown once.
fn together(mut here: Vec<Arc<SearchHit>>, phone: &[phone_files::Shot]) -> Vec<Arc<SearchHit>> {
    let copied: HashSet<(String, u64)> = here.iter().map(|h| (h.entry.name.to_lowercase(), h.entry.size)).collect();
    here.extend(
        phone
            .iter()
            .filter(|s| !copied.contains(&(s.entry.name.to_lowercase(), s.entry.size)))
            .map(|s| Arc::new(SearchHit { rel: Arc::clone(&s.path), entry: s.entry.clone(), snippet: None })),
    );
    here.sort_by_cached_key(|hit| (std::cmp::Reverse(taken(hit)), Arc::clone(&hit.rel)));
    here
}

fn folders(shell: &dyn Shell) -> Vec<PathBuf> {
    let wanted = |kind| matches!(kind, PlaceKind::Folder(KnownFolder::Pictures | KnownFolder::Videos));
    shell.load_places().into_iter().filter(|p| wanted(p.kind)).map(|p| p.path).collect()
}

impl Explorer {
    /// The pane is the Gallery.
    pub(crate) const fn shows_gallery(&self) -> bool {
        self.search.gallery.is_some()
    }

    /// The pane lists the shelf itself: [`Self::shows_shelf`] is true for the Gallery too, which is such a list.
    pub(crate) const fn shows_shelf_itself(&self) -> bool {
        self.shows_shelf() && !self.shows_gallery()
    }

    /// What the list in the folder's place is called.
    pub(crate) fn list_title(&self) -> String {
        if self.shows_gallery() { t!("suite.gallery").into_owned() } else { t!("shelf.title").into_owned() }
    }

    pub(crate) const fn list_icon(&self) -> crate::assets::Icon {
        if self.shows_gallery() { crate::assets::Icon::ViewPhotos } else { crate::assets::Icon::Shelf }
    }

    /// Makes this pane the Gallery.
    pub(crate) fn show_gallery(&mut self, cx: &mut Context<Self>) {
        if self.shows_shelf() {
            return;
        }
        self.reset_filter(cx);
        let (again, asked) = flume::bounded::<()>(1);
        let (tx, rx) = flume::unbounded::<Vec<Arc<SearchHit>>>();
        let stop = Arc::new(AtomicBool::new(false));
        let (fs, shell) = (Arc::clone(&self.services.fs), Arc::clone(&self.services.shell));
        let (stopped, ping) = (Arc::clone(&stop), again.clone());
        spawn_thread("gallery", move || {
            let folders = folders(shell.as_ref());
            // Held for as long as the Gallery is there.
            let _watches: Vec<_> = folders
                .iter()
                .filter_map(|folder| {
                    let ping = ping.clone();
                    fs.watch_tree(folder, Box::new(move |_| _ = ping.try_send(()))).ok()
                })
                .collect();
            drop(ping);
            let mut first = true;
            loop {
                phone_files::read_again();
                let phone = phone_files::shots();
                let phone = phone.as_ref().map_or(&[][..], |s| &s.all[..]);
                // What the phone has is known at once, a big folder on a hard disk takes a while.
                if std::mem::take(&mut first) && !phone.is_empty() && tx.send(together(Vec::new(), phone)).is_err() {
                    return;
                }
                let here = on_this_pc(fs.as_ref(), &folders, &stopped);
                if stopped.load(Ordering::Relaxed) || tx.send(together(here, phone)).is_err() || asked.recv().is_err() {
                    return;
                }
                while !stopped.load(Ordering::Relaxed) && asked.recv_timeout(QUIET).is_ok() {}
                if stopped.load(Ordering::Relaxed) {
                    return;
                }
            }
        });
        let task = cx.spawn(async move |this, cx| {
            while let Ok(all) = rx.recv_async().await {
                let told = this.update(cx, |this, cx| {
                    let Some(gallery) = &mut this.search.gallery else {
                        return;
                    };
                    let why = if std::mem::replace(&mut gallery.looked, true) { Fresh::Changed } else { Fresh::Query };
                    gallery.all = Arc::new(all);
                    this.list_gallery(why, cx);
                });
                if told.is_err() {
                    return;
                }
            }
        });
        self.search.gallery = Some(Gallery {
            all: Arc::default(),
            looked: false,
            again,
            stop,
            _task: task,
            cols: 1,
            tile: px(160.),
            shown_month: std::cell::Cell::default(),
        });
        self.search.shelf = Some(Subscription::new(|| {}));
        self.locked = true;
        self.set_search_mode(true, cx);
        cx.notify();
    }

    /// The folders and the phone's list are looked through again.
    pub(crate) fn look_again(&self) {
        if let Some(gallery) = &self.search.gallery {
            let _ = gallery.again.try_send(());
        }
    }

    /// Where the tiles are, for the marquee.
    pub(super) fn gallery_tiles(&self) -> Option<super::marquee::Tiles> {
        let (gallery, gap) = (self.search.gallery.as_ref()?, crate::theme::photo_gap());
        let line = gallery.tile + gap;
        Some(super::marquee::Tiles { across: gallery.cols, left: crate::theme::list_inset(), width: gallery.tile, gap, line })
    }

    /// Lists the Gallery less what the box's text leaves out.
    pub(super) fn list_gallery(&mut self, why: Fresh, cx: &mut Context<Self>) {
        let Some(gallery) = &self.search.gallery else {
            return;
        };
        let (all, looked) = (Arc::clone(&gallery.all), gallery.looked);
        let query = self.search_query();
        let hits = if self.nothing_to_search() {
            all
        } else {
            let entries: Vec<Entry> = all.iter().map(|hit| hit.entry.clone()).collect();
            // Files in different folders have the same name; the text a name is kept in is its own.
            let place = |entry: &Entry| Arc::as_ptr(&entry.name).cast::<u8>().addr();
            let of: HashMap<usize, usize> = entries.iter().enumerate().map(|(ix, entry)| (place(entry), ix)).collect();
            let found = super::tagging::find(&entries, &query, None, false).entries;
            let mut kept: Vec<usize> = found.iter().filter_map(|entry| of.get(&place(entry)).copied()).collect();
            kept.sort_unstable();
            Arc::new(kept.into_iter().map(|ix| Arc::clone(&all[ix])).collect())
        };
        let count = u32::try_from(hits.len()).unwrap_or(u32::MAX);
        let results = SearchResults {
            generation: self.search.service.current_gen(),
            root: PathBuf::new(),
            matched: count,
            similar: 0,
            hits,
            scanned: u64::from(count),
            errors: 0,
            searching: !looked,
            truncated: false,
            contents: false,
            read: 0,
            unread: 0,
            missing: 0,
        };
        if self.show_search_results(results, why) {
            cx.notify();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::UNIX_EPOCH;

    fn at(secs: u64) -> Option<SystemTime> {
        Some(UNIX_EPOCH + Duration::from_secs(secs))
    }

    #[test]
    fn the_newest_comes_first_and_a_copied_one_once() {
        let here = |name: &str, size, secs| {
            let entry = Entry::new(name, EntryKind::File, size, at(secs), 0);
            Arc::new(SearchHit { rel: format!("C:\\Pictures\\{name}").into(), entry, snippet: None })
        };
        let there = |name: &str, size, secs| {
            let mut entry = Entry::new(name, EntryKind::File, size, at(1), 0);
            entry.created = at(secs);
            phone_files::Shot { path: format!("http://serene@127.0.0.1:47813/DCIM/{name}").into(), video: false, entry }
        };
        let all = together(vec![here("old.jpg", 1, 10), here("both.jpg", 7, 30)], &[there("new.jpg", 2, 40), there("BOTH.jpg", 7, 30), there("mid.jpg", 7, 20)]);
        let names: Vec<_> = all.iter().map(|h| &*h.entry.name).collect();
        assert_eq!(names, ["new.jpg", "both.jpg", "mid.jpg", "old.jpg"]);
    }

    #[test]
    fn its_place_is_nowhere_on_the_disk() {
        assert!(arke_core::site::off_disk(Path::new(PLACE)) && is_gallery(Path::new(PLACE)) && !is_gallery(Path::new("C:\\")));
        assert_eq!(arke_core::site::site_of(Path::new(PLACE)), arke_core::site::Site::Unknown);
    }
}
