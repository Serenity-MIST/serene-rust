// SPDX-License-Identifier: AGPL-3.0-only

//! The file names of whole drives from Serene's search service, the one the launcher and the
//! taskbar ask: a named pipe per drive, `\\.\pipe\serene-index-C`. Serene Files needs no index of
//! its own while it runs. The service side is `plugins/serene-search` in this repository.
//!
//! The service knows names, and how big folders are, but no dates. Its pipe belongs to SYSTEM or the
//! administrators; one of the same name that belongs to anybody else isn't asked.

use std::fs::{File, OpenOptions};
use std::io::{self, Read as _, Write as _};
use std::os::windows::fs::OpenOptionsExt as _;
use std::os::windows::io::AsRawHandle as _;
use std::path::PathBuf;
use std::time::Duration;

use windows::Win32::Foundation::{
    ERROR_BROKEN_PIPE, ERROR_PIPE_BUSY, ERROR_PIPE_NOT_CONNECTED, ERROR_SUCCESS, HANDLE, HLOCAL,
    LocalFree,
};
use windows::Win32::Security::Authorization::{GetSecurityInfo, SE_KERNEL_OBJECT};
use windows::Win32::Security::{
    IsWellKnownSid, OWNER_SECURITY_INFORMATION, PSECURITY_DESCRIPTOR, PSID,
    WinBuiltinAdministratorsSid, WinLocalSystemSid,
};
use windows::Win32::Storage::FileSystem::{GetLogicalDrives, SECURITY_IDENTIFICATION};

/// The service hangs up on a longer request.
const REQUEST_MAX: usize = 4096;
/// Marks the parts of a request for a folder's names.
const MARK: char = '\u{2}';
/// Pages of the ranked reply (100 names each) read when too many names match to list them all.
const PAGES: usize = 5;

fn open(drive: char) -> Option<File> {
    let name = format!(r"\\.\pipe\serene-index-{drive}");
    for _ in 0..25 {
        let opened = OpenOptions::new()
            .read(true)
            .write(true)
            .security_qos_flags(SECURITY_IDENTIFICATION.0)
            .open(&name);
        match opened {
            Ok(pipe) => return from_the_system(&pipe).then_some(pipe),
            Err(err) if err.raw_os_error() == Some(ERROR_PIPE_BUSY.0.cast_signed()) => {
                std::thread::sleep(Duration::from_millis(5));
            }
            Err(_) => return None,
        }
    }
    None
}

/// Whether the pipe's owner is SYSTEM or the administrators, which no program of a normal user
/// can give it.
fn from_the_system(pipe: &File) -> bool {
    let mut owner = PSID::default();
    let mut descriptor = PSECURITY_DESCRIPTOR::default();
    // SAFETY: the handle is open for the whole call, the out pointers are valid; the owner points
    // into the descriptor, which is freed after its last use.
    unsafe {
        let got = GetSecurityInfo(
            HANDLE(pipe.as_raw_handle()),
            SE_KERNEL_OBJECT,
            OWNER_SECURITY_INFORMATION,
            Some(&raw mut owner),
            None,
            None,
            None,
            Some(&raw mut descriptor),
        );
        if got != ERROR_SUCCESS {
            return false;
        }
        let ours = IsWellKnownSid(owner, WinLocalSystemSid).as_bool()
            || IsWellKnownSid(owner, WinBuiltinAdministratorsSid).as_bool();
        LocalFree(Some(HLOCAL(descriptor.0)));
        ours
    }
}

fn ask(drive: char, request: &str) -> Option<String> {
    let mut pipe = open(drive)?;
    pipe.write_all(request.as_bytes()).ok()?;
    let mut reply = Vec::new();
    let mut chunk = vec![0u8; 1 << 16];
    loop {
        match pipe.read(&mut chunk) {
            Ok(0) => break,
            Ok(n) => reply.extend_from_slice(chunk.get(..n)?),
            // The service ends its reply by hanging up.
            Err(err) if hung_up(&err) => break,
            Err(_) => return None,
        }
    }
    Some(String::from_utf8_lossy(&reply).into_owned())
}

fn hung_up(err: &io::Error) -> bool {
    [ERROR_BROKEN_PIPE, ERROR_PIPE_NOT_CONNECTED]
        .iter()
        .any(|code| err.raw_os_error() == Some(code.0.cast_signed()))
}

/// The drives the service answers for. Touches no drive, so none is woken. Background thread.
pub fn drives() -> Vec<char> {
    // SAFETY: no arguments.
    let mask = unsafe { GetLogicalDrives() };
    ('A'..='Z')
        .enumerate()
        .filter(|(bit, _)| mask & (1 << bit) != 0)
        .map(|(_, letter)| letter)
        .filter(|&letter| open(letter).is_some())
        .collect()
}

