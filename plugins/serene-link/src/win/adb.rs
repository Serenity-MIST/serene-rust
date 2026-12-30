//! adb, Android's own tool, only to start the phone's helper (`helper.rs`). It is packed into this program (`build.rs`) and put beside our
//! data when it is needed, so nothing is downloaded.
use sha2::{Digest, Sha256};
use std::{io::Read, os::windows::process::CommandExt, path::{Path, PathBuf}, process::Command, time::{Duration, Instant}};

include!(concat!(env!("OUT_DIR"), "/adb.rs"));

/// Our own adb server, beside one that a programmer may have running.
const PORT: &str = "47814";
const NO_WINDOW: u32 = 0x0800_0000;

fn sum(b: &[u8]) -> String { Sha256::digest(b).iter().map(|b| format!("{b:02x}")).collect() }

/// The folder with adb.exe, each part checked. None: this build has none, or the disk is full.
pub fn tools() -> Option<PathBuf> {
    let dir = super::folder().join("adb");
    // up to 0.1.5 it was downloaded, together with the program for the phone's screen
    let _ = std::fs::remove_dir_all(super::folder().join("screen"));
    unpack(&dir).then_some(dir)
}

fn unpack(dir: &Path) -> bool {
    !ADB.is_empty() && std::fs::create_dir_all(dir).is_ok() && ADB.iter().all(|(name, known, packed)| {
        let to = dir.join(name);
        if std::fs::read(&to).is_ok_and(|b| sum(&b) == *known) { return true; }
        let mut b = vec![];
        lzma_rust2::XzReader::new(*packed, false).read_to_end(&mut b).is_ok() && sum(&b) == *known && std::fs::write(&to, b).is_ok()
    })
}

/// What adb says, for at most `wait`.
pub fn run(tools: &Path, args: &[&str], wait: Duration) -> String {
    let out = tools.join("said.txt");
    let Ok(f) = std::fs::File::create(&out) else { return String::new() };
    let Ok(both) = f.try_clone() else { return String::new() };
    // into a file: the server it starts keeps a pipe open for ever
    let Ok(mut c) = Command::new(tools.join("adb.exe")).args(args).env("ANDROID_ADB_SERVER_PORT", PORT).stdin(std::process::Stdio::null()).stdout(f).stderr(both).creation_flags(NO_WINDOW).spawn() else { return String::new() };
    let until = Instant::now() + wait;
    while Instant::now() < until && matches!(c.try_wait(), Ok(None)) { std::thread::sleep(Duration::from_millis(50)); }
    let _ = c.kill();
    let _ = c.wait();
    String::from_utf8_lossy(&std::fs::read(&out).unwrap_or_default()).into_owned()
}
