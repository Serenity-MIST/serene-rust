//! "Save as" and "Open" of any program: under the window stands the folder that is open in Serene Files, a click goes there.
//!
//! Everything happens on a thread of its own that lives as long as the dialog, so neither the dialog nor Serene Files can
//! hold up the taskbar. Never by itself: the dialog is touched only on the click.
use super::*;
use std::{cell::RefCell, path::Path};
use windows_sys::Win32::System::DataExchange::COPYDATASTRUCT;

const ARKE: usize = 0x454B_5241; // files/docs/integration.md
const LOOK: u32 = 100; // the button goes with the dialog
static AT: std::sync::atomic::AtomicIsize = std::sync::atomic::AtomicIsize::new(0);

thread_local! {
    static REPLY: RefCell<String> = const { RefCell::new(String::new()) };
    static LABEL: RefCell<Vec<u16>> = const { RefCell::new(Vec::new()) };
    static CLICKED: Cell<bool> = const { Cell::new(false) };
    static OVER: Cell<bool> = const { Cell::new(false) };
}

fn class_is(w: HWND, name: &str) -> bool {
    let mut c = [0u16; 40];
    let n = unsafe { GetClassNameW(w, c.as_mut_ptr(), 40) }.max(0) as usize;
    c[..n].iter().copied().eq(name.encode_utf16())
}

/// A window came to the front (called by the taskbar's event hook).
pub(crate) fn foreground(w: HWND) {
    if !class_is(w, "#32770") || AT.swap(w as isize, Relaxed) == w as isize { return; }
    let w = w as isize;
    std::thread::spawn(move || {
        // its parts are made a moment after the window
        for _ in 0..50 {
            std::thread::sleep(std::time::Duration::from_millis(100));
            if !stays(w as HWND) { break; }
            if let Some(edit) = unsafe { name_box(w as HWND) } { unsafe { stand_by(w as HWND, edit) }; break; }
        }
        let _ = AT.compare_exchange(w, 0, Relaxed, Relaxed);
    });
}

/// Whether the dialog is there still, and no other one came after it.
fn stays(dialog: HWND) -> bool { AT.load(Relaxed) == dialog as isize && unsafe { IsWindow(dialog) != 0 } }

/// The box for the file name. None: no dialog for files, or one that asks for a folder (there the path would be the answer).
unsafe fn name_box(dialog: HWND) -> Option<HWND> {
    unsafe extern "system" fn look(w: HWND, found: LPARAM) -> i32 {
        unsafe {
            if class_is(w, "Edit") && is_name_box(GetDlgCtrlID(w), GetDlgCtrlID(GetParent(w)), class_is(GetParent(w), "ComboBox")) {
                *(found as *mut HWND) = w;
                return 0;
            }
        }
        1
    }
    let mut found: HWND = null_mut();
    unsafe { EnumChildWindows(dialog, Some(look), &mut found as *mut _ as LPARAM) };
    (!found.is_null()).then_some(found)
}

/// `id` of the edit, of its parent, and whether that is a combo box: 1148 in "Open", 1001 in "Save as".
fn is_name_box(id: i32, parent: i32, combo: bool) -> bool { combo && (parent == 1148 || id == 1148 || id == 1001) }

/// The folder in front in the answer of Serene Files to `state`.
fn open_folder(reply: &str) -> Option<String> {
    let v: serde_json::Value = serde_json::from_str(reply).ok()?;
    let of = |v: &serde_json::Value, list: &str| {
        let all = v.get(list)?.as_array()?;
        all.iter().find(|x| x.get("active").and_then(|a| a.as_bool()) == Some(true)).or(all.first()).cloned()
    };
    let place = of(&of(&of(&v, "windows")?, "tabs")?, "panes")?.get("location")?.clone();
    (place.get("kind")?.as_str()? == "folder").then(|| place.get("path")?.as_str().map(String::from)).flatten()
}

