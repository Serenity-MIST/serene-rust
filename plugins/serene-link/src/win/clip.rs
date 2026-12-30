//! The clipboard both ways. A text copied here goes to the phone at once, unless the program that copied it asked for it to be kept from
//! others, as password managers do. The phone's comes when it is sent there: Android lets no app read it by itself.
use super::link;
use serde_json::json;
use std::{ptr::null_mut, sync::atomic::{AtomicU32, Ordering::SeqCst}};
use windows_sys::Win32::System::{DataExchange::*, Memory::*};

const CF_UNICODETEXT: u32 = 13;
/// Longer than anyone pastes on a phone.
const MOST: usize = 100_000;
/// The clipboard as it was when we wrote it ourselves.
static OWN: AtomicU32 = AtomicU32::new(0);

fn open() -> bool {
    (0..8).any(|i| {
        if i > 0 { std::thread::sleep(std::time::Duration::from_millis(25)); }
        unsafe { OpenClipboard(null_mut()) != 0 }
    })
}

fn has(name: &str) -> bool { unsafe { IsClipboardFormatAvailable(RegisterClipboardFormatW(super::wide(name).as_ptr())) != 0 } }

pub fn changed() {
    let n = unsafe { GetClipboardSequenceNumber() };
    if n == OWN.load(SeqCst) || unsafe { IsClipboardFormatAvailable(CF_UNICODETEXT) } == 0 { return; }
    if ["ExcludeClipboardContentFromMonitorProcessing", "Clipboard Viewer Ignore", "CanIncludeInClipboardHistory"].iter().any(|f| has(f)) { return; }
    if link().is_none_or(|l| !l.phone.about().online) || !serene_common::phone::wants("Clipboard") { return; }
    std::thread::spawn(|| if let Some(t) = read().filter(|t| !t.trim().is_empty()) && let Some(l) = link() {
        // a program that writes several formats one after the other says so each time
        static LAST: std::sync::Mutex<Option<(std::time::Instant, String)>> = std::sync::Mutex::new(None);
        let mut last = LAST.lock().unwrap();
        if last.as_ref().is_some_and(|l| l.0.elapsed().as_secs() < 2 && l.1 == t) { return; }
        l.phone.tell("clip", json!({ "text": &t }));
        *last = Some((std::time::Instant::now(), t));
    });
}

fn read() -> Option<String> {
    if !open() { return None; }
    let text = unsafe {
        let h = GetClipboardData(CF_UNICODETEXT);
        let p = if h.is_null() { std::ptr::null() } else { GlobalLock(h) as *const u16 };
        if p.is_null() { None } else {
            let n = (0..(GlobalSize(h) / 2).min(MOST + 1)).take_while(|&i| *p.add(i) != 0).count();
            let s = (n <= MOST).then(|| String::from_utf16_lossy(std::slice::from_raw_parts(p, n)));
            GlobalUnlock(h);
            s
        }
    };
    unsafe { CloseClipboard() };
    text
}

pub fn write(text: &str) {
    let w = super::wide(&text.replace("\r\n", "\n").replace('\n', "\r\n"));
    unsafe {
        let g = GlobalAlloc(GMEM_MOVEABLE, w.len() * 2);
        if g.is_null() { return; }
        std::ptr::copy_nonoverlapping(w.as_ptr(), GlobalLock(g) as *mut u16, w.len());
        GlobalUnlock(g);
        if !open() { windows_sys::Win32::Foundation::GlobalFree(g); return; }
        EmptyClipboard();
        if SetClipboardData(CF_UNICODETEXT, g).is_null() { windows_sys::Win32::Foundation::GlobalFree(g); }
        // counted while it is open: nobody else can have changed it in between
        OWN.store(GetClipboardSequenceNumber(), SeqCst);
        CloseClipboard();
        OWN.store(GetClipboardSequenceNumber(), SeqCst);
    }
}
