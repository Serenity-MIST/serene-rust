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
