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

/// The broadcast message after a change.
pub fn msg() -> u32 {
    static M: std::sync::OnceLock<u32> = std::sync::OnceLock::new();
    *M.get_or_init(|| unsafe { windows_sys::Win32::UI::WindowsAndMessaging::RegisterWindowMessageW("SerenePhoneChanged\0".encode_utf16().collect::<Vec<_>>().as_ptr()) })
}

fn exe() -> PathBuf { PathBuf::from(crate::launch::program_files_dir()).join(r"serenebar\serene-link.exe") }

/// Starts Serene Link with these words (`--pair`, `--ring`, `--send <file>`, ...), with the user's own rights.
pub fn ask(args: &[&str]) -> bool { let e = exe(); e.is_file() && crate::launch::executable_args(&e, args) }

/// Sees that the connection runs as long as there is a phone. For a thread of the taskbar.
pub fn keep() {
    let paired = PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_default()).join(r"Serene\link\phone.json");
    let class: Vec<u16> = "SereneLink\0".encode_utf16().collect();
    loop {
        if paired.is_file() && unsafe { windows_sys::Win32::UI::WindowsAndMessaging::FindWindowW(class.as_ptr(), std::ptr::null()) }.is_null() { ask(&[]); }
        std::thread::sleep(std::time::Duration::from_secs(60));
    }
}

/// Opens the phone's storage in Serene Files.
pub fn open_files() -> bool {
    let files = PathBuf::from(crate::launch::program_files_dir()).join(r"serene-files\serene-files.exe");
    files.is_file() && crate::launch::executable_args(&files, &[FILES])
}
