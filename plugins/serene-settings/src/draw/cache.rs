//! A picture or a video's thumbnail at the size it is shown.

use super::*;

/// The picture scaled to `w`x`h`; the desktop colour where there is none (or GDI+ cannot read it).
pub(crate) unsafe fn scaled_wallpaper(dc: HDC, path: Option<&std::path::Path>, w: i32, h: i32) -> HBITMAP {
    use windows_sys::Win32::Graphics::GdiPlus::*;
    unsafe {
        let (mem, bmp) = (CreateCompatibleDC(dc), CreateCompatibleBitmap(dc, w, h));
        let old = SelectObject(mem, bmp);
        FillRect(mem, &RECT { left: 0, top: 0, right: w, bottom: h }, GetSysColorBrush(COLOR_DESKTOP));
        if let Some(path) = path.filter(|p| live::is_video(p)) {
            if let Some(frame) = live::thumbnail(path, w.max(h) * 2) {
                let mut info: BITMAP = std::mem::zeroed();
                GetObjectW(frame as _, size_of::<BITMAP>() as i32, &mut info as *mut _ as _);
                let src = CreateCompatibleDC(dc);
                let was = SelectObject(src, frame as _);
                let (x, y, cw, ch) = serene_common::live_wallpaper::fill_crop(info.bmWidth, info.bmHeight, w, h);
                SetStretchBltMode(mem, HALFTONE);
                StretchBlt(mem, 0, 0, w, h, src, x, y, cw, ch, SRCCOPY);
                SelectObject(src, was);
                DeleteDC(src);
                DeleteObject(frame as _);
            }
        } else if let Some(path) = path {
            let (mut img, mut g) = (null_mut(), null_mut());
            if GdipLoadImageFromFile(wide(&path.to_string_lossy()).as_ptr(), &mut img) == Ok {
                let (mut iw, mut ih) = (0, 0);
                GdipGetImageWidth(img, &mut iw);
                GdipGetImageHeight(img, &mut ih);
                if GdipCreateFromHDC(mem, &mut g) == Ok {
                    let (x, y, cw, ch) = serene_common::live_wallpaper::fill_crop(iw as i32, ih as i32, w, h);
                    GdipSetInterpolationMode(g, InterpolationModeHighQualityBicubic);
                    // mirrored at its edges: past them is nothing, and scaling a small picture up (a solid color) mixes that in as stripes
                    let mut attrs = null_mut();
                    GdipCreateImageAttributes(&mut attrs);
                    GdipSetImageAttributesWrapMode(attrs, WrapModeTileFlipXY, 0, 0);
                    GdipDrawImageRectRectI(g, img, 0, 0, w, h, x, y, cw, ch, UnitPixel, attrs, 0, null_mut());
                    GdipDisposeImageAttributes(attrs);
                    GdipDeleteGraphics(g);
                }
                GdipDisposeImage(img); // releases the file
            }
        }
        SelectObject(mem, old);
        DeleteDC(mem);
        bmp
    }
}
