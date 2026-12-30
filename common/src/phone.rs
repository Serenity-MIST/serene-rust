//! The owner's phone, for every part that shows it. Serene Link (`plugins/serene-link`) keeps the connection and writes down how it is.
use crate::reg;
use std::path::PathBuf;

const KEY: &str = r"HKCU\Software\Serene\Link";
/// The phone's storage as Serene Files opens it: Serene Link stands behind this address on this computer (`tunnel.rs` there).
pub const FILES: &str = "http://serene@127.0.0.1:47813/";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Phone { pub name: String, pub online: bool, pub battery: Option<u32>, pub charging: bool }

/// None: no phone is connected to this computer at all.
pub fn get() -> Option<Phone> {
    let name = reg::get_text(KEY, "Name").filter(|n| !n.is_empty())?;
    let is = |n: &str| reg::get_dword(KEY, n) == Some(1);
    Some(Phone { name, online: is("Online"), battery: reg::get_dword(KEY, "Battery").filter(|b| *b <= 100), charging: is("Charging") })
}

/// `dwData` of a notification of the phone, from Serene Link to the taskbar's window (`copied::CLASS`).
pub const TOLD: usize = 0x5243_4C34;

/// A notification of the phone. `id`: the phone's name for it. `key`: what an answer is sent to, empty when it takes none. `gone`: it was
/// seen or cleared there.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Told { pub id: String, pub key: String, pub app: String, pub title: String, pub text: String, pub gone: bool }

impl Told {
    pub fn write(&self) -> String { serde_json::json!([self.id, self.key, self.app, self.title, self.text, self.gone]).to_string() }

    pub fn read(text: &str) -> Option<Self> {
        let v: serde_json::Value = serde_json::from_str(text).ok()?;
        let s = |i: usize| v[i].as_str().map(str::to_string);
        Some(Self { id: s(0)?, key: s(1)?, app: s(2)?, title: s(3)?, text: s(4)?, gone: v[5].as_bool()? })
    }

    /// False: no taskbar of ours took it.
    pub fn tell(&self) -> bool { crate::copied::tell(TOLD, &self.write()) }
}

/// What the owner may switch off (Settings › Phone): copied text, the phone's notifications, music quieter during a call, quiet on both.
pub const WANTS: [&str; 4] = ["Clipboard", "Notices", "Calls", "Quiet"];
// not under `KEY`: that one goes with the phone
const OPTIONS: &str = r"HKCU\Software\Serene\LinkOptions";
pub fn wants(what: &str) -> bool { reg::get_dword(OPTIONS, what) != Some(0) }
pub fn set_wants(what: &str, on: bool) { reg::set_dword(OPTIONS, what, on as u32); }

/// Text copied on the phone comes by itself: off until it was set up once, over wireless debugging.
pub fn helper() -> bool { reg::get_dword(OPTIONS, "Helper") == Some(1) }
pub fn set_helper(on: bool) { reg::set_dword(OPTIONS, "Helper", on as u32); }

/// The broadcast message after a change.
pub fn msg() -> u32 {
    static M: std::sync::OnceLock<u32> = std::sync::OnceLock::new();
    *M.get_or_init(|| unsafe { windows_sys::Win32::UI::WindowsAndMessaging::RegisterWindowMessageW("SerenePhoneChanged\0".encode_utf16().collect::<Vec<_>>().as_ptr()) })
}

fn exe() -> PathBuf { PathBuf::from(crate::launch::program_files_dir()).join(r"serenebar\serene-link.exe") }

/// Starts Serene Link with these words (`--pair`, `--ring`, `--send <file>`, ...), with the user's own rights.
pub fn ask(args: &[&str]) -> bool { let e = exe(); e.is_file() && crate::launch::executable_args(&e, args) }

