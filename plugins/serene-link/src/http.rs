//! As much HTTP/1.1 as two programs of ours and Serene Files' WebDAV need: a head, a body with its length, connections that stay.
use std::io::{self, Read, Write};

/// Longer than any head of ours.
const HEAD: usize = 32 << 10;

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Head { pub first: String, pub fields: Vec<(String, String)> }

impl Head {
    pub fn get(&self, name: &str) -> Option<&str> { self.fields.iter().find(|f| f.0.eq_ignore_ascii_case(name)).map(|f| f.1.as_str()) }
    pub fn set(&mut self, name: &str, value: impl ToString) {
        self.fields.retain(|f| !f.0.eq_ignore_ascii_case(name));
        self.fields.push((name.into(), value.to_string()));
    }
    pub fn drop(&mut self, name: &str) { self.fields.retain(|f| !f.0.eq_ignore_ascii_case(name)); }
    /// None: there is none, or it is no number.
    pub fn length(&self) -> Option<u64> { self.get("Content-Length")?.trim().parse().ok() }
    pub fn method(&self) -> &str { self.first.split(' ').next().unwrap_or_default() }
    pub fn target(&self) -> &str { self.first.split(' ').nth(1).unwrap_or_default() }
    pub fn path(&self) -> &str { self.target().split('?').next().unwrap_or_default() }
    /// A value of the query, decoded.
    pub fn query(&self, name: &str) -> Option<String> {
        self.target().split_once('?')?.1.split('&').filter_map(|p| p.split_once('=')).find(|p| p.0 == name).map(|p| decode(&p.1.replace('+', " ")))
    }
    pub fn status(&self) -> u16 { self.first.split(' ').nth(1).and_then(|s| s.parse().ok()).unwrap_or(0) }
    pub fn write(&self, to: &mut impl Write) -> io::Result<()> {
        let mut out = format!("{}\r\n", self.first);
        for (n, v) in &self.fields { out += &format!("{n}: {v}\r\n"); }
        out += "\r\n";
        to.write_all(out.as_bytes())
    }
}

fn hex(b: u8) -> Option<u8> { (b as char).to_digit(16).map(|d| d as u8) }

