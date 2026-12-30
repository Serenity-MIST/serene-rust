//! The phone's screen in a window on this computer, to use it with mouse and keyboard. scrcpy shows it (Apache-2.0, from its authors'
//! releases, fetched once and only as the file we know), through Android's own "Wireless debugging", which the owner switches on.
use super::{code::{dpi, fill, text}, link, on_window, wide};
use sha2::{Digest, Sha256};
use serene_common::{style::{pal, style, ui_face}, t, tf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::SeqCst};
use std::{cell::Cell, mem::zeroed, os::windows::process::CommandExt, path::{Path, PathBuf}, process::Command, ptr::{null, null_mut}, sync::Mutex, time::{Duration, Instant}};
use windows_sys::Win32::{Foundation::*, Graphics::{Dwm::DwmSetWindowAttribute, Gdi::*}, System::LibraryLoader::GetModuleHandleW, UI::{Input::KeyboardAndMouse::{SetFocus, VK_ESCAPE, VK_RETURN}, WindowsAndMessaging::*}};

const VERSION: &str = "5.0.1";
const FROM: &str = "https://github.com/Genymobile/scrcpy/releases/download/v5.0.1/scrcpy-win64-v5.0.1.zip";
const SUM: &str = "b12a2c4ee8be317422451fc7dcf8ee20a71b5ea7ef9ad73ddd825a25316227a5";
/// The app on the phone; its helper is started as a program of its own (`Shell.kt`).
const APP: &str = "dev.serene.phone";
/// Our own adb server, beside one that a programmer may have running.
const ADB_PORT: &str = "47814";
const NO_WINDOW: u32 = 0x0800_0000;

const WIDE: i32 = 440;
const TALL: i32 = 300;

#[derive(Clone, PartialEq, Debug)]
enum Step { Fetch, Wait(String), Code(String), Bad(String), Done(String) }
static STEP: Mutex<Step> = Mutex::new(Step::Fetch);

/// The window is there for the copied text, not for the picture of the phone.
static FOR_HELPER: AtomicBool = AtomicBool::new(false);

thread_local! {
    static WINDOW: Cell<isize> = const { Cell::new(0) };
    static EDIT: Cell<isize> = const { Cell::new(0) };
    static BRUSH: Cell<isize> = const { Cell::new(0) };
}

fn home() -> PathBuf { super::folder().join("screen").join(VERSION) }
/// The folder in it with scrcpy.exe and adb.exe.
fn tools() -> Option<PathBuf> { std::fs::read_dir(home()).ok()?.flatten().map(|e| e.path()).find(|d| d.join("scrcpy.exe").is_file() && d.join("adb.exe").is_file()) }
fn system(name: &str) -> PathBuf { PathBuf::from(std::env::var_os("SystemRoot").unwrap_or_else(|| r"C:\Windows".into())).join("System32").join(name) }

fn step(s: Step) {
    *STEP.lock().unwrap() = s;
    on_window(|| unsafe {
        let h = WINDOW.get() as HWND;
        if h.is_null() { return; }
        let code = matches!(*STEP.lock().unwrap(), Step::Code(_));
        ShowWindow(EDIT.get() as HWND, if code { SW_SHOW } else { SW_HIDE });
        if code { SetWindowTextW(EDIT.get() as HWND, wide("").as_ptr()); SetFocus(EDIT.get() as HWND); }
        InvalidateRect(h, null(), 1);
    });
}

fn close() { on_window(|| unsafe { if WINDOW.get() != 0 { DestroyWindow(WINDOW.get() as HWND); } }); }

// ---- the work, on a thread of its own