unsafe fn ask_files(me: HWND) -> Option<String> {
    let class = crate::wide("ArkeWindow");
    let mut files = null_mut();
    // the windows of Settings have the same class and do not answer
    loop {
        files = unsafe { FindWindowExW(null_mut(), files, class.as_ptr(), null()) };
        if files.is_null() { return None; }
        if let Some(folder) = unsafe { ask_window(me, files) } { return Some(folder); }
    }
}

unsafe fn ask_window(me: HWND, files: HWND) -> Option<String> {
    REPLY.with_borrow_mut(String::clear);
    let text = r#"{"v":1,"cmd":"state","selection":false}"#;
    let data = COPYDATASTRUCT { dwData: ARKE, cbData: text.len() as u32, lpData: text.as_ptr() as *mut _ };
    let mut r = 0usize;
    unsafe { SendMessageTimeoutW(files, WM_COPYDATA, me as usize, &data as *const _ as LPARAM, SMTO_ABORTIFHUNG, 500, &mut r) };
    REPLY.with_borrow(|t| open_folder(t))
}

fn label(folder: &str) -> String {
    let name = Path::new(folder).file_name().map_or_else(|| folder.to_string(), |n| n.to_string_lossy().into_owned());
    tf!("Перейти в «{}»", "Go to {}", ar: "انتقل إلى {}", ja: "{} へ移動", pt: "Ir para {}", zh: "转到 {}", es: "Ir a {}", de: "Zu {} wechseln", fr: "Aller à {}", tr: "{} klasörüne git", tw: "前往 {}", ko: "{}(으)로 이동", uk: "Перейти до «{}»", pl: "Przejdź do {}", name)
}

unsafe fn stand_by(dialog: HWND, edit: HWND) {
    unsafe {
        let (class, inst) = (crate::wide("SereneDialogJump"), GetModuleHandleW(null()));
        RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(proc), hInstance: inst, lpszClassName: class.as_ptr(), hCursor: LoadCursorW(null_mut(), IDC_HAND), ..zeroed() });
        let me = CreateWindowExW(WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TOPMOST, class.as_ptr(), null(), WS_POPUP, 0, 0, 0, 0, null_mut(), null_mut(), inst, null());
        if me.is_null() { return; }
        ChangeWindowMessageFilterEx(me, WM_COPYDATA, MSGFLT_ALLOW, null_mut()); // the taskbar may run with more rights than Serene Files
        SetTimer(me, 1, LOOK, None);
        let (mut msg, mut folder, mut front): (MSG, Option<String>, bool) = (zeroed(), None, false);
        while stays(dialog) {
            let now = GetForegroundWindow() == dialog && IsWindowVisible(dialog) != 0;
            if now && !front { // another folder may be open by now
                folder = ask_files(me);
                if let Some(f) = &folder { LABEL.set(crate::wide(&label(f))); InvalidateRect(me, null(), 0); }
            }
            front = now;
            match &folder {
                Some(f) if CLICKED.replace(false) => {
                    ShowWindow(me, SW_HIDE);
                    go(dialog, edit, f);
                    folder = None; // it is there now
                }
                Some(_) if now => follow(me, dialog),
                _ => _ = ShowWindow(me, SW_HIDE),
            }
            if GetMessageW(&mut msg, null_mut(), 0, 0) <= 0 { break; }
            DispatchMessageW(&msg);
        }
        DestroyWindow(me);
    }
}

/// Under the dialog's left end; above its lower edge when there is no room below.
fn place(d: RECT, area: RECT, w: i32, h: i32, gap: i32) -> (i32, i32) {
    let y = if d.bottom + gap + h <= area.bottom { d.bottom + gap } else { d.bottom - h - gap };
    ((d.left + gap).clamp(area.left, (area.right - w).max(area.left)), y)
}

