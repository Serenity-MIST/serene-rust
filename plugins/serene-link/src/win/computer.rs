//! What the phone can do on this computer.
use super::{clip, code, input, notices, on_window, reply, screen, sound, wide};
use serde_json::{Value, json};
use serene_common::{launch, t};
use serene_link::{Computer, LOCAL_PORT, phone::About, tunnel::USER};
use std::path::{Path, PathBuf};
use windows_sys::Win32::{Security::Credentials::{CRED_PERSIST_LOCAL_MACHINE, CRED_TYPE_GENERIC, CREDENTIALW, CredWriteW}, Storage::FileSystem::GetDriveTypeW};

pub struct Windows { name: String }

/// The user's own folder of that name, wherever it is.
fn known(id: &windows_sys::core::GUID) -> Option<PathBuf> {
    use windows_sys::Win32::{System::Com::CoTaskMemFree, UI::Shell::SHGetKnownFolderPath};
    unsafe {
        let mut p = std::ptr::null_mut();
        let ok = SHGetKnownFolderPath(id, 0, std::ptr::null_mut(), &mut p) == 0;
        let s = (ok && !p.is_null()).then(|| { let n = (0..).take_while(|&i| *p.add(i) != 0).count(); PathBuf::from(String::from_utf16_lossy(std::slice::from_raw_parts(p, n))) });
        CoTaskMemFree(p.cast());
        s
    }
}

/// So that Serene Files can sign in to the phone's files here (`target_name` in `files/crates/remote/src/creds.rs`).
pub fn save_password(password: &str) {
    let mut target = wide(&format!("Serene Files:http://{USER}@127.0.0.1:{LOCAL_PORT}"));
    let mut user = wide(USER);
    let mut blob: Vec<u8> = password.encode_utf16().flat_map(u16::to_le_bytes).collect();
    let c = CREDENTIALW { Type: CRED_TYPE_GENERIC, TargetName: target.as_mut_ptr(), CredentialBlobSize: blob.len() as u32, CredentialBlob: blob.as_mut_ptr(), Persist: CRED_PERSIST_LOCAL_MACHINE, UserName: user.as_mut_ptr(), ..unsafe { std::mem::zeroed() } };
    unsafe { CredWriteW(&c, 0) };
}

/// With the phone the password goes too; the next one gets it again.
pub fn drop_password() { unsafe { windows_sys::Win32::Security::Credentials::CredDeleteW(wide(&format!("Serene Files:http://{USER}@127.0.0.1:{LOCAL_PORT}")).as_ptr(), CRED_TYPE_GENERIC, 0) }; }

impl Windows { pub fn new() -> Self { Self { name: std::env::var("COMPUTERNAME").unwrap_or_else(|_| "PC".into()) } } }

impl Computer for Windows {
    fn name(&self) -> String { self.name.clone() }

    fn places(&self) -> Vec<(String, PathBuf)> {
        use windows_sys::Win32::UI::Shell::*;
        let mine = [
            (t!("Рабочий стол", "Desktop", de: "Desktop", fr: "Bureau", es: "Escritorio"), &FOLDERID_Desktop), (t!("Загрузки", "Downloads", de: "Downloads", fr: "Téléchargements", es: "Descargas"), &FOLDERID_Downloads),
            (t!("Документы", "Documents", de: "Dokumente", fr: "Documents", es: "Documentos"), &FOLDERID_Documents), (t!("Изображения", "Pictures", de: "Bilder", fr: "Images", es: "Imágenes"), &FOLDERID_Pictures),
            (t!("Музыка", "Music", de: "Musik", fr: "Musique", es: "Música"), &FOLDERID_Music), (t!("Видео", "Videos", de: "Videos", fr: "Vidéos", es: "Vídeos"), &FOLDERID_Videos),
        ];
        let drives = serene_common::search::drive_letters().into_iter().filter(|d| unsafe { GetDriveTypeW(wide(&format!("{d}:\\")).as_ptr()) } != 5); // no empty CD drive
        mine.into_iter().filter_map(|(n, id)| Some((n.to_string(), known(id)?))).chain(drives.map(|d| (format!("{d}:"), PathBuf::from(format!("{d}:\\"))))).collect()
    }

