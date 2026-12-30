// Copyright (C) 2026 Koimsurai
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under section 7 of the license: see NOTICE.

//! The window's look: Serene Shell's own, light or dark with Windows, in the accent of the suite;
//! the text size, density and the other display settings come from the settings.

use gpui::{App, Context, Window, WindowAppearance};

use super::Workspace;
use crate::explorer::Explorer;
use crate::settings::SettingsStore;
use crate::theme;

/// Serene Shell's blue, until another accent is picked there.
const SUITE_ACCENT: u32 = 0x0a_84ff;
static SUITE: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(SUITE_ACCENT);

/// The accent of the whole Serene Shell, picked in its Settings or on its taskbar.
pub(crate) fn suite_accent() -> u32 {
    SUITE.load(std::sync::atomic::Ordering::Relaxed)
}

/// `accent.txt`, which the other programs of Serene Shell write with each change of their look.
fn read_suite_accent() -> u32 {
    std::env::var_os("ProgramData")
        .map(|dir| std::path::PathBuf::from(dir).join("Serene").join("accent.txt"))
        .and_then(|path| std::fs::read_to_string(path).ok())
        .and_then(|text| crate::settings::parse_hex(&text))
        .unwrap_or(SUITE_ACCENT)
}

/// Keeps [`suite_accent`] in step while Serene Files runs: the file is read when Windows says that
/// something changed in its folder, away from the UI thread, and the windows are drawn again only
/// when it is another color. The suite is there on Windows only.
pub(crate) fn follow_suite(cx: &mut App) {
    use std::sync::atomic::Ordering;
    SUITE.store(read_suite_accent(), Ordering::Relaxed);
    let (tx, rx) = flume::unbounded::<()>();
    #[cfg(windows)]
    if let Some(data) = std::env::var_os("ProgramData") {
        let folder = std::path::PathBuf::from(data).join("Serene");
        let watching = std::thread::Builder::new().name("suite-accent".into()).spawn(move || {
            arke_platform::windows::folder_change::watch(&folder, || {
                let now = read_suite_accent();
                SUITE.swap(now, Ordering::Relaxed) == now || tx.send(()).is_ok()
            });
        });
        if let Err(err) = watching {
            log::warn!("the accent of the suite is not followed: {err}");
        }
    }
    #[cfg(not(windows))]
    drop(tx);
    cx.spawn(async move |cx| {
        while rx.recv_async().await.is_ok() {
            cx.update(|cx| {
                for handle in cx.windows() {
                    let _ = handle.update(cx, |_, window, cx| {
                        apply_theme(window, cx);
                        window.refresh();
                    });
                }
            });
        }
    })
    .detach();
}

/// Applies Serene Shell's look: light or dark with Windows (`ARKE_THEME` first), in its accent.
/// With Mica the window frame follows too, so Mica picks up the same color.
pub(crate) fn apply_theme(window: &mut Window, cx: &mut App) {
    let forced = std::env::var("ARKE_THEME")
        .ok()
        .and_then(|v| match v.as_str() {
            "light" => Some(false),
            "dark" => Some(true),
            _ => None,
        });
    let look = SettingsStore::global(cx).read(cx).settings.clone();
    // Run as another account than the desktop's, the desktop's mode counts (#1118).
    let dark = forced
        .or_else(|| crate::platform::sys::desktop_user_light_theme().map(|light| !light))
        .unwrap_or_else(|| is_dark(window.appearance()));
    if dark != theme::is_dark() {
        theme::set_dark(dark);
        window.refresh();
    }
    theme::set_sidebar_collapsed(look.sidebar_collapsed);
    theme::set_accent(Some(suite_accent()));
    crate::prefs::apply(&look, cx);
    crate::system_look::set(look.file_icons == crate::settings::FileIcons::System, cx);
    theme::set_font(&look.font);
    theme::set_text_weight(look.font_weight);
    theme::set_text_size(look.text_size);
    theme::set_scale(look.ui_scale);
    theme::set_sidebar_base(look.sidebar_width);
    theme::set_density(look.density);
    theme::set_backdrop(look.background_image.clone().map(|path| {
        (
            path,
            f32::from(look.background_opacity.clamp(5, 100)) / 100.,
        )
    }));
    // Machines without Mica always get solid.
    theme::set_mica(true);
    window.set_background_appearance(if theme::mica() {
        gpui::WindowBackgroundAppearance::MicaBackdrop
    } else {
        gpui::WindowBackgroundAppearance::Opaque
    });
    if theme::mica()
        && let Some(hwnd) = Explorer::owner_from(window)
    {
        crate::platform::sys::set_dark_frame(hwnd, dark);
    }
}

const fn is_dark(appearance: WindowAppearance) -> bool {
    matches!(
        appearance,
        WindowAppearance::Dark | WindowAppearance::VibrantDark
    )
}

impl Workspace {
    /// Applies the configured mode and accent, and repaints everything if it differs from what this
    /// window last drew. The look is app-wide, so another window may have applied it first.
    pub(super) fn sync_look(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        apply_theme(window, cx);
        let look = theme::look();
        if look != self.look_seen {
            self.look_seen = look;
            crate::window_place::follow_scale(window, cx);
            window.refresh();
        }
    }
}
