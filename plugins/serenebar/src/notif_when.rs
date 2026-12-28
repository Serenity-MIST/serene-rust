//! When a notification came, as the list under the calendar shows it: the time today, "Yesterday" and the time, else the date and the time.
use windows_sys::Win32::{
    Foundation::{FILETIME, SYSTEMTIME},
    Globalization::GetDateFormatEx,
    System::{SystemInformation::GetSystemTimeAsFileTime, Time::{FileTimeToSystemTime, SystemTimeToTzSpecificLocalTime}},
};

const DAY: i64 = 864_000_000_000; // 100 ns

#[derive(Debug, PartialEq, Clone, Copy)]
enum Age { Today, Yesterday, Older }

/// By local calendar days, not by 24 hours: 23:50 is "yesterday" at 00:10.
fn age(then_local: i64, now_local: i64) -> Age {
    match now_local.div_euclid(DAY) - then_local.div_euclid(DAY) {
        i64::MIN..=0 => Age::Today,
        1 => Age::Yesterday,
        _ => Age::Older,
    }
}

fn local(at: i64) -> Option<SYSTEMTIME> {
    let ft = FILETIME { dwLowDateTime: at as u32, dwHighDateTime: (at >> 32) as u32 };
    unsafe {
        let (mut utc, mut loc) = (std::mem::zeroed::<SYSTEMTIME>(), std::mem::zeroed::<SYSTEMTIME>());
        (FileTimeToSystemTime(&ft, &mut utc) != 0 && SystemTimeToTzSpecificLocalTime(std::ptr::null(), &utc, &mut loc) != 0).then_some(loc)
    }
}

/// A day number that only has to grow by one from day to day.
fn ticks(t: &SYSTEMTIME) -> i64 {
    let (y, m, d) = (t.wYear as i64, t.wMonth as i64, t.wDay as i64);
    let y = if m <= 2 { y - 1 } else { y };
    let doy = (153 * (m + if m > 2 { -3 } else { 9 }) + 2) / 5 + d - 1;
    (365 * y + y / 4 - y / 100 + y / 400 + doy) * DAY
}

fn now() -> i64 {
    let mut ft = FILETIME { dwLowDateTime: 0, dwHighDateTime: 0 };
    unsafe { GetSystemTimeAsFileTime(&mut ft) };
    (ft.dwHighDateTime as i64) << 32 | ft.dwLowDateTime as i64
}

fn short_date(t: &SYSTEMTIME) -> String {
    let format: Vec<u16> = "d MMM\0".encode_utf16().collect();
    let mut b = [0u16; 40];
    let n = unsafe { GetDateFormatEx(std::ptr::null(), 0, t, format.as_ptr(), b.as_mut_ptr(), b.len() as i32, std::ptr::null()) };
    String::from_utf16_lossy(&b[..(n - 1).max(0) as usize])
}

/// `at`: 100 ns since 1601, UTC (WinRT's `UniversalTime`); 0 = not known, no text.
pub(crate) fn label(at: i64) -> String {
    if at <= 0 { return String::new(); }
    let (Some(then), Some(today)) = (local(at), local(now())) else { return String::new() };
    let time = crate::clock::short_time(&then);
    match age(ticks(&then), ticks(&today)) {
        Age::Today => time,
        Age::Yesterday => format!("{} {time}", t!("Вчера", "Yesterday", ar: "أمس", ja: "昨日", pt: "Ontem", zh: "昨天", es: "Ayer", de: "Gestern", fr: "Hier", tr: "Dün", tw: "昨天", ko: "어제", uk: "Вчора", cs: "Včera", pl: "Wczoraj")),
        Age::Older => format!("{} {time}", short_date(&then)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn day(y: u16, m: u16, d: u16) -> i64 {
        ticks(&SYSTEMTIME { wYear: y, wMonth: m, wDayOfWeek: 0, wDay: d, wHour: 0, wMinute: 0, wSecond: 0, wMilliseconds: 0 })
    }
    #[test]
    fn ages_go_by_calendar_days() {
        assert_eq!(age(day(2026, 12, 28), day(2026, 12, 28)), Age::Today);
        assert_eq!(age(day(2026, 12, 31), day(2027, 1, 1)), Age::Yesterday);
        assert_eq!(age(day(2028, 2, 28), day(2028, 3, 1)), Age::Older, "a leap day lies between them");
        assert_eq!(age(day(2027, 2, 28), day(2027, 3, 1)), Age::Yesterday);
        assert_eq!(age(day(2026, 12, 29), day(2026, 12, 28)), Age::Today, "a clock set back shows no date");
    }
    #[test]
    fn an_unknown_time_says_nothing() {
        assert_eq!(label(0), "");
    }
}
