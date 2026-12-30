use super::*;

pub(crate) const CLR_NONE: isize = 0xFFFF_FFFF; // list background / text background: let the parent's wallpaper show through
thread_local! { pub(crate) static WALL: std::cell::Cell<(isize, i32, i32)> = const { std::cell::Cell::new((0, 0, 0)) }; } // (HBITMAP, w, h)
/// The virtual screen (every monitor): x, y, width, height. The desktop window covers it so each monitor gets its wallpaper.
pub(crate) fn virt() -> (i32, i32, i32, i32) {
    unsafe { (GetSystemMetrics(SM_XVIRTUALSCREEN), GetSystemMetrics(SM_YVIRTUALSCREEN), GetSystemMetrics(SM_CXVIRTUALSCREEN), GetSystemMetrics(SM_CYVIRTUALSCREEN)) }
}

pub(crate) static LABEL_OLD: std::sync::atomic::AtomicIsize = std::sync::atomic::AtomicIsize::new(0); // the rename box (only one exists at a time)

/// The Recycle Bin's shell address: the name of its row on the desktop.
pub(crate) const BIN: &str = "::{645FF040-5081-101B-9F08-00AA002F954E}";
/// Whether the bin holds anything: 0 not known yet, 1 empty, 2 full. Asked off the UI thread (a big bin is slow to count).
pub(crate) static BIN_FULL: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);
thread_local! { pub(crate) static BIN_SHOWN: std::cell::Cell<u8> = const { std::cell::Cell::new(0) }; }
pub(crate) const SIZE_UNKNOWN: u64 = u64::MAX; // a folder's size is not counted
#[derive(Clone)]
pub(crate) struct Row { pub(crate) name: String, pub(crate) dir: bool, pub(crate) size: u64, pub(crate) time: u64, pub(crate) icon: i32 }

/// The desktop's list, its folder and the rows shown.
pub(crate) struct State { pub(crate) list: HWND, pub(crate) dir: PathBuf, pub(crate) rows: Vec<Row> }
thread_local! {
    pub(crate) static ST: RefCell<State> = const { RefCell::new(State { list: ptr::null_mut(), dir: PathBuf::new(), rows: vec![] }) };
}
pub(crate) static SORT_COL: AtomicUsize = AtomicUsize::new(0); // 0 name, 1 modified, 2 type, 3 size
pub(crate) static SORT_ASC: AtomicBool = AtomicBool::new(true);

pub(crate) fn row(name: String, m: Option<&fs::Metadata>) -> Row {
    let dir = m.is_some_and(|m| m.is_dir());
    Row { name, dir, size: m.map_or(0, |m| m.len()), time: m.map_or(0, |m| m.last_write_time()), icon: -1 }
}

pub(crate) const MENU_ZIP: u32 = 0x9001;
pub(crate) const MENU_EXTRACT: u32 = 0x9002;
pub(crate) const MENU_START_PIN: u32 = 0x903A;
pub(crate) const MENU_RENAME: u32 = 0x9004;
pub(crate) const MENU_CMD: u32 = 0x9005;
pub(crate) const MENU_TERM: u32 = 0x9006;
pub(crate) const MENU_CODE: u32 = 0x9007;
pub(crate) const MENU_CMD_ADMIN: u32 = 0x9008;
pub(crate) const MENU_PS_ADMIN: u32 = 0x9009;
pub(crate) const MENU_OPEN: u32 = 0x9010;
pub(crate) const MENU_OPEN_WITH: u32 = 0x9011;
pub(crate) const MENU_CUT: u32 = 0x9012;
pub(crate) const MENU_COPY: u32 = 0x9013;
pub(crate) const MENU_COPY_PATH: u32 = 0x9014;
pub(crate) const MENU_DELETE: u32 = 0x9015;
pub(crate) const MENU_PROPERTIES: u32 = 0x9016;
pub(crate) const MENU_MORE: u32 = 0x9017;
pub(crate) const MENU_WALLPAPER: u32 = 0x9018;
pub(crate) const MENU_LOCATION: u32 = 0x9019;
pub(crate) const MENU_RUNAS: u32 = 0x901C;
pub(crate) const MENU_EDIT: u32 = 0x901D;
pub(crate) const MENU_SHORTCUT: u32 = 0x901E;
pub(crate) const MENU_SHORTCUT_DESKTOP: u32 = 0x9038;
pub(crate) const MENU_BG_FULL: u32 = 0x9039;
pub(crate) const MENU_CHECKSUM: u32 = 0x901F;
pub(crate) const MENU_PS_RUN: u32 = 0x9021;
pub(crate) const MENU_WALLPAPER_SCREEN: u32 = 0x9040; // + the screen's index, for up to WALLPAPER_SCREENS of them
pub(crate) const WALLPAPER_SCREENS: usize = 8;

pub(crate) static RENAMING: AtomicBool = AtomicBool::new(false); // sh::rename pumps messages; the refresh waits
