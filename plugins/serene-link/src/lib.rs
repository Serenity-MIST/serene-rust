//! Serene Link: the owner's phone as a part of the shell, at home only. The phone and this computer know each other's certificate
//! since they were paired; anything else that connects is turned away. No account, no server, nothing goes to the internet.
//!
//! Everything but `src/win*` runs on any system, so that a test can put it against the real app in an emulator.
//!
//! - `serve`: what the phone asks this computer for (files, clipboard, media keys, mouse).
//! - `tunnel`: `http://127.0.0.1:47813`, where Serene Files finds the phone's files (WebDAV); a broken link is taken up again inside.
//! - `index`: the list of the phone's files that is kept here.
//! - `phone`: the paired phone: where it is now, what it said about itself, what waits to be told to it.
#![cfg_attr(not(windows), allow(dead_code))]
pub mod files;
pub mod find;
pub mod http;
pub mod index;
pub mod pair;
pub mod phone;
pub mod serve;
pub mod store;
pub mod tls;
pub mod tunnel;
pub mod upload;

/// The computer's port for the phone, the one it is looked for by, the phone's own, and the one on this computer for Serene Files.
pub const PORT: u16 = 47810;
pub const FIND_PORT: u16 = 47811;
pub const PHONE_PORT: u16 = 47812;
pub const LOCAL_PORT: u16 = 47813;

/// What the phone can have done here. The tests have one that only takes notes.
pub trait Computer: Send + Sync + 'static {
    fn name(&self) -> String;
    /// The folders the phone starts from: name and path.
    fn places(&self) -> Vec<(String, std::path::PathBuf)>;
    /// Where a file goes that was shared from the phone (`photos` for a new photo).
    fn inbox(&self, photo: bool) -> std::path::PathBuf;
    /// Volume, what plays, the accent: for the phone's screen.
    fn state(&self) -> serde_json::Value;
    fn act(&self, what: &str, value: &serde_json::Value) -> bool;
    /// A line of the touchpad: `m dx dy`, `w dy`, `d l`, `u l`, `t text`, `k key`.
    fn input(&self, line: &str);
    fn set_clipboard(&self, text: &str);
    /// The phone said something about itself, or it came or went.
    fn phone_changed(&self, phone: &phone::About);
    /// The list of the phone's files that is kept here is a new one, of this many.
    fn files_changed(&self, _count: usize) {}
    /// A notification, call or message of the phone.
    fn notice(&self, notice: &serde_json::Value);
    /// A line for the log: what the connection does. No names of files.
    fn tell(&self, _what: &str) {}
    /// A file arrived here.
    fn arrived(&self, file: &std::path::Path, photo: bool);
    fn search(&self, words: &str) -> Vec<std::path::PathBuf>;
    /// A page or video from the phone, to go on with here.
    fn open(&self, address: &str);
    /// Something a program of ours asks for that is not the phone's (`tunnel`): show the code, hide it.
    fn asked(&self, _what: &str, _v: &serde_json::Value) -> bool { false }
    /// The phone is not ours any more, or not yet.
    fn unpaired(&self) {}
}
