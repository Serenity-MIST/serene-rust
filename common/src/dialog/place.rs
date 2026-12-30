//! Contrast ink selection, and owner-window centering for `crate::dialog`.
use crate::style::rgb;
use windows_sys::Win32::Foundation::RECT;

fn rel_luma(c: u32) -> f32 {
    let ch = |s: u32| {
        let v = ((c >> s) & 255) as f32 / 255.0;
        if v <= 0.03928 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
    };
    0.2126 * ch(0) + 0.7152 * ch(8) + 0.0722 * ch(16)
}

fn contrast_ratio(a: f32, b: f32) -> f32 {
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// Picks whichever of crisp white or near-black ink achieves higher WCAG contrast on `bg`.
pub(super) fn contrast_ink(bg: u32) -> u32 {
    let lb = rel_luma(bg);
    let dark = rgb(18, 22, 26);
    let white = rgb(255, 255, 255);
    if contrast_ratio(lb, rel_luma(dark)) >= contrast_ratio(lb, rel_luma(white)) { dark } else { white }
}

/// Centers a `(ww, wh)` dialog over `owner_rc` (or `work` when absent), clamped inside `work`.
pub(super) fn center_rect(owner_rc: Option<RECT>, work: RECT, ww: i32, wh: i32) -> (i32, i32) {
    let base = owner_rc.unwrap_or(work);
    let x = base.left + (base.right - base.left - ww) / 2;
    let y = base.top + (base.bottom - base.top - wh) / 2;
    let max_x = (work.right - ww).max(work.left);
    let max_y = (work.bottom - wh).max(work.top);
    (x.clamp(work.left, max_x), y.clamp(work.top, max_y))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contrast_ink_picks_readable_foreground_for_light_and_dark_accents() {
        assert_eq!(contrast_ink(rgb(43, 228, 202)), rgb(18, 22, 26));
        assert_eq!(contrast_ink(rgb(255, 143, 189)), rgb(18, 22, 26));
        assert_eq!(contrast_ink(rgb(0, 103, 192)), rgb(255, 255, 255));
        assert_eq!(contrast_ink(rgb(30, 30, 40)), rgb(255, 255, 255)); // dark custom accent
    }

    #[test]
    fn center_rect_centers_on_owner_and_clamps_to_work_area() {
        let work = RECT { left: 0, top: 0, right: 1920, bottom: 1040 };
        let owner = RECT { left: 100, top: 100, right: 900, bottom: 700 };
        assert_eq!(center_rect(Some(owner), work, 400, 300), (300, 250));
        let edge = RECT { left: -100, top: 900, right: 200, bottom: 1100 };
        assert_eq!(center_rect(Some(edge), work, 400, 300), (0, 740));
        assert_eq!(center_rect(None, work, 400, 300), (760, 370));
    }
}
