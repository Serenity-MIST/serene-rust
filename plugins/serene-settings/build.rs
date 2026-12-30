//! The unit tests of this library are a program of their own. Windows Server has no `wlanapi.dll` without its Wi-Fi feature
//! and no `wscapi.dll`: as ordinary imports they would stop it before its start. The real window: `files/crates/settings/build.rs`.

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
        for dll in ["wlanapi", "wscapi", "d2d1", "dwrite", "dxva2"] { println!("cargo:rustc-link-arg=/DELAYLOAD:{dll}.dll"); }
        println!("cargo:rustc-link-arg=/IGNORE:4199"); // the tests use only some of them
        println!("cargo:rustc-link-arg=delayimp.lib");
    }
}
