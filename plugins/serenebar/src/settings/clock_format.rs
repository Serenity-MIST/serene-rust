//! The clock as it was set in Serene Settings (bar-clock.txt).
use super::*;

#[derive(Clone, Copy, Default, PartialEq)]
struct Format {
    hour: u8,
    date: u8,
    seconds: bool,
    weekday: bool,
    inline: bool,
    date_first: bool,
    week: bool,
}

const FILE: &str = "bar-clock.txt";

thread_local! {
    static CURRENT: Cell<Format> = Cell::new(load());
}

fn path() -> Option<PathBuf> {
    std::env::var_os("APPDATA").map(|p| PathBuf::from(p).join(FILE))
}

fn load() -> Format {
    let raw = path().and_then(|p| std::fs::read(p).ok()).unwrap_or_default();
    match raw.as_slice() {
        [1, hour @ (0 | 12 | 24), date @ 0..=3, flags @ 0..=31] => Format {
            hour: *hour, date: *date, seconds: flags & 1 != 0, weekday: flags & 2 != 0,
            inline: flags & 4 != 0, date_first: flags & 8 != 0, week: flags & 16 != 0,
        },
        _ => Format::default(),
    }
}

fn save(f: Format) {
    let flags = f.seconds as u8 | (f.weekday as u8) << 1 | (f.inline as u8) << 2 | (f.date_first as u8) << 3 | (f.week as u8) << 4;
    let path = path();
    if path.is_none_or(|p| serene_common::files::save(p, [1, f.hour, f.date, flags]).is_err()) {
        unsafe { MessageBoxW(null_mut(), wide(t!("Не удалось сохранить", "Could not save", ar: "تعذّر الحفظ", tw: "無法儲存", zh: "无法保存", ja: "保存できません", ko: "저장 실패", de: "Speichern fehlgeschlagen", fr: "Échec de l’enregistrement", es: "Error al guardar", pt: "Falha ao salvar", cs: "Nelze uložit", tr: "Kaydedilemedi", uk: "Не вдалося зберегти", pl: "Nie udało się zapisać")).as_ptr(), wide(label()).as_ptr(), MB_ICONERROR); }
        return;
    }
    CURRENT.set(f);
    unsafe { relook(false); second::invalidate(); }
}

pub(crate) fn reload() -> bool {
    let next = load();
    CURRENT.replace(next) != next
}

fn localized(t: &SYSTEMTIME, pattern: &str, date: bool) -> String {
    let mut buf = [0u16; 80];
    let pattern = wide(pattern);
    let n = unsafe {
        let format = if date { GetDateFormatW } else { GetTimeFormatW };
        format(0x0400, 0, t, pattern.as_ptr(), buf.as_mut_ptr(), buf.len() as i32)
    };
    String::from_utf16_lossy(&buf[..n.saturating_sub(1).max(0) as usize])
}

/// "W52", short enough for the bar, as the user's language writes it.
pub(crate) fn week_label(n: i32) -> String {
    tf!("нед. {n}", "W{n}", ar: "W{n}", tw: "第{n}週", zh: "第{n}周", ja: "第{n}週", ko: "{n}주차", de: "KW {n}", fr: "S{n}", es: "sem. {n}", pt: "sem. {n}", cs: "{n}. týden", tr: "{n}. hafta", uk: "тиж. {n}", pl: "tydz. {n}")
}

fn week_of(t: &SYSTEMTIME) -> i32 {
    crate::week::number(t.wYear.into(), t.wMonth.into(), t.wDay.into(), week_rule())
}

/// The week number of the day the clock shows, when the clock is set to show it.
pub(crate) fn week(t: &SYSTEMTIME) -> Option<i32> {
    CURRENT.get().week.then(|| week_of(t))
}

pub(crate) fn shows_week() -> bool { CURRENT.get().week }

