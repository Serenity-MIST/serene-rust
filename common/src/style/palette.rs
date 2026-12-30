//! The colours of Serene, light and dark, the user's accent, and helpers for mixing colours.
use super::{Cached, broadcast, data_file, light, write_file};
use std::io;

/// Colours as COLORREF (0x00BBGGRR) like GDI wants them.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Pal {
    pub bg: u32,
    pub line: u32,
    pub hover: u32,
    pub active: u32,
    pub accent: u32,
    pub text: u32,
    pub dim: u32,
}

pub const fn rgb(r: u8, g: u8, b: u8) -> u32 {
    r as u32 | (g as u32) << 8 | (b as u32) << 16
}

/// The dark theme of Serene Files and Settings (files/crates/ui, `DARK`): its paper, its hairline, what is under the pointer and
/// pressed, and its ink, which is well below white.
pub const DARK: Pal = Pal { bg: rgb(24, 25, 27), line: rgb(40, 42, 45), hover: rgb(34, 35, 38), active: rgb(42, 44, 47), accent: rgb(10, 132, 255), text: rgb(222, 224, 228), dim: rgb(148, 151, 156) };

/// The same while Windows is light (files/crates/ui, `LIGHT`).
pub const LIGHT: Pal = Pal { bg: rgb(251, 251, 251), line: rgb(229, 229, 229), hover: rgb(241, 241, 241), active: rgb(233, 233, 233), accent: rgb(0, 103, 192), text: rgb(27, 27, 27), dim: rgb(94, 94, 94) };

/// Status colours (Apple's dark-mode system green, yellow, red).
pub const GOOD: u32 = rgb(48, 209, 88);
pub const WARN: u32 = rgb(255, 214, 10);
pub const BAD: u32 = rgb(255, 69, 58);

pub fn pal() -> &'static Pal {
    let (light, base) = if light() { (true, &LIGHT) } else { (false, &DARK) };
    let Some(accent) = custom_accent().or_else(super::wallpaper::accent) else { return base };
    // one leaked copy per accent: a handful at most, and it has to hand out a reference
    static MADE: std::sync::Mutex<Vec<(bool, u32, &'static Pal)>> = std::sync::Mutex::new(Vec::new());
    let mut made = MADE.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(m) = made.iter().find(|m| (m.0, m.1) == (light, accent)) { return m.2; }
    let p: &'static Pal = Box::leak(Box::new(Pal { accent: if light { on_white(accent) } else { accent }, ..*base }));
    made.push((light, accent, p));
    p
}

/// The accent of the whole suite: the user's own, the wallpaper's, or Serene's.
pub fn shared_accent() -> u32 { pal().accent }

/// `c` dark enough to be read on white.
fn on_white(c: u32) -> u32 {
    let light = |c: u32| { let [r, g, b, _] = c.to_le_bytes().map(u32::from); r * 299 + g * 587 + b * 114 };
    let mut t = 0.0;
    while light(mix(c, 0, t)) > 115_000 && t < 0.7 { t += 0.05; }
    mix(c, 0, t)
}

static ACCENT: Cached<u32> = Cached::new("colors.txt", u32::MAX);

/// `accent=RRGGBB`, a line of colors.txt.
fn parse(text: &str) -> Option<u32> {
    let v = text.split(['\n', ';']).filter_map(|l| l.split_once('=')).find(|(k, _)| k.trim() == "accent")?.1;
    u32::from_str_radix(v.trim(), 16).ok().filter(|v| *v <= 0xFF_FFFF).map(|v| rgb((v >> 16) as u8, (v >> 8) as u8, v as u8))
}

/// The accent the user picked; None: the wallpaper's or Serene's. Re-read once a second.
pub fn custom_accent() -> Option<u32> {
    Some(ACCENT.get(|t| parse(t.unwrap_or_default()).unwrap_or(u32::MAX))).filter(|&c| c != u32::MAX)
}

/// Sets the accent (COLORREF; None = no own one) and tells the other Serene windows to repaint.
pub fn try_set_custom_accent(c: Option<u32>) -> io::Result<()> {
    let f = data_file("colors.txt").ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "ProgramData"))?;
    let text = c.map_or(String::new(), |c| format!("accent={:02X}{:02X}{:02X}\n", c & 255, c >> 8 & 255, c >> 16 & 255));
    if !text.is_empty() || f.exists() { write_file("colors.txt", &text)?; }
    ACCENT.store(c.unwrap_or(u32::MAX));
    broadcast();
    Ok(())
}

pub(super) fn invalidate_accent() { ACCENT.invalidate(); }

/// A raised surface (a card, a tile): pure white while light, a step up from the background while dark.
pub fn card() -> u32 {
    if light() { rgb(255, 255, 255) } else { mix(pal().bg, pal().text, 0.06) }
}

/// Text and glyphs drawn on an accent fill.
pub fn on_accent() -> u32 {
    if light() || dark(pal().accent) { rgb(255, 255, 255) } else { pal().bg }
}

/// Too dark for dark text on it: only an accent the user picked is.
fn dark(accent: u32) -> bool {
    let [r, g, b, _] = accent.to_le_bytes().map(u32::from);
    r * 299 + g * 587 + b * 114 < 90_000
}

/// `a` moved toward `b` by `t` (0..1), per channel.
pub fn mix(a: u32, b: u32, t: f32) -> u32 {
    let ch = |s: u32| {
        let (x, y) = (((a >> s) & 255) as f32, ((b >> s) & 255) as f32);
        (x + (y - x) * t.clamp(0.0, 1.0)).round() as u32
    };
    ch(0) | ch(8) << 8 | ch(16) << 16
}

/// Converts a GDI COLORREF and `0.0..=1.0` opacity to a GDI+ ARGB colour (`0xAARRGGBB`).
pub fn argb(color: u32, a: f32) -> u32 { argb_u8(color, (a.clamp(0.0, 1.0) * 255.0) as u8) }

/// Converts a GDI COLORREF and `u8` alpha to a GDI+ ARGB colour (`0xAARRGGBB`).
pub fn argb_u8(color: u32, a: u8) -> u32 { u32::from(a) << 24 | colorref_to_rgb(color) }

/// Converts a GDI COLORREF (`0x00BBGGRR`) to a 32-bit DIB pixel (`0x00RRGGBB`).
pub fn colorref_to_rgb(c: u32) -> u32 { (c & 255) << 16 | (c & 0xFF00) | (c >> 16 & 255) }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_accent_of_an_old_look_counts() {
        assert_eq!(parse("bg=010203\naccent=FA8000\ntext=GG"), Some(rgb(250, 128, 0)));
        assert_eq!((parse(""), parse("accent=zz"), parse("bg=010203")), (None, None, None));
    }

    #[test]
    fn colours_mix_and_turn_into_pixels() {
        assert_eq!(mix(rgb(0, 0, 0), rgb(200, 100, 50), 0.5), rgb(100, 50, 25));
        assert_eq!((argb(rgb(1, 2, 3), 1.0), argb_u8(rgb(1, 2, 3), 0x80)), (0xFF01_0203, 0x8001_0203));
        assert!(!dark(DARK.accent) && dark(rgb(0, 0, 80)));
        assert_eq!(on_white(LIGHT.accent), LIGHT.accent, "dark enough as it is");
    }
}
