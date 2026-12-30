//! Looks at the wallpaper for the accent colour (`common/src/style/wallpaper.rs`) and for how bright it is under the bar: Wallpaper Engine's when it runs, else
//! Windows' own. It looks when a file changed where they and the setting are kept; the picture is read only when it is another one.
use serene_common::{changes::Folders, proc, style};
use std::{path::{Path, PathBuf}, sync::atomic::{AtomicU32, Ordering::Relaxed}, time::{Duration, SystemTime}};
use windows_sys::Win32::Graphics::GdiPlus::*;

/// How bright the wallpaper is along each edge of the screen, 0..=254, a byte per edge: bottom, top, left, right. 255: not known.
static EDGES: AtomicU32 = AtomicU32::new(u32::MAX);

/// The brightness of the wallpaper along the edge `side`.
pub(crate) fn brightness(side: style::Side) -> Option<u8> {
    let at = match side { style::Side::Bottom => 0, style::Side::Top => 1, style::Side::Left => 2, style::Side::Right => 3 };
    Some(EDGES.load(Relaxed).to_le_bytes()[at]).filter(|&b| b != u8::MAX)
}

/// The brightness along the four edges of a picture of `SIDE` x `SIDE` pixels.
fn edges(pixels: &[[u8; 3]]) -> [u8; 4] {
    const DEEP: usize = 4; // of 64: about as much of the screen as the bar takes
    let mut sums = [(0u32, 0u32); 4];
    for (i, [r, g, b]) in pixels.iter().enumerate() {
        let (x, y) = (i % SIDE, i / SIDE);
        let light = (u32::from(*r) * 299 + u32::from(*g) * 587 + u32::from(*b) * 114) / 1000;
        for (sum, on) in sums.iter_mut().zip([y >= SIDE - DEEP, y < DEEP, x < DEEP, x >= SIDE - DEEP]) {
            if on { *sum = (sum.0 + light, sum.1 + 1); }
        }
    }
    sums.map(|(sum, n)| if n == 0 { u8::MAX } else { (sum / n).min(254) as u8 })
}

const SIDE: usize = 64;

pub(crate) fn watch() {
    let mut seen: Option<(PathBuf, Option<SystemTime>, bool)> = None;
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
        let Some(file) = engine.as_deref().and_then(engine_picture).or_else(windows_picture) else { continue };
        let follows = style::accent_follows_wallpaper();
        let now = (file.clone(), changed(&file), follows);
        if seen.as_ref() == Some(&now) { continue; }
        if let Some(pixels) = unsafe { small(&file) } {
            let edges = u32::from_le_bytes(edges(&pixels));
            if EDGES.swap(edges, Relaxed) != edges { unsafe { crate::redraw_bars(); } }
            if follows { style::set_wallpaper_accent(style::pick_accent(&pixels)); }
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

/// The picture's colours, `SIDE` x `SIDE` of them, row by row.
unsafe fn small(file: &Path) -> Option<Vec<[u8; 3]>> {
    let name: Vec<u16> = file.to_str()?.encode_utf16().chain([0]).collect();
    let (mut image, mut thumb) = (std::ptr::null_mut::<GpBitmap>(), std::ptr::null_mut::<GpImage>());
    if GdipCreateBitmapFromFile(name.as_ptr(), &mut image) != 0 || image.is_null() { return None; }
    let made = GdipGetImageThumbnail(image as *mut GpImage, SIDE as u32, SIDE as u32, &mut thumb, 0, std::ptr::null_mut());
    GdipDisposeImage(image as *mut GpImage);
    if made != 0 || thumb.is_null() { return None; }
    let mut out = Vec::with_capacity(SIDE * SIDE);
    for y in 0..SIDE as i32 {
        for x in 0..SIDE as i32 {
            let mut argb = 0u32;
            GdipBitmapGetPixel(thumb as *mut GpBitmap, x, y, &mut argb);
            out.push([(argb >> 16) as u8, (argb >> 8) as u8, argb as u8]);
        }
    }
    GdipDisposeImage(thumb);
    (!out.is_empty()).then_some(out)
}

#[cfg(test)]
mod tests {
    use super::{SIDE, edges, selected};

    #[test]
    fn each_edge_has_its_own_brightness() {
        let white_below: Vec<[u8; 3]> = (0..SIDE * SIDE).map(|i| if i / SIDE >= SIDE / 2 { [255; 3] } else { [0; 3] }).collect();
        assert_eq!(edges(&white_below), [254, 0, 127, 127]);
        assert_eq!(edges(&[]), [u8::MAX; 4]);
    }

    #[test]
    fn the_first_monitor_with_a_wallpaper_counts() {
        let config = serde_json::json!({ "me": { "general": { "wallpaperconfig": { "selectedwallpapers": {
            "Monitor0": { "file": "" }, "Monitor1": { "file": "D:/we/431960/1/scene.pkg" } } } } } });
        assert_eq!(selected(&config, "me").as_deref(), Some("D:/we/431960/1/scene.pkg"));
        assert_eq!(selected(&config, "other"), None);
        assert_eq!(selected(&serde_json::json!({}), "me"), None);
    }
}
