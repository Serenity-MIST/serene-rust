//! The phone as a touchpad and keyboard, one line for each move.
use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;

#[derive(Debug, PartialEq)]
pub enum Move { By(i32, i32), Wheel(i32), Button(bool, bool), Text(String), Key(u16) }

pub fn read(line: &str) -> Option<Move> {
    let (what, rest) = line.split_once(' ')?;
    let mut n = rest.split(' ').map(|n| n.parse::<f32>().ok().filter(|n| n.is_finite()).map(|n| n.clamp(-4000.0, 4000.0).round() as i32));
    Some(match what {
        "m" => Move::By(n.next()??, n.next()??),
        "w" => Move::Wheel(n.next()??),
        "d" | "u" => Move::Button(rest == "r", what == "d"),
        "t" => Move::Text(rest.chars().filter(|c| !c.is_control()).take(500).collect()),
        "k" => Move::Key(match rest { "back" => VK_BACK, "enter" => VK_RETURN, "tab" => VK_TAB, "esc" => VK_ESCAPE, "left" => VK_LEFT, "right" => VK_RIGHT, "up" => VK_UP, "down" => VK_DOWN, "win" => VK_LWIN, "f5" => VK_F5, _ => return None }),
        _ => return None,
    })
}

fn mouse(dx: i32, dy: i32, data: i32, flags: u32) -> INPUT { INPUT { r#type: INPUT_MOUSE, Anonymous: INPUT_0 { mi: MOUSEINPUT { dx, dy, mouseData: data as u32, dwFlags: flags, time: 0, dwExtraInfo: 0 } } } }
fn key(vk: u16, scan: u16, flags: u32) -> INPUT { INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: vk, wScan: scan, dwFlags: flags, time: 0, dwExtraInfo: 0 } } } }

fn send(all: &[INPUT]) { unsafe { SendInput(all.len() as u32, all.as_ptr(), size_of::<INPUT>() as i32) }; }

pub fn press(vk: u16) { send(&[key(vk, 0, 0), key(vk, 0, KEYEVENTF_KEYUP)]); }

pub fn play(m: Move) {
    match m {
        Move::By(x, y) => send(&[mouse(x, y, 0, MOUSEEVENTF_MOVE)]),
        Move::Wheel(n) => send(&[mouse(0, 0, n, MOUSEEVENTF_WHEEL)]),
        Move::Button(right, down) => send(&[mouse(0, 0, 0, match (right, down) { (false, true) => MOUSEEVENTF_LEFTDOWN, (false, false) => MOUSEEVENTF_LEFTUP, (true, true) => MOUSEEVENTF_RIGHTDOWN, (true, false) => MOUSEEVENTF_RIGHTUP })]),
        Move::Text(t) => for u in t.encode_utf16() { send(&[key(0, u, KEYEVENTF_UNICODE), key(0, u, KEYEVENTF_UNICODE | KEYEVENTF_KEYUP)]); },
        Move::Key(vk) => press(vk),
    }
}

#[cfg(test)]
#[test]
fn lines_become_moves() {
    assert_eq!(read("m 3.6 -2"), Some(Move::By(4, -2)));
    assert_eq!(read("d r"), Some(Move::Button(true, true)));
    assert_eq!(read("u l"), Some(Move::Button(false, false)));
    assert_eq!(read("t a b"), Some(Move::Text("a b".into())));
    assert_eq!(read("k enter"), Some(Move::Key(VK_RETURN)));
    for bad in ["m 1", "m NaN 2", "x 1", "k delete-all", ""] { assert_eq!(read(bad), None, "{bad}"); }
}
