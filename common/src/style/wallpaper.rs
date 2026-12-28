//! The accent colour taken from the wallpaper: on until the user turns it off, and only while they picked no accent of their
//! own. The taskbar looks at the wallpaper (`serenebar/src/wall_accent.rs`) and leaves the colour in a shared file.
use super::{Style, cache::{Cached, Flag}, rgb, storage::write_file};
use std::io;

static FOLLOW: Flag = Flag::new("accent-wallpaper.txt");
static FOUND: Cached<u32> = Cached::new("wallpaper-accent.txt", u32::MAX);

pub fn accent_follows_wallpaper() -> bool { FOLLOW.get(|| true) }

pub fn try_set_accent_follows_wallpaper(on: bool) -> io::Result<()> {
    FOLLOW.set(on)?;
    super::broadcast();
    Ok(())
}

fn parse(text: Option<&str>) -> u32 {
    text.and_then(|t| u32::from_str_radix(t.trim(), 16).ok()).map_or(u32::MAX, |v| rgb((v >> 16) as u8, (v >> 8) as u8, v as u8))
}

/// The wallpaper's accent for `style`, when it is to be used there: the themed looks keep the colour they are made of.
pub(super) fn accent(style: Style) -> Option<u32> {
    let plain = matches!(style, Style::Normal | Style::Dock | Style::Tiling | Style::Win7 | Style::Win7Dark | Style::Win11Light | Style::Win11Dark);
    if !plain || !accent_follows_wallpaper() { return None; }
    Some(FOUND.get(parse)).filter(|&c| c != u32::MAX)
}

/// What the taskbar found in the wallpaper (None: no colour in it). Every program repaints when that is another one.
pub fn set_wallpaper_accent(c: Option<u32>) {
    let c = c.unwrap_or(u32::MAX);
    if FOUND.get(parse) == c { return; }
    let text = if c == u32::MAX { String::new() } else { format!("{:02X}{:02X}{:02X}", c & 255, c >> 8 & 255, c >> 16 & 255) };
    if write_file("wallpaper-accent.txt", &text).is_ok() {
        FOUND.store(c);
        super::broadcast();
    }
}

fn hsl([r, g, b]: [u8; 3]) -> (f32, f32, f32) {
    let [r, g, b] = [r, g, b].map(|v| v as f32 / 255.0);
    let (max, min) = (r.max(g).max(b), r.min(g).min(b));
    let (l, d) = ((max + min) / 2.0, max - min);
    if d < 1e-4 { return (0.0, 0.0, l); }
    let s = d / (1.0 - (2.0 * l - 1.0).abs());
    let h = if max == r { ((g - b) / d).rem_euclid(6.0) } else if max == g { (b - r) / d + 2.0 } else { (r - g) / d + 4.0 };
    (h * 60.0, s.min(1.0), l)
}

fn from_hsl(h: f32, s: f32, l: f32) -> u32 {
    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let x = c * (1.0 - ((h / 60.0).rem_euclid(2.0) - 1.0).abs());
    let (r, g, b) = match (h / 60.0) as u32 { 0 => (c, x, 0.0), 1 => (x, c, 0.0), 2 => (0.0, c, x), 3 => (0.0, x, c), 4 => (x, 0.0, c), _ => (c, 0.0, x) };
    let m = l - c / 2.0;
    let ch = |v: f32| ((v + m) * 255.0).round().clamp(0.0, 255.0) as u8;
    rgb(ch(r), ch(g), ch(b))
}

/// The colour that stands out in a picture, bright and strong enough for buttons and marks; None for a grey one.
pub fn pick_accent(pixels: &[[u8; 3]]) -> Option<u32> {
    const BUCKETS: usize = 24;
    let mut sums = [(0f32, 0f32, 0f32, 0f32); BUCKETS]; // weight, hue offset, saturation, lightness
    for &p in pixels {
        let (h, s, l) = hsl(p);
        // washed out, nearly black and nearly white pixels say nothing about the colour
        if s < 0.18 || !(0.12..=0.92).contains(&l) { continue; }
        let w = s * (1.0 - (2.0 * l - 1.0).abs());
        let i = (h / 15.0) as usize % BUCKETS;
        let e = &mut sums[i];
        *e = (e.0 + w, e.1 + w * (h - i as f32 * 15.0), e.2 + w * s, e.3 + w * l);
    }
    // a colour can lie across the border of two buckets: neighbours count half
    let weight = |i: usize| sums[i].0 + 0.5 * (sums[(i + 1) % BUCKETS].0 + sums[(i + BUCKETS - 1) % BUCKETS].0);
    let best = (0..BUCKETS).max_by(|&a, &b| weight(a).total_cmp(&weight(b)))?;
    let best = [best, (best + 1) % BUCKETS, (best + BUCKETS - 1) % BUCKETS].into_iter().max_by(|&a, &b| sums[a].0.total_cmp(&sums[b].0))?;
    let (w, h, s, l) = sums[best];
    if w <= pixels.len() as f32 * 0.004 { return None; }
    Some(from_hsl(best as f32 * 15.0 + h / w, (s / w).clamp(0.55, 0.95), (l / w).clamp(0.52, 0.66)))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn hue(c: u32) -> f32 { hsl([c as u8, (c >> 8) as u8, (c >> 16) as u8]).0 }

    #[test]
    fn a_grey_picture_has_no_accent() {
        assert_eq!(pick_accent(&[[90, 90, 92]; 400]), None);
        assert_eq!(pick_accent(&[[0, 0, 0]; 400]), None);
        assert_eq!(pick_accent(&[]), None);
    }

    #[test]
    fn the_colour_that_covers_most_wins_over_grey_and_specks() {
        let mut p = vec![[40, 40, 44]; 500];
        p.extend([[30, 90, 200]; 300]);
        p.extend([[250, 30, 30]; 20]);
        let h = hue(pick_accent(&p).unwrap());
        assert!((205.0..235.0).contains(&h), "{h}");
    }

    #[test]
    fn a_dark_or_pale_colour_becomes_one_that_can_be_seen() {
        for p in [[60, 20, 70], [235, 200, 240]] {
            let c = pick_accent(&[p; 100]).unwrap();
            let (_, s, l) = hsl([c as u8, (c >> 8) as u8, (c >> 16) as u8]);
            assert!((0.5..=0.68).contains(&l) && s >= 0.5, "{p:?}: {s} {l}");
        }
    }

    #[test]
    fn red_across_the_end_of_the_circle_stays_red() {
        let mut p = vec![[220, 30, 40]; 100];
        p.extend([[220, 45, 30]; 100]);
        let h = hue(pick_accent(&p).unwrap());
        assert!(!(20.0..340.0).contains(&h), "{h}");
    }

    #[test]
    fn colours_go_there_and_back() {
        assert_eq!(parse(Some("0A84FF")), rgb(10, 132, 255));
        assert_eq!(parse(Some("")), u32::MAX);
        assert_eq!(parse(None), u32::MAX);
    }
}
