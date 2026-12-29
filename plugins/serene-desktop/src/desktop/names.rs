//! Icon names on the desktop and the room between icons without names. Serene Shell starts without names, close together.
use super::*;
use std::sync::atomic::AtomicU32;

/// The room between two icons without names, in DIP: close, normal, wide.
pub(crate) const GAPS: [u32; 3] = [14, 26, 42];
const UNREAD: u32 = u32::MAX;
static NAMES: AtomicU32 = AtomicU32::new(UNREAD);
static GAP: AtomicU32 = AtomicU32::new(UNREAD);

fn file(name: &str) -> PathBuf { icons_marker().with_file_name(name) }

fn cached(cache: &AtomicU32, name: &str, or: u32, ok: impl Fn(u32) -> bool) -> u32 {
    let c = cache.load(Relaxed);
    if c != UNREAD { return c; }
    let v = fs::read_to_string(file(name)).ok().and_then(|s| s.trim().parse().ok()).filter(|&v| ok(v)).unwrap_or(or);
    cache.store(v, Relaxed);
    v
}

/// Whether icons have their names under them.
pub(crate) fn names_shown() -> bool { cached(&NAMES, "desktop-names.txt", u32::from(cfg!(test)), |v| v <= 1) == 1 }

pub(crate) fn gap() -> u32 { cached(&GAP, "desktop-icon-gap.txt", GAPS[0], |v| GAPS.contains(&v)) }

fn save(cache: &AtomicU32, name: &str, v: u32) {
    let p = file(name);
    if let Some(d) = p.parent() { let _ = fs::create_dir_all(d); }
    let _ = serene_common::files::save(p, v.to_string());
    cache.store(v, Relaxed);
    unsafe { apply_icon_size(ST.with_borrow(|st| st.list)) };
}

pub(crate) fn toggle_names() { save(&NAMES, "desktop-names.txt", u32::from(!names_shown())); }

pub(crate) fn set_gap(v: u32) { save(&GAP, "desktop-icon-gap.txt", v); }

/// (icon, cell width, cell height) in DIP: the sizes with names, or the icon and the chosen room around it.
pub(crate) fn cell(size: (i32, i32, i32), names: bool, gap: u32) -> (i32, i32, i32) {
    if names { size } else { (size.0, size.0 + gap as i32, size.0 + gap as i32) }
}

/// The desktop's cell now.
pub(crate) fn desktop_cell() -> (i32, i32, i32) { cell(desk_metrics::desktop_metrics(desktop_scale()), names_shown(), gap()) }

pub(crate) fn names_label() -> &'static str {
    t!("Имена значков", "Icon names", ar: "أسماء الرموز", ja: "アイコンの名前", pt: "Nomes dos ícones", zh: "图标名称", es: "Nombres de los iconos", de: "Symbolnamen", fr: "Noms des icônes", tr: "Simge adları", tw: "圖示名稱", ko: "아이콘 이름", uk: "Назви значків", pl: "Nazwy ikon")
}

pub(crate) fn gap_label() -> &'static str {
    t!("Расстояние между значками", "Icon spacing", ar: "تباعد الرموز", ja: "アイコンの間隔", pt: "Espaço entre ícones", zh: "图标间距", es: "Espacio entre iconos", de: "Symbolabstand", fr: "Espacement des icônes", tr: "Simge aralığı", tw: "圖示間距", ko: "아이콘 간격", uk: "Відстань між значками", pl: "Odstępy ikon")
}

pub(crate) fn gap_names() -> [&'static str; 3] {
    [
        t!("Близко", "Close", ar: "متقارب", ja: "狭い", pt: "Próximo", zh: "紧凑", es: "Juntos", de: "Eng", fr: "Serré", tr: "Yakın", tw: "緊密", ko: "좁게", uk: "Близько", pl: "Blisko"),
        t!("Обычно", "Normal", ar: "عادي", ja: "標準", pt: "Normal", zh: "正常", es: "Normal", de: "Normal", fr: "Normal", tr: "Normal", tw: "正常", ko: "보통", uk: "Звичайно", pl: "Normalnie"),
        t!("Широко", "Wide", ar: "واسع", ja: "広い", pt: "Amplo", zh: "宽松", es: "Separados", de: "Weit", fr: "Large", tr: "Geniş", tw: "寬鬆", ko: "넓게", uk: "Широко", pl: "Szeroko"),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn without_names_the_cell_is_the_icon_and_the_gap() {
        assert_eq!(cell((48, 78, 98), false, GAPS[0]), (48, 62, 62));
        assert_eq!(cell((48, 78, 98), true, GAPS[0]), (48, 78, 98));
        for size in DESKTOP_SIZES {
            let with = desk_metrics::desktop_metrics(size);
            assert!(cell(with, false, GAPS[0]).2 < with.2, "closer together than with names");
        }
    }
}
