//! Serene Link's program: see `lib.rs`. Here only which system it runs on.
#![cfg_attr(windows, windows_subsystem = "windows")]

#[cfg(windows)]
mod win;

#[cfg(windows)]
fn main() { win::main(); }

/// `serene-link <folder> <host>`: for the test with the app in an emulator. Keeps to that folder, prints what would happen here, and
/// writes the pairing address into `pair.txt` there.
#[cfg(not(windows))]
fn main() {
    use serene_link::{Computer, find, pair, phone::About, serve::Link, store::Store, tunnel};
    use std::{path::{Path, PathBuf}, sync::Arc};
    struct Test(PathBuf);
    impl Test { fn log(&self, l: &str) { println!("{l}"); } }
    impl Computer for Test {
        fn name(&self) -> String { "Test PC".into() }
        fn places(&self) -> Vec<(String, PathBuf)> { vec![("Documents".into(), self.0.join("Documents")), ("Pictures".into(), self.0.join("Pictures")), ("Local Disk (C:)".into(), self.0.clone())] }
        fn inbox(&self, photo: bool) -> PathBuf { self.0.join(if photo { "Photos" } else { "Inbox" }) }
        fn state(&self) -> serde_json::Value { serde_json::json!({ "volume": 40, "muted": false, "playing": true, "title": "A song", "artist": "Somebody", "accent": "#4cc2ff", "light": false }) }
        fn act(&self, what: &str, value: &serde_json::Value) -> bool { self.log(&format!("do {what} {value}")); true }
        fn input(&self, line: &str) { self.log(&format!("input {line}")); }
        fn set_clipboard(&self, text: &str) { self.log(&format!("clip {text}")); }
        fn phone_changed(&self, p: &About) { self.log(&format!("phone {p:?}")); }
        fn files_changed(&self, count: usize) { self.log(&format!("files {}", count > 0)); }
        fn notice(&self, n: &serde_json::Value) { self.log(&format!("notice {n}")); }
        fn arrived(&self, f: &Path, photo: bool) { self.log(&format!("arrived {} photo {photo}", f.display())); }
        fn search(&self, words: &str) -> Vec<PathBuf> { self.log(&format!("search {words}")); vec![self.0.join("Documents").join("notes.txt")] }
        fn open(&self, address: &str) { self.log(&format!("open {address}")); }
    }
    let mut a = std::env::args().skip(1);
    let (dir, host) = (PathBuf::from(a.next().expect("a folder")), a.next().unwrap_or_else(|| "10.0.2.2".into()));
    let store = Arc::new(Store::open(&dir.join("link")).unwrap());
    let link = Link::new(store.clone(), Box::new(Test(dir.clone())));
    link.listen().unwrap();
    tunnel::listen(link.clone()).unwrap();
    find::listen(store.clone()).unwrap();
    let address = pair::link(&store, "Test PC", &host, &link.pairing.begin());
    std::fs::write(dir.join("pair.txt"), &address).unwrap();
    println!("pair {address}");
    loop { std::thread::park(); }
}
