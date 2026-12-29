//! `serenebar-taskband\\story.log`: when a pin was made, taken away or found missing at a start, for a pin that is gone afterwards.
use super::*;

/// Lines that are kept: some weeks of use.
const MOST: usize = 200;

fn file() -> PathBuf { appdata_file(r"serenebar-taskband\story.log") }

fn add(old: &str, line: &str) -> String {
    let skip = (old.lines().count() + 1).saturating_sub(MOST);
    old.lines().skip(skip).chain([line]).map(|l| format!("{l}\n")).collect()
}

pub(super) fn tell(line: &str) {
    if cfg!(test) { return; } // the tests make pins too, not in the folder of whoever runs them
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let old = std::fs::read_to_string(file()).unwrap_or_default();
    let _ = std::fs::create_dir_all(appdata_file("serenebar-taskband"));
    let _ = serene_common::files::save(file(), add(&old, &format!("[{now}] {line}")));
}

/// The names of the shortcuts, for a line.
pub(super) fn names(files: &[PathBuf]) -> String {
    files.iter().map(|f| f.file_stem().unwrap_or_default().to_string_lossy().into_owned()).collect::<Vec<_>>().join(", ")
}

#[cfg(test)]
#[test]
fn the_oldest_lines_go() {
    let mut all = String::new();
    for i in 0..MOST + 5 { all = add(&all, &i.to_string()); }
    assert_eq!((all.lines().count(), all.lines().next()), (MOST, Some("5")));
    assert_eq!(names(&[PathBuf::from(r"C:\a\Chrome.lnk"), PathBuf::from("b.lnk")]), "Chrome, b");
}
