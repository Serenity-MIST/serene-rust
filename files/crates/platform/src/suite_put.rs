// SPDX-License-Identifier: AGPL-3.0-only

//! A file for the phone, sent by Serene Link itself: it reads the file on this computer, so that nothing goes through two programs,
//! and says how far it is (`plugins/serene-link/src/upload.rs` in the shell's repository).

use std::io::{BufRead as _, ErrorKind, Read as _, Write as _};
use std::net::{SocketAddr, TcpStream};
use std::time::Duration;

/// How a file is getting on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// So many bytes of it are on the phone.
    There(u64),
    /// The phone went; the rest goes when it is back.
    Waiting,
    /// Nothing new: asked now and then whether to go on.
    Still,
}

/// Asks the Serene Link at `at` to send the file `from` to `to`, a path on the phone. `go_on` is told each step; `false` from it stops
/// the copy, and what the phone has of it goes away. The phone's HTTP status, `None` when it was stopped. Background thread.
pub fn send(at: SocketAddr, password: &str, from: &str, to: &str, go_on: &mut dyn FnMut(Step) -> bool) -> std::io::Result<Option<u16>> {
    let body = serde_json::json!({ "from": from, "to": to }).to_string();
    let mut tcp = TcpStream::connect_timeout(&at, Duration::from_secs(2))?;
    tcp.set_nodelay(true)?;
    tcp.set_read_timeout(Some(Duration::from_millis(200)))?;
    let sign_in = base64(format!("serene:{}", password.trim()).as_bytes());
    write!(tcp, "POST /_serene/put HTTP/1.1\r\nAuthorization: Basic {sign_in}\r\nContent-Length: {}\r\n\r\n{body}", body.len())?;
    let (mut answers, mut line, mut head) = (std::io::BufReader::new(tcp), Vec::new(), true);
    loop {
        match answers.by_ref().take(4096).read_until(b'\n', &mut line) {
            Ok(0) => return Err(ErrorKind::UnexpectedEof.into()),
            Ok(_) if line.last() != Some(&b'\n') => continue,
            Ok(_) => {}
            // What came of a line stays in `line`.
            Err(e) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => {
                if !go_on(Step::Still) {
                    return Ok(None);
                }
                continue;
            }
            Err(e) => return Err(e),
        }
        let text = String::from_utf8_lossy(&line).trim_end().to_owned();
        line.clear();
        if head {
            if let Some(status) = text.strip_prefix("HTTP/1.1 ")
                && !status.starts_with("200")
            {
                return Err(std::io::Error::other(format!("Serene Link: {status}")));
            }
            head = !text.is_empty();
            continue;
        }
        if let Some(status) = text.strip_prefix('=') {
            return Ok(Some(status.parse().unwrap_or(500)));
        }
        let step = text.parse().map_or(Step::Waiting, Step::There);
        if !go_on(step) {
            return Ok(None);
        }
        // Serene Link sends no more than it gets a word for: a paused copy pauses there too.
        answers.get_mut().write_all(b".")?;
    }
}

pub(crate) fn base64(bytes: &[u8]) -> String {
    const A: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let digit = |n: u32, i: usize| char::from(A[(n >> (18 - 6 * i) & 63) as usize]);
    let mut out = String::new();
    for c in bytes.chunks(3) {
        let n = u32::from(c[0]) << 16 | u32::from(*c.get(1).unwrap_or(&0)) << 8 | u32::from(*c.get(2).unwrap_or(&0));
        out.extend((0..4).map(|i| if i <= c.len() { digit(n, i) } else { '=' }));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A Serene Link that says `lines`, slowly, and gives back what it was asked and how many words it got.
    fn link(lines: &'static [&'static str]) -> (SocketAddr, std::thread::JoinHandle<(String, usize)>) {
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let at = l.local_addr().unwrap();
        let run = std::thread::spawn(move || {
            let mut r = std::io::BufReader::new(l.accept().unwrap().0);
            let (mut asked, mut length) = (String::new(), 0);
            loop {
                let mut line = String::new();
                r.read_line(&mut line).unwrap();
                if let Some(n) = line.strip_prefix("Content-Length: ") {
                    length = n.trim().parse().unwrap();
                }
                asked += &line;
                if line == "\r\n" {
                    break;
                }
            }
            let mut body = vec![0; length];
            r.read_exact(&mut body).unwrap();
            asked += std::str::from_utf8(&body).unwrap();
            r.get_mut().write_all(b"HTTP/1.1 200 OK\r\nConnection: close\r\n\r\n").unwrap();
            let mut words = 0;
            for line in lines {
                // In two halves with a rest between them, longer than one read waits.
                let (a, b) = line.split_at(1);
                r.get_mut().write_all(a.as_bytes()).unwrap();
                std::thread::sleep(Duration::from_millis(250));
                r.get_mut().write_all(format!("{b}\n").as_bytes()).unwrap();
                if !line.starts_with('=') {
                    match r.read(&mut [0; 1]) {
                        Ok(1) => words += 1,
                        _ => break,
                    }
                }
            }
            (asked, words)
        });
        (at, run)
    }

    #[test]
    fn a_copy_says_how_far_it_is_and_how_it_ended() {
        let (at, run) = link(&["5", "wait", "12", "=201"]);
        let mut steps = Vec::new();
        let end = send(at, "abc\n", r"C:\ü b.txt", "/Download/ü b.txt", &mut |s| {
            if s != Step::Still {
                steps.push(s);
            }
            true
        });
        assert_eq!(end.unwrap(), Some(201));
        assert_eq!(steps, [Step::There(5), Step::Waiting, Step::There(12)]);
        let (asked, words) = run.join().unwrap();
        assert!(asked.starts_with("POST /_serene/put HTTP/1.1\r\nAuthorization: Basic c2VyZW5lOmFiYw==\r\n"), "{asked}");
        assert!(asked.ends_with(r#"{"from":"C:\\ü b.txt","to":"/Download/ü b.txt"}"#), "{asked}");
        assert_eq!(words, 3);
    }

    #[test]
    fn a_stopped_copy_lets_the_connection_go() {
        let (at, run) = link(&["5", "9", "=201"]);
        let end = send(at, "abc", "a", "/a", &mut |s| s != Step::There(5));
        assert_eq!(end.unwrap(), None);
        assert_eq!(run.join().unwrap().1, 0);
    }
}
