//! Pure typed notification card model and action routing.

use std::path::PathBuf;

pub(crate) const MAX_VISIBLE: usize = 4;
pub(crate) const MAX_PENDING: usize = 20;
pub(crate) const DEFAULT_TIMEOUT_MS: u64 = 6000;
pub(crate) const SHOT_TIMEOUT_MS: u64 = 8000;

/// Typed notification origin. First-party providers carry exact IDs so stale cards never act on newer data.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) enum ToastSource {
    App { notif_id: u32, aumid: String },
    ScreenshotAuto { capture_id: u64, copied: bool, w: i32, h: i32, has_bmp: bool },
    ScreenshotSaved { path: PathBuf, size: String, video: bool },
    LowBattery { pct: i32 },
    Reminder,
    /// Its number in `notif_keep`.
    TrayBalloon(u32),
}

/// The tray icon that said it, which is told of a click: its window, its message, its number and the version it speaks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub(crate) struct Teller { pub(crate) hwnd: isize, pub(crate) message: u32, pub(crate) id: u32, pub(crate) version: u32 }

impl Teller {
    /// Tells the program that its message was clicked. False: it wants no messages.
    pub(crate) unsafe fn tell(&self) -> bool {
        use windows_sys::Win32::{Foundation::{HWND, POINT}, UI::WindowsAndMessaging::{AllowSetForegroundWindow, GetCursorPos, GetWindowThreadProcessId, IsWindow, PostMessageW}};
        let mut at = POINT { x: 0, y: 0 };
        unsafe { GetCursorPos(&mut at) };
        let Some((wp, lp)) = self.click(at.x, at.y) else { return false };
        let (window, mut pid) = (self.hwnd as HWND, 0);
        unsafe {
            if IsWindow(window) == 0 { return false; } // it ended since
            GetWindowThreadProcessId(window, &mut pid);
            AllowSetForegroundWindow(pid); // it may open a window now
            PostMessageW(window, self.message, wp, lp) != 0
        }
    }

    /// NIN_BALLOONUSERCLICK as `Shell_NotifyIcon` promises it: (wParam, lParam). None: the program wants no messages.
    pub(crate) fn click(&self, x: i32, y: i32) -> Option<(usize, isize)> {
        const CLICKED: u32 = 0x405;
        if self.hwnd == 0 || self.message == 0 { return None; }
        Some(if self.version >= 4 { ((x as u16 as usize) | (y as u16 as usize) << 16, (CLICKED | (self.id & 0xffff) << 16) as isize) } else { (self.id as usize, CLICKED as isize) })
    }
}

impl ToastSource {
    pub(crate) fn is_screenshot(&self) -> bool {
        matches!(self, Self::ScreenshotAuto { .. } | Self::ScreenshotSaved { .. })
    }

    pub(crate) fn capture_id(&self) -> Option<u64> {
        match self {
            Self::ScreenshotAuto { capture_id, .. } => Some(*capture_id),
            _ => None,
        }
    }
}

/// Action buttons and card click targets. Third-party replies/buttons are intentionally never fabricated.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CardAction {
    OpenCard,
    OpenApp,
    EditShot,
    RetryCopy,
    CopySaved,
    OpenFolder,
    ToggleExpand,
    Dismiss,
}

/// One live notification card in the stack.
#[derive(Clone, Debug)]
pub(crate) struct ToastCard {
    pub(crate) uid: u64,
    pub(crate) source: ToastSource,
    pub(crate) app: String,
    pub(crate) title: String,
    pub(crate) body: String,
    pub(crate) time: String,
    pub(crate) expanded: bool,
    pub(crate) timeout_ms: u64,
    pub(crate) remaining_ms: f32,
    pub(crate) leaving: bool,
    pub(crate) hovered: bool,
    pub(crate) feedback: Option<String>,
}

impl ToastCard {
    pub(crate) fn new(source: ToastSource, app: String, title: String, body: String, time: String, timeout_ms: u64) -> Self {
        let timeout_ms = timeout_ms.max(1000);
        Self { uid: 0, source, app, title, body, time, expanded: false, timeout_ms, remaining_ms: timeout_ms as f32, leaving: false, hovered: false, feedback: None }
    }

    pub(crate) fn can_expand(&self) -> bool {
        self.body.chars().count() > 80 || self.body.contains('\n')
    }
}

/// Returns the ordered pill actions shown on `card` (excluding the always-present close glyph).
pub(crate) fn actions_for(card: &ToastCard) -> Vec<CardAction> {
    let mut out = Vec::new();
    match &card.source {
        ToastSource::App { aumid, .. } => {
            if !aumid.is_empty() {
                out.push(CardAction::OpenApp);
            }
            if card.can_expand() {
                out.push(CardAction::ToggleExpand);
            }
        }
        ToastSource::ScreenshotAuto { copied, has_bmp, .. } => {
            if *has_bmp && !*copied {
                out.push(CardAction::RetryCopy);
            }
            if *has_bmp {
                out.push(CardAction::EditShot);
            }
        }
        ToastSource::ScreenshotSaved { video, .. } => {
            if !*video {
                out.push(CardAction::CopySaved);
            }
            out.push(CardAction::EditShot);
            out.push(CardAction::OpenFolder);
        }
        ToastSource::LowBattery { .. } | ToastSource::Reminder | ToastSource::TrayBalloon(_) => {
            if card.can_expand() {
                out.push(CardAction::ToggleExpand);
            }
        }
    }
    out
}
