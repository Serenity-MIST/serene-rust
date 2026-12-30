//! How big each file is, for the sizes of folders in Serene Files. The table of the drive has them all and is read once, in the
//! background; the journal then says which files changed, and those are asked again when somebody wants a folder's size.
use super::*;
use std::collections::HashSet;
use windows_sys::Win32::System::Ioctl::{NTFS_FILE_RECORD_INPUT_BUFFER, NTFS_FILE_RECORD_OUTPUT_BUFFER, FSCTL_GET_NTFS_FILE_RECORD};
use serene_common::{mft, mft_read::Table};

/// What the journal says of a file that got longer or shorter.
pub(crate) const RESIZED: u32 = USN_REASON_DATA_EXTEND | USN_REASON_DATA_TRUNCATION;
/// Request and first line of the reply; `folder` follows the first, `bytes\tfiles\tname` lines the second.
pub(crate) const SIZES: &str = "\u{2}sizes";
/// The sizes are not known yet: they are being read now.
const SOON: &str = "\u{2}soon\n";
const NEVER: &str = "\u{2}no\n";
/// More changed files than this are not asked one by one: the table is read again.
const STALE_MAX: usize = 100_000;

const NONE: u32 = u32::MAX;
const DIR: u32 = u32::MAX - 1;
const LARGE: u32 = 1 << 31;

/// A size in four bytes: exact below 2 GB, to 4 KB above, up to 8 TB.
fn pack(n: u64) -> u32 { if n < u64::from(LARGE) { n as u32 } else { (n >> 12).min(u64::from(LARGE) - 3) as u32 | LARGE } }
fn unpack(n: u32) -> u64 { if n & LARGE == 0 { u64::from(n) } else { u64::from(n & !LARGE) << 12 } }

#[derive(Default)]
pub(crate) struct Sizes {
    by: Vec<u32>, // by record; empty: not read yet
    stale: HashSet<u32>,
    reading: bool,
}

impl Sizes {
    /// The size of this file is another one, or it is new. Only what is followed counts.
    pub(crate) fn changed(&mut self, frn: u64) {
        if self.by.is_empty() && !self.reading { return; }
        if self.stale.len() >= STALE_MAX && !self.reading { *self = Self::default(); return; }
        self.stale.insert((frn & REC_MASK) as u32);
    }

    fn set(&mut self, rec: u32, size: u32) {
        if rec as usize >= self.by.len() { self.by.resize(rec as usize + 1, NONE); }
        self.by[rec as usize] = size;
    }
}

/// Reads the sizes of all files, unless they are known or on their way.
pub(crate) fn learn(drive: char, sh: &Mutex<Shared>) {
    {
        let s = &mut lock(sh).idx.sizes;
        if s.reading || !s.by.is_empty() { return; }
        s.reading = true;
    }
    let read = || -> Result<Vec<u32>, String> {
        flush(drive)?;
        let h = open_volume_bg(drive)?;
        let r = Table::open(h, drive).and_then(|t| {
            let mut all = vec![NONE; t.records()];
            let mut more: Vec<(u32, u64)> = vec![]; // the rest of a file whose record was too small
            t.each(h, |rec, b| {
                let Some((base, r)) = mft::parse(b) else { return };
                if base != 0 { if r.logical > 0 { more.push((base as u32, r.logical)); } return; }
                if let Some(s) = all.get_mut(rec as usize) { *s = if r.dir { DIR } else { pack(r.logical) }; }
            })?;
            for (rec, n) in more { if let Some(s) = all.get_mut(rec as usize).filter(|s| **s < DIR) { *s = pack(unpack(*s) + n); } }
            Ok(all)
        });
        unsafe { CloseHandle(h) };
        r
    };
    let got = std::panic::catch_unwind(std::panic::AssertUnwindSafe(read)).unwrap_or_else(|_| Err("panic".into()));
    let s = &mut lock(sh).idx.sizes;
    s.reading = false;
    match got {
        // what changed meanwhile is in `stale`
        Ok(by) => s.by = by,
        Err(e) => { s.stale.clear(); eprintln!("sizes of {drive}: {e}"); }
    }
}

