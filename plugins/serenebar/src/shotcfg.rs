//! serenebar: the screenshot settings that are text (serenebar-shot.txt), the file name template and the capture hotkey.
//! No window and no network here, so all of it is tested on the host.

/// `%APPDATA%\serenebar-shot.txt`: `key = value` lines, `#` comments. Unknown keys are left alone.
#[derive(Default, Clone, PartialEq, Debug)]
pub(crate) struct Cfg {
    pub folder: String, // empty: Pictures\Screenshots
    pub name: String,
}

pub(crate) const DEFAULT_NAME: &str = "Screenshot %Y-%m-%d %H-%M-%S";

pub(crate) fn parse(text: &str) -> Cfg {
    let mut c = Cfg::default();
    for line in text.lines().map(|l| l.trim_start_matches('\u{feff}').trim()).filter(|l| !l.starts_with('#')) {
        let Some((k, v)) = line.split_once('=') else { continue };
        let (k, v) = (k.trim(), v.trim().to_string());
        match k {
            "folder" => c.folder = v,
            "name" => c.name = v,
            _ => {}
        }
    }
    c
}

/// The settings file's text when its bytes say for certain what it is: UTF-16 with a byte order mark, or UTF-8.
/// Only this may be written back: a guessed text can differ from what the user typed.
pub(crate) fn exact(bytes: &[u8]) -> Option<String> {
    let units = |b: &[u8], unit: fn([u8; 2]) -> u16| {
        let text = String::from_utf16(&b.chunks_exact(2).map(|c| unit([c[0], c[1]])).collect::<Vec<_>>()).ok();
        text.filter(|_| b.chunks_exact(2).remainder().is_empty())
    };
    match bytes {
        [0xFF, 0xFE, rest @ ..] => units(rest, u16::from_le_bytes),
        [0xFE, 0xFF, rest @ ..] => units(rest, u16::from_be_bytes),
        _ => String::from_utf8(bytes.to_vec()).ok(),
    }
}

/// The settings file's text for reading: `exact`, or else the system's ANSI code page, which `ansi` decodes.
pub(crate) fn decode(bytes: &[u8], ansi: impl FnOnce(&[u8]) -> String) -> String {
    exact(bytes).unwrap_or_else(|| ansi(bytes))
}

