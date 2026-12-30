//! Shapes, app icons and pictures drawn with GDI+: smooth edges at any scale.
use super::*;
use windows_sys::Win32::Graphics::GdiPlus::{
    ColorAdjustTypeDefault, ColorMatrix, ColorMatrixFlagsDefault, GdipAddPathArc, GdipClosePathFigure, GdipCreateBitmapFromScan0, GdipCreateImageAttributes, GdipCreatePath, GdipDeletePath, GdipDisposeImage,
    GdipDisposeImageAttributes, GdipDrawImageRectRect, GdipDrawLine, GdipFillPath, GdipSetImageAttributesColorMatrix, GdipSetInterpolationMode, GdipSetPixelOffsetMode, GdipSetSmoothingMode, GpBitmap, GpImage,
    GpImageAttributes, InterpolationModeHighQualityBicubic, PixelOffsetModeHighQuality,
};

mod icons;
mod labels;
mod shapes;
mod system;

pub(crate) use icons::{canvas, draw_icon, draw_icon_temp, draw_tray_icon, forget_icons, forget_tray_icons};
pub(crate) use labels::{app_name, real_name};
pub(crate) use shapes::{fill_round, hair, wash};
pub(crate) use system::{dib, draw_avatar, power_with_update, user_name};

use shapes::{argb, round_path};
