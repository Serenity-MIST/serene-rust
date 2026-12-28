//! File types and Windows programs that Serene registers as handlers and redirects: shared by the installer (serenetools and
//! Photo Viewer) and by the Default apps page of serene-settings, so the lists cannot drift apart.

/// Windows' programs that serenetools stands in for. mmc.exe: only eventvwr/devmgmt/diskmgmt.msc, the rest passes through.
pub const WT_REPLACES: [&str; 5] = ["notepad.exe", "calc.exe", "regedit.exe", "mmc.exe", "wmplayer.exe"];

/// (ProgID, name in "Open with" and RegisteredApplications, serenetools command, what it is, extensions).
pub const WT_TYPES: [(&str, &str, &str, &str, &[&str]); 2] = [
    ("SereneText", "Serene Notepad", "notepad", "Text file", &["txt", "log", "ini", "cfg", "md", "env"]),
    ("SereneMedia", "Serene Player", "player", "Media file", &["mp3", "wav", "wma", "m4a", "aac", "flac", "ogg", "opus", "mp4", "m4v", "mkv", "avi", "wmv", "mov", "webm", "3gp"]),
];

/// Photo Viewer's types, in step with serenephotos's EXTS.
pub const PV_EXTS: [&str; 11] = ["jpg", "jpeg", "jfif", "png", "bmp", "gif", "tif", "tiff", "webp", "heic", "avif"];
pub const PV_PROG: &str = "SerenePhoto";
pub const PV_APP: &str = "Serene Photo Viewer";