impl Format {
    fn render(self, t: &SYSTEMTIME, (mut time, mut date): (String, String)) -> (String, String) {
        let (y, m, d) = (t.wYear, t.wMonth, t.wDay);
        if self.hour == 12 {
            time = localized(t, if self.seconds { "hh:mm:ss tt" } else { "hh:mm tt" }, false);
        } else if self.hour == 24 {
            time = format!("{:02}:{:02}", t.wHour, t.wMinute);
            if self.seconds { time.push_str(&format!(":{:02}", t.wSecond)); }
        }
        date = match self.date {
            1 => format!("{y:04}-{m:02}-{d:02}"),
            2 => format!("{d:02}/{m:02}/{y:04}"),
            3 => format!("{}/{m:02}/{d:02}", if y > 1911 { y - 1911 } else { y }),
            _ => date,
        };
        if self.weekday { date.push_str(&format!(" {}", localized(t, "ddd", true))); }
        if self.week { date.push_str(&format!(" {}", week_label(week_of(t)))); }
        if self.date_first { std::mem::swap(&mut time, &mut date); }
        if self.inline { return (format!("{time}  {date}"), String::new()); }
        (time, date)
    }
}

pub(crate) fn render(t: &SYSTEMTIME, original: (String, String), side: bool) -> (String, String) {
    let f = CURRENT.get();
    // On a narrow side bar the single line is drawn turned along the bar (see paint/side_clock.rs); on a wide side bar
    // with titles, and on a horizontal bar, it stays horizontal. No reason to drop the option on the side bar any more.
    Format { week: f.week && !side, inline: f.inline, ..f }.render(t, original)
}

/// Whether the clock is set to "One line".
pub(crate) fn one_line() -> bool {
    CURRENT.get().inline
}

pub(crate) fn custom() -> bool { CURRENT.get() != Format::default() }

pub(crate) fn custom_time() -> bool { CURRENT.get().hour != 0 }

pub(crate) fn hour_mode() -> u8 { CURRENT.get().hour }

pub(crate) fn toggle_seconds() {
    let f = CURRENT.get();
    save(Format { seconds: !f.seconds, ..f });
}

pub(crate) fn seconds() -> bool {
    if custom_time() { CURRENT.get().seconds } else { SHOW_SECONDS.get() }
}

fn label() -> &'static str {
    t!("Часы", "Clock", ar: "الساعة", tw: "時鐘", zh: "时钟", ja: "時計", ko: "시계", de: "Uhr", fr: "Horloge", es: "Reloj", pt: "Relógio", cs: "Hodiny", tr: "Saat", uk: "Годинник", pl: "Zegar")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn midnight_leap_day_and_era() {
        let mut t: SYSTEMTIME = unsafe { std::mem::zeroed() };
        t.wYear = 2024;
        t.wMonth = 2;
        t.wDay = 29;
        let f = Format { hour: 12, date: 3, seconds: true, ..Format::default() };
        let (time, date) = f.render(&t, ("old".into(), "old".into()));
        assert!(time.contains("12:00:00"));
        assert_eq!(date, "113/02/29");
        t.wYear = 1911;
        assert_eq!(f.render(&t, Default::default()).1, "1911/02/29");
    }
    #[test]
    fn single_line_survives_the_side_bar() {
        let t = unsafe { std::mem::zeroed() };
        let old = ("08:12".into(), "date".into());
        CURRENT.set(Format { inline: true, ..Format::default() });
        assert_eq!(render(&t, old.clone(), true), ("08:12  date".into(), String::new()));
        CURRENT.set(Format::default());
        assert_eq!(render(&t, old, true), ("08:12".into(), "date".into()));
    }

    #[test]
    fn default_and_compact() {
        let t = unsafe { std::mem::zeroed() };
        let old = ("08:12".into(), "date".into());
        assert_eq!(Format::default().render(&t, old.clone()), old);
        let f = Format { inline: true, ..Format::default() };
        assert_eq!(f.render(&t, old), ("08:12  date".into(), String::new()));
    }
    #[test]
    fn week_follows_the_date() {
        let mut t: SYSTEMTIME = unsafe { std::mem::zeroed() };
        (t.wYear, t.wMonth, t.wDay) = (2026, 6, 17); // mid-year: any region's rule gives 24 or 25
        let old = ("08:12".to_string(), "date".to_string());
        let week = week_label(week_of(&t));
        assert!(week == "нед. 24" || week == "нед. 25", "{week}");
        let f = Format { week: true, ..Format::default() };
        assert_eq!(f.render(&t, old.clone()), ("08:12".into(), format!("date {week}")));
        let f = Format { inline: true, date_first: true, ..f };
        assert_eq!(f.render(&t, old), (format!("date {week}  08:12"), String::new()));
    }
}
