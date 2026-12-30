// SPDX-License-Identifier: AGPL-3.0-only

//! The phone that Serene Link connects to this computer over the home network. Its storage is a WebDAV server on this computer
//! (`plugins/serene-link/src/tunnel.rs` in the shell's repository), the password for it is in the Credential Manager where a saved
//! location's is, and its name and whether it is there stand in the registry.

use arke_core::wide;
use windows::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_DWORD, RRF_RT_REG_SZ, RegGetValueW};
use windows::core::PCWSTR;

const KEY: &str = r"Software\Serene\Link";

/// The phone's name, while it is connected.
pub fn connected() -> Option<String> {
    let key = wide(KEY);
    let (name, online) = (wide("Name"), wide("Online"));
    let (mut on, mut len) = (0u32, size_of::<u32>() as u32);
    // SAFETY: a read of one DWORD into `on`; the strings are NUL-terminated.
    let read = unsafe {
        RegGetValueW(HKEY_CURRENT_USER, PCWSTR(key.as_ptr()), PCWSTR(online.as_ptr()), RRF_RT_REG_DWORD, None, Some((&raw mut on).cast()), Some(&raw mut len))
    };
    if read.ok().is_err() || on == 0 {
        return None;
    }
    let mut buf = vec![0u16; 256];
    let mut bytes = (buf.len() * 2) as u32;
    // SAFETY: the strings are NUL-terminated; buf has `bytes` writable bytes.
    let read = unsafe {
        RegGetValueW(HKEY_CURRENT_USER, PCWSTR(key.as_ptr()), PCWSTR(name.as_ptr()), RRF_RT_REG_SZ, None, Some(buf.as_mut_ptr().cast()), Some(&raw mut bytes))
    };
    read.ok().ok()?;
    let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    Some(String::from_utf16_lossy(&buf[..end])).filter(|name| !name.is_empty())
}

/// Tells when that may have changed, until it is dropped.
pub struct Watch {
    _registry: super::reg_watch::RegistryWatch,
}

/// Starts to watch; `changed` is called on a thread of its own.
pub fn watch(changed: impl Fn() + Send + 'static) -> Option<Watch> {
    let keys = vec![(KEY.to_owned(), false), (r"Software\Serene".to_owned(), false), ("Software".to_owned(), false)];
    super::reg_watch::RegistryWatch::start("serene-phone", keys, changed).map(|registry| Watch { _registry: registry })
}

/// Another number each time that list is a new one.
pub fn index_turn() -> u32 {
    let (key, name) = (wide(KEY), wide("Turn"));
    let (mut turn, mut len) = (0u32, size_of::<u32>() as u32);
    // SAFETY: a read of one DWORD into `turn`; the strings are NUL-terminated.
    let read = unsafe {
        RegGetValueW(HKEY_CURRENT_USER, PCWSTR(key.as_ptr()), PCWSTR(name.as_ptr()), RRF_RT_REG_DWORD, None, Some((&raw mut turn).cast()), Some(&raw mut len))
    };
    if read.ok().is_ok() { turn } else { 0 }
}

fn link_folder() -> std::path::PathBuf {
    std::path::PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_default()).join(r"Serene\link")
}

/// The list of all files of the phone that Serene Link keeps on this computer (`plugins/serene-link/src/index.rs`).
pub fn index_file() -> std::path::PathBuf {
    link_folder().join("phone-files.txt")
}

/// A connection to Serene Link that is open still, with what came after the last answer.
type Line = std::io::BufReader<std::net::TcpStream>;
static LINES: parking_lot::Mutex<Vec<Line>> = parking_lot::Mutex::new(Vec::new());

/// The small picture the phone makes of a picture or a video; `path` from the storage's root, `/` between folders. `None`: it has none.
/// An error: the phone is not there. Background thread.
pub fn small_picture(path: &str) -> std::io::Result<Option<Vec<u8>>> {
    use std::io::{BufRead as _, Error, ErrorKind, Read as _, Write as _};
    if connected().is_none() {
        return Err(ErrorKind::NotConnected.into());
    }
    let password = std::fs::read_to_string(link_folder().join("local.txt"))?;
    let mut ask = format!("GET /_serene/thumb?p={} HTTP/1.1\r\nContent-Length: 0\r\nAuthorization: Basic ", percent(path));
    ask += &base64(format!("serene:{}", password.trim()).as_bytes());
    ask += "\r\n\r\n";
    let once = |line: &mut Line| -> std::io::Result<Option<Vec<u8>>> {
        line.get_mut().write_all(ask.as_bytes())?;
        let (mut status, mut length, mut first) = (0u32, 0u64, true);
        loop {
            let mut text = String::new();
            if line.read_line(&mut text)? == 0 {
                return Err(ErrorKind::UnexpectedEof.into());
            }
            let text = text.trim_end();
            if first {
                status = text.split(' ').nth(1).and_then(|s| s.parse().ok()).unwrap_or(0);
                first = false;
            } else if text.is_empty() {
                break;
            } else if let Some((name, value)) = text.split_once(':')
                && name.eq_ignore_ascii_case("content-length")
            {
                length = value.trim().parse().map_err(|_| Error::from(ErrorKind::InvalidData))?;
            }
        }
        if length > 8 << 20 {
            return Err(ErrorKind::InvalidData.into());
        }
        let mut body = vec![0; length as usize];
        line.read_exact(&mut body)?;
        match status {
            200 => Ok(Some(body)),
            404 | 403 => Ok(None),
            _ => Err(ErrorKind::NotConnected.into()),
        }
    };
    // One that waited may be closed by now.
    if let Some(mut line) = LINES.lock().pop()
        && let Ok(found) = once(&mut line)
    {
        LINES.lock().push(line);
        return Ok(found);
    }
    let tcp = std::net::TcpStream::connect_timeout(&([127, 0, 0, 1], 47813).into(), std::time::Duration::from_millis(500))?;
    tcp.set_read_timeout(Some(std::time::Duration::from_secs(15)))?;
    let mut line = Line::new(tcp);
    let found = once(&mut line)?;
    LINES.lock().push(line);
    Ok(found)
}

fn percent(text: &str) -> String {
    use std::fmt::Write as _;
    let mut out = String::with_capacity(text.len());
    for b in text.bytes() {
        if b.is_ascii_alphanumeric() || b"/-_.".contains(&b) {
            out.push(char::from(b));
        } else {
            let _ = write!(out, "%{b:02X}");
        }
    }
    out
}

fn base64(bytes: &[u8]) -> String {
    const A: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let digit = |n: u32, i: usize| char::from(A[(n >> (18 - 6 * i) & 63) as usize]);
    let mut out = String::new();
    for c in bytes.chunks(3) {
        let n = u32::from(c[0]) << 16 | u32::from(*c.get(1).unwrap_or(&0)) << 8 | u32::from(*c.get(2).unwrap_or(&0));
        out.extend((0..4).map(|i| if i <= c.len() { digit(n, i) } else { '=' }));
    }
    out
}

#[cfg(test)]
#[test]
fn a_path_and_the_password_are_written_as_serene_link_reads_them() {
    assert_eq!(percent("/DCIM/a b+ü.jpg"), "/DCIM/a%20b%2B%C3%BC.jpg");
    assert_eq!(base64(b"serene:abc"), "c2VyZW5lOmFiYw==");
}
