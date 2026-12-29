//! How far an update is, from the program that does it (elevated, without a window) to the one that shows it: a small file.
use crate::tf;
use std::{fs, path::{Path, PathBuf}, time::{SystemTime, UNIX_EPOCH}};

/// A line older than this comes from an update that ended or was cut.
const OLD_SECS: u64 = 20;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Step {
    /// Bytes that are here, and all of them (0: not known yet).
    Download(u64, u64),
    /// Parts put in place, and all of them.
    Install(u64, u64),
}

impl Step {
    /// Nine tenths of the bar are the download, by its bytes.
    pub fn percent(self) -> u8 {
        let part = |n: u64, all: u64, of: u64| if all == 0 { 0 } else { (n.min(all) * of / all) as u8 };
        match self {
            Step::Download(n, all) => part(n, all, 90),
            Step::Install(n, all) => 90 + part(n, all, 9),
        }
    }

    pub fn text(self, version: &str) -> String {
        let mb = |b: u64| b.div_ceil(1_000_000);
        match self {
            Step::Download(n, all) if all > 0 => tf!("Загрузка {version}: {} из {} МБ", "Downloading {version}: {} of {} MB", ar: "جارٍ تنزيل {version}: {} من {} م.ب", ja: "{version} をダウンロード中: {} / {} MB", pt: "Baixando {version}: {} de {} MB", zh: "正在下载 {version}：{} / {} MB", es: "Descargando {version}: {} de {} MB", de: "{version} wird geladen: {} von {} MB", fr: "Téléchargement de {version}\u{00a0}: {} sur {} Mo", tr: "{version} indiriliyor: {} / {} MB", tw: "正在下載 {version}：{} / {} MB", ko: "{version} 다운로드 중: {} / {}MB", uk: "Завантаження {version}: {} із {} МБ", pl: "Pobieranie {version}: {} z {} MB", mb(n), mb(all)),
            Step::Download(..) => tf!("Загрузка {version}…", "Downloading {version}…", ar: "جارٍ تنزيل {version}…", ja: "{version} をダウンロード中…", pt: "Baixando {version}…", zh: "正在下载 {version}…", es: "Descargando {version}…", de: "{version} wird geladen…", fr: "Téléchargement de {version}…", tr: "{version} indiriliyor…", tw: "正在下載 {version}…", ko: "{version} 다운로드 중…", uk: "Завантаження {version}…", pl: "Pobieranie {version}…"),
            Step::Install(..) => tf!("Установка {version}…", "Installing {version}…", ar: "جارٍ تثبيت {version}…", ja: "{version} をインストール中…", pt: "Instalando {version}…", zh: "正在安装 {version}…", es: "Instalando {version}…", de: "{version} wird installiert…", fr: "Installation de {version}…", tr: "{version} yükleniyor…", tw: "正在安裝 {version}…", ko: "{version} 설치 중…", uk: "Встановлення {version}…", pl: "Instalowanie {version}…"),
        }
    }
}

fn file() -> PathBuf { PathBuf::from(crate::launch::program_data_dir()).join(r"Serene\update-progress.txt") }

fn now() -> u64 { SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs()) }

fn line(step: Step, at: u64) -> String {
    let (what, n, all) = match step { Step::Download(n, all) => ("download", n, all), Step::Install(n, all) => ("install", n, all) };
    format!("{at} {what} {n} {all}")
}

fn parse(text: &str, now: u64) -> Option<Step> {
    let mut w = text.split_whitespace();
    let at: u64 = w.next()?.parse().ok()?;
    let what = w.next()?;
    let (n, all) = (w.next()?.parse().ok()?, w.next()?.parse().ok()?);
    if now.saturating_sub(at) > OLD_SECS { return None; }
    match what { "download" => Some(Step::Download(n, all)), "install" => Some(Step::Install(n, all)), _ => None }
}

/// Said by the updater. It goes on without anybody who reads it.
pub fn say(step: Step) { let _ = fs::write(file(), line(step, now())); }

/// Where the running update is; None when it has not said anything lately.
pub fn read() -> Option<Step> { parse(&fs::read_to_string(file()).ok()?, now()) }

/// The size of the file from the headers curl wrote (`-D`): the last answer's, after the redirects.
pub fn size_from(headers: &Path) -> u64 {
    let Ok(text) = fs::read(headers) else { return 0 };
    let text = String::from_utf8_lossy(&text);
    let last = text.rfind("HTTP/").map_or("", |i| &text[i..]);
    if !last.split_whitespace().nth(1).is_some_and(|code| code == "200") { return 0; }
    last.lines().filter_map(|l| l.split_once(':')).find(|(k, _)| k.trim().eq_ignore_ascii_case("content-length")).and_then(|(_, v)| v.trim().parse().ok()).unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bar_goes_with_the_bytes() {
        assert_eq!(Step::Download(0, 0).percent(), 0);
        assert_eq!(Step::Download(1_000_000, 130_000_000).percent(), 0);
        assert_eq!(Step::Download(65_000_000, 130_000_000).percent(), 45);
        assert_eq!(Step::Download(130_000_000, 130_000_000).percent(), 90);
        assert_eq!((Step::Install(0, 16).percent(), Step::Install(16, 16).percent()), (90, 99));
        assert_eq!(Step::Download(12_000_000, 130_000_000).text("v1"), "Загрузка v1: 12 из 130 МБ");
    }

    #[test]
    fn a_line_from_an_earlier_update_does_not_count() {
        let l = line(Step::Download(5, 10), 100);
        assert_eq!(parse(&l, 110), Some(Step::Download(5, 10)));
        assert_eq!(parse(&l, 200), None);
        assert_eq!(parse("", 0), None);
    }

    #[test]
    fn the_size_is_the_last_answers() {
        let f = std::env::temp_dir().join(format!("serene-head-{}", std::process::id()));
        std::fs::write(&f, "HTTP/1.1 302 Found\r\nContent-Length: 0\r\nLocation: x\r\n\r\n").unwrap();
        assert_eq!(size_from(&f), 0, "still on its way");
        std::fs::write(&f, "HTTP/1.1 302 Found\r\nContent-Length: 0\r\n\r\nHTTP/1.1 200 OK\r\ncontent-length: 39625753\r\n\r\n").unwrap();
        assert_eq!(size_from(&f), 39_625_753);
        std::fs::remove_file(&f).unwrap();
    }
}