/// The size of one file as its record says it, or the file itself when its record holds only a part. None: there is no such file.
fn ask(h: HANDLE, rec: u32) -> Option<u32> {
    let input = NTFS_FILE_RECORD_INPUT_BUFFER { FileReferenceNumber: i64::from(rec) };
    let mut out = [0u64; 520]; // a record of up to 4 KB; aligned to 8
    let mut n = 0u32;
    let ok = unsafe { DeviceIoControl(h, FSCTL_GET_NTFS_FILE_RECORD, &input as *const _ as _, size_of::<NTFS_FILE_RECORD_INPUT_BUFFER>() as u32, out.as_mut_ptr() as _, size_of_val(&out) as u32, &mut n, ptr::null_mut()) };
    if ok == 0 { return None; }
    let found = out[0] & REC_MASK; // of a free one Windows gives the next below it that is in use
    let at = std::mem::offset_of!(NTFS_FILE_RECORD_OUTPUT_BUFFER, FileRecordBuffer);
    let bytes = unsafe { std::slice::from_raw_parts((out.as_ptr() as *const u8).add(at), (n as usize).saturating_sub(at).min(size_of_val(&out) - at)) };
    if found != u64::from(rec) { return None; }
    let (r, whole) = mft::parse_done(bytes)?;
    if r.dir { return Some(DIR); }
    if whole { return Some(pack(r.logical)); }
    let id = FILE_ID_DESCRIPTOR { dwSize: size_of::<FILE_ID_DESCRIPTOR>() as u32, Type: FileIdType, Anonymous: FILE_ID_DESCRIPTOR_0 { FileId: i64::from(rec) | (mft::rd(bytes, 0x10, 2)? as i64) << 48 } };
    let mut size = 0i64;
    unsafe {
        let f = OpenFileById(h, &id, FILE_READ_ATTRIBUTES, FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE, ptr::null(), FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT);
        if f == INVALID_HANDLE_VALUE { return Some(pack(r.logical)); }
        GetFileSizeEx(f, &mut size);
        CloseHandle(f);
    }
    Some(pack(size.max(0) as u64))
}

/// Asks the files that changed since. Not under the lock: searches go on.
fn freshen(drive: char, sh: &Mutex<Shared>) {
    let stale = std::mem::take(&mut lock(sh).idx.sizes.stale);
    if stale.is_empty() { return; }
    let Ok(h) = open_volume(drive) else { lock(sh).idx.sizes.stale.extend(stale); return };
    let known: Vec<(u32, u32)> = stale.into_iter().map(|rec| (rec, ask(h, rec).unwrap_or(NONE))).collect();
    unsafe { CloseHandle(h) };
    let s = &mut lock(sh).idx.sizes;
    if !s.by.is_empty() { for (rec, size) in known { s.set(rec, size); } }
}

/// The answer to a request for the sizes of the folders in `folder` (`C:\Users`).
pub(crate) fn reply(drive: char, sh: &'static Mutex<Shared>, folder: &str) -> String {
    {
        let g = lock(sh);
        if g.jid == refs::REFS_JID { return NEVER.into(); }
        if g.idx.sizes.by.is_empty() {
            drop(g);
            thread::spawn(move || learn(drive, sh));
            return SOON.into();
        }
    }
    freshen(drive, sh);
    match below(&lock(sh).idx, drive, folder) {
        Some(all) => all.into_iter().fold(format!("{SIZES}\n"), |out, (name, bytes, files)| out + &format!("{bytes}\t{files}\t{name}\n")),
        None => NEVER.into(),
    }
}

