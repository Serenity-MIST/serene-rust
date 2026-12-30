//! The off-screen picture of the two window preview popups: painted there and copied to the window in one go. The popups
//! are normal windows rather than layered ones, which keeps DWM's live thumbnails above their own paint.
use super::*;

struct Buffer {
    dc: HDC,
    bmp: HBITMAP,
    old: HGDIOBJ,
    w: i32,
    h: i32,
}

impl Buffer {
    unsafe fn new(dc: HDC, w: i32, h: i32) -> Option<Self> {
        let bmp = CreateCompatibleBitmap(dc, w, h);
        if bmp.is_null() { return None; }
        let memory = CreateCompatibleDC(dc);
        if memory.is_null() {
            DeleteObject(bmp);
            return None;
        }
        Some(Self { dc: memory, bmp, old: SelectObject(memory, bmp), w, h })
    }
}

impl Drop for Buffer {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.old);
            DeleteObject(self.bmp);
            DeleteDC(self.dc);
        }
    }
}

thread_local! {
    static FRAME_CACHE: RefCell<HashMap<usize, Buffer>> = RefCell::new(HashMap::new());
}

/// Drops the picture kept for `host` when the popup hides.
pub(super) fn release(host: HWND) {
    if !host.is_null() {
        FRAME_CACHE.with_borrow_mut(|cache| { cache.remove(&(host as usize)); });
    }
}

pub(super) struct Frame {
    host: usize,
    buffer: Option<Buffer>,
    paint: RECT,
}

impl Frame {
    pub(super) unsafe fn new(host: HWND, dc: HDC, bounds: RECT, rc_paint: RECT) -> Option<Self> {
        let (w, h) = (bounds.right - bounds.left, bounds.bottom - bounds.top);
        if w <= 0 || h <= 0 { return None; }
        let paint = thumbs::clamp_paint_rect(rc_paint, RECT { left: 0, top: 0, right: w, bottom: h })?;
        let kept = if host.is_null() { None } else { FRAME_CACHE.with_borrow_mut(|c| c.remove(&(host as usize))) };
        let buffer = match kept {
            Some(b) if b.w == w && b.h == h => b,
            _ => Buffer::new(dc, w, h)?,
        };
        SelectClipRgn(buffer.dc, null_mut());
        IntersectClipRect(buffer.dc, paint.left, paint.top, paint.right, paint.bottom);
        PatBlt(buffer.dc, paint.left, paint.top, paint.right - paint.left, paint.bottom - paint.top, BLACKNESS);
        Some(Self { host: host as usize, buffer: Some(buffer), paint })
    }

    pub(super) fn dc(&self) -> HDC { self.buffer.as_ref().unwrap().dc }

    pub(super) fn paint(&self) -> RECT { self.paint }

    pub(super) unsafe fn present(&self, dc: HDC) {
        let p = self.paint;
        BitBlt(dc, p.left, p.top, p.right - p.left, p.bottom - p.top, self.dc(), p.left, p.top, SRCCOPY);
    }
}

impl Drop for Frame {
    fn drop(&mut self) {
        if let Some(buffer) = self.buffer.take() {
            unsafe { SelectClipRgn(buffer.dc, null_mut()) };
            if self.host != 0 {
                FRAME_CACHE.with_borrow_mut(|cache| { cache.insert(self.host, buffer); });
            }
        }
    }
}
