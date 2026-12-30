//! The look shared by the Serene programs: Serene's own, light or dark as Windows is, with the accent of the wallpaper or the user's.
//! Programs re-read its files within a second of a change and repaint at once on the broadcast (`msg()`).
#[cfg(test)]
use std::io;
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
use windows_sys::Win32::UI::WindowsAndMessaging::{HWND_BROADCAST, PostMessageW, RegisterWindowMessageW};

mod bar;
mod cache;
mod dwm;
mod font_probe;
mod fonts;
mod light;
mod menus;
mod palette;
mod storage;
mod wallpaper;

pub use bar::{
    AUTOHIDES, AutoHide, BAR_SIZES, ICON_SIZES, OPACITIES, SIDES, Side, align_left,
    alttab_per_monitor, autohide, autohide_mode, bar_opacity, bar_size, floating, icon_size,
    reset_side, set_align_left, set_alttab_per_monitor, set_autohide_mode, set_bar_opacity, set_bar_size,
    set_floating, set_icon_size, set_side, set_start_left, set_tray_all, side, start_left,
    tray_all, try_set_align_left, try_set_autohide_mode, try_set_bar_opacity, try_set_bar_size,
    try_set_icon_size, try_set_side, try_set_start_left,
};
pub use dwm::{dark_title_bar_attr, set_dark_title_bar};
pub use font_probe::icon_face_for;
pub use fonts::{custom_ui_font, icon_face, sans_face, set_custom_ui_font, system_font_substitute, ui_face};
pub use light::{light, refresh_light};
pub use menus::{
    MENU_CORNER_D, MENU_GLYPH_PX, MENU_HOVER_R, MENU_ICON_PX, MENU_ICON_SLOT, MENU_INNER_PAD,
    MENU_OUTER_MARGIN, MENU_RIGHT_SLOT, MENU_ROW_H, MENU_SEP_H, MENU_SEP_INSET, MenuMetrics,
    high_contrast, menu_metrics, menus, set_menu_theme, uxtheme_mode,
};
pub use palette::{BAD, DARK, GOOD, LIGHT, Pal, WARN, argb, argb_u8, card, colorref_to_rgb, custom_accent, mix, on_accent, pal, rgb, shared_accent, try_set_custom_accent};
pub use storage::{SHARED_FILES, data_dir, data_file, is_writable, read_or_missing, write_atomic_bytes};
pub use wallpaper::{accent_follows_wallpaper, pick_accent, set_wallpaper_accent, try_set_accent_follows_wallpaper};

use bar::{clear_tray_all, invalidate_all as invalidate_bar};
use cache::{Cached, CachedU8, Flag};
use fonts::invalidate_fonts;
pub(crate) use storage::{read_file, write_atomic, write_file};
use storage::write_file_in;

/// Re-read every cached value on the next call (invoked when another program broadcasts a look change).
pub fn reload() {
    invalidate_bar();
    palette::invalidate_accent();
    invalidate_fonts();
    refresh_light();
    crate::reload_lang(); // the same broadcast also announces a language switch
}

/// Everything back to how it is on a new computer.
pub fn reset_all() {
    reset_side();
    set_bar_size(1);
    set_icon_size(60);
    set_autohide_mode(AutoHide::Off);
    set_floating(false);
    set_align_left(!crate::win11()); // as a fresh install on this Windows: left on 10, centered on 11
    clear_tray_all();
    set_start_left(false);
    set_alttab_per_monitor(false);
    let _ = try_set_accent_follows_wallpaper(true);
    let _ = try_set_custom_accent(None);
    let _ = try_set_bar_opacity(0);
    broadcast();
}

/// Notify windows after the effective look changes.
pub fn broadcast() {
    // Serene Files reads the accent as it came out; it has its own drawing
    let accent = shared_accent();
    let _ = write_file("accent.txt", &format!("{:02X}{:02X}{:02X}", accent & 255, accent >> 8 & 255, accent >> 16 & 255));
    crate::terminal::sync();
    unsafe { PostMessageW(HWND_BROADCAST, msg(), 0, 0) };
}

/// The broadcast message a window gets when the style changed: call `reload()` and repaint.
pub fn msg() -> u32 {
    static M: AtomicU32 = AtomicU32::new(0);
    match M.load(Relaxed) {
        0 => {
            let n: Vec<u16> = "SereneStyleChanged\0".encode_utf16().collect();
            let m = unsafe { RegisterWindowMessageW(n.as_ptr()) };
            M.store(m, Relaxed);
            m
        }
        m => m,
    }
}

