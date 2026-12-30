//! Serene Link on Windows. It runs only when there is a phone (the taskbar starts it), or while the code for a new one is on screen.
//!
//! `serene-link` stays and serves; the others ask the one that stays: `--pair`, `--unpair`, `--ring`, `--send <files>`, `--open <address>`.
mod adb;
mod clip;
mod code;
mod computer;
mod helper;
mod input;
mod notices;
mod reply;
mod sound;

use serde_json::json;
use serene_common::{t, tf};
use serene_link::{find, serve::Link, store::Store, tunnel};
use std::{mem::zeroed, path::PathBuf, ptr::{null, null_mut}, sync::{Arc, Mutex, OnceLock, atomic::{AtomicBool, AtomicIsize, Ordering::SeqCst}}};
use windows_sys::Win32::{
    Foundation::{ERROR_ALREADY_EXISTS, GetLastError, HWND, LPARAM, LRESULT, WPARAM},
    System::{DataExchange::AddClipboardFormatListener, LibraryLoader::GetModuleHandleW, Threading::CreateMutexW},
    UI::WindowsAndMessaging::*,
};

const WM_JOB: u32 = WM_APP + 1;
static HOST: AtomicIsize = AtomicIsize::new(0);
static LINK: OnceLock<Arc<Link>> = OnceLock::new();
/// Started only to pair: without a phone in the end there is nothing to stay for.
static STAYS: AtomicBool = AtomicBool::new(true);

type Job = Box<dyn FnOnce() + Send>;
static JOBS: Mutex<Vec<Job>> = Mutex::new(Vec::new());

fn wide(s: &str) -> Vec<u16> { s.encode_utf16().chain([0]).collect() }

/// Runs on the thread with the windows.
fn on_window(f: impl FnOnce() + Send + 'static) {
    JOBS.lock().unwrap().push(Box::new(f));
    unsafe { PostMessageW(HOST.load(SeqCst) as HWND, WM_JOB, 0, 0) };
}

fn link() -> Option<&'static Arc<Link>> { LINK.get() }

pub fn folder() -> PathBuf { PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_default()).join(r"Serene\link") }

fn tell(text: &str) {
    unsafe { MessageBoxW(null_mut(), wide(text).as_ptr(), wide("Serene").as_ptr(), MB_ICONINFORMATION | MB_TOPMOST | MB_SETFOREGROUND) };
}

/// Asks the one that runs. False: none does.
fn ask(what: &str, v: &serde_json::Value) -> Option<u16> {
    let password = std::fs::read_to_string(folder().join("local.txt")).ok()?;
    tunnel::ask(password.trim(), what, v).ok()
}

pub fn main() {
    serene_common::launch::only_starts();
    serene_common::crash::log_panics("serene-link");
    let a: Vec<String> = serene_common::launch::args().skip(1).collect();
    let not_there = || tell(t!("Телефон сейчас не подключён. Он подключается сам, когда находится в той же сети Wi-Fi.", "The phone is not connected right now. It connects by itself when it is in the same Wi-Fi."));
    match a.first().map(String::as_str) {
        None => stay(false),
        Some("--pair") => if ask("pair", &json!({})) != Some(200) { stay(true) },
        Some("--unpair") => let_go(),
        Some("--ring") => if ask("ring", &json!({})) != Some(200) { not_there() },
        Some("--send") => if ask("send", &json!({ "files": &a[1..] })) != Some(200) { not_there() },
        Some("--open") => if ask("open", &json!({ "address": a.get(1) })) != Some(200) { not_there() },
        Some("--reply") => { let t = |i: usize| a.get(i).cloned().unwrap_or_default(); if ask("reply", &json!({ "key": t(1), "who": t(2), "text": t(3) })) != Some(200) { not_there() } }
        Some("--helper") => if ask("helper", &json!({})) != Some(200) { not_there() },
        Some("--helper-off") => if ask("helper-off", &json!({})).is_none() { serene_common::phone::set_helper(false) },
        Some(_) => {}
    }
}

