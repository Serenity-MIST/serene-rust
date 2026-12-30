//! This computer's files for the phone: a folder's list, a file from any place in it, and a file that comes in pieces.
use serde_json::{Value, json};
use std::{fs::{self, File}, io::{self, Read, Seek, SeekFrom}, path::{Path, PathBuf}, time::UNIX_EPOCH};

/// The end of the name of a file that is not here whole yet.
const PART: &str = ".serene-part";

fn hidden(m: &fs::Metadata, name: &str) -> bool {
    #[cfg(windows)]
    { let _ = name; std::os::windows::fs::MetadataExt::file_attributes(m) & 6 != 0 } // hidden or system
    #[cfg(not(windows))]
    { let _ = m; name.starts_with('.') }
}

/// Folders first, by name; hidden ones and pieces are left out.
pub fn list(dir: &Path) -> io::Result<Value> {
    let mut all: Vec<(bool, String, u64, u64)> = fs::read_dir(dir)?.flatten().filter_map(|e| {
        let (name, m) = (e.file_name().to_string_lossy().into_owned(), e.metadata().ok()?);
        if hidden(&m, &name) || name.ends_with(PART) { return None; }
        let at = m.modified().ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs());
        let dir = if m.is_symlink() { fs::metadata(e.path()).is_ok_and(|m| m.is_dir()) } else { m.is_dir() };
        Some((!dir, name, m.len(), at))
    }).collect();
    all.sort_by_cached_key(|e| (e.0, e.1.to_lowercase()));
    Ok(all.into_iter().map(|(file, n, s, m)| if file { json!({ "n": n, "s": s, "m": m }) } else { json!({ "n": n, "d": true, "m": m }) }).collect())
}

/// The file from `from`, and its whole size.
pub fn open(path: &Path) -> io::Result<(File, u64)> {
    let f = File::open(path)?;
    let m = f.metadata()?;
    if !m.is_file() { return Err(io::ErrorKind::NotFound.into()); }
    Ok((f, m.len()))
}

/// A name that is no path, and that Windows takes.
pub fn plain_name(name: &str) -> Option<String> {
    let n: String = name.chars().map(|c| if c.is_control() || r#"<>:"/\|?*"#.contains(c) { '_' } else { c }).collect();
    let n = n.trim().trim_end_matches('.').to_string();
    (!n.is_empty() && n.chars().any(|c| c != '_' && c != '.') && n.len() < 240).then_some(n)
}

/// `a.txt`, or `a (2).txt` when there is one already.
pub fn free(path: &Path) -> PathBuf {
    let (stem, ext) = (path.file_stem().unwrap_or_default().to_string_lossy(), path.extension().map(|e| format!(".{}", e.to_string_lossy())).unwrap_or_default());
    (1..).map(|n| if n == 1 { path.to_path_buf() } else { path.with_file_name(format!("{stem} ({n}){ext}")) }).find(|p| !p.exists()).unwrap_or_else(|| path.to_path_buf())
}

fn part(path: &Path) -> PathBuf { path.with_file_name(format!("{}{PART}", path.file_name().unwrap_or_default().to_string_lossy())) }

/// How much of it is here from a copy that broke off.
pub fn have(path: &Path) -> u64 { fs::metadata(part(path)).map_or(0, |m| m.len()) }

/// One piece of a file with `total` bytes, to stand at `offset`. With the last one the file gets its name, a free one unless `over`.
/// Some: it is whole now.
pub fn take(path: &Path, offset: u64, length: u64, total: u64, over: bool, from: &mut impl Read) -> io::Result<Option<PathBuf>> {
    if offset.checked_add(length).is_none_or(|end| end > total) { return Err(io::ErrorKind::InvalidInput.into()); }
    if let Some(d) = path.parent() { fs::create_dir_all(d)?; }
    let part = part(path);
    let mut f = File::options().create(true).write(true).truncate(false).open(&part)?;
    if f.metadata()?.len() < offset { return Err(io::ErrorKind::InvalidInput.into()); } // a hole
    f.set_len(offset)?;
    f.seek(SeekFrom::Start(offset))?;
    let got = io::copy(&mut from.take(length), &mut f)?;
    if got != length { return Err(io::ErrorKind::UnexpectedEof.into()); }
    if offset + length < total { return Ok(None); }
    f.sync_all()?;
    std::mem::drop(f);
    let to = if over { path.to_path_buf() } else { free(path) };
    fs::rename(&part, &to)?;
    Ok(Some(to))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_comes_in_pieces_and_goes_on_where_it_broke_off() {
        let d = std::env::temp_dir().join(format!("serene-link-files-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        let f = d.join("in").join("a.txt");
        assert_eq!(take(&f, 0, 3, 6, false, &mut &b"abc"[..]).unwrap(), None);
        assert_eq!(have(&f), 3);
        assert!(take(&f, 5, 1, 6, false, &mut &b"f"[..]).is_err(), "a hole");
        assert!(take(&f, 3, 3, 6, false, &mut &b"d"[..]).is_err(), "broke off");
        assert_eq!(list(&d.join("in")).unwrap(), json!([]), "a piece is not shown");
        assert_eq!(take(&f, 3, 3, 6, false, &mut &b"def"[..]).unwrap(), Some(f.clone()));
        assert_eq!(fs::read(&f).unwrap(), b"abcdef");
        assert_eq!(take(&f, 0, 1, 1, false, &mut &b"x"[..]).unwrap(), Some(d.join("in").join("a (2).txt")));
        assert_eq!(take(&f, 0, 0, 0, true, &mut &b""[..]).unwrap(), Some(f.clone()));
        let names: Vec<String> = list(&d.join("in")).unwrap().as_array().unwrap().iter().map(|e| e["n"].as_str().unwrap().into()).collect();
        assert_eq!(names, ["a (2).txt", "a.txt"]);
        fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn a_name_cannot_lead_elsewhere() {
        assert_eq!(plain_name(r"..\..\x.exe").as_deref(), Some(".._.._x.exe"));
        assert_eq!(plain_name("IMG 1.jpg").as_deref(), Some("IMG 1.jpg"));
        assert!(plain_name("..").is_none() && plain_name("/").is_none() && plain_name("").is_none());
    }
}
