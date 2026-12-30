//! serenebar: macOS dock rounded primitives and vector glyphs.

use super::*;

/// A rounded rectangle path (`rad` = corner radius) in `g`.
pub(super) unsafe fn round_path(x: f32, y: f32, w: f32, h: f32, rad: f32) -> *mut GpPath {
    let d = (2.0 * rad).min(w).min(h).max(0.5);
    let mut path: *mut GpPath = null_mut();
    GdipCreatePath(FillModeAlternate, &mut path);
    GdipAddPathArc(path, x, y, d, d, 180.0, 90.0);
    GdipAddPathArc(path, x + w - d, y, d, d, 270.0, 90.0);
    GdipAddPathArc(path, x + w - d, y + h - d, d, d, 0.0, 90.0);
    GdipAddPathArc(path, x, y + h - d, d, d, 90.0, 90.0);
    GdipClosePathFigure(path);
    path
}

pub(super) fn argb(c: u32, a: f32) -> u32 {
    ((a.clamp(0.0, 1.0) * 255.0).round() as u32) << 24 | (c & 255) << 16 | (c & 0xFF00) | (c >> 16 & 255)
}

/// A hairline on glass (dividers, separators in panels): solid, a step off the glass.
pub(crate) fn hair() -> u32 {
    if light() { rgb(198, 201, 208) } else { rgb(72, 72, 78) }
}

pub(crate) unsafe fn fill_round(dc: HDC, x: f32, y: f32, w: f32, h: f32, rad: f32, c: u32, a: f32) {
    if a <= 0.004 || w <= 0.0 || h <= 0.0 {
        return;
    }
    let g = canvas(dc);
    if g.is_null() {
        return;
    }
    let path = round_path(x, y, w, h, rad);
    let mut br: *mut GpSolidFill = null_mut();
    GdipCreateSolidFill(argb(c, a), &mut br);
    GdipFillPath(g, br as *mut GpBrush, path);
    GdipDeleteBrush(br as *mut GpBrush);
    GdipDeletePath(path);
    GdipDeleteGraphics(g);
}

/// A soft rounded wash over the glass (hover, the app in front, the open panel's item) of strength `a`: a veil of
/// white on dark glass, of black on light glass.
pub(crate) unsafe fn wash(dc: HDC, r: RECT, a: f32, rad: i32) {
    let (c, a) = if light() { (rgb(20, 24, 34), a * 0.62) } else { (rgb(255, 255, 255), a) };
    fill_round(dc, r.left as f32, r.top as f32, (r.right - r.left) as f32, (r.bottom - r.top) as f32, rad as f32, c, a);
}

