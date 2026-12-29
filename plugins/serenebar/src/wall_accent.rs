//! Looks at the wallpaper for the accent colour (`common/src/style/wallpaper.rs`): Wallpaper Engine's when it runs, else
//! Windows' own. It looks when a file changed where they and the setting are kept; the picture is read only when it is another one.
use serene_common::{changes::Folders, proc, style};
use std::{path::{Path, PathBuf}, time::{Duration, SystemTime}};
use windows_sys::Win32::Graphics::GdiPlus::*;

pub(crate) fn watch() {
    let mut seen: Option<(PathBuf, Option<SystemTime>)> = None;
    let mut engine = engine_dir();
    let mut places = folders(engine.as_deref());
    std::thread::sleep(Duration::from_secs(4));
    let mut first = true;
    loop {
        // now and then without a sign too: Wallpaper Engine may have been started or closed
        let told = first || places.wait(Duration::from_secs(30));
        let now = engine_dir();
        let moved = now != engine;
        if moved { places = folders(now.as_deref()); engine = now; }
        if !told && !moved { continue; }
        if !std::mem::take(&mut first) { std::thread::sleep(Duration::from_secs(1)); } // until all of it is written
        serene_common::gaming::wait_over(); // no look at the disk during a game
        if !style::accent_follows_wallpaper() { seen = None; continue; }
        let Some(file) = engine.as_deref().and_then(engine_picture).or_else(windows_picture) else { continue };
        let now = (file.clone(), changed(&file));
        if seen.as_ref() == Some(&now) { continue; }
        if let Some(pixels) = unsafe { small(&file) } {
            style::set_wallpaper_accent(style::pick_accent(&pixels));
        }
        seen = Some(now); // a picture that cannot be read is not tried again until it changes
    }
}

fn changed(p: &Path) -> Option<SystemTime> { p.metadata().and_then(|m| m.modified()).ok() }

fn folders(engine: Option<&Path>) -> Folders {
    let themes = std::env::var_os("APPDATA").map(|d| PathBuf::from(d).join(r"Microsoft\Windows\Themes"));
    Folders::new(themes.into_iter().chain(style::data_dir()).chain(engine.map(Path::to_path_buf)))
}

/// Where Wallpaper Engine is, while it runs.
fn engine_dir() -> Option<PathBuf> {
    let pid = ["wallpaper64.exe", "wallpaper32.exe"].into_iter().find_map(|n| proc::pids(n).first().copied())?;
    PathBuf::from(proc::exe_path(pid)?).parent().map(Path::to_path_buf)
}

/// Windows keeps a JPEG copy of whatever picture is the wallpaper.
fn windows_picture() -> Option<PathBuf> {
    let copy = PathBuf::from(std::env::var_os("APPDATA")?).join(r"Microsoft\Windows\Themes\TranscodedWallpaper");
    copy.is_file().then_some(copy)
}

/// The preview of the wallpaper Wallpaper Engine shows on its first monitor.
fn engine_picture(dir: &Path) -> Option<PathBuf> {
    let config = std::fs::read(dir.join("config.json")).ok()?;
    let file = selected(&serde_json::from_slice(&config).ok()?, &std::env::var("USERNAME").unwrap_or_default())?;
    let folder = PathBuf::from(file.replace('/', r"\")).parent()?.to_path_buf();
    let named = std::fs::read(folder.join("project.json")).ok()
        .and_then(|t| serde_json::from_slice::<serde_json::Value>(&t).ok())
        .and_then(|v| Some(v.get("preview")?.as_str()?.to_string()));
    named.into_iter().chain(["preview.jpg", "preview.gif", "preview.png"].map(String::from)).map(|n| folder.join(n)).find(|p| p.is_file())
}

/// The file of the first monitor that has a wallpaper, from Wallpaper Engine's config.json for this Windows user.
fn selected(config: &serde_json::Value, user: &str) -> Option<String> {
    let picked = config.get(user)?.get("general")?.get("wallpaperconfig")?.get("selectedwallpapers")?;
    (0..16).filter_map(|i| picked.get(format!("Monitor{i}"))?.get("file")?.as_str()).find(|f| !f.is_empty()).map(String::from)
}

/// The picture's colours, at most 64 x 64 of them.
unsafe fn small(file: &Path) -> Option<Vec<[u8; 3]>> {
    let name: Vec<u16> = file.to_str()?.encode_utf16().chain([0]).collect();
    let (mut image, mut thumb) = (std::ptr::null_mut::<GpBitmap>(), std::ptr::null_mut::<GpImage>());
    if GdipCreateBitmapFromFile(name.as_ptr(), &mut image) != 0 || image.is_null() { return None; }
    let made = GdipGetImageThumbnail(image as *mut GpImage, 64, 64, &mut thumb, 0, std::ptr::null_mut());
    GdipDisposeImage(image as *mut GpImage);
    if made != 0 || thumb.is_null() { return None; }
    let mut out = Vec::with_capacity(64 * 64);
    for y in 0..64 {
        for x in 0..64 {
            let mut argb = 0u32;
            if GdipBitmapGetPixel(thumb as *mut GpBitmap, x, y, &mut argb) == 0 && argb >> 24 > 127 {
                out.push([(argb >> 16) as u8, (argb >> 8) as u8, argb as u8]);
            }
        }
    }
    GdipDisposeImage(thumb);
    (!out.is_empty()).then_some(out)
}

#[cfg(test)]
mod tests {
    use super::selected;
    #[test]
    fn the_first_monitor_with_a_wallpaper_counts() {
        let config = serde_json::json!({ "me": { "general": { "wallpaperconfig": { "selectedwallpapers": {
            "Monitor0": { "file": "" }, "Monitor1": { "file": "D:/we/431960/1/scene.pkg" } } } } } });
        assert_eq!(selected(&config, "me").as_deref(), Some("D:/we/431960/1/scene.pkg"));
        assert_eq!(selected(&config, "other"), None);
        assert_eq!(selected(&serde_json::json!({}), "me"), None);
    }
}