fn fetch() -> Result<(), String> {
    let home = home();
    let _ = std::fs::remove_dir_all(&home);
    std::fs::create_dir_all(&home).map_err(|e| e.to_string())?;
    let zip = home.join("scrcpy.zip");
    let ok = Command::new(system("curl.exe")).args(["--fail", "--silent", "--location", "--proto", "=https", "--max-time", "600", "--output"]).arg(&zip).arg(FROM).creation_flags(NO_WINDOW).status().is_ok_and(|s| s.success());
    if !ok { return Err(t!("Не удалось скачать. Есть ли интернет?", "It could not be downloaded. Is there an internet connection?").into()); }
    let sum: String = Sha256::digest(std::fs::read(&zip).map_err(|e| e.to_string())?).iter().map(|b| format!("{b:02x}")).collect();
    if sum != SUM { let _ = std::fs::remove_file(&zip); return Err(t!("Скачан не тот файл, поэтому он удалён.", "The file is not the one it should be, so it was deleted.").into()); }
    let ok = Command::new(system("tar.exe")).arg("-xf").arg(&zip).arg("-C").arg(&home).creation_flags(NO_WINDOW).status().is_ok_and(|s| s.success());
    let _ = std::fs::remove_file(&zip);
    if ok && tools().is_some() { Ok(()) } else { Err(t!("Не удалось распаковать.", "It could not be unpacked.").into()) }
}

/// What adb says, for at most `wait`.
fn adb(tools: &Path, args: &[&str], wait: Duration) -> String {
    let out = tools.join("said.txt");
    let Ok(f) = std::fs::File::create(&out) else { return String::new() };
    let Ok(both) = f.try_clone() else { return String::new() };
    // into a file: the server it starts keeps a pipe open for ever
    let Ok(mut c) = Command::new(tools.join("adb.exe")).args(args).env("ANDROID_ADB_SERVER_PORT", ADB_PORT).stdin(std::process::Stdio::null()).stdout(f).stderr(both).creation_flags(NO_WINDOW).spawn() else { return String::new() };
    let until = Instant::now() + wait;
    while Instant::now() < until && matches!(c.try_wait(), Ok(None)) { std::thread::sleep(Duration::from_millis(50)); }
    let _ = c.kill();
    let _ = c.wait();
    String::from_utf8_lossy(&std::fs::read(&out).unwrap_or_default()).into_owned()
}

/// The two ports of the phone's wireless debugging: to connect, and to pair while its code is on the screen. 0: not there.
fn ports() -> (u16, u16) {
    // the app switches it on by itself once it was allowed to
    let v = link().and_then(|l| serene_link::tunnel::phone(l, "/_serene/debugging?on=1")).unwrap_or_default();
    let port = |n: &str| v[n].as_u64().and_then(|p| u16::try_from(p).ok()).unwrap_or(0);
    (port("connect"), port("pair"))
}

fn how() -> String { t!("На телефоне: Настройки › Для разработчиков › «Отладка по Wi-Fi» включить, открыть и нажать «Подключить устройство с помощью кода подключения». Введите сюда шесть цифр.\n\nНет раздела «Для разработчиков»? Семь раз нажмите «Номер сборки» в «О телефоне».", "On the phone: Settings › Developer options › Wireless debugging: switch it on, open it and tap \"Pair device with pairing code\". Type the six digits here.\n\nNo Developer options? Tap \"Build number\" in About phone seven times.").into() }

fn connect() {
    let Some(tools) = tools() else { return step(Step::Fetch) };
    let Some(ip) = link().and_then(|l| l.phone.at()).map(|a| a.ip()) else { return step(Step::Bad(t!("Телефон сейчас не подключён.", "The phone is not connected right now.").into())) };
    step(Step::Wait(t!("Подключаюсь к экрану телефона…", "Connecting to the phone's screen…").into()));
    let port = ports().0;
    let at = format!("{ip}:{port}");
    if port == 0 || !adb(&tools, &["connect", &at], Duration::from_secs(12)).contains("connected to") {
        if let Some(l) = link() { l.phone.tell("debugging", serde_json::Value::Null); }
        return step(Step::Code(how()));
    }
    let copies = start_helper(&tools, &at);
    if !FOR_HELPER.load(SeqCst) { return watch(&tools, &at); }
    adb(&tools, &["kill-server"], Duration::from_secs(5));
    if !copies { return step(Step::Bad(t!("Телефон подключён, но помощник не запустился.", "The phone is connected, but the helper did not start.").into())); }
    serene_common::phone::set_helper(true);
    step(Step::Done(t!("Скопируйте что-нибудь на телефоне: оно сразу появится здесь. После перезапуска телефона всё включится само.", "Copy something on the phone: it is here at once. After the phone restarts it comes back by itself.").into()));
}