/// The phone is forgotten, whatever happens: when the one that runs does not do it, it ends, and what is kept goes from here.
fn let_go() {
    if ask("unpair", &json!({})) != Some(200) {
        unsafe {
            let running = FindWindowW(wide("SereneLink").as_ptr(), null());
            if !running.is_null() { PostMessageW(running, WM_CLOSE, 0, 0); std::thread::sleep(std::time::Duration::from_millis(800)); }
        }
        serene_common::story::tell("phone link", "the running one did not let the phone go: forgotten without it");
    }
    // also after a yes: that one tells the phone first
    std::thread::sleep(std::time::Duration::from_millis(700));
    if let Ok(s) = Store::open(&folder()) { let _ = s.pair(None); }
    computer::drop_password();
    serene_common::phone::forget();
}

fn stay(pair: bool) {
    if serene_common::launch::leave_job() { return; }
    unsafe {
        let m = CreateMutexW(null(), 0, wide("Local\\serene-link").as_ptr());
        if m.is_null() || GetLastError() == ERROR_ALREADY_EXISTS { return; }
    }
    let store = match Store::open(&folder()) {
        Ok(s) => Arc::new(s),
        Err(e) => return tell(&tf!("Не удалось сохранить данные для телефона: {e}", "Cannot keep what belongs to the phone: {e}")),
    };
    let has = store.paired().is_some();
    if !has && !pair { return notices::show_state(&Default::default()); }
    STAYS.store(has, SeqCst);
    serene_common::story::started("phone link");
    unsafe {
        let (class, inst) = (wide("SereneLink"), GetModuleHandleW(null()));
        RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(proc), hInstance: inst, lpszClassName: class.as_ptr(), ..zeroed() });
        // a window that nobody sees, but no message-only one: those get no broadcasts
        let host = CreateWindowExW(WS_EX_TOOLWINDOW, class.as_ptr(), null(), WS_POPUP, 0, 0, 0, 0, null_mut(), null_mut(), inst, null());
        if host.is_null() { return; }
        HOST.store(host as isize, SeqCst);
        AddClipboardFormatListener(host);
    }
    let link = Link::new(store.clone(), Box::new(computer::Windows::new()));
    if let Err(e) = link.listen().and_then(|()| tunnel::listen(link.clone())) {
        serene_common::story::tell("phone link", &format!("cannot listen: {e}"));
        if pair { tell(&tf!("Порт для телефона занят другой программой: {e}", "Another program uses the port for the phone: {e}")); }
        return;
    }
    let _ = find::listen(store.clone());
    let _ = LINK.set(link);
    computer::save_password(&store.password);
    notices::show_state(&serene_link::phone::About { name: store.paired().map(|p| p.name).unwrap_or_default(), ..Default::default() });
    if pair { code::show(); }
    let mut msg: MSG = unsafe { zeroed() };
    while serene_common::msg::next(&mut msg) {
        unsafe {
            if reply::key(&msg) || helper::key(&msg) { continue; }
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
    notices::end();
}

/// The code was closed: stay if a phone was paired.
fn code_closed() {
    if let Some(l) = link() {
        l.pairing.end();
        if l.store.paired().is_none() && !STAYS.load(SeqCst) { unsafe { PostQuitMessage(0) }; }
    }
}

unsafe extern "system" fn proc(h: HWND, m: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if m == serene_common::quiet::msg() && m != 0 {
        if serene_common::phone::wants("Quiet") && let Some(l) = link() { l.phone.tell("quiet", json!({ "on": serene_common::quiet::on() })); }
        return 0;
    }
    if m == serene_common::style::msg() && m != 0 {
        serene_common::style::reload();
        if let Some(l) = link() { std::thread::spawn(|| l.phone.tell("state", json!({ "state": l.computer.state() }))); }
        return 0;
    }
    match m {
        WM_JOB => {
            let jobs = std::mem::take(&mut *JOBS.lock().unwrap());
            jobs.into_iter().for_each(|j| j());
            0
        }
        WM_CLIPBOARDUPDATE => { clip::changed(); 0 }
        notices::WM_NOTICE => { notices::clicked(lp as u32 & 0xffff); 0 }
        WM_CLOSE => { unsafe { PostQuitMessage(0) }; 0 }
        WM_ENDSESSION if wp != 0 => { notices::end(); 0 }
        _ => unsafe { DefWindowProcW(h, m, wp, lp) },
    }
}
