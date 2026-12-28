//! Exercise the production language cache for Arabic without writing the user's Serene settings.
use std::{env, fs, path::PathBuf, process::Command, time::{SystemTime, UNIX_EPOCH}};
use serene_common::{Lang, lang, reload_lang, shortcuts::Action, tables};

struct TempDir(PathBuf);
impl Drop for TempDir {
    fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); }
}

#[test]
fn language_switch_activates_arabic() {
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos();
    let root = TempDir(env::temp_dir().join(format!("serene-ar-{}-{nanos}", std::process::id())));
    let _ = fs::remove_dir_all(&root.0);
    fs::create_dir_all(root.0.join("Serene")).unwrap();
    let status = Command::new(env::current_exe().unwrap())
        .args(["--ignored", "--exact", "isolated_switch"])
        .env("ProgramData", &root.0)
        .env("SERENE_TEST_ROOT", &root.0)
        .status().unwrap();
    assert!(status.success());
}

#[test]
#[ignore = "run with an isolated ProgramData from the parent test"]
fn isolated_switch() {
    let root = std::path::PathBuf::from(env::var_os("SERENE_TEST_ROOT").unwrap());
    assert_eq!(Some(root.as_os_str()), env::var_os("ProgramData").as_deref());
    for (tag, want, label) in [
        ("en", Lang::En, "Open search"),
        ("\u{feff}ar\r\n", Lang::Ar, "فتح البحث"),
        ("ar-SA", Lang::Ar, "فتح البحث"),
        ("ar_SA", Lang::Ar, "فتح البحث"),
        ("invalid", Lang::En, "Open search"),
    ] {
        fs::write(root.join("Serene/lang.txt"), tag).unwrap();
        reload_lang();
        assert_eq!(lang(), want);
        assert_eq!(Action::SearchOpen.label(), label);
        assert_eq!(Action::SearchOpen.id(), "search.open");
        if want == Lang::Ar {
            assert_eq!(tables::extra("Text file", "Text file"), "ملف نصي");
            assert_eq!(tables::extra("Media file", "Media file"), "ملف وسائط");
            assert_eq!(tables::extra("Serene Notepad", "Serene Notepad"), "مفكرة Serene");
            assert_eq!(tables::extra("File search", "File search"), "بحث الملفات");
            assert_eq!(tables::start_name("Serene Notepad"), "مفكرة Serene");
        }
    }
}