fn helper_runs() -> Option<(bool, String)> {
    let v = link().and_then(|l| serene_link::tunnel::phone(l, "/_serene/helper"))?;
    let word = v["word"].as_str().filter(|w| w.len() == 48 && w.bytes().all(|b| b.is_ascii_hexdigit()))?;
    Some((v["running"].as_bool()?, word.into()))
}

/// Starts the app's helper with the rights of Android's shell, and allows the app to switch wireless debugging on by itself next time.
fn start_helper(tools: &Path, at: &str) -> bool {
    let Some((running, word)) = helper_runs() else { return false };
    if let Some(l) = link() { l.phone.tell("helper", serde_json::json!({ "on": true })); }
    if running { return true; }
    let line = format!("pm grant {APP} android.permission.WRITE_SECURE_SETTINGS; (CLASSPATH=$(pm path {APP} | sed 's/^package://') setsid app_process / {APP}.Shell {word} >/dev/null 2>&1 &)");
    adb(tools, &["-s", at, "shell", &line], Duration::from_secs(15));
    (0..20).any(|_| { std::thread::sleep(Duration::from_millis(500)); helper_runs().is_some_and(|h| h.0) })
}

/// The phone is there: its helper is started again when it is not running, which it is not after a restart of the phone. Without a window
/// and without a question; what is missing is tried again some minutes later.
pub fn keep_helper(online: bool) {
    static WAS: AtomicBool = AtomicBool::new(false);
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let came = online && !WAS.swap(online, SeqCst);
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
    if !online || !serene_common::phone::helper() || !came && now < NEXT.load(SeqCst) { return; }
    NEXT.store(now + 600, SeqCst);
    let Some(tools) = tools() else { return };
    work(move || {
        for wait in [3, 10, 30] {
            std::thread::sleep(Duration::from_secs(wait));
            let Some(ip) = link().and_then(|l| l.phone.at()).map(|a| a.ip()) else { return };
            if helper_runs().is_some_and(|h| h.0) { return; }
            let port = ports().0;
            let at = format!("{ip}:{port}");
            let on = port != 0 && adb(&tools, &["connect", &at], Duration::from_secs(12)).contains("connected to") && start_helper(&tools, &at);
            adb(&tools, &["kill-server"], Duration::from_secs(5));
            serene_common::story::tell("phone link", if on { "the phone's helper was started" } else { "the phone's helper could not be started" });
            if on { return; }
        }
    });
}

fn pair(code: &str) {
    let (Some(tools), Some(ip)) = (tools(), link().and_then(|l| l.phone.at()).map(|a| a.ip())) else { return };
    step(Step::Wait(t!("Соединяю…", "Pairing…").into()));
    let port = ports().1;
    if port == 0 { return step(Step::Code(tf!("Телефон не показывает код. Оставьте окно с кодом открытым на телефоне.\n\n{}", "The phone shows no code. Leave the code open on the phone while you type it here.\n\n{}", how()))); }
    let said = adb(&tools, &["pair", &format!("{ip}:{port}"), code], Duration::from_secs(20));
    if !said.contains("Successfully paired") { return step(Step::Code(tf!("Код не подошёл.\n\n{}", "That code did not work.\n\n{}", how()))); }
    connect();
}

fn watch(tools: &Path, at: &str) {
    let name = link().and_then(|l| l.store.paired()).map_or_else(|| "Serene".into(), |p| p.name);
    let started = Command::new(tools.join("scrcpy.exe")).args(["--serial", at, "--window-title", &name]).current_dir(tools)
        .env("ANDROID_ADB_SERVER_PORT", ADB_PORT).env("ADB", tools.join("adb.exe")).creation_flags(NO_WINDOW).spawn();
    let Ok(mut c) = started else { return step(Step::Bad(t!("Не удалось показать экран.", "The screen could not be shown.").into())) };
    let begun = Instant::now();
    std::thread::sleep(Duration::from_secs(2));
    if matches!(c.try_wait(), Ok(None)) { close(); }
    let fine = c.wait().is_ok_and(|s| s.success());
    if !fine && begun.elapsed() < Duration::from_secs(8) { step(Step::Bad(t!("Телефон прервал показ экрана.", "The phone ended the picture.").into())); }
    adb(tools, &["kill-server"], Duration::from_secs(5)); // nothing stays in memory for it
}

