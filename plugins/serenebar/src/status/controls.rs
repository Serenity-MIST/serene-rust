//! The battery of the panels, and the glyphs beside it.
use super::*;

/// The battery with its level and a bolt; while it charges it breathes a little.
unsafe fn battery(dc: HDC, cx: i32, cy: i32, side: i32, ink: u32) {
    let (pct, ac) = BAT.get();
    let side = side.max(1);
    let ink = if crate::paint::battery_moves(pct, ac) { mix(ink, pal().text, pulse(now_ms())) } else { ink };
    let left = cx - side / 2;
    let right = left + side - sc(3);
    let h = side / 4;
    let b = RECT { left, right, top: cy - h, bottom: cy + h };
    let d = sc(1);
    fill(dc, b, ink, sc(4));
    fill(dc, RECT { left: left + d, right: right - d, top: cy - h + d, bottom: cy + h - d }, pal().bg, sc(3));
    fill(dc, RECT { left: right + d, right: right + sc(3), top: cy - h / 2, bottom: cy + h / 2 }, ink, d);
    crate::paint::battery_level(dc, b, pct, ac, ink);
}

fn pulse(ms: u64) -> f32 {
    let phase = (ms % 2400) as f32 / 2400.0;
    0.48 * (1.0 - (2.0 * phase - 1.0).abs())
}

/// The speaker for a volume and mute state (the rows of the mixer).
pub(crate) unsafe fn speaker_level(dc: HDC, rc: RECT, ink: u32, level: i32, muted: bool) {
    text(dc, if muted || level <= 0 { "\u{E74F}" } else { "\u{E767}" }, rc, ink, DT_CENTER);
}

/// A glyph of a panel; the battery is drawn with its level while the PC is plugged in.
pub(crate) unsafe fn control(dc: HDC, glyph: &str, rc: RECT, ink: u32, flags: u32) {
    if matches!(glyph, "\u{E83E}" | "\u{E83F}") && BAT.get().1 {
        let side = sc(22).min(rc.right - rc.left).min(rc.bottom - rc.top);
        return battery(dc, (rc.left + rc.right) / 2, (rc.top + rc.bottom) / 2, side, ink);
    }
    text(dc, glyph, rc, ink, flags);
}

#[cfg(test)]
#[test]
fn the_charging_battery_breathes() {
    assert_eq!(pulse(0), pulse(2400));
    assert!(pulse(1200) > pulse(400));
}
