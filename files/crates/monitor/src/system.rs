// Copyright (C) 2026 the Serene Shell authors
// SPDX-License-Identifier: AGPL-3.0-only

//! What the Task Manager does to Windows: ending a program, and the programs that start at sign-in.

/// A program that starts at sign-in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Startup {
    pub name: String,
    pub command: String,
    pub on: bool,
    pub place: Place,
}

/// Where Windows keeps it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    User,
    Machine,
    Machine32,
}

/// Windows' own switch: the first byte of the `StartupApproved` value is even for on. No value: on.
pub fn approved(value: Option<&[u8]>) -> bool {
    value.and_then(|v| v.first()).is_none_or(|b| b % 2 == 0)
}

#[cfg(windows)]
mod os {
    use super::{Place, Startup, approved};
    use windows::Win32::Foundation::{CloseHandle, ERROR_SUCCESS, HANDLE};
    use windows::Win32::Security::{GetTokenInformation, TOKEN_ELEVATION, TOKEN_QUERY, TokenElevation};
    use windows::Win32::System::Registry::{
        HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ, KEY_SET_VALUE, REG_BINARY,
        RegCloseKey, RegCreateKeyExW, RegEnumValueW, RegOpenKeyExW, RegQueryValueExW,
        RegSetValueExW, REG_OPTION_NON_VOLATILE,
    };
    use windows::Win32::System::Threading::{
        GetCurrentProcess, OpenProcess, OpenProcessToken, PROCESS_TERMINATE, TerminateProcess,
    };
    use windows::core::{HSTRING, PWSTR};

    impl Place {
        fn run(self) -> (HKEY, &'static str) {
            match self {
                Self::User => (HKEY_CURRENT_USER, r"Software\Microsoft\Windows\CurrentVersion\Run"),
                Self::Machine => (HKEY_LOCAL_MACHINE, r"SOFTWARE\Microsoft\Windows\CurrentVersion\Run"),
                Self::Machine32 => (HKEY_LOCAL_MACHINE, r"SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Run"),
            }
        }
        fn approved(self) -> (HKEY, &'static str) {
            const K: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run";
            const K32: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run32";
            match self {
                Self::User => (HKEY_CURRENT_USER, K),
                Self::Machine => (HKEY_LOCAL_MACHINE, K),
                Self::Machine32 => (HKEY_LOCAL_MACHINE, K32),
            }
        }
    }

    struct Key(HKEY);
    impl Drop for Key {
        fn drop(&mut self) {
            // SAFETY: a key this program opened, closed once.
            let _ = unsafe { RegCloseKey(self.0) };
        }
    }

    fn open((root, path): (HKEY, &str)) -> Option<Key> {
        let mut key = HKEY::default();
        // SAFETY: plain registry call with an out pointer that lives through it.
        let rc = unsafe { RegOpenKeyExW(root, &HSTRING::from(path), None, KEY_READ, &raw mut key) };
        (rc == ERROR_SUCCESS).then_some(Key(key))
    }

    fn value(key: &Key, name: &str) -> Option<Vec<u8>> {
        let (name, mut len) = (HSTRING::from(name), 0u32);
        // SAFETY: asked for the size first, then for as many bytes as the buffer has.
        unsafe {
            (RegQueryValueExW(key.0, &name, None, None, None, Some(&raw mut len)) == ERROR_SUCCESS).then_some(())?;
            let mut data = vec![0u8; len as usize];
            (RegQueryValueExW(key.0, &name, None, None, Some(data.as_mut_ptr()), Some(&raw mut len)) == ERROR_SUCCESS).then_some(())?;
            data.truncate(len as usize);
            Some(data)
        }
    }

    fn text(data: &[u8]) -> String {
        let units: Vec<u16> = data.as_chunks::<2>().0.iter().map(|c| u16::from_le_bytes(*c)).take_while(|&u| u != 0).collect();
        String::from_utf16_lossy(&units)
    }

    pub fn startup() -> Vec<Startup> {
        let mut out = vec![];
        for place in [Place::User, Place::Machine, Place::Machine32] {
            let Some(run) = open(place.run()) else { continue };
            let switches = open(place.approved());
            for index in 0.. {
                let mut name = [0u16; 512];
                let mut len = name.len() as u32;
                // SAFETY: the buffer and its length belong together.
                let rc = unsafe { RegEnumValueW(run.0, index, Some(PWSTR(name.as_mut_ptr())), &raw mut len, None, None, None, None) };
                if rc != ERROR_SUCCESS {
                    break;
                }
                let name = String::from_utf16_lossy(&name[..len as usize]);
                if name.is_empty() {
                    continue;
                }
                let command = value(&run, &name).map(|d| text(&d)).unwrap_or_default();
                let on = approved(switches.as_ref().and_then(|k| value(k, &name)).as_deref());
                out.push(Startup { name, command, on, place });
            }
        }
        out.sort_by_key(|s| s.name.to_lowercase());
        out
    }

    /// Turns a program's start at sign-in on or off, as Windows' own Task Manager does.
    pub fn set_startup(item: &Startup, on: bool) -> bool {
        let (root, path) = item.place.approved();
        let mut key = HKEY::default();
        let mut data = [0u8; 12];
        data[0] = if on { 2 } else { 3 };
        // SAFETY: plain registry calls; the data outlives them.
        unsafe {
            if RegCreateKeyExW(root, &HSTRING::from(path), None, None, REG_OPTION_NON_VOLATILE, KEY_SET_VALUE, None, &raw mut key, None) != ERROR_SUCCESS {
                return false;
            }
            let key = Key(key);
            RegSetValueExW(key.0, &HSTRING::from(item.name.as_str()), None, REG_BINARY, Some(&data)) == ERROR_SUCCESS
        }
    }