/// Everything on `drive` with `text` in its name; the best few hundred when there is more than the
/// service lists. Background thread.
pub fn named(drive: char, text: &str) -> Vec<PathBuf> {
    let text = text.to_lowercase();
    if text.is_empty() || text.contains(['\n', MARK]) {
        return Vec::new();
    }
    let request = format!("{MARK}{drive}:\\{MARK}{MARK}{text}");
    if request.len() > REQUEST_MAX {
        return Vec::new();
    }
    if let Some(paths) = ask(drive, &request).as_deref().and_then(listed) {
        return paths;
    }
    // Too many: the ranked reply, a page at a time.
    let mut out = Vec::new();
    for page in 1..=PAGES {
        let Some(reply) = ask(drive, &format!("page:{page} {text}")) else {
            break;
        };
        let (paths, more) = ranked(&reply);
        out.extend(paths);
        if !more {
            break;
        }
    }
    out
}

/// Every file on `drive` with one of these extensions (no dot). Background thread.
pub fn with_extension(drive: char, extensions: &[String]) -> Vec<PathBuf> {
    let request = format!("{MARK}{drive}:\\{MARK}{}", extensions.join(","));
    if extensions.is_empty() || request.len() > REQUEST_MAX {
        return Vec::new();
    }
    ask(drive, &request)
        .as_deref()
        .and_then(listed)
        .unwrap_or_default()
}

/// Name, bytes and number of files of each folder right in `folder`, from the sizes the service keeps. `None`: it can't tell, or not
/// yet. Background thread.
pub fn folder_sizes(folder: &std::path::Path) -> Option<Vec<(String, u64, u64)>> {
    let text = folder.to_str()?;
    let mut chars = text.chars();
    let drive = chars.next()?.to_ascii_uppercase();
    if !drive.is_ascii_alphabetic() || chars.next() != Some(':') || text.contains(['\n', MARK]) {
        return None;
    }
    let request = format!("{MARK}{MARK}sizes{MARK}{text}");
    if request.len() > REQUEST_MAX {
        return None;
    }
    sizes(&ask(drive, &request)?)
}

fn sizes(reply: &str) -> Option<Vec<(String, u64, u64)>> {
    let (first, lines) = reply.split_once('\n')?;
    if first.strip_prefix(MARK)? != "sizes" {
        return None;
    }
    let one = |line: &str| {
        let mut parts = line.splitn(3, '\t');
        let (bytes, files) = (parts.next()?.parse().ok()?, parts.next()?.parse().ok()?);
        Some((parts.next()?.to_owned(), bytes, files))
    };
    lines.lines().map(one).collect()
}

/// The paths of a reply that lists everything asked for; `None` when it isn't one.
fn listed(reply: &str) -> Option<Vec<PathBuf>> {
    let (first, paths) = reply.split_once('\n')?;
    let first = first.strip_prefix(MARK)?;
    matches!(first, "named" | "named all" | "ok")
        .then(|| paths.lines().filter(|l| !l.is_empty()).map(PathBuf::from).collect())
}

/// The paths of a ranked reply, and whether it has another page.
fn ranked(reply: &str) -> (Vec<PathBuf>, bool) {
    let mut more = false;
    let mut paths = Vec::new();
    for line in reply.lines() {
        if line.starts_with("... ") {
            more = true;
        } else if !line.is_empty() && !line.starts_with('\u{1}') {
            paths.push(PathBuf::from(line));
        }
    }
    (paths, more)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_list_needs_its_first_line() {
        let all = Some(vec![PathBuf::from(r"C:\a"), PathBuf::from(r"C:\b c")]);
        assert_eq!(listed("\u{2}named all\nC:\\a\nC:\\b c"), all);
        assert_eq!(listed("\u{2}ok\nC:\\a\nC:\\b c\n"), all);
        assert_eq!(listed("\u{2}named\n"), Some(Vec::new()));
        assert_eq!(listed("C:\\a\nC:\\b c"), None, "a ranked reply");
        assert_eq!(listed(""), None, "too many");
    }

    #[test]
    fn sizes_need_their_first_line_too() {
        let all = Some(vec![("My docs".to_owned(), 10, 2), ("Empty".to_owned(), 0, 0)]);
        assert_eq!(sizes("\u{2}sizes\n10\t2\tMy docs\n0\t0\tEmpty\n"), all);
        assert_eq!(sizes("\u{2}soon\n"), None);
        assert_eq!(sizes("\u{2}ok\n"), None, "a service from before it");
    }

    #[test]
    fn a_ranked_reply_says_whether_there_is_more() {
        let one = vec![PathBuf::from(r"C:\a")];
        assert_eq!(ranked("C:\\a\n"), (one.clone(), false));
        assert_eq!(ranked("C:\\a\n... 7 more (page:2)\n"), (one, true));
    }

    #[test]
    fn no_service_means_no_names() {
        assert!(named('?', "report").is_empty());
        assert!(named('C', "").is_empty());
        assert!(with_extension('C', &[]).is_empty());
    }
}
