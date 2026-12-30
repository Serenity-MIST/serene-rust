//! serene-desktop: the desktop (`--desktop`: icons, fences, wallpaper), the Recycle Bin (`--bin`) and the "Choose an app" window
//! (`--choose-app <file>`). Folders are Serene Files' business: started with one, this program hands it on (`startup.rs`).
#![windows_subsystem = "windows"]
use std::{cell::RefCell, env, fs, os::windows::fs::MetadataExt, path::{Path, PathBuf}, ptr, sync::atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed}};
use serene_common::{t, tf, THIS_PC, is_this_pc_address};
use windows_sys::Win32::{Foundation::*, Graphics::Gdi::{ClientToScreen, GetStockObject, InvalidateRect, ScreenToClient}, System::LibraryLoader::GetModuleHandleW, UI::{Controls::*, HiDpi::GetDpiForWindow, Input::KeyboardAndMouse::{GetCapture, GetFocus, GetKeyState, IsWindowEnabled, ReleaseCapture, SetCapture, SetFocus}, Shell::*, WindowsAndMessaging::*}};
mod everything;
mod handlers;
use handlers::*;
mod zipx; // our own ZIP engine (deflate, inflate, container)
mod jobs; // our own copier, ZIP packer, ZIP/7z unpacker (background, progress in the status line)
mod in_use; mod exact; // exact: files whose name an ordinary path cannot say
mod progress; // the Windows 11 style file-operation dialog: percentage, speed, remaining time, Pause / Resume and Cancel
mod shellwin; // registers the window as a shell window: "Show in folder" from other apps selects the file
mod classic; // the desktop hands Explorer's own folder windows (explorer.exe /select) over to us (#342)
mod menu; // the folder's own menu, painted in our colours
mod item_tip; // full-filename and metadata hover tooltip for list items
mod preview; // the picture next to the pointer over pictures and videos
mod copy_conflicts;
mod task_dialog; mod checksum; // "SHA-256 checksum" of a file, compared with the one on the clipboard
mod power; // the desktop's Alt+F4: shut down, restart, sleep, sign out
mod ui; // the look: palette, painted tabs / toolbar / address pill / status line, dark theme
mod pins; mod jump_list; mod labels; mod start_pins; // jump_list: the pins in the taskbar's menu (#3238); labels: colour labels of folders, the "Favorites" of the left pane (#2191); start_pins: Serene Start pins shared with serenebar
mod explorer_pins; // Windows Explorer's pinned Quick access folders, imported on first run (#1109)
mod recycle; // serene-desktop --bin: the Recycle Bin window (restore, delete, empty) without Explorer
mod desk_arrow; mod desk_icons; // high-DPI shell icons (SHIL_EXTRALARGE / SHIL_JUMBO) and drag ghost bitmaps; also the shortcut arrow
mod desk_alpha; // unified 32-bit ARGB dirty-rect desktop compositor (live wallpapers + static)
mod desk_thumbs; // desktop file thumbnails loaded in the background (#1109)
mod desk_metrics; // icon / cell / label numbers for the desktop size presets (pure, tested without Windows)
mod places;
mod slideshow; // Windows' desktop slideshow, moved on while Explorer is not there to do it (#1934)
mod desktop; mod desk_sys; mod fences; // desktop system rows + desktop fences
mod newfile; // "New" submenu: registry ShellNew file types with their icons, plus "New file type…"
mod layouts; // desktop icon history, manual checkpoints and undo restore
mod listing;
mod date_format;
mod actions; mod ask_delete; mod icons_only; mod batch_rename; // the question before the Recycle Bin (#1931); Rename: the name box on one item, a window for several
mod undo; // Ctrl+Z / Ctrl+Y: undo and redo file operations made through this window
mod menus;
mod openwith; // "Open with…": Windows' picker, else our own list of the file type's programs (#667)
mod appchooser; // the "Choose an app" window of "Open with…": every app that can open the file, a search field, "Browse…" last
mod drop_effect;
mod startup; mod navigate; mod home;
use home::{HOME, home_label, is_home, is_home_address};
mod rowicons; mod thumbicons; // the icons of the file list and thumbnail placeholders, read in the background
mod details; // the details pane on the right of the list (icon, name, type / size / location / date, Properties)
mod finding;
mod edits;
mod clipboard_file;
mod clipcue; // the cue on files waiting on the clipboard: cut = dimmed icon, copy = outline (#681)
mod share;
mod thumbq; // which picture is made next: the rows on screen first
mod viewmode; mod selmenu; mod compact; // compact (#1786): "Decrease space between items", spacing numbers, pure and tested
mod folder_dates; mod folders; mod shellbags; // each folder's sort order, view, visits, and Windows Explorer ShellBags fallback
mod wm; mod runtime_guard; // custom: crash breadcrumbs and a message pump that survives GetMessageW errors
use wm::{WM_DESKCHANGED, WM_DESTHUMB, WM_DIRSIZE, WM_GO, WM_JOB, WM_LABEL_FULL, WM_LOOK, WM_NAV, WM_NET, WM_PICTURE, WM_RENAMED, WM_RETRY, WM_SEARCH, WM_SELECT, WM_TAB, WM_TAB_DRAG, WM_TAB_DRAG_LEAVE, WM_TAB_MOVE, WM_THUMB, WM_THUMB_ICON};
use places::*;
use desktop::*; use desk_sys::*;
use listing::*;
use actions::*;
use undo::*;
use menus::*;
use startup::*;
pub(crate) use navigate::*;
use rowicons::*;
use finding::*;
use edits::*;

