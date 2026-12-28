//! The icon and manifest of the program, and the DLLs that are only loaded when used: Windows
//! Server has no `wlanapi.dll` without its Wi-Fi feature, and no `wscapi.dll`.

fn main() {
    let resources = "../../../plugins/serene-settings/app.rc";
    println!("cargo:rerun-if-changed={resources}");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    embed_resource::compile(resources, embed_resource::NONE).manifest_optional().expect("app.rc");
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
        for dll in ["wlanapi", "wscapi", "d2d1", "dwrite", "dxva2"] {
            println!("cargo:rustc-link-arg-bins=/DELAYLOAD:{dll}.dll");
        }
        println!("cargo:rustc-link-arg-bins=/IGNORE:4199");
        println!("cargo:rustc-link-arg-bins=delayimp.lib");
    }
}
