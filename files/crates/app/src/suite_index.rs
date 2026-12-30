// SPDX-License-Identifier: AGPL-3.0-only

//! "This PC" searches through Serene's search service (`suite_search` in arke-platform): one file
//! index for the launcher, the taskbar and Serene Files, instead of a second one here.
//!
//! Used while the computer index of Serene Files is off, which is the default. The service knows
//! names only: sizes and dates of what it finds are read from the disk, and a search that has
//! neither a name nor an extension (`size:>1gb`) needs the own index ([`needle`]).

use std::cmp::Reverse;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

use arke_core::Fs;
use arke_core::dirsize::DirSize;
use arke_core::index::IndexHit;
use arke_core::index_query::{BestBy, NameMatch, Query};
use arke_core::rank::{Stat, hits_among, match_class};

/// The drives the service answered for when last looked.
static DRIVES: parking_lot::RwLock<Vec<char>> = parking_lot::RwLock::new(Vec::new());

/// What the service is asked for.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Needle {
    /// Names with this text.
    Text(String),
    /// Files with these extensions.
    Extensions(Vec<String>),
}

/// The part of the search text that narrows it down most, from which the service lists names;
/// what else was typed is checked on those. `None`: only the own index can answer.
pub(crate) fn needle(input: &str, query: &Query) -> Option<Needle> {
    let name = query.text.rsplit(['\\', '/']).next().unwrap_or_default();
    let words = name.split_whitespace().filter(|w| !w.starts_with('!')).map(|w| {
        w.trim_start_matches(['^', '\'']).trim_end_matches('$')
    });
    // `report*.pdf`: the longest run without a wildcard.
    let patterns = input
        .split_whitespace()
        .filter(|w| w.contains(['*', '?']) && !w.contains(':'))
        .flat_map(|w| w.split(['*', '?']));
    let longest = words
        .chain(patterns)
        .max_by_key(|w| w.chars().count())
        .filter(|w| !w.is_empty() && *w != ".");
    if let Some(text) = longest {
        return Some(Needle::Text(text.to_owned()));
    }
    (!query.ext.is_empty()).then(|| Needle::Extensions(query.ext.clone()))
}

/// Whether the service answered when last looked.
pub(crate) fn present() -> bool {
    !DRIVES.read().is_empty()
}

/// The sizes of the folders in `dir`, from the service's index. Background thread.
pub(crate) fn child_dir_sizes(dir: &Path) -> Option<Vec<(String, DirSize)>> {
    let sizes = crate::platform::sys::suite_folder_sizes(dir)?;
    Some(sizes.into_iter().map(|(name, bytes, files)| (name, DirSize { bytes, files, partial: false })).collect())
}

/// Looks which drives the service has. Background thread.
pub(crate) fn look() {
    let drives = crate::platform::sys::suite_drives();
    if *DRIVES.read() != drives {
        log::info!("global search: Serene's search service has drives {drives:?}");
        *DRIVES.write() = drives;
    }
}

/// The items that match `input` on every drive the service has. Similar names (fuzzy) can't be
/// asked for. Background thread.
pub(crate) fn hits(
    fs: &dyn Fs,
    input: &str,
    query: &Query,
    limit: usize,
    cancel: &AtomicBool,
) -> Vec<IndexHit> {
    let Some(needle) = needle(input, query).filter(|_| query.names != NameMatch::Similar) else {
        return Vec::new();
    };
    let drives = DRIVES.read().clone();
    let mut paths: Vec<PathBuf> = drives
        .into_iter()
        .flat_map(|drive| crate::platform::sys::suite_names(drive, &needle))
        .collect();
    best_first(&mut paths, &query.text);
    // Picked by date or size, each has to be read to know its place.
    let max = if query.best == BestBy::Match { limit } else { usize::MAX };
    hits_among(
        paths.iter().map(PathBuf::as_path),
        query,
        false,
        max,
        cancel,
        |path| stat(fs, path),
    )
}

/// Best names first, for only the first ones are read from the disk. System stores of old
/// component versions last.
fn best_first(paths: &mut [PathBuf], text: &str) {
    let name_part = text.rsplit(['\\', '/']).next().unwrap_or_default().trim();
    paths.sort_by_cached_key(|path| {
        let name = path.file_name().map_or_default(|n| n.to_string_lossy());
        let lower = path.to_string_lossy().to_lowercase();
        let store = ["\\winsxs\\", "\\windowsapps\\", "\\servicing\\"]
            .iter()
            .any(|dir| lower.contains(dir));
        let class = (!name_part.is_empty()).then(|| match_class(&name, name_part));
        (store, Reverse(class), lower.len())
    });
}

fn stat(fs: &dyn Fs, path: &Path) -> Option<Stat> {
    let entry = fs.stat(path).ok()?;
    Some(Stat {
        is_dir: entry.is_dir_like(),
        size: entry.size,
        modified: entry.modified,
        hidden: entry.is_hidden(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use arke_core::index_query::Clock;

    fn needle_of(input: &str) -> Option<Needle> {
        needle(input, &Query::parse(input, Clock::default()))
    }

    #[test]
    fn the_longest_word_of_the_name_is_asked_for() {
        let text = |t: &str| Some(Needle::Text(t.to_owned()));
        assert_eq!(needle_of("my report 24"), text("report"));
        assert_eq!(needle_of(r"documents\tax"), text("tax"), "the folder is checked here");
        assert_eq!(needle_of("'report"), text("report"));
        assert_eq!(needle_of("a !excluded"), text("a"));
        assert_eq!(needle_of("inv*2026.pdf"), text("2026.pdf"));
        assert_eq!(needle_of("tax ext:pdf"), text("tax"));
    }

    #[test]
    fn without_a_name_the_extensions_are_and_else_nothing() {
        assert_eq!(needle_of("ext:pdf"), Some(Needle::Extensions(vec!["pdf".into()])));
        assert_eq!(needle_of("size:>1gb"), None);
        assert_eq!(needle_of("*"), None);
    }

    #[test]
    fn better_names_come_first_and_system_stores_last() {
        let mut paths: Vec<PathBuf> = [
            r"C:\Windows\WinSxS\x\notes.txt",
            r"C:\Users\a\my notes.txt",
            r"C:\Users\a\deep\folder\notes.txt",
            r"C:\Users\a\notes.txt",
        ]
        .map(PathBuf::from)
        .to_vec();
        best_first(&mut paths, "notes");
        assert_eq!(
            paths,
            [
                r"C:\Users\a\notes.txt",
                r"C:\Users\a\deep\folder\notes.txt",
                r"C:\Users\a\my notes.txt",
                r"C:\Windows\WinSxS\x\notes.txt",
            ]
            .map(PathBuf::from)
        );
    }
}