unsafe fn follow(me: HWND, dialog: HWND) {
    unsafe {
        let (mut d, mut was): (RECT, RECT) = (zeroed(), zeroed());
        if windows_sys::Win32::Graphics::Dwm::DwmGetWindowAttribute(dialog, 9, &mut d as *mut _ as _, 16) != 0 { GetWindowRect(dialog, &mut d); } // without its shadow
        let mut info: MONITORINFO = zeroed();
        info.cbSize = size_of::<MONITORINFO>() as u32;
        GetMonitorInfoW(MonitorFromWindow(dialog, MONITOR_DEFAULTTONEAREST), &mut info);
        let k = windows_sys::Win32::UI::HiDpi::GetDpiForWindow(dialog).max(96) as i32;
        let h = 34 * k / 96;
        let dc = GetDC(me);
        let font = face(h);
        let old = SelectObject(dc, font);
        let mut sz: SIZE = zeroed();
        LABEL.with_borrow(|l| GetTextExtentPoint32W(dc, l.as_ptr(), l.len().saturating_sub(1) as i32, &mut sz));
        SelectObject(dc, old);
        DeleteObject(font);
        ReleaseDC(me, dc);
        let w = (sz.cx + 28 * k / 96).min(420 * k / 96);
        let (x, y) = place(d, info.rcWork, w, h, 6 * k / 96);
        GetWindowRect(me, &mut was);
        if IsWindowVisible(me) != 0 && (was.left, was.top, was.right, was.bottom) == (x, y, x + w, y + h) { return; }
        let (corner, line): (i32, u32) = (if crate::style().square() { 1 } else { 2 }, pal().line);
        windows_sys::Win32::Graphics::Dwm::DwmSetWindowAttribute(me, 33, &corner as *const i32 as _, 4);
        windows_sys::Win32::Graphics::Dwm::DwmSetWindowAttribute(me, 34, &line as *const u32 as _, 4);
        SetWindowPos(me, HWND_TOPMOST, x, y, w, h, SWP_NOACTIVATE | SWP_SHOWWINDOW);
        InvalidateRect(me, null(), 0);
    }
}

unsafe fn face(h: i32) -> HFONT { unsafe { CreateFontW(-h * 2 / 5, 0, 0, 0, 500, 0, 0, 0, 1, 0, 0, 5, 0, crate::wide(ui_face()).as_ptr()) } }

/// Through the address bar, as somebody who types there: the name stays as the dialog has it, with an ending that Windows hides. A
/// dialog without one (of an old program) goes by the name's box.
unsafe fn go(dialog: HWND, edit: HWND, folder: &str) {
    unsafe {
        if !by_address(dialog, folder) { return by_name(dialog, edit, folder); }
        for _ in 0..40 { // the address is a box as long as it goes there
            std::thread::sleep(std::time::Duration::from_millis(50));
            if address_box(dialog).is_none() { break; }
        }
        std::thread::sleep(std::time::Duration::from_millis(200));
        PostMessageW(dialog, WM_NEXTDLGCTL, edit as usize, 1); // back to the name: Enter saves
    }
}

/// The address bar's box. It is there only while the address is typed.
unsafe fn address_box(dialog: HWND) -> Option<HWND> {
    unsafe extern "system" fn look(w: HWND, found: LPARAM) -> i32 {
        unsafe {
            if class_is(w, "Edit") && IsWindowVisible(w) != 0 {
                let mut up = GetParent(w);
                for _ in 0..5 {
                    if class_is(up, "Address Band Root") { *(found as *mut HWND) = w; return 0; }
                    up = GetParent(up);
                }
            }
        }
        1
    }
    let mut found: HWND = null_mut();
    unsafe { EnumChildWindows(dialog, Some(look), &mut found as *mut _ as LPARAM) };
    (!found.is_null()).then_some(found)
}

