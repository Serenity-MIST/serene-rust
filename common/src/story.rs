//! `%LOCALAPPDATA%\Serene\story.log`: what the parts of Serene did, in one file and in order: starts, the end of a session, pins, opened
//! apps. For a trouble that shows only on somebody's own PC; "Save logs" takes it along. No names of documents go in here.
use std::{fs, io::Write, path::{Path, PathBuf}, time::{SystemTime, UNIX_EPOCH}};

/// Then it becomes `story-before.log` and a new one begins: weeks of use, and never more than two of them.
const MOST: u64 = 512 << 10;

fn file() -> Option<PathBuf> { std::env::var_os("LOCALAPPDATA").map(|d| Path::new(&d).join("Serene").join("story.log")) }

fn add(file: &Path, line: &str) {
    if fs::metadata(file).is_ok_and(|m| m.len() > MOST) { let _ = fs::rename(file, file.with_file_name("story-before.log")); }
    let _ = file.parent().map(fs::create_dir_all);
    // one write of a whole line: several programs share the file
    if let Ok(mut f) = fs::File::options().create(true).append(true).open(file) { let _ = f.write_all(format!("{}\n", line.replace(['\r', '\n'], " ")).as_bytes()); }
}

/// One line, with the time and the part that says it. Nothing from a unit test: that would write into the folder of whoever runs it.
pub fn tell(part: &str, what: &str) {
    if std::env::var_os("CARGO_MANIFEST_DIR").is_some() { return; }
    let now = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
    if let Some(f) = file() { add(&f, &format!("[{now}] {part}: {what}")); }
}

/// A part starts: its version, how long Windows runs already, and whether it has administrator rights.
pub fn started(part: &str) {
    let up = unsafe { windows_sys::Win32::System::SystemInformation::GetTickCount64() } / 1000;
    tell(part, &format!("starts, {}, Windows runs for {up} s, administrator: {}, process {}", env!("SERENE_VERSION"), crate::proc::elevated(), std::process::id()));
}

#[cfg(test)]
#[test]
fn lines_stay_whole_and_the_file_stays_small() {
    let dir = std::env::temp_dir().join(format!("serene-story-{}", std::process::id()));
    let f = dir.join("story.log");
    add(&f, "one\r\ntwo");
    add(&f, "three");
    assert_eq!(fs::read_to_string(&f).unwrap(), "one  two\nthree\n");
    fs::write(&f, vec![b'x'; MOST as usize + 1]).unwrap();
    add(&f, "new");
    assert_eq!(fs::read_to_string(&f).unwrap(), "new\n");
    assert!(dir.join("story-before.log").exists());
    fs::remove_dir_all(&dir).unwrap();
}
