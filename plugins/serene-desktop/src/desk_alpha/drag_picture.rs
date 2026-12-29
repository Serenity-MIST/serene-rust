//! What hangs on the pointer while desktop icons are dragged: the icons themselves, as big as on the desktop. Without a picture
//! of ours `SHDoDragDrop` adds Windows' own, twice that size, which hid the place the icon would land on.
use super::*;

/// No picture is wider or higher than this around the pointer: icons far from the grabbed one are left out.
const REACH: i32 = 220;

/// A 32-bit premultiplied picture and where the pointer is in it. Whoever gets it owns `bmp`.
pub struct DragPicture { pub bmp: HBITMAP, pub w: i32, pub h: i32, pub hot: (i32, i32) }

/// The smallest rectangle around the icons (left, top, size) that are in reach of the pointer; None: none is.
fn around(icons: &[(i32, i32, i32)], at: (i32, i32), reach: i32) -> Option<RECT> {
    icons.iter().filter(|i| near(**i, at, reach)).map(|&(x, y, px)| RECT { left: x, top: y, right: x + px, bottom: y + px }).reduce(rect_union)
}

fn near((x, y, px): (i32, i32, i32), at: (i32, i32), reach: i32) -> bool {
    x >= at.0 - reach && y >= at.1 - reach && x + px <= at.0 + reach && y + px <= at.1 + reach
}

/// The selected icons as they are on the desktop now; `at`: the pointer in list coordinates.
pub unsafe fn drag_picture(at: (i32, i32)) -> Option<DragPicture> {
    let reach = ui::sc(REACH);
    let items: Vec<ItemLayout> = STATE.with_borrow(|s| s.items.iter().filter(|it| it.sel).cloned().collect());
    let place = |it: &ItemLayout| (it.cx - it.m.icon_px / 2, it.iy, it.m.icon_px);
    let area = around(&items.iter().map(place).collect::<Vec<_>>(), at, reach)?;
    let mut surf = Surface::default();
    if !surf.ensure(area.right - area.left, area.bottom - area.top) { return None; }
    let (mut canvas, mut g): (*mut GpBitmap, *mut GpGraphics) = (ptr::null_mut(), ptr::null_mut());
    if GdipCreateBitmapFromScan0(surf.w, surf.h, surf.w * 4, PX_PARGB, surf.bits as *mut u8, &mut canvas) != 0 || canvas.is_null() { return None; }
    if GdipGetImageGraphicsContext(canvas as *mut GpImage, &mut g) == 0 && !g.is_null() {
        GdipSetPixelOffsetMode(g, PixelOffsetModeHalf);
        for it in items.iter().filter(|it| near(place(it), at, reach)) {
            let (x, y, px) = place(it);
            let thumb = it.thumb_path.as_ref().map_or(ptr::null_mut(), |p| crate::desk_thumbs::get(p, px));
            let icon = if thumb.is_null() { crate::desk_icons::ensure_cached(it.sys_idx, px) } else { thumb };
            let arrow = if it.link { crate::desk_arrow::ensure(px) } else { ptr::null_mut() };
            for part in [icon, arrow].into_iter().filter(|p| !p.is_null()) {
                GdipDrawImageRectI(g, part as *mut GpImage, x - area.left, y - area.top, px, px);
            }
        }
        GdipDeleteGraphics(g);
    }
    GdipDisposeImage(canvas as *mut GpImage);
    // the bitmap leaves the surface, which then has only its device context to free
    SelectObject(surf.dc, surf.old);
    let bmp = std::mem::replace(&mut surf.bmp, ptr::null_mut());
    surf.old = ptr::null_mut();
    Some(DragPicture { bmp, w: surf.w, h: surf.h, hot: (at.0 - area.left, at.1 - area.top) })
}

#[cfg(test)]
#[test]
fn the_picture_is_as_big_as_the_icons_near_the_pointer() {
    let size = |r: RECT| (r.right - r.left, r.bottom - r.top);
    // one icon: its own size, not Windows' 96
    assert_eq!(size(around(&[(10, 20, 48)], (30, 40), 220).unwrap()), (48, 48));
    // a neighbour comes along, one at the other end of the screen does not
    assert_eq!(size(around(&[(10, 20, 48), (10, 84, 48), (1200, 20, 48)], (30, 40), 220).unwrap()), (48, 112));
    assert!(around(&[(1200, 20, 48)], (30, 40), 220).is_none());
}