unsafe fn by_address(dialog: HWND, folder: &str) -> bool {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{KEYEVENTF_KEYUP, VK_CONTROL, VK_RETURN, keybd_event};
    unsafe {
        if GetForegroundWindow() != dialog { return false; }
        for (key, how) in [(VK_CONTROL as u8, 0), (b'L', 0), (b'L', KEYEVENTF_KEYUP), (VK_CONTROL as u8, KEYEVENTF_KEYUP)] { keybd_event(key, 0, how, 0); }
        let Some(address) = (0..10).find_map(|_| { std::thread::sleep(std::time::Duration::from_millis(50)); address_box(dialog) }) else { return false };
        let (path, mut r) = (crate::wide(folder), 0usize);
        if SendMessageTimeoutW(address, WM_SETTEXT, 0, path.as_ptr() as LPARAM, SMTO_ABORTIFHUNG, 1000, &mut r) == 0 { return false; }
        PostMessageW(address, WM_KEYDOWN, VK_RETURN as usize, 1);
        PostMessageW(address, WM_KEYUP, VK_RETURN as usize, 0xC000_0001u32 as i32 as LPARAM);
        true
    }
}

/// A path in the box and "OK" goes there and leaves the dialog open; then the name the user had is put back.
unsafe fn by_name(dialog: HWND, edit: HWND, folder: &str) {
    unsafe {
        let mut r = 0usize;
        let mut name = [0u16; 1024];
        let send = |m: u32, w: usize, l: LPARAM, r: &mut usize| SendMessageTimeoutW(edit, m, w, l, SMTO_ABORTIFHUNG, 1000, r) != 0;
        if !send(WM_GETTEXT, name.len(), name.as_mut_ptr() as LPARAM, &mut r) { return; }
        let path = crate::wide(&format!("{}\\", folder.trim_end_matches('\\')));
        // as if typed: the dialog takes no notice of a text that is only set, and "OK" would save into the folder it is in
        let write = |text: &[u16], r: &mut usize| send(0xB1, 0, -1, r) && send(0xC2, 1, text.as_ptr() as LPARAM, r); // EM_SETSEL, EM_REPLACESEL
        if !write(&path, &mut r) { return; }
        let mut now = [0u16; 1024];
        if !send(WM_GETTEXT, now.len(), now.as_mut_ptr() as LPARAM, &mut r) || !now.starts_with(&path) { return; }
        std::thread::sleep(std::time::Duration::from_millis(100));
        PostMessageW(dialog, WM_COMMAND, IDOK as usize, GetDlgItem(dialog, IDOK) as LPARAM);
        for _ in 0..20 {
            std::thread::sleep(std::time::Duration::from_millis(100));
            if IsWindow(edit) == 0 { return; }
            let mut now = [0u16; 1024];
            send(WM_GETTEXT, now.len(), now.as_mut_ptr() as LPARAM, &mut r);
            if !now.starts_with(&path[..path.len() - 1]) { break; } // it went there and emptied the box
        }
        write(&name, &mut r);
    }
}

