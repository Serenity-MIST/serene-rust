//! What the phone has to say, shown the way every program's messages are: through the taskbar, which has its own look for them. And the
//! phone's name, battery and whether it is there, for the taskbar and Serene Files (`HKCU\Software\Serene\Link`).
use super::{HOST, LINK, on_window, reply, sound, wide};
use serde_json::{Value, json};
use serene_common::{phone::{self, wants}, reg, t, tf};
use serene_link::phone::About;
use std::{mem::zeroed, path::{Path, PathBuf}, sync::{Mutex, atomic::Ordering::SeqCst}};
use windows_sys::Win32::{Foundation::HWND, UI::{Shell::*, WindowsAndMessaging::*}};

pub const WM_NOTICE: u32 = WM_APP + 2;
const KEY: &str = r"HKCU\Software\Serene\Link";
const NIN_BALLOONUSERCLICK: u32 = WM_USER + 5;

/// What a click on the message on screen does.
enum Click { Nothing, Show(PathBuf), Reply { key: String, who: String, text: String }, Open(String) }
static CLICK: Mutex<Click> = Mutex::new(Click::Nothing);

/// The broadcast message after a change of the phone's state.
pub fn show_state(p: &About) {
    if p.name.is_empty() { let _ = reg::delete_tree(KEY); } else {
        reg::set_text(KEY, "Name", &p.name);
        reg::set_dword(KEY, "Online", p.online as u32);
        reg::set_dword(KEY, "Charging", p.charging as u32);
        match p.battery { Some(b) => _ = reg::set_dword(KEY, "Battery", b as u32), None => _ = reg::delete_value(KEY, "Battery") }
    }
    unsafe { PostMessageW(HWND_BROADCAST, RegisterWindowMessageW(wide("SerenePhoneChanged").as_ptr()), 0, 0) };
}

/// How many files the kept list has; whoever shows them reads it again.
pub fn show_files(count: usize) {
    // the same number for another list is no change in the registry, which is what Serene Files watches
    let turn = reg::get_dword(KEY, "Turn").unwrap_or(0).wrapping_add(1);
    reg::set_dword(KEY, "Files", count as u32);
    reg::set_dword(KEY, "Turn", turn);
    unsafe { PostMessageW(HWND_BROADCAST, RegisterWindowMessageW(wide("SerenePhoneChanged").as_ptr()), 0, 0) };
}

fn copy(to: &mut [u16], s: &str) {
    let w: Vec<u16> = s.encode_utf16().take(to.len() - 1).collect();
    to[..w.len()].copy_from_slice(&w);
    to[w.len()] = 0;
}

fn icon(flags: u32) -> NOTIFYICONDATAW {
    let mut n: NOTIFYICONDATAW = unsafe { zeroed() };
    n.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
    (n.hWnd, n.uID, n.uFlags, n.uCallbackMessage) = (HOST.load(SeqCst) as HWND, 1, flags, WM_NOTICE);
    n
}

fn say(title: String, text: String, click: Click) {
    on_window(move || unsafe {
        *CLICK.lock().unwrap() = click;
        // an icon that stays out of sight: only its messages are wanted
        let mut n = icon(NIF_MESSAGE | NIF_ICON | NIF_TIP | NIF_STATE);
        n.hIcon = LoadIconW(windows_sys::Win32::System::LibraryLoader::GetModuleHandleW(std::ptr::null()), 1 as _);
        (n.dwState, n.dwStateMask) = (NIS_HIDDEN, NIS_HIDDEN);
        copy(&mut n.szTip, t!("Телефон", "Phone"));
        let here = Shell_NotifyIconW(NIM_ADD, &n) != 0 || Shell_NotifyIconW(NIM_MODIFY, &n) != 0;
        let mut n = icon(NIF_INFO);
        copy(&mut n.szInfoTitle, &title);
        copy(&mut n.szInfo, if text.is_empty() { " " } else { &text });
        n.dwInfoFlags = NIIF_USER | NIIF_LARGE_ICON | NIIF_NOSOUND | NIIF_RESPECT_QUIET_TIME;
        n.hBalloonIcon = LoadIconW(windows_sys::Win32::System::LibraryLoader::GetModuleHandleW(std::ptr::null()), 1 as _);
        if Shell_NotifyIconW(NIM_MODIFY, &n) == 0 { serene_common::story::tell("phone link", &format!("a message was not taken (icon: {here})")); }
    });
}

pub fn end() { unsafe { Shell_NotifyIconW(NIM_DELETE, &icon(0)) }; }

pub fn clicked(what: u32) {
    if what != NIN_BALLOONUSERCLICK { return; }
    match std::mem::replace(&mut *CLICK.lock().unwrap(), Click::Nothing) {
        Click::Nothing => {}
        Click::Show(f) => serene_common::reveal(&f.to_string_lossy()),
        Click::Open(a) => _ = serene_common::launch::url(&a),
        Click::Reply { key, who, text } => reply::show(key, who, text),
    }
}

pub fn arrived(file: &Path) {
    let name = file.file_name().unwrap_or_default().to_string_lossy().into_owned();
    say(t!("С телефона", "From the phone").into(), name, Click::Show(file.into()));
}

/// `kind`: `message` (with `key` when it can be answered), `call` (`state`: ringing, talking, over), `sent`, `link`.
pub fn show(v: &Value) {
    let s = |n: &str| v[n].as_str().unwrap_or_default().to_string();
    let kind = v["kind"].as_str().unwrap_or_default();
    if matches!(kind, "message" | "gone") && !wants("Notices") { return; }
    let told = |text: String, title: String, app: String| phone::Told { id: s("id"), key: s("key"), app, title, text, gone: kind == "gone" }.tell();
    match kind {
        "gone" => { told(String::new(), String::new(), String::new()); }
        "message" if !s("id").is_empty() && told(s("text"), s("title"), s("app")) => {} // the taskbar has it, with its own list
        "message" => {
            let title = [s("title"), s("app")].into_iter().filter(|p| !p.is_empty()).collect::<Vec<_>>().join(" · ");
            let click = if s("key").is_empty() { Click::Nothing } else { Click::Reply { key: s("key"), who: s("title"), text: s("text") } };
            say(title, s("text"), click);
        }
        "call" => {
            let on = v["state"].as_str().is_some_and(|s| s != "over");
            if wants("Calls") || !on { sound::call(on); }
            if v["state"] == "ringing" && wants("Notices") {
                let who = if s("who").is_empty() { t!("Неизвестный номер", "Unknown number").to_string() } else { s("who") };
                say(t!("Звонок на телефоне", "The phone rings").into(), who, Click::Nothing);
            }
        }
        "sent" => {
            let (sent, of) = (v["sent"].as_u64().unwrap_or(0), v["of"].as_u64().unwrap_or(0));
            let text = if sent == of { t!("Файлы в папке «Загрузки» телефона.", "They are in the phone's Download folder.").to_string() } else { tf!("Скопировано: {sent} из {of}.", "Copied: {sent} of {of}.") };
            say(t!("Отправлено на телефон", "Sent to the phone").into(), text, Click::Nothing);
        }
        "link" => if serene_common::launch::is_safe_http_url(&s("address")) { say(t!("Продолжить здесь", "Carry on here").into(), s("address"), Click::Open(s("address"))) },
        _ => {}
    }
}

/// An answer to a message, written on this computer.
pub fn answer(key: &str, text: &str) { if let Some(l) = LINK.get() { l.phone.tell("answer", json!({ "key": key, "text": text })); } }
