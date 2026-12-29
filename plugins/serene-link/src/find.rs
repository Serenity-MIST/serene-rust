//! The phone looks for its computer in the home network: "SERENE1 <print>" to everybody, and only the computer that is meant answers.
//! That proves nothing and need not: what counts is the certificate, once they are connected.
use std::{io, net::UdpSocket, sync::Arc};
use crate::{FIND_PORT, PORT, store::Store};

const WORD: &str = "SERENE1 ";

fn answer(asked: &[u8], print: &str) -> Option<String> {
    (std::str::from_utf8(asked).ok()?.strip_prefix(WORD)?.trim() == &print[..32]).then(|| format!("{WORD}{} {PORT}", &print[..32]))
}

pub fn listen(store: Arc<Store>) -> io::Result<()> {
    let s = UdpSocket::bind(("0.0.0.0", FIND_PORT))?;
    std::thread::spawn(move || {
        let mut b = [0u8; 256];
        loop {
            match s.recv_from(&mut b) {
                Ok((n, from)) => if let Some(a) = answer(&b[..n], &store.print) { let _ = s.send_to(a.as_bytes(), from); },
                Err(_) => std::thread::sleep(std::time::Duration::from_secs(1)), // a sender that is gone counts as an error on Windows
            }
        }
    });
    Ok(())
}

#[cfg(test)]
#[test]
fn only_the_computer_that_is_meant_answers() {
    let print = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
    assert_eq!(answer(b"SERENE1 0123456789abcdef0123456789abcdef", print).as_deref(), Some("SERENE1 0123456789abcdef0123456789abcdef 47810"));
    assert!(answer(b"SERENE1 ffff456789abcdef0123456789abcdef", print).is_none() && answer(b"\xff", print).is_none() && answer(b"SERENE1", print).is_none());
}
