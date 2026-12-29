//! The texts copied last, which only the taskbar keeps, for the search (`clip:`): it asks, the taskbar answers by window message.
//! Nothing goes through a file, and the taskbar answers only our own search.
use std::{cell::RefCell, mem::zeroed, ptr::{null, null_mut}};
use windows_sys::Win32::{Foundation::*, System::{DataExchange::COPYDATASTRUCT, LibraryLoader::GetModuleHandleW}, UI::WindowsAndMessaging::*};

/// What the search box starts with; copied texts never show without it.
pub const PREFIX: &str = "clip:";
/// Class of the taskbar's window that is asked.
pub const CLASS: &str = "SereneCopied";
/// `dwData` of a question (the words looked for), of its answer, and of the wish to have one on the clipboard again (its number).
pub const FIND: usize = 0x5243_4C31;
pub const FOUND: usize = 0x5243_4C32;
pub const TAKE: usize = 0x5243_4C33;
/// Longer than one row of the search shows.
const SHOWN: usize = 160;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Copied { pub id: u64, pub files: bool, pub text: String }

fn wide(s: &str) -> Vec<u16> { s.encode_utf16().chain([0]).collect() }

/// One line of it, without the spaces it is indented by.
pub fn short(text: &str) -> String {
    let mut out = String::new();
    for word in text.split_whitespace() {
        if out.chars().count() >= SHOWN { break; }
        if !out.is_empty() { out.push(' '); }
        out.extend(word.chars().filter(|c| !c.is_control()).take(SHOWN));
    }
    out
}

pub fn write(all: &[Copied]) -> String { all.iter().map(|c| format!("{}\t{}\t{}\n", c.id, c.files as u8, short(&c.text))).collect() }

pub fn read(text: &str) -> Vec<Copied> {
    text.lines().filter_map(|l| {
        let mut part = l.splitn(3, '\t');
        Some(Copied { id: part.next()?.parse().ok()?, files: part.next()? == "1", text: part.next()?.into() })
    }).collect()
}

thread_local!(static ANSWER: RefCell<Vec<Copied>> = const { RefCell::new(vec![]) });

unsafe extern "system" fn proc(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if msg != WM_COPYDATA { return unsafe { DefWindowProcW(h, msg, wp, lp) }; }
    let Some(text) = (unsafe { said(lp, FOUND) }) else { return 0 };
    ANSWER.set(read(&text));
    1
}

/// The text of a WM_COPYDATA of this kind.
/// # Safety
/// `lp` is the lParam of a WM_COPYDATA.
pub unsafe fn said(lp: LPARAM, kind: usize) -> Option<String> {
    let d = unsafe { (lp as *const COPYDATASTRUCT).as_ref() }?;
    if d.dwData != kind || d.cbData > 1 << 20 { return None; }
    if d.cbData == 0 || d.lpData.is_null() { return Some(String::new()); }
    Some(String::from_utf8_lossy(unsafe { std::slice::from_raw_parts(d.lpData.cast::<u8>(), d.cbData as usize) }).into_owned())
}

pub fn say(to: HWND, from: HWND, kind: usize, text: &str) -> bool {
    let data = COPYDATASTRUCT { dwData: kind, cbData: text.len() as u32, lpData: text.as_ptr() as *mut _ };
    let mut r = 0;
    unsafe { SendMessageTimeoutW(to, WM_COPYDATA, from as usize, (&raw const data) as LPARAM, SMTO_ABORTIFHUNG, 1000, &mut r) != 0 && r == 1 }
}

/// The taskbar's window, a window of ours on this thread for its answer, and what to do with both.
fn with_taskbar<R>(f: impl FnOnce(HWND, HWND) -> R) -> Option<R> {
    unsafe {
        let bar = FindWindowExW(HWND_MESSAGE, null_mut(), wide(CLASS).as_ptr(), null());
        if bar.is_null() { return None; }
        let (class, inst) = (wide("SereneCopiedAsk"), GetModuleHandleW(null()));
        RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(proc), hInstance: inst, lpszClassName: class.as_ptr(), ..zeroed() });
        let me = CreateWindowExW(0, class.as_ptr(), null(), 0, 0, 0, 0, 0, HWND_MESSAGE, null_mut(), inst, null());
        if me.is_null() { return None; }
        let r = f(bar, me);
        DestroyWindow(me);
        Some(r)
    }
}

/// The copied texts and files with these words, the last one first. Not for a window's thread: it waits for the taskbar.
pub fn find(words: &str) -> Vec<Copied> {
    ANSWER.take();
    with_taskbar(|bar, me| say(bar, me, FIND, words));
    ANSWER.take()
}

/// Puts this one on the clipboard again.
pub fn take(id: u64) -> bool { with_taskbar(|bar, me| say(bar, me, TAKE, &id.to_string())).unwrap_or(false) }

/// The window belongs to the program `name` in our own folder.
pub fn is_ours(window: HWND, name: &str) -> bool {
    let mut pid = 0;
    unsafe { GetWindowThreadProcessId(window, &mut pid) };
    let here = std::env::current_exe().ok().and_then(|e| Some(e.parent()?.join(name)));
    pid != 0 && crate::proc::exe_path(pid).zip(here).is_some_and(|(a, b)| a.eq_ignore_ascii_case(&b.to_string_lossy()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_answer_comes_back_as_it_was() {
        let all = [Copied { id: 7, files: false, text: "a b".into() }, Copied { id: 3, files: true, text: r"C:\x y.txt".into() }];
        assert_eq!(read(&write(&all)), all);
        assert!(read("").is_empty() && read("x\t0\ty\n1").is_empty());
    }

    #[test]
    fn a_long_text_is_one_short_line() {
        assert_eq!(short("  fn a() {\n\t\tb();\r\n}\u{1}"), "fn a() { b(); }");
        assert!(short(&"x".repeat(5000)).len() <= SHOWN);
        assert!(short(&"ab ".repeat(5000)).chars().count() < SHOWN * 2);
    }
}