/// Name, bytes and number of files of each folder right in `folder`. None: it is not in the index.
pub(crate) fn below(idx: &Index, drive: char, folder: &str) -> Option<Vec<(String, u64, u64)>> {
    let lower = folder.replace('/', "\\").to_lowercase();
    let mut parts = lower.split('\\').filter(|c| !c.is_empty());
    if parts.next()? != format!("{}:", drive.to_ascii_lowercase()) { return None; }
    let path: Vec<&str> = parts.collect();
    let same = |rec: u32| { // `rec` has exactly this path
        let mut at = rec;
        for p in path.iter().rev() {
            let Some((parent, name)) = idx.get(at) else { return false };
            if name.to_lowercase() != *p { return false; }
            at = parent;
        }
        idx.get(at).is_none()
    };
    // the root is no record: None
    let target = match path.last() {
        None => None,
        Some(last) => Some(*idx.par_filter_map(|rec, name| ((if name.is_ascii() { name.eq_ignore_ascii_case(last) } else { name.to_lowercase() == *last }) && same(rec)).then_some(rec)).first()?),
    };
    const UNKNOWN: u32 = 0;
    const OUTSIDE: u32 = 1;
    // for each folder the child of `folder` it is in, + 2
    let mut owner = vec![UNKNOWN; idx.ents.len()];
    let mut own = |rec: u32| -> u32 {
        let (mut way, mut at) = (vec![], rec);
        let found = loop {
            let known = owner.get(at as usize).copied().unwrap_or(OUTSIDE);
            if known != UNKNOWN { break known; }
            let Some((parent, _)) = idx.get(at) else { break OUTSIDE };
            way.push(at);
            if way.len() > 512 { break OUTSIDE; } // a circle in a corrupt index
            if match target { Some(t) => parent == t, None => idx.get(parent).is_none() } { break at + 2; }
            at = parent;
        };
        for r in way { if let Some(o) = owner.get_mut(r as usize) { *o = found; } }
        found
    };
    let mut sum = std::collections::HashMap::<u32, (u64, u64)>::new();
    let sizes = &idx.sizes.by;
    let size = |rec: usize| sizes.get(rec).copied().unwrap_or(NONE);
    let mut add = |rec: usize, parent: u32| match size(rec) {
        DIR => { let o = own(rec as u32); if o == rec as u32 + 2 { sum.entry(o).or_default(); } }
        s => {
            let o = own(parent);
            if o > OUTSIDE { let e = sum.entry(o).or_default(); e.0 += if s == NONE { 0 } else { unpack(s) }; e.1 += 1; }
        }
    };
    for (rec, e) in idx.ents.iter().enumerate().filter(|(_, e)| e.len > 0) { add(rec, e.parent); }
    // each further name of a file counts, as a walk through the folders would count it
    for l in &idx.links { add(l.rec as usize, { l.name }.parent); }
    Some(sum.into_iter().filter_map(|(o, (bytes, files))| Some((idx.get(o - 2)?.1.to_string(), bytes, files))).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn four_bytes_are_enough_for_a_size() {
        for n in [0, 1, 4095, (1 << 31) - 1] { assert_eq!(unpack(pack(n)), n); }
        for n in [1u64 << 31, 5 << 30, 3 << 40] { assert_eq!(unpack(pack(n)), n); }
        assert!(pack(u64::MAX) < DIR);
    }

    #[test]
    fn a_folder_has_what_is_in_it_and_below_it() {
        let mut idx = Index::new();
        for (rec, parent, name, size) in [(10, 5, "Users", DIR), (11, 10, "Me", DIR), (12, 11, "Docs", DIR), (13, 12, "a.txt", 100), (14, 11, "b.txt", 10), (15, 11, "Empty", DIR), (16, 5, "x.bin", 7), (17, 12, "Deep", DIR), (18, 17, "c", pack(5 << 30)), (19, 5, "me", DIR), (20, 19, "z", 1)] {
            idx.insert(rec, parent, name);
            idx.sizes.set(rec as u32, size);
        }
        idx.add_link(13, 15, "again.txt");
        idx.sort_links();
        let get = |f: &str| below(&idx, 'C', f).map(|mut v| { v.sort(); v });
        assert_eq!(get("C:\\users\\ME"), Some(vec![("Docs".into(), 100 + (5 << 30), 2), ("Empty".into(), 100, 1)]));
        assert_eq!(get("C:\\"), Some(vec![("Users".into(), 210 + (5 << 30), 4), ("me".into(), 1, 1)]));
        assert_eq!(get("C:\\users\\me\\docs\\deep"), Some(vec![]));
        assert_eq!((get("C:\\none"), get("D:\\")), (None, None));
    }

    #[test]
    fn only_what_is_followed_is_remembered() {
        let mut s = Sizes::default();
        s.changed(7);
        assert!(s.stale.is_empty(), "nothing was read yet");
        s.set(7, 5);
        s.changed((3 << 48) | 7);
        assert!(s.stale.contains(&7));
    }
}
