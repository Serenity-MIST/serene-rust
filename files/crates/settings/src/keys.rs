// Copyright (C) 2026 the Serene Shell authors
// SPDX-License-Identifier: AGPL-3.0-only

//! Keys pressed for a shortcut.

/// Windows' code of a key as GPUI names it.
pub(crate) fn virtual_key(key: &str) -> Option<u32> {
    let named = [
        ("escape", 0x1B), ("enter", 0x0D), ("space", 0x20), ("tab", 0x09), ("backspace", 0x08), ("delete", 0x2E), ("insert", 0x2D),
        ("home", 0x24), ("end", 0x23), ("pageup", 0x21), ("pagedown", 0x22), ("left", 0x25), ("up", 0x26), ("right", 0x27), ("down", 0x28),
        (";", 0xBA), ("=", 0xBB), (",", 0xBC), ("-", 0xBD), (".", 0xBE), ("/", 0xBF), ("`", 0xC0), ("[", 0xDB), ("\\", 0xDC), ("]", 0xDD), ("'", 0xDE),
    ];
    if let Some((_, code)) = named.iter().find(|(name, _)| *name == key) {
        return Some(*code);
    }
    if let Some(n) = key.strip_prefix('f').and_then(|n| n.parse::<u32>().ok()).filter(|n| (1..=24).contains(n)) {
        return Some(0x6F + n);
    }
    let mut chars = key.chars();
    match (chars.next(), chars.next()) {
        (Some(c), None) if c.is_ascii_alphanumeric() => Some(u32::from(c.to_ascii_uppercase())),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_have_windows_codes() {
        assert_eq!(virtual_key("a"), Some(0x41));
        assert_eq!(virtual_key("7"), Some(0x37));
        assert_eq!(virtual_key("f12"), Some(0x7B));
        assert_eq!(virtual_key("f"), Some(0x46));
        assert_eq!(virtual_key("space"), Some(0x20));
        assert_eq!(virtual_key("control"), None, "a modifier alone");
    }
}