pub fn decode(s: &str) -> String {
    let (b, mut out, mut i) = (s.as_bytes(), vec![], 0);
    while i < b.len() {
        match (b[i], b.get(i + 1).copied().and_then(hex), b.get(i + 2).copied().and_then(hex)) {
            (b'%', Some(h), Some(l)) => { out.push(h << 4 | l); i += 3; }
            (c, ..) => { out.push(c); i += 1; }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

pub fn encode(s: &str) -> String {
    s.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-._~/".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}

/// Reads from it and keeps what came too early (the body after a head).
pub struct Reader<S> { pub from: S, kept: Vec<u8>, at: usize }

impl<S: Read> Reader<S> {
    pub fn new(from: S) -> Self { Self { from, kept: vec![], at: 0 } }

    /// The next head; None when the other side is done.
    pub fn head(&mut self) -> io::Result<Option<Head>> {
        let bad = |t: &str| io::Error::new(io::ErrorKind::InvalidData, t.to_string());
        loop {
            if let Some(end) = self.kept[self.at..].windows(4).position(|w| w == b"\r\n\r\n") {
                let text = String::from_utf8(self.kept[self.at..self.at + end].to_vec()).map_err(|_| bad("a head that is no text"))?;
                self.at += end + 4;
                let mut lines = text.split("\r\n");
                let first = lines.next().unwrap_or_default().to_string();
                let fields = lines.map(|l| l.split_once(':').map(|(n, v)| (n.trim().to_string(), v.trim().to_string())).ok_or_else(|| bad("a line without a name"))).collect::<Result<_, _>>()?;
                return Ok(Some(Head { first, fields }));
            }
            if self.kept.len() - self.at > HEAD { return Err(bad("the head has no end")); }
            if self.more()? == 0 { return if self.at == self.kept.len() { Ok(None) } else { Err(io::ErrorKind::UnexpectedEof.into()) }; }
        }
    }

    fn more(&mut self) -> io::Result<usize> {
        self.kept.drain(..self.at);
        self.at = 0;
        let mut b = [0u8; 8192];
        let n = self.from.read(&mut b)?;
        self.kept.extend_from_slice(&b[..n]);
        Ok(n)
    }

    /// The next line, for the streams of the touchpad and the news; None at the end.
    pub fn line(&mut self) -> io::Result<Option<String>> {
        loop {
            if let Some(end) = self.kept[self.at..].iter().position(|&b| b == b'\n') {
                let l = String::from_utf8_lossy(&self.kept[self.at..self.at + end]).trim_end().to_string();
                self.at += end + 1;
                return Ok(Some(l));
            }
            if self.kept.len() - self.at > 1 << 20 { return Err(io::ErrorKind::InvalidData.into()); }
            if self.more()? == 0 { return Ok(None); }
        }
    }

    pub fn all(&mut self, length: u64, most: u64) -> io::Result<Vec<u8>> {
        if length > most { return Err(io::Error::new(io::ErrorKind::InvalidData, "too long")); }
        let mut b = vec![0; length as usize];
        self.read_exact(&mut b)?;
        Ok(b)
    }
}

impl<S: Read> Read for Reader<S> {
    fn read(&mut self, b: &mut [u8]) -> io::Result<usize> {
        if self.at < self.kept.len() {
            let n = b.len().min(self.kept.len() - self.at);
            b[..n].copy_from_slice(&self.kept[self.at..self.at + n]);
            self.at += n;
            return Ok(n);
        }
        self.from.read(b)
    }
}

pub fn reply(to: &mut impl Write, status: u16, kind: &str, body: &[u8]) -> io::Result<()> {
    let word = match status { 200 => "OK", 201 => "Created", 204 => "No Content", 206 => "Partial Content", 400 => "Bad Request", 401 => "Unauthorized", 403 => "Forbidden", 404 => "Not Found", 409 => "Conflict", 416 => "Range Not Satisfiable", 503 => "Service Unavailable", _ => "Error" };
    let mut h = Head { first: format!("HTTP/1.1 {status} {word}"), fields: vec![] };
    if !kind.is_empty() { h.set("Content-Type", kind); }
    h.set("Content-Length", body.len());
    h.write(to)?;
    to.write_all(body)?;
    to.flush()
}

/// `bytes=5-` or `bytes=5-9` of a file with `size` bytes: from where and how much.
pub fn range(text: &str, size: u64) -> Option<(u64, u64)> {
    let (from, to) = text.trim().strip_prefix("bytes=")?.split_once('-')?;
    let from: u64 = from.parse().ok()?;
    let to = if to.is_empty() { size.checked_sub(1)? } else { to.parse::<u64>().ok()?.min(size.checked_sub(1)?) };
    (from <= to).then(|| (from, to - from + 1))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn heads_bodies_and_lines_come_one_after_the_other() {
        let mut r = Reader::new(&b"PUT /a%20b?to=x%26y+z HTTP/1.1\r\nContent-length: 3\r\n\r\nabcGET / HTTP/1.1\r\n\r\nm 1 2\nd l\n"[..]);
        let h = r.head().unwrap().unwrap();
        assert_eq!((h.method(), decode(h.path()).as_str(), h.query("to").as_deref(), h.length()), ("PUT", "/a b", Some("x&y z"), Some(3)));
        assert_eq!(r.all(3, 9).unwrap(), b"abc");
        assert_eq!(r.head().unwrap().unwrap().method(), "GET");
        assert_eq!((r.line().unwrap().as_deref(), r.line().unwrap().as_deref(), r.line().unwrap()), (Some("m 1 2"), Some("d l"), None));
        assert!(Reader::new(&b"GET / HT"[..]).head().is_err() && Reader::new(&b""[..]).head().unwrap().is_none());
        assert!(Reader::new(&vec![b'a'; HEAD * 2][..]).head().is_err());
    }

    #[test]
    fn ranges_stay_inside_the_file() {
        assert_eq!(range("bytes=0-", 10), Some((0, 10)));
        assert_eq!(range("bytes=4-5", 10), Some((4, 2)));
        assert_eq!(range("bytes=4-99", 10), Some((4, 6)));
        assert!(range("bytes=10-", 10).is_none() && range("bytes=0-", 0).is_none() && range("x", 5).is_none());
        assert_eq!(decode(&encode("ä b/ü%.txt")), "ä b/ü%.txt");
    }
}
