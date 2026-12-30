use sha2::{Digest, Sha256};
use std::{env, fs, io::Write, path::Path};

/// adb as `scripts/fetch-adb.ps1` puts it into `adb\`: only these very files go in.
const ADB: [(&str, &str); 3] = [
    ("adb.exe", "b4a6b455702684652cccf7b46258b29e653538904359a58fd4931cf3ef286b3f"),
    ("AdbWinApi.dll", "c1d653030b4bde65d3e07e4d0b0979e17be56df1436cdd15528630f27808050d"),
    ("AdbWinUsbApi.dll", "0710e894d9b40f71a670c13c694079d564c92c1279da382cfe4850983aaebe1b"),
];

fn main() {
    println!("cargo:rerun-if-changed=app.rc");
    println!("cargo:rerun-if-changed=app.ico");
    println!("cargo:rerun-if-changed=adb");
    println!("cargo:rerun-if-env-changed=SERENE_WHOLE");
    embed_resource::compile("app.rc", embed_resource::NONE).manifest_optional().unwrap(); // icon only

    // without the files (a check, a test, Linux) the program is built without adb; what is shipped (build-plugins.ps1) must have it
    let (dir, out) = (Path::new("adb"), env::var("OUT_DIR").unwrap());
    let there = ADB.iter().all(|(n, _)| dir.join(n).is_file());
    assert!(there || env::var_os("SERENE_WHOLE").is_none(), r"adb is not there: run scripts\fetch-adb.ps1");
    let mut code = String::from("static ADB: &[(&str, &str, &[u8])] = &[\n");
    for (name, sum) in ADB.iter().filter(|_| there) {
        let file = fs::read(dir.join(name)).unwrap();
        let is: String = Sha256::digest(&file).iter().map(|b| format!("{b:02x}")).collect();
        assert_eq!(&is, sum, "{name} is not the file we know");
        let packed = Path::new(&out).join(format!("{name}.xz"));
        let mut how = lzma_rust2::XzOptions::with_preset(9);
        how.prepend_pre_filter(lzma_rust2::filter::FilterType::BcjX86, 0);
        let mut to = lzma_rust2::XzWriter::new(Vec::new(), how).unwrap();
        to.write_all(&file).unwrap();
        fs::write(&packed, to.finish().unwrap()).unwrap();
        code += &format!("    ({name:?}, {sum:?}, include_bytes!({:?})),\n", packed.display().to_string());
    }
    fs::write(Path::new(&out).join("adb.rs"), code + "];\n").unwrap();
}
