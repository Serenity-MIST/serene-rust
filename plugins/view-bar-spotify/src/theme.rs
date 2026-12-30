//! As cores do Serene, claras ou escuras como o Windows, com o realce e a fonte que a barra usa (%ProgramData%\Serene).
use windows::{Win32::System::Registry::*, core::*};

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Rgb(pub u8, pub u8, pub u8);

#[derive(Clone, PartialEq, Default)]
pub struct Theme { pub bg: Rgb, pub line: Rgb, pub hover: Rgb, pub accent: Rgb, pub text: Rgb, pub dim: Rgb, pub fonts: Vec<String> }

// bg, line, hover, accent, text, dim: DARK e LIGHT de common/src/style/palette.rs
const DARK: [u32; 6] = [0x18191B, 0x282A2D, 0x222326, 0x0A84FF, 0xDEE0E4, 0x94979C];
const LIGHT: [u32; 6] = [0xFBFBFB, 0xE5E5E5, 0xF1F1F1, 0x0067C0, 0x1B1B1B, 0x5E5E5E];

fn rgb(v: u32) -> Rgb { Rgb((v >> 16) as u8, (v >> 8) as u8, v as u8) }

fn read(file: &str) -> String {
    let dir = std::env::var("ProgramData").unwrap_or_else(|_| "C:\\ProgramData".into());
    std::fs::read(format!("{dir}\\Serene\\{file}")).map(|b| String::from_utf8_lossy(&b).trim_start_matches('\u{feff}').trim().to_string()).unwrap_or_default()
}

fn light() -> bool {
    let (mut v, mut n) = (0u32, 4u32);
    let key = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize");
    let r = unsafe { RegGetValueW(HKEY_CURRENT_USER, key, w!("AppsUseLightTheme"), RRF_RT_REG_DWORD, None, Some(&mut v as *mut _ as _), Some(&mut n)) };
    r.is_err() || v != 0
}

pub fn load() -> Theme {
    let [bg, line, hover, accent, text, dim] = if light() { LIGHT } else { DARK }.map(rgb);
    // o realce como a barra o escreveu por ultimo
    let accent = u32::from_str_radix(&read("accent.txt"), 16).map_or(accent, rgb);
    let mut fonts: Vec<String> = read("ui-font.txt").split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect();
    fonts.extend(["Segoe UI Variable Text".into(), "Segoe UI".into()]);
    Theme { bg, line, hover, accent, text, dim, fonts }
}
