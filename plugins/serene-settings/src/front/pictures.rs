//! Clicks in a drawing, the programs' icons and the wallpapers as pixels.
use super::*;

/// A click in the picture at `x`, `y`, as parts of its width and height.
pub fn press_picture(row: usize, x: f32, y: f32, event: Mouse) {
    let Some((l, top, _)) = spot(row) else { return };
    let (dpi, high) = APP.with_borrow(|a| (a.dpi, a.pages.get(a.page).map_or(0, |p| p.rows[row..row + picture_rows(&p.rows, row).max(1)].iter().map(row_height).sum::<i32>())));
    let r = col(WIDE * dpi / 96, dpi).1;
    let lp = at(l + ((r - l) as f32 * x) as i32, top + ((high * dpi / 96) as f32 * y) as i32);
    let msg = match event { Mouse::Down => WM_LBUTTONDOWN, Mouse::Move => WM_MOUSEMOVE, Mouse::Up => WM_LBUTTONUP };
    unsafe { SendMessageW(host(), msg, 0, lp) };
    tell(Change::Page);
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mouse { Down, Move, Up }

/// The icon of a program, `size` pixels. Reads the file, so from a thread of its own.
pub fn program_picture(file: &str, index: i32, size: i32) -> Option<Picture> {
    let mut icon: HICON = null_mut();
    if unsafe { windows_sys::Win32::UI::Shell::SHDefExtractIconW(wide(file).as_ptr(), index, 0, &mut icon, null_mut(), size as u32 & 0xFFFF) } != 0 || icon.is_null() { return None; }
    let on = |ground: u32| dib_of(size, size, ground, |dc| unsafe { _ = DrawIconEx(dc, 0, 0, icon, size, size, 0, null_mut(), DI_NORMAL) });
    let both = (on(0), on(0xFF_FFFF));
    unsafe { DestroyIcon(icon) };
    Some(Picture { wide: size as u32, high: size as u32, bgra: cut_out(&both.0?, &both.1?) })
}

/// A picture or a video's thumbnail from a file, filling `w` by `h`; without a file the desktop's colour.
pub(super) fn of_file(file: Option<&std::path::Path>, w: i32, h: i32) -> Option<Picture> {
    let mut bgra = dib_of(w, h, 0, |dc| unsafe {
        let bmp = scaled_wallpaper(dc, file, w, h);
        if bmp.is_null() { return; }
        let mem = CreateCompatibleDC(dc);
        let old = SelectObject(mem, bmp);
        BitBlt(dc, 0, 0, w, h, mem, 0, 0, SRCCOPY);
        SelectObject(mem, old);
        DeleteDC(mem);
        DeleteObject(bmp);
    })?;
    for p in bgra.as_chunks_mut::<4>().0 { p[3] = 255; }
    Some(Picture { wide: w as u32, high: h as u32, bgra })
}

/// A 32-bit picture in memory (top row first) and its pixels.
unsafe fn dib(like: HDC, w: i32, h: i32) -> Option<(HBITMAP, *mut u32)> {
    let mut bi: BITMAPINFO = std::mem::zeroed();
    bi.bmiHeader = BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: w, biHeight: -h, biPlanes: 1, biBitCount: 32, ..std::mem::zeroed() };
    let mut bits = null_mut();
    let bmp = CreateDIBSection(like, &bi, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
    (!bmp.is_null()).then_some((bmp, bits as *mut u32))
}

/// What `draw` paints on a ground of `ground` (0x00BBGGRR), as pixels.
fn dib_of(w: i32, h: i32, ground: u32, draw: impl FnOnce(HDC)) -> Option<Vec<u8>> {
    unsafe {
        let screen = GetDC(null_mut());
        let mem = CreateCompatibleDC(screen);
        let made = dib(screen, w.max(1), h.max(1));
        ReleaseDC(null_mut(), screen);
        let Some((bmp, bits)) = made else { DeleteDC(mem); return None };
        let old = SelectObject(mem, bmp as _);
        let brush = CreateSolidBrush(ground);
        FillRect(mem, &RECT { left: 0, top: 0, right: w, bottom: h }, brush);
        DeleteObject(brush as _);
        draw(mem);
        GdiFlush();
        let px = std::slice::from_raw_parts(bits as *const u8, (w * h * 4) as usize).to_vec();
        SelectObject(mem, old);
        DeleteObject(bmp as _);
        DeleteDC(mem);
        Some(px)
    }
}

/// The same drawing on black and on white: how much of the ground shows through is the opacity.
fn cut_out(black: &[u8], white: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(black.len());
    for (b, w) in black.as_chunks::<4>().0.iter().zip(white.as_chunks::<4>().0) {
        let through = (0..3).map(|i| w[i].saturating_sub(b[i])).max().unwrap_or(0);
        let a = 255 - through;
        let full = |c: u8| if a == 0 { 0 } else { (u32::from(c) * 255 / u32::from(a)).min(255) as u8 };
        out.extend([full(b[0]), full(b[1]), full(b[2]), a]);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_drawing_on_black_and_white_gives_its_opacity() {
        // nothing drawn, a solid red (BGRA), half a white
        let out = cut_out(&[0, 0, 0, 0, 0, 0, 255, 0, 128, 128, 128, 0], &[255, 255, 255, 0, 0, 0, 255, 0, 255, 255, 255, 0]);
        assert_eq!(out, [0, 0, 0, 0, 0, 0, 255, 255, 255, 255, 255, 128]);
    }
}
