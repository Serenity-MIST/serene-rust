//! The icon a program gave its window while it runs, where it is another picture than the one in its exe: a music player that
//! wears its theme. Windows' own taskbar shows that one. The exe's stays for all the others: it comes at the exact size,
//! while a window's is 32 px or, often, 16.
use super::*;

const SIDE: i32 = 24;
type Look = [u32; (SIDE * SIDE) as usize];

thread_local! {
    /// By window: the handle it gave last, and our copy of it (null: the same picture as the exe's).
    static OWN: RefCell<HashMap<usize, (usize, HICON)>> = RefCell::new(HashMap::new());
    /// Copies no longer in use. A button may be painted once more with one: the last few stay.
    static OLD: RefCell<std::collections::VecDeque<HICON>> = const { RefCell::new(std::collections::VecDeque::new()) };
    /// Windows seen a moment ago, and for how many seconds.
    static YOUNG: RefCell<Vec<(usize, u32)>> = const { RefCell::new(Vec::new()) };
}

/// Whether these are two pictures, and not one at two sizes: how far their pixels are apart on average.
fn differs(a: &Look, b: &Look) -> bool {
    let part = |v: u32, s: u32| (v >> s & 0xFF) as i64;
    let sum: i64 = a.iter().zip(b).map(|(&a, &b)| [0, 8, 16].iter().map(|&s| (part(a, s) - part(b, s)).abs()).sum::<i64>()).sum();
    sum / (i64::from(SIDE * SIDE) * 3) >= 14
}

/// The icon on middle grey, so that see-through parts count the same in both.
unsafe fn look_of(icon: HICON) -> Option<Look> {
    let screen = GetDC(null_mut());
    let dc = CreateCompatibleDC(screen);
    let (bmp, bits) = crate::art::dib(screen, SIDE, SIDE);
    ReleaseDC(null_mut(), screen);
    let mut out = None;
    if !bmp.is_null() && !bits.is_null() {
        let was = SelectObject(dc, bmp as _);
        let all = std::slice::from_raw_parts_mut(bits, (SIDE * SIDE) as usize);
        all.fill(0x0080_8080);
        if DrawIconEx(dc, 0, 0, icon, SIDE, SIDE, 0, null_mut(), DI_NORMAL) != 0 {
            GdiFlush();
            out = (&*all).try_into().ok();
        }
        SelectObject(dc, was);
        DeleteObject(bmp as _);
    }
    DeleteDC(dc);
    out
}

fn retire(icon: HICON) {
    if icon.is_null() { return; }
    let gone = OLD.with_borrow_mut(|old| { old.push_back(icon); if old.len() > 24 { old.pop_front() } else { None } });
    if let Some(icon) = gone { unsafe { DestroyIcon(icon) }; }
}

/// The window's own picture when it is not that of `exe`. Asks the window, so not while painting.
pub(super) unsafe fn of(w: HWND, exe: HICON) -> Option<HICON> {
    let given = crate::paint::window_icon(w);
    if let Some((was, copy)) = OWN.with_borrow(|m| m.get(&(w as usize)).copied()) {
        if was == given as usize { return (!copy.is_null()).then_some(copy); }
    }
    let other = !given.is_null() && !exe.is_null()
        && look_of(given).zip(look_of(exe)).is_some_and(|(a, b)| differs(&a, &b));
    // a copy: the program destroys its icon when it takes another
    let copy = if other { CopyIcon(given) } else { null_mut() };
    let stale = OWN.with_borrow_mut(|m| {
        let mut stale: Vec<HICON> = if m.len() > 256 { m.drain().map(|(_, v)| v.1).collect() } else { Vec::new() };
        match m.insert(w as usize, (given as usize, copy)) {
            Some(v) => stale.push(v.1),
            None => YOUNG.with_borrow_mut(|y| if y.len() < 64 { y.push((w as usize, 0)) }),
        }
        stale
    });
    stale.into_iter().for_each(retire);
    (!copy.is_null()).then_some(copy)
}

/// What a button shows: the picture one of its windows wears, or else `usual`.
pub(crate) fn or(wins: &[HWND], usual: HICON) -> HICON {
    OWN.with_borrow(|m| wins.iter().find_map(|&w| m.get(&(w as usize)).map(|v| v.1).filter(|i| !i.is_null()))).unwrap_or(usual)
}

/// The window says that its title or icon is another now. True when it had one of its own or may have taken one.
pub(crate) unsafe fn changed(w: HWND) -> bool {
    let given = crate::paint::window_icon(w) as usize;
    OWN.with_borrow(|m| m.get(&(w as usize)).is_some_and(|v| v.0 != given))
}

/// A new window is asked again after 1, 2, 4 and 8 seconds.
fn due(age: u32) -> bool { age.is_power_of_two() }
const GROWN: u32 = 8;

/// Once a second: a program busy with its start may not have answered when its window was new, and says nothing later.
/// The windows whose picture is another now.
pub(crate) unsafe fn settle() -> Vec<HWND> {
    let ask: Vec<usize> = YOUNG.with_borrow_mut(|y| {
        y.iter_mut().for_each(|e| e.1 += 1);
        let ask = y.iter().filter(|e| due(e.1)).map(|e| e.0).collect();
        y.retain(|e| e.1 < GROWN);
        ask
    });
    // one that still does not answer keeps what it has
    let answers = |w: HWND| SendMessageTimeoutW(w, WM_NULL, 0, 0, SMTO_ABORTIFHUNG | SMTO_ERRORONEXIT, 40, null_mut()) != 0;
    ask.into_iter().map(|w| w as HWND).filter(|&w| IsWindow(w) != 0 && answers(w) && changed(w)).collect()
}

#[cfg(test)]
#[test]
fn a_new_window_is_asked_four_times_and_then_left_alone() {
    assert_eq!((1..=GROWN).filter(|&a| due(a)).collect::<Vec<_>>(), [1, 2, 4, 8]);
}

#[cfg(test)]
#[test]
fn another_picture_is_told_from_the_same_one_at_another_size() {
    let disc = |r: i32, color: u32| -> Look {
        std::array::from_fn(|i| { let (x, y) = (i as i32 % SIDE - 12, i as i32 / SIDE - 12); if x * x + y * y < r * r { color } else { 0x0080_8080 } })
    };
    assert!(!differs(&disc(10, 0x00FF_5030), &disc(10, 0x00FF_5030)));
    assert!(!differs(&disc(10, 0x00FF_5030), &disc(11, 0x00FA_5535)), "smoothed a little differently");
    assert!(differs(&disc(10, 0x00FF_5030), &disc(10, 0x0010_40FF)), "the same shape in another colour");
    assert!(differs(&disc(10, 0x00FF_5030), &disc(4, 0x0000_0000)));
}
