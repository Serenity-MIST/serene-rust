//! Start button navigation metrics and Start/Windows logo rendering.

use super::*;

/// Computes `(tile_px, gap_px)` for the four-square Start logo.
/// At 100% scale with Auto (`nav_px == None`), draws a 21 px logo (two 10 px tiles + 1 px gap)
/// when space permits, while respecting fixed navigation sizes and never clipping or overlapping.
pub(crate) fn logo_metrics(slot: i32, nav_px: Option<i32>, scale: f32, hover: f32, press: f32) -> (i32, i32) {
    let scale = scale.max(0.5);
    let gap = (scale as i32).max(1);
    let margin = (scale as i32).max(1);
    let max_total = (slot - 2 * margin).max(1);
    let max_tile = ((max_total - gap) / 2).max(1);
    let auto_tile = ((10.0 * scale).round() as i32).max(1);
    let base = app_icon::start_tile(nav_px, gap, auto_tile);
    let t = (base as f32 * (1.0 + 0.12 * hover) * (1.0 - 0.2 * press)).round() as i32;
    (t.clamp(1, max_tile), gap)
}

/// Use the same scaled size on each bar without changing hit targets.
pub(crate) fn navigation_px(r: RECT) -> Option<i32> {
    app_icon::navigation_px(opt(Opt::NavigationIconPx), display_scale(), (r.right - r.left).min(r.bottom - r.top))
}

/// The Start logo: four flat accent-tinted squares, growing gently on hover and squeezing on click.
pub(crate) unsafe fn start_logo(dc: HDC, r: RECT, hover: f32, press: f32) {
    let slot = (r.right - r.left).min(r.bottom - r.top);
    let (t, gap) = logo_metrics(slot, navigation_px(r), display_scale(), hover, press);
    let total = 2 * t + gap;
    let x0 = (r.left + r.right - total) / 2;
    let y0 = (r.top + r.bottom - total) / 2;
    let step = t + gap;
    let tint = [mix(pal().accent, pal().text, 0.35), mix(pal().accent, pal().text, 0.15), mix(pal().accent, pal().text, 0.15), pal().accent];
    for (k, (dx, dy)) in [(0, 0), (1, 0), (0, 1), (1, 1)].into_iter().enumerate() {
        let (px, py) = (x0 + dx * step, y0 + dy * step);
        unsafe { fill(dc, RECT { left: px, top: py, right: px + t, bottom: py + t }, tint[k], sc(3)) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn logo_metrics_draws_21px_at_100_percent_auto_and_respects_fixed_and_narrow_slots() {
        // 100% scale, Auto, normal 48 px bar (slot ~ 40 px): 2 * 10 + 1 = 21 px
        let (t, gap) = logo_metrics(40, None, 1.0, 0.0, 0.0);
        assert_eq!((t, gap), (10, 1));
        assert_eq!(2 * t + gap, 21);

        // 200% scale, Auto: 2 * 20 + 2 = 42 px
        let (t2, gap2) = logo_metrics(80, None, 2.0, 0.0, 0.0);
        assert_eq!((t2, gap2), (20, 2));
        assert_eq!(2 * t2 + gap2, 42);

        // Fixed navigation icon size takes precedence via app_icon::start_tile
        let (tf, gf) = logo_metrics(40, Some(24), 1.0, 0.0, 0.0);
        assert_eq!(tf, app_icon::start_tile(Some(24), gf, 10));
        assert_eq!((tf, gf), (11, 1));
        let (ts, gs) = logo_metrics(40, Some(16), 1.0, 0.0, 0.0);
        assert_eq!((ts, gs), (7, 1));

        // Narrow and tiny bar slots clamp without clipping or overlapping
        for slot in [6, 12, 18, 22] {
            let (tn, gn) = logo_metrics(slot, None, 1.0, 1.0, 0.0);
            assert!(tn >= 1 && gn >= 1);
            assert!(2 * tn + gn <= slot - 2, "slot={slot} total={} > {}", 2 * tn + gn, slot - 2);
        }
        let (tmin, gmin) = logo_metrics(2, None, 1.0, 0.0, 0.0);
        assert_eq!((tmin, gmin), (1, 1));
    }

}