/// One at a time.
fn work(f: impl FnOnce() + Send + 'static) {
    static BUSY: Mutex<()> = Mutex::new(());
    std::thread::spawn(move || if let Ok(_one) = BUSY.try_lock() { f() });
}

// ---- the window

/// The same steps, to have text copied on the phone here by itself.
pub fn show_helper() { open(true) }
pub fn show() { open(false) }

fn open(helper: bool) {
    unsafe {
        let old = WINDOW.get() as HWND;
        if !old.is_null() { serene_common::fg::force(old); return; }
        FOR_HELPER.store(helper, SeqCst);
        *STEP.lock().unwrap() = Step::Fetch;
        let (class, inst) = (wide("SereneLinkScreen"), GetModuleHandleW(null()));
        RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(proc), hInstance: inst, lpszClassName: class.as_ptr(), hCursor: LoadCursorW(null_mut(), IDC_ARROW), hIcon: LoadIconW(inst, 1 as _), ..zeroed() });
        let h = CreateWindowExW(0, class.as_ptr(), wide(t!("Экран телефона", "The phone's screen", de: "Bildschirm des Handys", es: "Pantalla del teléfono", fr: "Écran du téléphone")).as_ptr(), WS_POPUP | WS_CAPTION | WS_SYSMENU | WS_CLIPCHILDREN, 0, 0, 10, 10, null_mut(), null_mut(), inst, null());
        if h.is_null() { return; }
        WINDOW.set(h as isize);
        serene_common::style::set_dark_title_bar(h, !style().light());
        let ground = pal().bg;
        DwmSetWindowAttribute(h, 35, &ground as *const u32 as _, 4);
        let p = |n| dpi(h, n);
        let mut r = RECT { left: 0, top: 0, right: p(WIDE), bottom: p(TALL) };
        AdjustWindowRectEx(&mut r, WS_POPUP | WS_CAPTION | WS_SYSMENU, 0, 0);
        let (w, tall, mut work_area) = (r.right - r.left, r.bottom - r.top, zeroed::<RECT>());
        SystemParametersInfoW(SPI_GETWORKAREA, 0, &mut work_area as *mut _ as _, 0);
        SetWindowPos(h, null_mut(), (work_area.left + work_area.right - w) / 2, (work_area.top + work_area.bottom - tall) / 2, w, tall, SWP_NOZORDER);
        BRUSH.set(CreateSolidBrush(pal().hover) as isize);
        let e = CreateWindowExW(0, wide("EDIT").as_ptr(), null(), WS_CHILD | (ES_NUMBER | ES_CENTER) as u32, p(36), p(TALL - 52), p(WIDE - 72), p(26), h, null_mut(), inst, null());
        let f = CreateFontW(-p(18), 0, 0, 0, 600, 0, 0, 0, DEFAULT_CHARSET as _, 0, 0, CLEARTYPE_QUALITY as _, 0, wide(ui_face()).as_ptr());
        SendMessageW(e, WM_SETFONT, f as usize, 1);
        SendMessageW(e, 0x00C5, 6, 0); // EM_LIMITTEXT
        EDIT.set(e as isize);
        ShowWindow(h, SW_SHOW);
        serene_common::fg::force(h);
        if tools().is_some() { work(connect); }
    }
}

/// Enter and Esc; true: the key is dealt with.
pub fn key(m: &MSG) -> bool {
    let h = WINDOW.get() as HWND;
    if m.message != WM_KEYDOWN || h.is_null() || (m.hwnd != h && m.hwnd as isize != EDIT.get()) { return false; }
    if m.wParam == VK_ESCAPE as usize { unsafe { DestroyWindow(h) }; return true; }
    if m.wParam != VK_RETURN as usize { return false; }
    go();
    true
}

/// The button at the bottom, or Enter.
fn go() {
    let now = STEP.lock().unwrap().clone();
    match now {
        Step::Fetch => work(|| {
            step(Step::Wait(t!("Скачиваю…", "Downloading…").into()));
            match fetch() { Ok(()) => connect(), Err(e) => step(Step::Bad(e)) }
        }),
        Step::Bad(_) => work(connect),
        Step::Wait(_) => {}
        Step::Done(_) => close(),
        Step::Code(_) => {
            let mut b = [0u16; 8];
            let n = unsafe { GetWindowTextW(EDIT.get() as HWND, b.as_mut_ptr(), 8) }.max(0) as usize;
            let code = String::from_utf16_lossy(&b[..n]);
            if code.len() == 6 && code.bytes().all(|c| c.is_ascii_digit()) { work(move || pair(&code)); }
        }
    }
}

