//! Whether a window lies under a bar, and how strong the shade around the bar's texts (`halo.rs`) is because of it.

use super::*;

/// Over the wallpaper, whose brightness the texts already go by, and over a window of any colour.
const RESTING: u8 = 75;
const COVERED: u8 = 205;

thread_local! {
    static UNDER: RefCell<Vec<(HWND, bool)>> = const { RefCell::new(Vec::new()) }; // as `look` last saw it
}

/// Looks under every bar again; what it finds is part of the bars' signature (`view_sig`), so a change draws them again.
pub(crate) unsafe fn look() -> Vec<bool> {
    let bars = if see_through() { std::iter::once(BAR.load(Relaxed) as HWND).chain(second::bars().into_iter().map(|b| b.0)).filter(|b| !b.is_null()).collect() } else { Vec::new() };
    let _aware = tiler::Aware::new(); // the bar's own coordinates are scaled on a monitor of another DPI
    let now: Vec<_> = bars.into_iter().map(|b| (b, window_under(b))).collect();
    let found = now.iter().map(|n| n.1).collect();
    UNDER.set(now);
    found
}

unsafe fn window_under(bar: HWND) -> bool {
    let (mut at, mut both): (RECT, RECT) = (zeroed(), zeroed());
    if IsWindowVisible(bar) == 0 || GetWindowRect(bar, &mut at) == 0 { return false; }
    let mut w = bar;
    // the Z-order can change during the walk: never without an end
    for _ in 0..2000 {
        w = GetWindow(w, GW_HWNDNEXT);
        if w.is_null() { return false; }
        if IsWindowVisible(w) == 0 || IsIconic(w) != 0 || GetWindowLongW(w, GWL_EXSTYLE) as u32 & WS_EX_TRANSPARENT != 0 { continue; }
        // a maximized window and the edge of another may touch the bar by a pixel or two
        if IntersectRect(&mut both, &snap::frame(w), &at) == 0 || (both.right - both.left).min(both.bottom - both.top) < sc(6) { continue; }
        if fullscreen::desktop_class(w) { return false; } // the wallpaper: nothing below it is seen
        if tray::window_pid(w) != std::process::id() && !fullscreen::cloaked(w) { return true; }
    }
    false
}

fn see_through() -> bool { i18n::style::bar_opacity() < 55 }

/// How strong the shade on `hwnd` is, 0 for none: only the bars have one, and only while they are see-through.
pub(super) fn strength(hwnd: HWND) -> u8 {
    if !see_through() || (hwnd != BAR.load(Relaxed) as HWND && !second::is_bar(hwnd)) { return 0; }
    if UNDER.with_borrow(|u| u.iter().any(|&(b, under)| b == hwnd && under)) { COVERED } else { RESTING }
}

/// The colour of the small second line (the date): nearly as strong as the text itself over a window, softer over the wallpaper.
pub(crate) fn second_line() -> u32 {
    mix(pal().dim, pal().text, if UNDER.with_borrow(|u| u.iter().any(|u| u.1)) { 0.9 } else { 0.35 })
}