    fn inbox(&self, photo: bool) -> PathBuf {
        use windows_sys::Win32::UI::Shell::{FOLDERID_Downloads, FOLDERID_Pictures};
        if photo { known(&FOLDERID_Pictures).unwrap_or_default().join(t!("Телефон", "Phone", de: "Handy", fr: "Téléphone", es: "Teléfono")) } else { known(&FOLDERID_Downloads).unwrap_or_default() }
    }

    fn state(&self) -> Value {
        let mut v = sound::state();
        let c = serene_common::style::shared_accent();
        v["accent"] = json!(format!("#{:02x}{:02x}{:02x}", c & 255, c >> 8 & 255, c >> 16 & 255));
        v["light"] = json!(serene_common::style::light());
        v["quiet"] = json!(serene_common::quiet::on());
        v["name"] = json!(self.name);
        v
    }

    fn act(&self, what: &str, value: &Value) -> bool {
        use windows_sys::Win32::UI::Input::KeyboardAndMouse::{VK_MEDIA_NEXT_TRACK, VK_MEDIA_PLAY_PAUSE, VK_MEDIA_PREV_TRACK};
        match what {
            "play" => input::press(VK_MEDIA_PLAY_PAUSE),
            "next" => input::press(VK_MEDIA_NEXT_TRACK),
            "previous" => input::press(VK_MEDIA_PREV_TRACK),
            "volume" => return value.as_f64().is_some_and(sound::set),
            "mute" => return sound::mute(value.as_bool()),
            "lock" => { unsafe { windows_sys::Win32::System::Shutdown::LockWorkStation() }; }
            // after the answer is on its way
            "sleep" => { std::thread::spawn(|| { std::thread::sleep(std::time::Duration::from_millis(700)); serene_common::power::sleep_now(); }); }
            "helper" => on_window(screen::show_helper),
            "quiet" if !serene_common::phone::wants("Quiet") => {}
            "quiet" => { let on = value.as_bool().unwrap_or(false); if serene_common::quiet::on() != on { serene_common::quiet::set(on); } }
            _ => return false,
        }
        true
    }

    fn input(&self, line: &str) { if let Some(m) = input::read(line) { input::play(m); } }
    fn set_clipboard(&self, text: &str) { clip::write(text); }
    fn phone_changed(&self, p: &About) { notices::show_state(p); code::paired(); screen::keep_helper(p.online); }
    fn files_changed(&self, count: usize) { notices::show_files(count); }
    fn tell(&self, what: &str) { serene_common::story::tell("phone link", what); }
    fn notice(&self, n: &Value) { notices::show(n); }

    fn arrived(&self, file: &Path, photo: bool) {
        serene_common::files::add_to_recent(file);
        if !photo { notices::arrived(file); }
    }

    fn search(&self, words: &str) -> Vec<PathBuf> {
        if words.trim().chars().count() < 2 { return vec![]; }
        serene_common::search::ask_all(words.trim()).into_iter().take(60).map(PathBuf::from).collect()
    }

    /// Only a web page: anything else could start a program.
    fn open(&self, address: &str) { if launch::is_safe_http_url(address) { launch::url(address); } }

    fn asked(&self, what: &str, v: &Value) -> bool {
        match what { "pair" => on_window(code::show), "screen" => on_window(screen::show),
            "helper" => on_window(screen::show_helper),
            "helper-off" => { serene_common::phone::set_helper(false); if let Some(l) = super::link() { l.phone.tell("helper", json!({ "on": false })); } }
            "reply" => { let s = |n: &str| v[n].as_str().unwrap_or_default().to_string(); let (key, who, text) = (s("key"), s("who"), s("text")); on_window(move || reply::show(key, who, text)) } _ => return false }
        true
    }

    fn unpaired(&self) {
        drop_password();
        super::STAYS.store(false, std::sync::atomic::Ordering::SeqCst);
        on_window(super::code_closed);
    }
}