/// Lets the phone go when Serene Link does not do it: whatever is wrong with it, nothing of the phone stays here. True: so it is.
pub fn forget() -> bool {
    let at = PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_default()).join(r"Serene\link");
    for f in ["phone.json", "phone-files.txt"] { let _ = std::fs::remove_file(at.join(f)); }
    let _ = reg::delete_tree(KEY);
    unsafe { windows_sys::Win32::UI::WindowsAndMessaging::PostMessageW(windows_sys::Win32::UI::WindowsAndMessaging::HWND_BROADCAST, msg(), 0, 0) };
    !at.join("phone.json").exists()
}

/// Sees that the connection runs as long as there is a phone. For a thread of the taskbar.
pub fn keep() {
    let paired = PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_default()).join(r"Serene\link\phone.json");
    let class: Vec<u16> = "SereneLink\0".encode_utf16().collect();
    loop {
        if paired.is_file() && unsafe { windows_sys::Win32::UI::WindowsAndMessaging::FindWindowW(class.as_ptr(), std::ptr::null()) }.is_null() { ask(&[]); }
        std::thread::sleep(std::time::Duration::from_secs(60));
    }
}

fn files(args: &[&str]) -> bool {
    let files = PathBuf::from(crate::launch::program_files_dir()).join(r"serene-files\serene-files.exe");
    files.is_file() && crate::launch::executable_args(&files, args)
}

/// Opens the phone's storage in Serene Files.
pub fn open_files() -> bool { files(&[FILES]) }

/// Shows a file or opens a folder of the phone; `path` as [`Found`] has it.
pub fn show(path: &str, folder: bool) -> bool {
    let at = format!("{}{}", FILES.trim_end_matches('/'), path);
    if folder { files(&[&at]) } else { files(&["--select", &at]) }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Found { pub name: String, pub path: String, pub folder: bool }

/// The kept list of the phone's files (`plugins/serene-link/src/index.rs`), read again when it is another one.
fn list() -> std::sync::Arc<Vec<Listed>> {
    use std::{sync::{Arc, Mutex}, time::SystemTime};
    static KEPT: Mutex<Option<(SystemTime, Arc<Vec<Listed>>)>> = Mutex::new(None);
    let file = PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_default()).join(r"Serene\link\phone-files.txt");
    let mut kept = KEPT.lock().unwrap_or_else(|e| e.into_inner());
    let Some(at) = std::fs::metadata(&file).and_then(|m| m.modified()).ok() else { *kept = None; return Arc::default() };
    if let Some((was, l)) = &*kept && *was == at { return l.clone(); }
    let l = Arc::new(read_list(&std::fs::read_to_string(&file).unwrap_or_default()));
    *kept = Some((at, l.clone()));
    l
}

/// A file or a folder in it: the time it was changed, its path, and the same in small letters.
struct Listed { at: u64, path: String, low: String, folder: bool }

fn read_list(text: &str) -> Vec<Listed> {
    let (mut all, mut folders) = (vec![], std::collections::HashMap::<&str, u64>::new());
    for l in text.lines().skip(1) {
        let mut p = l.splitn(5, '\t').skip(2);
        let (Some(at), Some(_), Some(path)) = (p.next().and_then(|t| t.parse().ok()), p.next(), p.next().filter(|p| p.starts_with('/'))) else { continue };
        all.push(Listed { at, path: path.into(), low: path.to_lowercase(), folder: false });
        let mut up = path;
        while let Some((d, _)) = up.rsplit_once('/').filter(|d| !d.0.is_empty()) {
            let e = folders.entry(d).or_insert(0);
            if *e >= at && *e != 0 { break; } // so are those above it
            *e = at;
            up = d;
        }
    }
    all.extend(folders.into_iter().map(|(d, at)| Listed { at, path: d.into(), low: d.to_lowercase(), folder: true }));
    all
}

/// How many files of the phone are known here; 0 without a phone.
pub fn count() -> u32 { reg::get_dword(KEY, "Files").unwrap_or(0) }

/// The phone's files and folders with these words in their names, the newest first; from the list kept here, so while it is away, too.
pub fn search(words: &str) -> Vec<Found> {
    if words.trim().chars().count() < 2 || get().is_none() { return vec![]; }
    find(&list(), words)
}

