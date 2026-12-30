//! The list of pages with the sections they are in, and what a search finds.

use super::*;

/// Non-clickable section captions grouping the sidebar pages when search is empty.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Group {
    System,
    AppsUpdates,
    Serene,
    SecurityShortcuts,
    UpdatesAbout,
}

impl Group {
    pub(crate) fn title(self) -> &'static str {
        match self {
            Group::System => t!("Система", "System", ar: "النظام", ja: "システム", pt: "Sistema", zh: "系统", cs: "Systém", es: "Sistema", de: "System", fr: "Système", tr: "Sistem", tw: "系統", ko: "시스템", uk: "Система", pl: "System"),
            Group::AppsUpdates => t!("Приложения и обновления", "Apps & updates", ar: "التطبيقات والتحديثات", ja: "アプリと更新", pt: "Apps e atualizações", zh: "应用与更新", cs: "Aplikace a aktualizace", es: "Aplicaciones y actualizaciones", de: "Apps & Updates", fr: "Applications et mises à jour", tr: "Uygulamalar ve güncellemeler", tw: "應用程式與更新", ko: "앱 및 업데이트", uk: "Програми та оновлення", pl: "Aplikacje i aktualizacje"),
            Group::Serene => "Serene",
            Group::SecurityShortcuts => t!("Безопасность и клавиши", "Security & shortcuts", ar: "الأمان والاختصارات", ja: "セキュリティとショートカット", pt: "Segurança e atalhos", zh: "安全与快捷键", cs: "Zabezpečení a zkratky", es: "Seguridad y atajos", de: "Sicherheit & Tastenkürzel", fr: "Sécurité et raccourcis", tr: "Güvenlik ve kısayollar", tw: "安全性與快速鍵", ko: "보안 및 단축키", uk: "Безпека та гарячі клавіші", pl: "Bezpieczeństwo i skróty"),
            Group::UpdatesAbout => t!("Обновления и о системе", "Updates & about", ar: "التحديثات وحول", ja: "更新とバージョン情報", pt: "Atualizações e sobre", zh: "更新与关于", cs: "Aktualizace a o systému", es: "Actualizaciones y acerca de", de: "Updates & Info", fr: "Mises à jour et à propos", tr: "Güncellemeler ve hakkında", tw: "更新與關於", ko: "업데이트 및 정보", uk: "Оновлення та про систему", pl: "Aktualizacje i informacje"),
        }
    }
}

/// Which sidebar section a page belongs to, keeping `PAGE_KEYS` / `ICONS` indices intact.
pub(super) fn page_group(page: usize) -> Option<Group> {
    match page {
        0..=BT_PAGE | CARE_PAGE | FIXES_PAGE => Some(Group::System),
        APPS_PAGE..=WU_PAGE => Some(Group::AppsUpdates),
        PERSONAL_PAGE..=MENU_PAGE | FILES_PAGE | PHONE_PAGE => Some(Group::Serene),
        SECURITY_PAGE..=SHORTCUTS_PAGE => Some(Group::SecurityShortcuts),
        SERENE_UPDATE_PAGE..=ABOUT_PAGE | HEALTH_PAGE => Some(Group::UpdatesAbout),
        _ => None,
    }
}

/// One line in the sidebar list: either a non-clickable section caption or a clickable page/search hit.
#[derive(Debug, PartialEq)]
pub(crate) enum Entry {
    Group(Group),
    Item(find::Hit),
}

/// The lines for `query`: every visible page grouped under section captions when empty, else search hits only.
pub(super) fn entries_with(pages: &[Page], query: &str, visible: impl Fn(usize) -> bool) -> Vec<Entry> {
    if query.trim().is_empty() {
        let mut out = Vec::with_capacity(pages.len() + 5);
        let mut last = None;
        // the first page stands above the sections
        let order = [HOME_PAGE, CARE_PAGE, FIXES_PAGE].into_iter().chain(0..=MENU_PAGE).chain([FILES_PAGE, PHONE_PAGE]).chain(SECURITY_PAGE..ABOUT_PAGE).chain([HEALTH_PAGE, ABOUT_PAGE]).filter(|&i| i < pages.len());
        for page in order.filter(|&i| visible(i)) {
            if let Some(g) = page_group(page).filter(|&g| last != Some(g)) {
                out.push(Entry::Group(g));
                last = Some(g);
            }
            out.push(Entry::Item(find::Hit { page, section: String::new(), name: String::new() }));
        }
        return out;
    }
    find::hits_with(pages, query, visible).into_iter().map(Entry::Item).collect()
}

pub(crate) fn entries(pages: &[Page], query: &str) -> Vec<Entry> {
    entries_with(pages, query, page_visible)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn is_item(e: &Entry) -> bool { matches!(e, Entry::Item(_)) }

    #[test]
    fn an_empty_search_groups_every_page_and_search_results_have_no_groups() {
        let mut p: Vec<Page> = (0..PAGE_KEYS.len()).map(|i| Page { title: format!("Page {i}"), rows: vec![] }).collect();
        for i in 0..PAGE_KEYS.len() {
            assert_eq!(page_group(i).is_none(), i == HOME_PAGE, "page {i} is in no section");
        }
        let all = entries_with(&p, "  ", |_| true);
        assert_eq!((all.iter().filter(|e| is_item(e)).count(), all.iter().filter(|e| !is_item(e)).count()), (p.len(), 5));
        assert!(matches!(&all[0], Entry::Item(h) if h.page == HOME_PAGE));
        assert!(matches!(all[1], Entry::Group(Group::System)));
        let no_bar = entries_with(&p, "  ", |i| page_visible_with(i, false));
        assert_eq!(no_bar.iter().filter(|e| is_item(e)).count(), p.len() - 2, "the bar and the phone, which comes with it");
        p[1].rows = ["Вывод", "Ввод"].iter().flat_map(|h| [Row::Header((*h).into()), Row::Info("Громкость".into(), String::new())]).collect();
        let found = entries_with(&p, "громк", |i| i != SERENEBAR_PAGE);
        assert!(found.len() == 2 && found.iter().all(is_item), "search results have no sections");
    }
}