/// The file name (no extension) of the template: %Y %m %d %H %M %S, %window (the program in front), %% a percent sign.
/// `t`: year, month, day, hour, minute, second. Characters a file name cannot hold become `_`.
pub(crate) fn file_name(template: &str, t: [u16; 6], window: &str) -> String {
    let template = if template.is_empty() { DEFAULT_NAME } else { template };
    let mut out = String::new();
    let mut rest = template;
    while let Some(at) = rest.find('%') {
        out += &rest[..at];
        rest = &rest[at + 1..];
        if let Some(r) = rest.strip_prefix("window") {
            out += window;
            rest = r;
            continue;
        }
        let Some(c) = rest.chars().next() else {
            out.push('%');
            break;
        };
        rest = &rest[c.len_utf8()..];
        match "YmdHMS".find(c) {
            Some(0) => out += &format!("{:04}", t[0]),
            Some(i) => out += &format!("{:02}", t[i]),
            None if c == '%' => out.push('%'),
            None => out.extend(['%', c]),
        }
    }
    out += rest;
    let out: String = out.chars().map(|c| if c.is_control() || r#"\/:*?"<>|"#.contains(c) { '_' } else { c }).take(150).collect();
    let out = out.trim().trim_end_matches('.').to_string(); // Windows drops these, and ".." must not remain
    if out.is_empty() { "Screenshot".to_string() } else { out }
}

/// The picture Edit opens: the saved file (`saved` is "" when none was kept), else the copy in the temp folder.
pub(crate) fn edit_file(saved: Option<String>, temp: Option<std::path::PathBuf>) -> Option<std::path::PathBuf> {
    saved.filter(|p| !p.is_empty()).map(Into::into).or(temp)
}

// ---------- the hotkey ----------

pub(crate) const CTRL: u32 = 0x100;
pub(crate) const SHIFT: u32 = 0x200;
pub(crate) const ALT: u32 = 0x400;
pub(crate) const WIN: u32 = 0x800;

/// Converts `shotcfg`'s packed `vk | modifiers` (0: default `PrtSc`) into a `Shortcut`.
pub(crate) fn to_shortcut(set: u32) -> crate::i18n::shortcuts::Shortcut {
    use crate::i18n::shortcuts::{Action, MOD_ALT, MOD_CONTROL, MOD_SHIFT, MOD_WIN, Shortcut};
    if set == 0 {
        return Action::BarScreenshot.default();
    }
    let mut mods = 0;
    if set & CTRL != 0 { mods |= MOD_CONTROL; }
    if set & SHIFT != 0 { mods |= MOD_SHIFT; }
    if set & ALT != 0 { mods |= MOD_ALT; }
    if set & WIN != 0 { mods |= MOD_WIN; }
    Shortcut::new(mods, set & 0xFF)
}

// ---------- after the capture ----------

/// What `save_bitmap` hands back: the file's path ("": none wanted) when anything worked. Err: a file was wanted and not
/// written; it holds whether the picture is on the clipboard all the same. `sent` is false since the generic uploader is gone.
pub(crate) fn outcome(file_wanted: bool, saved: String, clip: bool, sent: bool) -> Result<Option<String>, bool> {
    if file_wanted && saved.is_empty() {
        return Err(clip);
    }
    Ok((!saved.is_empty() || clip || sent).then_some(saved))
}
#[cfg(test)]
mod tests {
    use super::*;

    const T: [u16; 6] = [2026, 12, 17, 15, 51, 0];

    #[test]
    fn names() {
        assert_eq!(file_name("%Y-%m-%d_%H-%M-%S_%window", T, "Discord"), "2026-12-17_15-51-00_Discord");
        assert_eq!(file_name("", T, "x"), "Screenshot 2026-12-17 15-51-00");
        assert_eq!(file_name(r"..\..\a:b %q %% %", T, ""), ".._.._a_b %q % %");
        assert_eq!(file_name("..", T, ""), "Screenshot");
        assert_eq!(file_name("%window", T, "a/b"), "a_b");
    }

    #[test]
    fn edit_opens_a_temp_copy_when_no_file_is_saved() {
        let temp = || Some(std::path::PathBuf::from(r"C:\t\snip.png"));
        assert_eq!(edit_file(Some(r"C:\s\a.png".into()), None), Some(r"C:\s\a.png".into()));
        assert_eq!(edit_file(Some(String::new()), temp()), temp()); // "To a file" is off: clipboard only
        assert_eq!(edit_file(None, temp()), temp()); // the clipboard was busy as well
        assert_eq!(edit_file(Some(String::new()), None), None); // the temp copy could not be written
    }

    #[test]
    fn config_is_read() {
        let text = "\u{feff}# c\nname = %window\nurl = https://old.test/u\nfield.reqtype = fileupload\n";
        assert_eq!(parse(text).name, "%window");
        assert_eq!(parse(text).folder, "");
    }

    #[test]
    fn settings_saved_as_utf16_or_ansi_are_read() {
        let text = "folder = D:\\Снимки\nname = Shot\n";
        let utf16 = |unit: fn(u16) -> [u8; 2]| "\u{feff}".encode_utf16().chain(text.encode_utf16()).flat_map(unit).collect::<Vec<u8>>();
        let latin1 = |b: &[u8]| b.iter().map(|&b| b as char).collect::<String>(); // stands for the ANSI code page
        for bytes in [text.into(), format!("\u{feff}{text}").into_bytes(), utf16(u16::to_le_bytes), utf16(u16::to_be_bytes)] {
            assert_eq!(parse(&decode(&bytes, latin1)), parse(text), "{:?}", &bytes[..4]);
        }
        let c = parse(&decode(b"folder = D:\\Espa\xf1a\nname = Shot\n", latin1));
        assert_eq!((c.folder.as_str(), c.name.as_str()), ("D:\\España", "Shot"));
    }

    #[test]
    fn settings_not_read_exactly_are_not_written_back() {
        let ansi = b"name = Caf\xe9\nfolder = D:\\Shots\n";
        assert_eq!(parse(&decode(ansi, |b| String::from_utf8_lossy(b).into())).folder, "D:\\Shots"); // read all the same
        assert_eq!(exact(ansi), None);
        assert_eq!(exact("name = Снимок\n# é\n".as_bytes()).as_deref(), Some("name = Снимок\n# é\n"));
        assert_eq!(exact(&["name = Снимок\n# ".as_bytes(), b"\xe9\n"].concat()), None); // UTF-8 but for one byte
        assert_eq!(exact(b"\xff\xfea\0=\0b\0").as_deref(), Some("a=b"));
        assert_eq!(exact(b"\xff\xfea\0=\0\x00\xd8"), None); // half a surrogate pair
        assert_eq!(exact(b"\xff\xfea\0=\0b"), None); // half a character
    }

    #[test]
    fn a_file_that_was_not_written_is_not_a_screenshot_taken() {
        let s = String::from;
        // file wanted, its path, on the clipboard, uploading
        assert_eq!(outcome(true, s(""), true, false), Err(true));
        assert_eq!(outcome(true, s(""), false, false), Err(false));
        assert_eq!(outcome(true, s(r"C:\s\a.png"), true, false), Ok(Some(s(r"C:\s\a.png"))));
        assert_eq!(outcome(false, s(""), true, false), Ok(Some(s("")))); // "To a file" is off
        assert_eq!(outcome(false, s(""), false, true), Ok(Some(s(""))));
        assert_eq!(outcome(false, s(""), false, false), Ok(None));
    }
}