fn find(list: &[Listed], words: &str) -> Vec<Found> {
    let words = words.to_lowercase();
    let words: Vec<&str> = words.split_whitespace().collect();
    let name = |p: &str| p.rsplit_once('/').map_or(0, |d| d.0.len() + 1);
    let mut hits: Vec<&Listed> = list.iter().filter(|f| { let n = &f.low[name(&f.low)..]; words.iter().all(|w| n.contains(w)) }).collect();
    hits.sort_by(|a, b| b.at.cmp(&a.at).then_with(|| a.path.cmp(&b.path)));
    hits.into_iter().take(30).map(|f| Found { name: f.path[name(&f.path)..].into(), path: f.path.clone(), folder: f.folder }).collect()
}

/// What the app wrote down, while the phone is connected.
pub fn log() -> Option<String> { get().filter(|p| p.online).and_then(|_| asked("log")) }

fn asked(what: &str) -> Option<String> {
    use std::{io::{Read, Write}, time::Duration};
    let password = std::fs::read_to_string(PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join(r"Serene\link\local.txt")).ok()?;
    let mut tcp = std::net::TcpStream::connect_timeout(&([127, 0, 0, 1], 47813).into(), Duration::from_millis(500)).ok()?;
    tcp.set_read_timeout(Some(Duration::from_secs(8))).ok()?;
    write!(tcp, "GET /_serene/{what} HTTP/1.1\r\nAuthorization: Basic {}\r\nConnection: close\r\n\r\n", base64(format!("serene:{}", password.trim()).as_bytes())).ok()?;
    let mut all = vec![];
    tcp.take(4 << 20).read_to_end(&mut all).ok()?;
    let all = String::from_utf8_lossy(&all).into_owned();
    let (head, body) = all.split_once("\r\n\r\n")?;
    head.split(' ').nth(1).is_some_and(|s| s == "200").then(|| body.to_string())
}

fn base64(b: &[u8]) -> String {
    const A: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    b.chunks(3).map(|c| {
        let n = u32::from(c[0]) << 16 | u32::from(*c.get(1).unwrap_or(&0)) << 8 | u32::from(*c.get(2).unwrap_or(&0));
        (0..4).map(|i| if i <= c.len() { A[(n >> (18 - 6 * i) & 63) as usize] as char } else { '=' }).collect::<String>()
    }).collect()
}

#[cfg(test)]
#[test]
fn the_kept_list_is_searched() {
    let l = read_list("9.1\ni\t5\t100\t90\t/DCIM/Camera/Rome 1.jpg\n-\t5\t300\t0\t/Download/rome plan.pdf\nbroken\nv\t1\t200\t1\t/DCIM/Camera/sea.mp4\n");
    let names = |w| find(&l, w).into_iter().map(|f| (f.name, f.folder)).collect::<Vec<_>>();
    assert_eq!(names("ROME"), [("rome plan.pdf".to_string(), false), ("Rome 1.jpg".into(), false)]);
    assert_eq!(names("jpg rome"), [("Rome 1.jpg".to_string(), false)]);
    assert_eq!(names("came"), [("Camera".to_string(), true)]);
    assert_eq!(l.iter().find(|f| f.path == "/DCIM").map(|f| f.at), Some(200), "as new as the newest in it");
    assert!(read_list("").is_empty());
    assert_eq!(base64(b"serene:abc"), "c2VyZW5lOmFiYw==");
}

#[cfg(test)]
#[test]
fn a_notification_arrives_as_it_was_sent() {
    let t = Told { id: "0|x|1".into(), key: String::new(), app: "Messages".into(), title: "Ada".into(), text: "two\nlines \"here\"".into(), gone: false };
    assert_eq!(Told::read(&t.write()), Some(t));
    assert!(Told::read("").is_none() && Told::read("[1,2]").is_none());
}
