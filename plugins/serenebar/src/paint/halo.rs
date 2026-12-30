//! A soft shade around what is drawn on a see-through bar, dark around light text and light around dark text, so that it can be read
//! over a white window as over the wallpaper: as Windows does it for the names on the desktop. Pure: `cover.rs` says how strong.

/// `px` are the bar's pixels, premultiplied, `w` in a row, with `ground` as the alpha of its background. Whatever is more solid than
/// that was drawn on it and gets the shade, `strong` of 255 beside it and gone `2 * r` pixels further.
pub(crate) fn shade(px: &mut [u32], w: usize, ground: u8, r: usize, strong: u8, dark: bool) {
    if strong == 0 || w == 0 || px.len() < w { return; }
    let (h, ground, room) = (px.len() / w, u32::from(ground), 255 - u32::from(ground).min(254));
    let mut on: Vec<u8> = px.iter().map(|p| ((p >> 24).saturating_sub(ground) * 255 / room) as u8).collect();
    let mut line = vec![0u8; w.max(h)];
    for _ in 0..2 {
        for y in 0..h { blur(&mut on, y * w, 1, w, r, &mut line); }
        for x in 0..w { blur(&mut on, x, w, h, r, &mut line); }
    }
    for (p, on) in px.iter_mut().zip(on) {
        // a letter is thin: near it a third of the pixels are its own
        let near = (u32::from(on) * 7 / 2).min(255) * u32::from(strong) / 255;
        let a = *p >> 24;
        if near == 0 || a == 255 { continue; }
        let under = near * (255 - a) / 255;
        let c = if dark { 0 } else { under * 0x0001_0101 };
        *p = (a + under) << 24 | ((*p & 0x00FF_FFFF) + c);
    }
}

/// The mean over `2 * r + 1` neighbours, for the `n` values from `from` on, `step` apart.
fn blur(v: &mut [u8], from: usize, step: usize, n: usize, r: usize, line: &mut [u8]) {
    for i in 0..n { line[i] = v[from + i * step]; }
    let mut sum: u32 = line[..n.min(r)].iter().map(|&b| u32::from(b)).sum();
    for i in 0..n {
        if i + r < n { sum += u32::from(line[i + r]); }
        if i > r { sum -= u32::from(line[i - r - 1]); }
        v[from + i * step] = (sum / (2 * r as u32 + 1)) as u8;
    }
}

#[cfg(test)]
mod tests {
    use super::shade;

    /// A white line of 2 x 10 pixels in the middle of 40 x 30, on a bar with an alpha of 1.
    fn bar(line: u32) -> Vec<u32> { (0..40 * 30).map(|i| if (19..21).contains(&(i % 40)) && (10..20).contains(&(i / 40)) { line } else { 0x0100_0000 }).collect() }
    /// What one sees of a pixel over a window of one grey.
    fn over(p: u32, below: u32) -> u32 { (p & 255) + below * (255 - (p >> 24)) / 255 }

    #[test]
    fn white_text_is_read_over_a_white_window_and_black_over_black() {
        let mut px = bar(0xFFFF_FFFF);
        shade(&mut px, 40, 1, 3, 190, true);
        assert_eq!(px[15 * 40 + 19], 0xFFFF_FFFF, "the text stays as it is");
        assert!(over(px[15 * 40 + 18], 255) < 130, "beside it: {}", over(px[15 * 40 + 18], 255));
        assert_eq!(px[0], 0x0100_0000, "far from it the bar stays see-through");
        let mut px = bar(0xFF00_0000);
        shade(&mut px, 40, 1, 3, 190, false);
        assert!(over(px[15 * 40 + 18], 0) > 125, "beside it: {}", over(px[15 * 40 + 18], 0));
        assert!(px.iter().all(|p| p & 255 <= p >> 24), "premultiplied still");
    }

    #[test]
    fn nothing_changes_without_anything_drawn_or_wanted() {
        let mut px = vec![0x6600_0000; 60];
        shade(&mut px, 10, 0x66, 3, 190, true);
        assert_eq!(px, vec![0x6600_0000; 60]);
        let (mut a, b) = (bar(0xFFFF_FFFF), bar(0xFFFF_FFFF));
        shade(&mut a, 40, 1, 3, 0, true);
        assert_eq!(a, b);
    }
}