fn button(h: HWND) -> RECT { let p = |n| dpi(h, n); RECT { left: p(24), top: p(TALL - 60), right: p(WIDE - 24), bottom: p(TALL - 20) } }

unsafe extern "system" fn proc(h: HWND, m: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        match m {
            WM_CTLCOLOREDIT => {
                SetTextColor(wp as HDC, pal().text);
                SetBkColor(wp as HDC, pal().hover);
                BRUSH.get()
            }
            WM_ERASEBKGND => 1,
            WM_PAINT => {
                let mut ps: PAINTSTRUCT = zeroed();
                let dc = BeginPaint(h, &mut ps);
                paint(h, dc);
                EndPaint(h, &ps);
                0
            }
            WM_LBUTTONUP => {
                let (r, p) = (button(h), POINT { x: lp as i16 as i32, y: (lp >> 16) as i16 as i32 });
                if PtInRect(&r, p) != 0 { go(); }
                0
            }
            WM_DESTROY => {
                DeleteObject(SendMessageW(EDIT.get() as HWND, WM_GETFONT, 0, 0) as _);
                DeleteObject(BRUSH.replace(0) as _);
                WINDOW.set(0);
                EDIT.set(0);
                0
            }
            _ => DefWindowProcW(h, m, wp, lp),
        }
    }
}

unsafe fn paint(h: HWND, dc: HDC) {
    unsafe {
        let mut r: RECT = zeroed();
        GetClientRect(h, &mut r);
        let (p, c, b) = (|n| dpi(h, n), pal(), button(h));
        fill(dc, r, c.bg);
        let now = STEP.lock().unwrap().clone();
        let (title, words, act) = match now {
            Step::Fetch if FOR_HELPER.load(SeqCst) => (t!("Скопированное на телефоне, здесь", "Copied on the phone, here"), t!("Чтобы текст с телефона появлялся здесь сам, Serene один раз скачает adb (вместе с открытой программой scrcpy, около 12 МБ).", "To have text you copy on the phone here by itself, Serene downloads adb once (with the open-source program scrcpy, about 12 MB).").to_string(), Some(t!("Скачать", "Download", de: "Herunterladen", es: "Descargar", fr: "Télécharger"))),
            Step::Fetch => (t!("Экран телефона здесь", "The phone's screen here"), t!("Чтобы показать экран телефона и управлять им мышью и клавиатурой, Serene один раз скачает scrcpy, открытую программу (около 12 МБ).", "To show the phone's screen and use it with mouse and keyboard, Serene downloads scrcpy once, an open-source program (about 12 MB).").to_string(), Some(t!("Скачать", "Download", de: "Herunterladen", es: "Descargar", fr: "Télécharger"))),
            Step::Done(s) => (t!("Готово", "Done", de: "Fertig", es: "Listo", fr: "Terminé"), s, Some(t!("Закрыть", "Close", de: "Schließen", es: "Cerrar", fr: "Fermer"))),
            Step::Wait(s) => (t!("Один момент", "One moment"), s, None),
            Step::Code(s) => (t!("Разрешите это на телефоне", "Allow it on the phone"), s, Some("")),
            Step::Bad(s) => (t!("Не получилось", "That did not work"), s, Some(t!("Ещё раз", "Try again", de: "Noch einmal", es: "Otra vez", fr: "Réessayer"))),
        };
        text(h, dc, title, RECT { left: p(24), top: p(14), right: r.right - p(24), bottom: p(46) }, 20, true, c.text, DT_SINGLELINE | DT_VCENTER);
        text(h, dc, &words, RECT { left: p(24), top: p(54), right: r.right - p(24), bottom: b.top - p(8) }, 14, false, c.dim, DT_WORDBREAK);
        if let Some(act) = act {
            fill(dc, b, c.hover);
            text(h, dc, act, b, 14, false, c.text, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
        }
    }
}
