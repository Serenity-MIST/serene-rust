//! How see-through the bar and its panels are.
use super::*;

/// The background's alpha for the chosen opacity. The bar must keep receiving clicks even when its background is transparent.
pub(super) fn bar_alpha() -> u8 { super::surface::bar_alpha_of(i18n::style::bar_opacity()) }

/// Draws for the ground the bar lies on: with little of its own background that is the wallpaper, whichever mode Windows is in.
pub(crate) fn ground() -> i18n::style::Ground {
    let own = i18n::style::bar_opacity() >= 55;
    let wall = if own { None } else { crate::wall_accent::brightness(i18n::style::side()) };
    i18n::style::on_ground(wall.map_or_else(light, |b| b > 150))
}

// Flyouts already fade the whole window. Keep the existing opening and closing
// curve and cap only its endpoint, even with Windows animations off.
pub(crate) fn fade(progress: f32) -> u8 {
    (progress.clamp(0.0, 1.0) * 255.0) as u8
}

pub(crate) unsafe fn refresh_popups() {
    for h in [SWWND.get(), thumbs::PVWND.get(), TIPWND.get()] {
        if !h.is_null() && IsWindowVisible(h) != 0 { InvalidateRect(h, null(), 0); }
    }
    for h in [crate::fly::current_hwnd().unwrap_or(null_mut()), TRAYFLY.get()] {
        if h.is_null() || IsWindowVisible(h) == 0 { continue; }
        let (mut value, mut flags) = (0, 0);
        // Never set layered attributes on an UpdateLayeredWindow surface.
        if GetLayeredWindowAttributes(h, null_mut(), &mut value, &mut flags) != 0 && flags == LWA_ALPHA {
            let target = fade(1.0);
            if value != target { SetLayeredWindowAttributes(h, 0, target, LWA_ALPHA); }
        }
        InvalidateRect(h, null(), 0);
    }
}