mod state;
use state::*;
use state::CLR_NONE; // explicit: the UI globals also export a CLR_NONE
/// Wallpaper for the desktop window.
mod wall;
mod wndproc;
use wndproc::proc;
mod main_helpers;
use main_helpers::*;
#[cfg(test)]
mod main_tests;

/// Shell integration through COM (windows crate): file operations, context menu, drag and drop.
mod sh;

/// The desktop's own logic: icons stay where the user puts them (positions saved per name), dropping one onto a folder
/// icon moves it into the folder, and a host window for Wallpaper Engine (it draws behind the icons).
mod desk;

fn main() {
    serene_common::launch::only_starts();
    runtime_guard::install();
    if serene_common::launch::args().nth(1).as_deref() == Some("--settings") {
        return serene_common::settings::open_and_wait(&serene_common::launch::args().nth(2).unwrap_or_default());
    }
    if startup::choose_app() { return; }
    let bin = bin_wanted();
    if let Some(t) = namespace_target().filter(|t| !bin && !is_this_pc_address(t) && !is_network_address(t) && !is_home_address(t)) {
        // control.exe opens its own window; explorer.exe given a namespace address opens it directly (no folder verb involved)
        // Only the "open" verb of folders is ours: control.exe and explorer.exe <address> both come back here through it
        // (an endless control.exe <-> serene-desktop loop, flickering cursor). The "explore" verb still has Explorer's own
        // handler, so it shows the panel / Recycle Bin in a real Explorer window. The hop mark stops any loop that remains.
        if env::var_os("RX_NS_HOP").is_none() {
            let addr = if t.starts_with("::") { format!("shell:{t}") } else { t };
            unsafe { env::set_var("RX_NS_HOP", "1") }; // inherited by whatever the shell starts from here
            let (f, v) = (w(&addr), w("explore"));
            let mut sei: SHELLEXECUTEINFOW = unsafe { std::mem::zeroed() };
            sei.cbSize = size_of::<SHELLEXECUTEINFOW>() as u32;
            sei.fMask = 0x0000_0100 | 0x0000_0400; // SEE_MASK_NOASYNC (we exit right after) | SEE_MASK_FLAG_NO_UI
            sei.lpVerb = v.as_ptr();
            sei.lpFile = f.as_ptr();
            sei.nShow = SW_SHOWNORMAL;
            unsafe { ShellExecuteExW(&mut sei) };
        }
        return;
    }
    let desktop = serene_common::launch::args().nth(1).as_deref() == Some("--desktop");
    if !desktop && !bin { return startup::open_folder(); }
    let _desktop_guard = if desktop { let Some(guard) = claim_desktop_instance() else { return }; Some(guard) } else { None };
    sh::init();
    unsafe {
        // DPI awareness is declared in the manifest. The screen DPI is just the startup default.
        ui::init_scale();
        ui::gdiplus_start(); icons_only::reload(); desk_arrow::reload(); date_format::reload();
        ui::dark_mode();
        InitCommonControlsEx(&INITCOMMONCONTROLSEX { dwSize: size_of::<INITCOMMONCONTROLSEX>() as u32, dwICC: ICC_LISTVIEW_CLASSES });
        if bin { sh::init(); return recycle::run(); } // OLE: for dragging out
        let inst = GetModuleHandleW(ptr::null());
        serene_common::story::started("desktop");
        // a Progman window of ours up before Explorer's kept a sign-in Explorer from becoming the shell (no Settings, no Win+I)
        serene_common::settings::wait_for_explorer(std::time::Duration::from_secs(45));
        // COLOR_BACKGROUND, the user's solid colour when there is no picture, never black (#108, #111)
        let bg = windows_sys::Win32::Graphics::Gdi::GetSysColorBrush(1) as _;
        // the whole screen: it paints the wallpaper too; the icon list sits above the bar (desk_top / desk_bottom)
            // class "Progman" like explorer's desktop, so Wallpaper Engine & co. find it; title "serene-desk" tells it apart
            // from explorer's ("Program Manager") for serene-session
            let pm = w("Progman");
            RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(proc), hInstance: inst, lpszClassName: pm.as_ptr(), hCursor: LoadCursorW(0 as _, IDC_ARROW), hIcon: LoadIconW(inst, 1 as _), hbrBackground: bg, ..std::mem::zeroed() });
            RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(desk::workerw_proc), hInstance: inst, lpszClassName: w("WorkerW").as_ptr(), ..std::mem::zeroed() });
            RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(desk::defview_proc), hInstance: inst, lpszClassName: w("SHELLDLL_DefView").as_ptr(), ..std::mem::zeroed() });
            let (vx, vy, vw, vh) = virt(); // every monitor: the wallpaper reaches the secondary ones too (#67)
            let d = CreateWindowExW(WS_EX_TOOLWINDOW, pm.as_ptr(), w("serene-desk").as_ptr(), desk::DESKTOP_STYLE, vx, vy, vw, vh, 0 as _, 0 as _, inst, ptr::null());
            SetWindowPos(d, HWND_BOTTOM, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW);
        let mut msg = std::mem::zeroed();
        while runtime_guard::next_message(&mut msg) {
            let list = ST.with_borrow(|st| st.list);
            // Before translating or dispatching to the focused child: the list, address/search
            // edit and navigation all share the close-tab and reopen-tab shortcuts, but owned dialogs have their own root
            // and bare/Shift-only bindings must not steal typing in text boxes.
            if (msg.message == WM_KEYDOWN || msg.message == WM_SYSKEYDOWN)
                && !browser.is_null() && GetAncestor(msg.hwnd, GA_ROOT) == browser && IsWindowEnabled(browser) != 0
            {
                let mods = serene_common::shortcuts::current_mods();
                if handlers::allow_close_tab_globally(msg.hwnd == list, mods)
                    && serene_common::shortcuts::get(serene_common::shortcuts::Action::ExplorerCloseTab).matches(mods, msg.wParam as u32)
                {
                    if msg.lParam & (1 << 30) == 0 { tab_close(browser); }
                    continue;
                }
                if handlers::allow_close_tab_globally(msg.hwnd == list, mods)
                    && serene_common::shortcuts::get(serene_common::shortcuts::Action::ExplorerReopenTab).matches(mods, msg.wParam as u32)
                {
                    if msg.lParam & (1 << 30) == 0 { tab_reopen(browser); }
                    continue;
                }
            }
            // F11 (configurable): the whole screen and back, as in Explorer (#779)
            if (msg.message == WM_KEYDOWN || msg.message == WM_SYSKEYDOWN)
                && !browser.is_null() && GetAncestor(msg.hwnd, GA_ROOT) == browser
            {
                let mods = serene_common::shortcuts::current_mods();
                let vk = msg.wParam as u32;
                if serene_common::shortcuts::get(serene_common::shortcuts::Action::ExplorerFullscreen).matches(mods, vk)
                    && handlers::allow_fullscreen_key(focus_is_text_input(browser), mods, vk)
                {
                    if msg.lParam & (1 << 30) == 0 {
                        toggle_fullscreen(browser);
                    }
                    continue;
                }
            }
            // ` opens Terminal in the folder shown; WM_CHAR already accounts for Shift and the layout, edit boxes are left alone
            if msg.message == WM_CHAR && msg.wParam == b'`' as usize && !msg.hwnd.is_null() {
                let list = ST.with_borrow(|st| st.list);
                let root = GetAncestor(list, GA_ROOT);
                let dir = cur_dir();
                if (msg.hwnd == list || msg.hwnd == root) && dir.is_absolute() && !sh::is_portable(&dir) {
                    if msg.lParam & (1 << 30) == 0 { open_term(root, &dir); } // once per press
                    continue;
                }
            }
            if matches!(msg.message, WM_MOUSEWHEEL | WM_MOUSEHWHEEL) && folder_wheel(&msg) { continue; }
            if msg.message == WM_KEYDOWN || msg.message == WM_SYSKEYDOWN {
                let mods = serene_common::shortcuts::current_mods();
                let is_undo = serene_common::shortcuts::get(serene_common::shortcuts::Action::ExplorerUndo).matches(mods, msg.wParam as u32);
                let is_redo = serene_common::shortcuts::get(serene_common::shortcuts::Action::ExplorerRedo).matches(mods, msg.wParam as u32);
                if is_undo || is_redo {
                    let root = GetAncestor(msg.hwnd, GA_ROOT);
                    let target = if !browser.is_null() { browser } else { FindWindowW(w("Progman").as_ptr(), w("serene-desk").as_ptr()) };
                    if !target.is_null() && root == target && IsWindowEnabled(target) != 0 && !focus_is_text_input(target) {
                        if msg.lParam & (1 << 30) == 0 {
                            if is_undo { undo_last(target); } else { redo_last(target); }
                        } // first key-down only; edit boxes keep native text undo/redo
                        continue;
                    }
                }
            }
            if wndproc::dispatch_loop_key(&msg, list) { continue; }
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
    undo::wait_for_deletes();
}