unsafe extern "system" fn proc(hw: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        match msg {
            WM_COPYDATA => {
                let d = &*(lp as *const COPYDATASTRUCT);
                if d.dwData != ARKE || d.lpData.is_null() || d.cbData > 1 << 20 { return 0; }
                let text = String::from_utf8_lossy(std::slice::from_raw_parts(d.lpData as *const u8, d.cbData as usize)).into_owned();
                REPLY.set(text);
                1
            }
            WM_MOUSEACTIVATE => MA_NOACTIVATE as _,
            WM_LBUTTONUP => { CLICKED.set(true); 0 }
            WM_TIMER | WM_MOUSEMOVE => {
                let (mut p, mut r): (POINT, RECT) = (zeroed(), zeroed());
                GetCursorPos(&mut p);
                GetWindowRect(hw, &mut r);
                let over = PtInRect(&r, p) != 0;
                if OVER.replace(over) != over { InvalidateRect(hw, null(), 0); }
                0
            }
            WM_PAINT => {
                let mut ps: PAINTSTRUCT = zeroed();
                let dc = BeginPaint(hw, &mut ps);
                let mut r: RECT = zeroed();
                GetClientRect(hw, &mut r);
                let p = pal();
                let ground = CreateSolidBrush(if OVER.get() { p.hover } else { p.bg });
                FillRect(dc, &r, ground);
                DeleteObject(ground);
                let font = face(r.bottom);
                let old = SelectObject(dc, font);
                SetTextColor(dc, p.text);
                SetBkMode(dc, TRANSPARENT as i32);
                LABEL.with_borrow_mut(|l| DrawTextW(dc, l.as_mut_ptr(), -1, &mut r, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX | DT_END_ELLIPSIS));
                SelectObject(dc, old);
                DeleteObject(font);
                EndPaint(hw, &ps);
                0
            }
            _ => DefWindowProcW(hw, msg, wp, lp),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_folder_in_front_is_taken() {
        let pane = |active: bool, place: &str| format!(r#"{{"active":{active},"location":{place}}}"#);
        let reply = |panes: String| format!(r#"{{"v":1,"windows":[{{"active":true,"tabs":[{{"active":false,"panes":[]}},{{"active":true,"panes":[{panes}]}}]}}]}}"#);
        let (a, b) = (pane(false, r#"{"kind":"folder","path":"C:\\a"}"#), pane(true, r#"{"kind":"folder","path":"D:\\b"}"#));
        assert_eq!(open_folder(&reply(format!("{a},{b}"))).as_deref(), Some(r"D:\b"));
        assert_eq!(open_folder(&reply(pane(true, r#"{"kind":"home"}"#))), None);
        assert_eq!(open_folder(r#"{"v":1,"windows":[]}"#), None);
        assert_eq!(open_folder(""), None);
    }

    #[test]
    fn only_the_box_for_a_file_name_counts() {
        assert!(is_name_box(1148, 1148, true) && is_name_box(1001, 0, true));
        assert!(!is_name_box(1152, 0, false)); // asks for a folder
        assert!(!is_name_box(1001, 0, false));
    }

    /// With Windows' own dialog, on CI's machine only: nobody wants one to pop up at home.
    #[test]
    fn a_real_dialog_goes_to_the_folder_and_keeps_the_name() {
        use windows_sys::Win32::UI::Controls::Dialogs::{GetSaveFileNameW, OFN_EXPLORER, OPENFILENAMEW};
        if std::env::var_os("GITHUB_ACTIONS").is_none() { return; }
        let folder = std::env::temp_dir().join(format!("serene-jump-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let asks = std::thread::spawn(|| unsafe {
            let (mut file, title, dir) = ([0u16; 600], crate::wide("Serene jump test"), crate::wide(r"C:\Windows"));
            for (to, from) in file.iter_mut().zip("name.txt".encode_utf16()) { *to = from; }
            let mut o: OPENFILENAMEW = zeroed();
            o.lStructSize = size_of::<OPENFILENAMEW>() as u32;
            (o.lpstrFile, o.nMaxFile, o.lpstrTitle, o.lpstrInitialDir, o.Flags) = (file.as_mut_ptr(), 600, title.as_ptr(), dir.as_ptr(), OFN_EXPLORER);
            let done = GetSaveFileNameW(&mut o) != 0;
            (done, String::from_utf16_lossy(&file[..file.iter().position(|&c| c == 0).unwrap()]))
        });
        static FOLDER: std::sync::OnceLock<String> = std::sync::OnceLock::new();
        unsafe extern "system" fn files(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
            if m != WM_COPYDATA { return unsafe { DefWindowProcW(h, m, w, l) }; }
            let text = serde_json::json!({ "v": 1, "windows": [{ "active": true, "tabs": [{ "active": true, "panes": [
                { "active": true, "location": { "kind": "folder", "path": FOLDER.get().unwrap() } }] }] }] }).to_string();
            let data = COPYDATASTRUCT { dwData: ARKE, cbData: text.len() as u32, lpData: text.as_ptr() as *mut _ };
            unsafe { SendMessageTimeoutW(w as HWND, WM_COPYDATA, h as usize, &data as *const _ as LPARAM, SMTO_ABORTIFHUNG | SMTO_BLOCK, 5000, null_mut()) };
            1
        }
        unsafe extern "system" fn list(w: HWND, out: LPARAM) -> i32 {
            let mut c = [0u16; 60];
            unsafe {
                let n = GetClassNameW(w, c.as_mut_ptr(), 60) as usize;
                (*(out as *mut Vec<String>)).push(format!("{} {}", String::from_utf16_lossy(&c[..n]), GetDlgCtrlID(w)));
            }
            1
        }
        unsafe {
            let (mut dialog, mut edit) = (null_mut(), None);
            for _ in 0..150 {
                std::thread::sleep(std::time::Duration::from_millis(100));
                dialog = FindWindowW(crate::wide("#32770").as_ptr(), crate::wide("Serene jump test").as_ptr());
                edit = if dialog.is_null() { None } else { name_box(dialog) };
                if edit.is_some() { break; }
            }
            let mut all: Vec<String> = vec![];
            EnumChildWindows(dialog, Some(list), &mut all as *mut _ as LPARAM);
            let edit = edit.unwrap_or_else(|| panic!("no box for the name in {all:?}"));
            std::thread::sleep(std::time::Duration::from_secs(1));
            assert!(IsWindow(edit) != 0);
            // somebody who answers as Serene Files does, and the button as the taskbar shows it
            FOLDER.set(folder.to_string_lossy().into_owned()).unwrap();
            std::thread::spawn(|| {
                let (class, inst) = (crate::wide("ArkeWindow"), GetModuleHandleW(null()));
                RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(files), hInstance: inst, lpszClassName: class.as_ptr(), ..zeroed() });
                assert!(!CreateWindowExW(WS_EX_NOACTIVATE, class.as_ptr(), null(), WS_POPUP, 0, 0, 10, 10, null_mut(), null_mut(), inst, null()).is_null());
                let mut m: MSG = zeroed();
                while GetMessageW(&mut m, null_mut(), 0, 0) > 0 { DispatchMessageW(&m); }
            });
            std::thread::sleep(std::time::Duration::from_millis(500));
            force_fg(dialog);
            foreground(dialog);
            let button = (0..80).find_map(|_| {
                std::thread::sleep(std::time::Duration::from_millis(100));
                let b = FindWindowW(crate::wide("SereneDialogJump").as_ptr(), null());
                (!b.is_null() && IsWindowVisible(b) != 0).then_some(b)
            });
            let front = GetForegroundWindow();
            PostMessageW(button.unwrap_or_else(|| panic!("no button; in front: {front:?}, the dialog: {dialog:?}")), WM_LBUTTONUP, 0, 0);
            std::thread::sleep(std::time::Duration::from_secs(3));
            let mut info: GUITHREADINFO = zeroed();
            info.cbSize = size_of::<GUITHREADINFO>() as u32;
            GetGUIThreadInfo(GetWindowThreadProcessId(dialog, null_mut()), &mut info);
            assert_eq!(info.hwndFocus, edit, "the name has the focus again");
            PostMessageW(dialog, WM_COMMAND, IDOK as usize, GetDlgItem(dialog, IDOK) as LPARAM);
            for _ in 0..50 { if asks.is_finished() { break; } std::thread::sleep(std::time::Duration::from_millis(100)); }
            assert!(asks.is_finished(), "still open: {all:?}");
            let (done, file) = asks.join().unwrap(); // the folder can come back under its long name
            assert!(done && Path::new(&file).ends_with(Path::new(folder.file_name().unwrap()).join("name.txt")), "{file}");
        }
        let _ = std::fs::remove_dir_all(&folder); // the dialog may still hold it
    }

    #[test]
    fn the_button_stays_on_the_screen() {
        let r = |left, top, right, bottom| RECT { left, top, right, bottom };
        assert_eq!(place(r(100, 100, 700, 500), r(0, 0, 1366, 728), 200, 34, 6), (106, 506));
        assert_eq!(place(r(100, 100, 700, 720), r(0, 0, 1366, 728), 200, 34, 6), (106, 680));
        assert_eq!(place(r(1300, 0, 1900, 500), r(0, 0, 1366, 728), 200, 34, 6).0, 1166);
        assert_eq!(label(r"D:\"), r"Перейти в «D:\»");
    }
}