    pub fn end(pid: u32) -> bool {
        // SAFETY: the handle is checked and closed.
        unsafe {
            let Ok(process) = OpenProcess(PROCESS_TERMINATE, false, pid) else { return false };
            let done = TerminateProcess(process, 1).is_ok();
            let _ = CloseHandle(process);
            done
        }
    }

    pub fn elevated() -> bool {
        // SAFETY: the token is closed; the struct has the size that is passed.
        unsafe {
            let mut token = HANDLE::default();
            if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &raw mut token).is_err() {
                return false;
            }
            let (mut info, mut len) = (TOKEN_ELEVATION::default(), 0u32);
            let ok = GetTokenInformation(token, TokenElevation, Some((&raw mut info).cast()), size_of::<TOKEN_ELEVATION>() as u32, &raw mut len).is_ok();
            let _ = CloseHandle(token);
            ok && info.TokenIsElevated != 0
        }
    }

    fn hidden(program: &str, args: &[&str]) -> bool {
        use std::os::windows::process::CommandExt as _;
        let system = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into());
        std::process::Command::new(format!(r"{system}\{program}"))
            .args(args)
            .creation_flags(0x0800_0000)
            .status()
            .is_ok_and(|s| s.success())
    }

    /// Starts this program again as administrator through the task the installer made: no prompt.
    pub fn through_task() -> bool {
        hidden(r"System32\schtasks.exe", &["/Run", "/TN", "serene-monitor"])
    }

    /// A program's icon, 32 px wide, as RGBA.
    pub fn icon(exe: &std::path::Path) -> Option<(u32, u32, Vec<u8>)> {
        arke_platform::windows::icons::resource_icon(exe, 0, 32).map(|i| (i.width, i.height, i.rgba))
    }

    /// Whether this is the only one; else the window that is open already comes to the front.
    pub fn only_one(title: &str) -> bool {
        use windows::Win32::Foundation::{ERROR_ALREADY_EXISTS, GetLastError};
        use windows::Win32::System::Threading::CreateMutexW;
        use windows::Win32::UI::WindowsAndMessaging::{FindWindowW, SW_RESTORE, SetForegroundWindow, ShowWindow, IsIconic};
        // SAFETY: plain calls; the mutex is kept on purpose until the program ends.
        unsafe {
            let made = CreateMutexW(None, false, windows::core::w!("Local\\Serene.Monitor"));
            if made.is_err() || GetLastError() != ERROR_ALREADY_EXISTS {
                return true;
            }
            if let Ok(window) = FindWindowW(None, &HSTRING::from(title)) {
                if IsIconic(window).as_bool() {
                    let _ = ShowWindow(window, SW_RESTORE);
                }
                let _ = SetForegroundWindow(window);
            }
            false
        }
    }

    /// The Task Manager from before this one, next to it: services, the graphics card, clean-up.
    pub fn more_tools() {
        if let Some(dir) = std::env::current_exe().ok().as_deref().and_then(std::path::Path::parent) {
            let _ = std::process::Command::new(dir.join("serene-tasks.exe")).spawn();
        }
    }

    pub fn show_file(path: &std::path::Path) {
        // `/select,` and the path are one argument with the quotes inside it.
        use std::os::windows::process::CommandExt as _;
        let files = std::env::var("ProgramFiles").unwrap_or_else(|_| r"C:\Program Files".into());
        let ours = std::path::PathBuf::from(files).join(r"serene-files\serene-files.exe");
        let _ = if ours.is_file() {
            std::process::Command::new(ours).arg("--select").arg(path).spawn()
        } else {
            std::process::Command::new("explorer.exe").raw_arg(format!("/select,\"{}\"", path.display())).spawn()
        };
    }
}

#[cfg(not(windows))]
mod os {
    //! Stand-ins, so that the window can be drawn and tested elsewhere.
    use super::{Place, Startup};
    pub fn startup() -> Vec<Startup> {
        [("Discord", true), ("OneDrive", false), ("Steam", true)]
            .map(|(name, on)| Startup { name: name.into(), command: format!(r"C:\Program Files\{name}\{name}.exe"), on, place: Place::User })
            .into()
    }
    pub const fn set_startup(_: &Startup, _: bool) -> bool { true }
    pub const fn end(_: u32) -> bool { false }
    pub const fn elevated() -> bool { true }
    pub const fn through_task() -> bool { false }
    pub const fn icon(_: &std::path::Path) -> Option<(u32, u32, Vec<u8>)> { None }
    pub const fn only_one(_: &str) -> bool { true }
    pub const fn more_tools() {}
    pub const fn show_file(_: &std::path::Path) {}
}

pub use os::{elevated, end, icon, more_tools, only_one, set_startup, show_file, startup, through_task};

#[cfg(test)]
mod tests {
    use super::approved;
    #[test]
    fn windows_switch_is_the_first_byte() {
        assert!(approved(None) && approved(Some(&[])) && approved(Some(&[2, 0])) && approved(Some(&[6])));
        assert!(!approved(Some(&[3, 0, 0])) && !approved(Some(&[7])));
    }
}
