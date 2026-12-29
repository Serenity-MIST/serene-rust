//! The programs this installer carries, packed (`build.rs`). They are unpacked straight into the file they go to: the largest
//! has 70 MB, which nobody needs in memory.
use sha2::{Digest, Sha256};
use std::{fs, io::{self, Read, Write}, path::Path};

pub(crate) struct Packed { pub(crate) xz: &'static [u8], pub(crate) sha: &'static str }

include!(concat!(env!("OUT_DIR"), "/payload.rs")); // PAYLOAD: the exes listed in payload.txt

pub(crate) fn find(name: &str) -> Option<&'static Packed> { PAYLOAD.iter().find(|(n, _)| *n == name).map(|(_, p)| p) }

/// Unpacks one of them. A file that did not come out whole is an error, and is not left there.
pub(crate) fn unpack(name: &str, to: &Path) -> Result<(), String> {
    let p = find(name).ok_or_else(|| format!("{name}: not in this installer"))?;
    write(p, to).map_err(|e| { let _ = fs::remove_file(to); format!("{name}: {e}") })
}

fn write(p: &Packed, to: &Path) -> io::Result<()> {
    let (mut from, mut file, mut sum) = (lzma_rust2::XzReader::new(p.xz, false), fs::File::create(to)?, Sha256::new());
    let mut part = vec![0u8; 1 << 20];
    loop {
        let n = from.read(&mut part)?;
        if n == 0 { break; }
        sum.update(&part[..n]);
        file.write_all(&part[..n])?;
    }
    let sha: String = sum.finalize().iter().map(|b| format!("{b:02x}")).collect();
    if sha != p.sha { return Err(io::Error::new(io::ErrorKind::InvalidData, "SHA-256")); }
    Ok(())
}
