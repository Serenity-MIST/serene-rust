//! The version of Serene Shell is in the root `Cargo.toml` and nowhere else.
fn main() {
    println!("cargo:rerun-if-changed=../Cargo.toml");
    let toml = std::fs::read_to_string("../Cargo.toml").expect("the root Cargo.toml");
    let version = toml.lines().find_map(|l| l.strip_prefix("version = \"")).and_then(|v| v.split('"').next()).expect("a version");
    println!("cargo:rustc-env=SERENE_VERSION={version}");
}
