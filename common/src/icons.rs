//! Window icons for a light and a dark Windows. Each program carries them as resources `id * 100 + look` (0 dark, 1 light),
//! drawn by scripts/make-icons.mjs; `id` is its plain icon's.
use crate::style;
use windows_sys::Win32::{
    Foundation::HWND,
    System::LibraryLoader::GetModuleHandleW,
    UI::WindowsAndMessaging::{GetSystemMetrics, ICON_BIG, ICON_SMALL, IMAGE_ICON, LR_SHARED, LoadImageW, SM_CXICON, SM_CXSMICON, SendMessageW, WM_GETICON, WM_SETICON},
};

/// The icon resource of program `id`, light or dark.
pub fn resource(id: u16) -> u16 { id * 100 + u16::from(style::light()) }

/// Gives `hwnd` the icon of program `id` for the current style. Call it once the window exists and on
/// every `style::msg()`; a program without these resources keeps the icon it has.
pub fn apply(hwnd: HWND, id: u16) {
    let res = resource(id);
    unsafe {
        for (which, metric) in [(ICON_BIG, SM_CXICON), (ICON_SMALL, SM_CXSMICON)] {
            let size = GetSystemMetrics(metric);
            let icon = LoadImageW(GetModuleHandleW(std::ptr::null()), res as usize as *const u16, IMAGE_ICON, size, size, LR_SHARED);
            if !icon.is_null() && SendMessageW(hwnd, WM_GETICON, which as usize, 0) != icon as isize {
                SendMessageW(hwnd, WM_SETICON, which as usize, icon as isize);
            }
        }
    }
}
