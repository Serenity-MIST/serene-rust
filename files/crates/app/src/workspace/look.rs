// Copyright (C) 2026 Koimsurai
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under section 7 of the license: see NOTICE.

//! The window's look: light or dark, accent, tint, material and the other appearance settings,
//! applied from settings and the system.

use gpui::{App, Context, Window, WindowAppearance};

use super::Workspace;
use crate::explorer::Explorer;
use crate::settings::SettingsStore;
use crate::theme;

/// Serene Shell's blue, until another accent is picked.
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
        .and_then(|text| crate::settings::Accent::parse_hex(&text))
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

/// Actual accent color for the setting.
pub(crate) fn chosen_accent(accent: crate::settings::Accent) -> Option<u32> {
    match accent {
        crate::settings::Accent::Arke => Some(suite_accent()),
        // Fall back to the default if the system color cannot be read.
        crate::settings::Accent::Windows => crate::platform::sys::system_accent(),
        crate::settings::Accent::Color(color) => Some(color),
    }
}

/// The theme's dark style for the setting.
pub(super) const fn dark_style(shade: crate::settings::DarkShade) -> theme::DarkStyle {
    use crate::settings::DarkShade;
    match shade {
        DarkShade::Black => theme::DarkStyle::Black,
        DarkShade::Gray => theme::DarkStyle::Gray,
        DarkShade::Pure => theme::DarkStyle::Pure,
    }
}

/// Applies light/dark mode and accent. Mode priority: ARKE_THEME, then settings, then system.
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
    let accent = chosen_accent(look.accent);
    let chosen = match look.theme {
        crate::settings::ThemeMode::Light => Some(false),
        crate::settings::ThemeMode::Dark => Some(true),
        crate::settings::ThemeMode::System => None,
    };
    // Run as another account than the desktop's, "System" is the desktop's (#1118).
    let dark = forced
        .or(chosen)
        .or_else(|| crate::platform::sys::desktop_user_light_theme().map(|light| !light))
        .unwrap_or_else(|| is_dark(window.appearance()));
    // First: whether there is a material depends on both, and the accent and tint are worked out
    // against the dark palette.
    if dark != theme::is_dark() {
        theme::set_dark(dark);
        window.refresh();
    }
    theme::set_dark_style(dark_style(look.dark_shade));
    theme::set_sidebar_collapsed(look.sidebar_collapsed);
    theme::set_accent(accent);
    theme::set_tint(match look.tint {
        crate::settings::Tint::None
        | crate::settings::Tint::Paper
        | crate::settings::Tint::White => None,
        crate::settings::Tint::Accent => Some(accent.unwrap_or(theme::ARKE_ACCENT)),
        crate::settings::Tint::Color(color) => Some(color),
    });
    // The sidebar and top bar in the file list's color (#576).
    theme::set_frame_paper(look.tint == crate::settings::Tint::Paper);
    // The file list in pure white in the light theme.
    theme::set_white_paper(look.tint == crate::settings::Tint::White);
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
    // Material follows the setting; machines without Mica always get solid (Acrylic included).
    theme::set_mica(look.material != crate::settings::Material::Solid);
    theme::set_acrylic(look.material == crate::settings::Material::Acrylic);
    window.set_background_appearance(if theme::mica() {
        match look.material {
            crate::settings::Material::MicaAlt => gpui::WindowBackgroundAppearance::MicaAltBackdrop,
            crate::settings::Material::Acrylic => gpui::WindowBackgroundAppearance::AcrylicBackdrop,
            crate::settings::Material::Mica | crate::settings::Material::Solid => {
                gpui::WindowBackgroundAppearance::MicaBackdrop
            }
        }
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
