//! The look shared by the desktop's dialogs, menus and the Recycle Bin: colours, scale, fonts and painting.
#![allow(unsafe_op_in_unsafe_fn)]
use super::*;
use std::{cell::{Cell, RefCell}, collections::HashMap};
use windows_sys::Win32::Graphics::Gdi::*;

mod bin_list;
mod dialog_dpi;
mod frame;
mod name_box;
mod paint;

use bin_list::forget_brush;
pub use bin_list::{row_hot, style_list};
pub(crate) use bin_list::clear_below_rows;
pub(crate) use dialog_dpi::*;
pub use frame::{dark_mode, dark_title, restyle, show_painted};
pub(crate) use name_box::*;
pub(crate) use paint::*;
pub use serene_common::style::{pal, ui_face};

// sunk surfaces: darker than the window while dark, white while light
pub fn listbg() -> u32 { if serene_common::style::light() { serene_common::style::card() } else { mix(pal().bg, 0, 0.22) } }
pub fn pill() -> u32 { if serene_common::style::light() { mix(pal().bg, pal().text, 0.06) } else { mix(pal().bg, 0, 0.35) } }
pub fn off() -> u32 { mix(pal().dim, pal().bg, 0.45) }

thread_local! {
    pub(crate) static SCALE: Cell<f32> = const { Cell::new(1.0) };
    pub(crate) static DPI_GEN: Cell<u32> = const { Cell::new(0) }; // bumped whenever the DPI changes: desktop cache invalidation
}

pub(crate) fn dpi_gen() -> u32 { DPI_GEN.get() }

pub fn init_scale() {
    unsafe {
        let dc = GetDC(ptr::null_mut());
        set_dpi(GetDeviceCaps(dc, LOGPIXELSX as i32) as u32);
        ReleaseDC(ptr::null_mut(), dc);
    }
}

pub fn set_dpi(dpi: u32) {
    if dpi != 0 {
        if (SCALE.get() * 96.0).round() as u32 != dpi { DPI_GEN.set(DPI_GEN.get().wrapping_add(1)); } // only a real change bumps (#3837)
        SCALE.set(dpi as f32 / 96.0);
    }
}

pub fn sc(v: i32) -> i32 { (v as f32 * SCALE.get()).round() as i32 }
/// The window's DPI scale factor (1.0 at 96 DPI).
pub(crate) fn scale() -> f32 { SCALE.get() }

pub(crate) fn mix(a: u32, b: u32, t: f32) -> u32 {
    let ch = |s: u32| {
        let (x, y) = (((a >> s) & 255) as f32, ((b >> s) & 255) as f32);
        (x + (y - x) * t) as u32
    };
    ch(0) | ch(8) << 8 | ch(16) << 16
}

/// `font`, kept for good: for a paint that runs on every frame. Never `DeleteObject` it.
pub(crate) fn kept_font(px: i32, weight: i32, face: &'static str) -> isize {
    thread_local!(static KEPT: RefCell<HashMap<(i32, i32, &'static str), isize>> = RefCell::new(HashMap::new()));
    let height = sc(px); // the few sizes of the look, once per scale the window has been at
    KEPT.with_borrow_mut(|k| *k.entry((height, weight, face)).or_insert_with(|| font_px(height, weight, face)))
}

pub fn font(px: i32, weight: i32, face: &str) -> isize {
    font_px(sc(px), weight, face)
}

pub(super) fn font_px(height: i32, weight: i32, face: &str) -> isize {
    unsafe { CreateFontW(-height, 0, 0, 0, weight, 0, 0, 0, 1, 0, 0, 5, 0, w(face).as_ptr()) as isize }
}