/// The message that opens the bar's settings window, for Serene Settings (#2177). 0 when Windows gave none.
pub fn bar_settings_msg() -> u32 {
    static M: std::sync::OnceLock<u32> = std::sync::OnceLock::new();
    *M.get_or_init(|| unsafe { RegisterWindowMessageW("SereneBarSettings\0".encode_utf16().collect::<Vec<u16>>().as_ptr()) })
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::fonts::{message_face, parse_font_substitute, set_custom_ui_font_in};
    use super::bar::valid_icon_size;
    use super::storage::{is_writable_in, keep_tmp_on_replace_error, split_atomic_target, write_file_in};
    use std::path::Path;

    #[test]
    fn side_parses_and_defaults_to_bottom() {
        assert_eq!(Side::parse(" Left
"), Side::Left);
        assert_eq!(Side::parse("right"), Side::Right);
        assert_eq!(Side::parse("TOP"), Side::Top);
        assert_eq!(Side::Top.name(), "top");
        assert_eq!(Side::parse(""), Side::Bottom);
        assert_eq!(Side::parse("unknown"), Side::Bottom);
    }

    #[test]
    fn icon_size_accepts_menu_choices_only() {
        assert_eq!(valid_icon_size(50), Some(50));
        assert_eq!(valid_icon_size(60), Some(60));
        assert_eq!(valid_icon_size(100), Some(100));
        assert_eq!(valid_icon_size(55), None);
        assert_eq!(valid_icon_size(0), None);
    }

    #[test]
    fn shared_files_and_option_tables_are_complete() {
        let mut seen = std::collections::HashSet::new();
        for &name in SHARED_FILES {
            assert!(seen.insert(name), "duplicate shared file {name}");
        }
        for required in ["icons.txt", "tray-all.txt", "alttab-monitor.txt", "colors.txt", "ui-font.txt"] {
            assert!(seen.contains(required), "missing shared file {required}");
        }
        assert!(ICON_SIZES.iter().all(|&v| valid_icon_size(v) == Some(v)));
        assert!(OPACITIES.iter().all(|&v| v <= 100));
        assert_eq!(SIDES.len(), 4);
        assert_eq!(AUTOHIDES.len(), 3);
    }

    #[test]
    fn cached_flag_and_u8_round_trip_invalidate_and_propagate_errors() {
        let dir = std::env::temp_dir().join(format!("serene-style-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let flag = Flag::new("test-flag.txt");
        assert!(!flag.get_in(Some(&dir), || false));
        flag.set_in(Some(&dir), true).unwrap();
        assert!(flag.get_in(Some(&dir), || false));
        // Disk edit is cached until invalidated.
        std::fs::write(dir.join("test-flag.txt"), "0").unwrap();
        assert!(flag.get_in(Some(&dir), || false));
        flag.invalidate();
        assert!(!flag.get_in(Some(&dir), || false));
        // Missing root propagates error and leaves cached state untouched.
        assert!(flag.set_in(None, true).is_err());
        assert!(!flag.get_in(Some(&dir), || false));

        let num = CachedU8::new("test-num.txt", 60);
        assert_eq!(num.get_in(Some(&dir), |s| s.and_then(|v| v.trim().parse().ok()).unwrap_or(60)), 60);
        num.set_in(Some(&dir), 80, "80").unwrap();
        assert_eq!(num.get_in(Some(&dir), |s| s.and_then(|v| v.trim().parse().ok()).unwrap_or(60)), 80);
        std::fs::write(dir.join("test-num.txt"), "90").unwrap();
        assert_eq!(num.get_in(Some(&dir), |s| s.and_then(|v| v.trim().parse().ok()).unwrap_or(60)), 80);
        num.invalidate();
        assert_eq!(num.get_in(Some(&dir), |s| s.and_then(|v| v.trim().parse().ok()).unwrap_or(60)), 90);
        assert!(num.set_in(None, 50, "50").is_err());
        assert_eq!(num.get_in(Some(&dir), |s| s.and_then(|v| v.trim().parse().ok()).unwrap_or(60)), 90);

        assert!(is_writable_in(Some(&dir), "new-file.txt"));
        assert!(is_writable_in(Some(&dir), "test-flag.txt"));
        assert!(!is_writable_in(None, "test-flag.txt"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_font_of_ones_own_comes_and_goes_with_its_file() {
        let dir = std::env::temp_dir().join(format!("serene-style-font-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let font = Cached::new("ui-font.txt", None);
        let now = |font: &Cached<Option<String>>| font.get_in(Some(&dir), |t| t.and_then(|s| parse_font_substitute(s).map(str::to_string)));
        set_custom_ui_font_in(Some(&dir), &font, "JetBrains Mono").unwrap();
        assert_eq!((now(&font).as_deref(), std::fs::read_to_string(dir.join("ui-font.txt")).unwrap().as_str()), (Some("JetBrains Mono"), "JetBrains Mono"));
        // a change on the disk is cached until invalidated
        std::fs::write(dir.join("ui-font.txt"), "Fira Code").unwrap();
        assert_eq!(now(&font).as_deref(), Some("JetBrains Mono"));
        font.invalidate();
        assert_eq!(now(&font).as_deref(), Some("Fira Code"));
        set_custom_ui_font_in(Some(&dir), &font, "").unwrap();
        assert!(now(&font).is_none() && !dir.join("ui-font.txt").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn message_face_reads_horizontal_logfont_names_up_to_the_first_nul() {
        let face = |s: &str| message_face(&s.encode_utf16().collect::<Vec<_>>());
        assert_eq!(face("DejaVu Sans Mono\0old name").as_deref(), Some("DejaVu Sans Mono"));
        assert_eq!(face("微软雅黑").as_deref(), Some("微软雅黑"));
        assert_eq!(face("@微软雅黑"), None);
        assert_eq!(face(" \0stale"), None);
        assert_eq!(message_face(&[0xd800, 0]), None);
    }

    #[test]
    fn parse_font_substitute_handles_custom_names_and_defaults() {
        assert_eq!(parse_font_substitute(""), None);
        assert_eq!(parse_font_substitute("   "), None);
        assert_eq!(parse_font_substitute("Segoe UI"), None);
        assert_eq!(parse_font_substitute("segoe ui,0"), None);
        assert_eq!(parse_font_substitute("Pacifico"), Some("Pacifico"));
        assert_eq!(parse_font_substitute("  JetBrains Mono, 0 "), Some("JetBrains Mono"));
    }

    #[cfg(windows)]
    #[test]
    fn keep_tmp_only_on_replace_move_errors() {
        use windows_sys::Win32::Foundation::{ERROR_ACCESS_DENIED, ERROR_SHARING_VIOLATION, ERROR_UNABLE_TO_MOVE_REPLACEMENT, ERROR_UNABLE_TO_MOVE_REPLACEMENT_2, ERROR_UNABLE_TO_REMOVE_REPLACED};
        assert!(keep_tmp_on_replace_error(&io::Error::from_raw_os_error(ERROR_UNABLE_TO_MOVE_REPLACEMENT as i32)));
        assert!(keep_tmp_on_replace_error(&io::Error::from_raw_os_error(ERROR_UNABLE_TO_MOVE_REPLACEMENT_2 as i32)));
        assert!(!keep_tmp_on_replace_error(&io::Error::from_raw_os_error(ERROR_UNABLE_TO_REMOVE_REPLACED as i32)));
        assert!(!keep_tmp_on_replace_error(&io::Error::from_raw_os_error(ERROR_SHARING_VIOLATION as i32)));
        assert!(!keep_tmp_on_replace_error(&io::Error::from_raw_os_error(ERROR_ACCESS_DENIED as i32)));
    }

    #[test]
    fn write_atomic_bytes_validates_targets_and_supports_non_utf8_names() {
        assert_eq!(split_atomic_target(Path::new("bare.txt")).unwrap(), (Path::new("."), std::ffi::OsStr::new("bare.txt")));
        assert_eq!(split_atomic_target(Path::new("sub/file.txt")).unwrap(), (Path::new("sub"), std::ffi::OsStr::new("file.txt")));
        for bad in ["", ".", "sub/dir/", "dir/.", "/"] {
            assert_eq!(write_atomic_bytes(Path::new(bad), b"x").unwrap_err().kind(), io::ErrorKind::InvalidInput, "bad={bad:?}");
        }
        #[cfg(windows)]
        {
            use std::os::windows::ffi::OsStringExt;
            for bad in ["C:\\", "sub\\dir\\", "dir\\."] {
                assert_eq!(write_atomic_bytes(Path::new(bad), b"x").unwrap_err().kind(), io::ErrorKind::InvalidInput, "bad={bad:?}");
            }
            let dir = std::env::temp_dir().join(format!("serene-atomic-nonutf8-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            let name = std::ffi::OsString::from_wide(&[b'a' as u16, 0xD800, b'.' as u16, b't' as u16, b'x' as u16, b't' as u16]);
            let target = dir.join(&name);
            write_atomic_bytes(&target, b"first").unwrap();
            assert_eq!(std::fs::read(&target).unwrap(), b"first");
            write_atomic_bytes(&target, b"second").unwrap();
            assert_eq!(std::fs::read(&target).unwrap(), b"second");
            let leftovers: Vec<_> = std::fs::read_dir(&dir)
                .unwrap()
                .filter_map(|e| e.ok())
                .filter(|e| e.file_name().as_encoded_bytes().ends_with(b".tmp"))
                .collect();
            assert!(leftovers.is_empty(), "leftover tmp files: {leftovers:?}");
            let _ = std::fs::remove_dir_all(&dir);
        }
    }
}
