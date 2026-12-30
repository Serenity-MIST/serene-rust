//! What is kept on the disk: this computer's certificate with its key, and the phone it is paired with.
use serde_json::{Value, json};
use std::{fs, io, path::{Path, PathBuf}, sync::Mutex};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Paired { pub name: String, pub print: String, pub address: Option<String> }

pub struct Store { dir: PathBuf, paired: Mutex<Option<Paired>>, pub cert: Vec<u8>, pub key: Vec<u8>, pub print: String, pub password: String }

/// SHA-256 of a certificate, in hex: what one side knows the other by.
pub fn print_of(cert: &[u8]) -> String {
    use sha2::Digest;
    sha2::Sha256::digest(cert).iter().map(|b| format!("{b:02x}")).collect()
}

/// `n` bytes nobody can guess, in hex.
pub fn secret(n: usize) -> String {
    let mut b = vec![0u8; n];
    crate::tls::provider().secure_random.fill(&mut b).expect("random numbers");
    b.iter().map(|b| format!("{b:02x}")).collect()
}

fn write(path: &Path, data: &[u8]) -> io::Result<()> {
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, data)?;
    #[cfg(unix)]
    fs::set_permissions(&tmp, std::os::unix::fs::PermissionsExt::from_mode(0o600))?;
    fs::rename(tmp, path)
}

impl Store {
    pub fn open(dir: &Path) -> io::Result<Self> {
        fs::create_dir_all(dir)?;
        let read = |n: &str| fs::read(dir.join(n)).ok().filter(|b| !b.is_empty());
        let (cert, key) = match (read("cert.der"), read("key.der")) {
            (Some(c), Some(k)) => (c, k),
            _ => {
                let made = rcgen::generate_simple_self_signed(vec!["serene".to_string()]).map_err(io::Error::other)?;
                let (c, k) = (made.cert.der().to_vec(), made.signing_key.serialize_der());
                write(&dir.join("key.der"), &k)?;
                write(&dir.join("cert.der"), &c)?;
                (c, k)
            }
        };
        let password = match read("local.txt").and_then(|b| String::from_utf8(b).ok()) {
            Some(p) => p,
            None => { let p = secret(24); write(&dir.join("local.txt"), p.as_bytes())?; p }
        };
        let paired = read("phone.json").and_then(|b| serde_json::from_slice::<Value>(&b).ok()).and_then(|v| Some(Paired {
            name: v["name"].as_str()?.into(), print: v["print"].as_str()?.into(), address: v["address"].as_str().map(Into::into),
        }));
        Ok(Self { dir: dir.into(), paired: Mutex::new(paired), print: print_of(&cert), cert, key, password })
    }

    /// A text kept beside the rest, which goes with the phone.
    pub fn read(&self, name: &str) -> Option<String> { fs::read_to_string(self.dir.join(name)).ok() }
    pub fn write(&self, name: &str, data: &[u8]) -> io::Result<()> { write(&self.dir.join(name), data) }

    pub fn paired(&self) -> Option<Paired> { self.paired.lock().unwrap().clone() }

    /// Remembers the phone, or forgets it.
    pub fn pair(&self, phone: Option<Paired>) -> io::Result<()> {
        let mut now = self.paired.lock().unwrap();
        if *now == phone { return Ok(()); }
        let file = self.dir.join("phone.json");
        if phone.as_ref().map(|p| &p.print) != now.as_ref().map(|p| &p.print) { let _ = fs::remove_file(self.dir.join(crate::index::FILE)); }
        if phone.is_none() { *now = None; } // also when the file cannot be removed right now
        match &phone {
            Some(p) => write(&file, json!({ "name": p.name, "print": p.print, "address": p.address }).to_string().as_bytes())?,
            None => if let Err(e) = fs::remove_file(file) && e.kind() != io::ErrorKind::NotFound { return Err(e) },
        }
        *now = phone;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_same_certificate_and_phone_are_there_again() {
        let dir = std::env::temp_dir().join(format!("serene-link-store-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let a = Store::open(&dir).unwrap();
        assert!(a.paired().is_none() && a.print.len() == 64 && a.password.len() == 48);
        let phone = Paired { name: "Pixel".into(), print: "ab".into(), address: Some("10.0.0.2".into()) };
        a.pair(Some(phone.clone())).unwrap();
        let b = Store::open(&dir).unwrap();
        assert_eq!((b.paired(), &b.print, &b.password), (Some(phone), &a.print, &a.password));
        b.pair(None).unwrap();
        assert!(Store::open(&dir).unwrap().paired().is_none());
        fs::remove_dir_all(&dir).unwrap();
    }
}
