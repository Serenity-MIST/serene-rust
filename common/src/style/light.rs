//! Light or dark: the look goes with Windows' app mode.
use std::{cell::Cell, sync::atomic::{AtomicU8, Ordering::Relaxed}};

/// Windows' app mode as it was last seen: 0 dark, 1 light, 2 not read yet.
static LIGHT: AtomicU8 = AtomicU8::new(2);

thread_local! { static GROUND: Cell<Option<bool>> = const { Cell::new(None) }; }

/// While it lives, this thread draws for a light or a dark ground, whichever mode Windows is in: the see-through bar lies on
/// the wallpaper.
pub struct Ground(Option<bool>);

pub fn on_ground(light: bool) -> Ground { Ground(GROUND.replace(Some(light))) }

impl Drop for Ground {
    fn drop(&mut self) { GROUND.set(self.0); }
}

fn windows_is_light() -> bool {
    match std::env::var("SERENE_STYLE").as_deref() { // to look at one of the two without switching Windows
        Ok("light") => true,
        Ok("dark") => false,
        _ => crate::reg::get_dword(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize", "AppsUseLightTheme").unwrap_or(1) != 0,
    }
}

/// Dark text on a light background. It changes only with a notification from Windows (`refresh_light`) or of our own (`reload`), so that
/// a window never paints half in one and half in the other.
pub fn light() -> bool {
    if let Some(light) = GROUND.get() { return light; }
    match LIGHT.load(Relaxed) {
        2 => { let light = windows_is_light(); LIGHT.store(u8::from(light), Relaxed); light }
        v => v == 1,
    }
}

/// Reads the app mode again, for a notification from Windows: whether it changed.
pub fn refresh_light() -> bool {
    let now = u8::from(windows_is_light());
    LIGHT.swap(now, Relaxed) != now
}
