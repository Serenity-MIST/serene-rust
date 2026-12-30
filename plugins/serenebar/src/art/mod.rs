//! Shapes, app icons and pictures drawn with GDI+: smooth edges at any scale.
use super::*;
use windows_sys::Win32::Graphics::GdiPlus::{
    GdipAddPathArc, GdipClosePathFigure, GdipCreateBitmapFromScan0, GdipCreatePath, GdipDeletePath, GdipDisposeImage,
    GdipDrawImageRectRect, GdipFillPath, GdipSetInterpolationMode, GdipSetPixelOffsetMode, GdipSetSmoothingMode, GpBitmap, GpImage,
    InterpolationModeHighQualityBicubic, PixelOffsetModeHighQuality,
};

mod icons;
mod labels;
mod shapes;
mod system;

pub(crate) use icons::{canvas, draw_icon, draw_icon_temp, forget_icons};
pub(crate) use labels::app_name;
pub(crate) use shapes::{fill_round, hair, wash};
pub(crate) use system::dib;

