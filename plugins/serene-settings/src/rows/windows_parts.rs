//! "Windows parts": which of Windows' own programs Serene Shell stands in for, and one row that gives them all back.
use super::{*, pages::drive_name};
use serene_common::parts::{PARTS, Part, REPLACE_KEY};

fn label(p: Part) -> &'static str {
    match p {
        Part::Explorer => t!("Заменить панель задач и рабочий стол", "Replace the Windows taskbar and desktop", de: "Windows-Taskleiste und Desktop ersetzen", es: "Reemplazar la barra de tareas y el escritorio", fr: "Remplacer la barre des tâches et le bureau", pt: "Substituir a barra de tarefas e a área de trabalho", zh: "替换 Windows 任务栏和桌面", ja: "Windows のタスクバーとデスクトップを置き換える"),
        Part::Start => t!("Заменить меню «Пуск»", "Replace the Windows Start menu", de: "Windows-Startmenü ersetzen", es: "Reemplazar el menú Inicio", fr: "Remplacer le menu Démarrer", pt: "Substituir o menu Iniciar", zh: "替换 Windows 开始菜单", ja: "Windows のスタート メニューを置き換える"),
        Part::Search => t!("Заменить поиск Windows", "Replace Windows Search", de: "Windows-Suche ersetzen", es: "Reemplazar la búsqueda de Windows", fr: "Remplacer la recherche Windows", pt: "Substituir a pesquisa do Windows", zh: "替换 Windows 搜索", ja: "Windows Search を置き換える"),
        Part::TaskManager => t!("Заменить диспетчер задач", "Replace Task Manager", de: "Task-Manager ersetzen", es: "Reemplazar el Administrador de tareas", fr: "Remplacer le Gestionnaire des tâches", pt: "Substituir o Gerenciador de Tarefas", zh: "替换任务管理器", ja: "タスク マネージャーを置き換える"),
        Part::Widgets => t!("Отключить виджеты", "Turn off Widgets", de: "Widgets ausschalten", es: "Desactivar los widgets", fr: "Désactiver les widgets", pt: "Desativar os widgets", zh: "关闭小组件", ja: "ウィジェットをオフにする"),
        Part::PhoneLink => t!("Отключить «Связь с телефоном»", "Turn off Phone Link", de: "Smartphone-Link ausschalten", es: "Desactivar Enlace Móvil", fr: "Désactiver Mobile connecté", pt: "Desativar o Vincular ao Celular", zh: "关闭手机连接", ja: "スマートフォン連携をオフにする"),
    }
}

fn hint(p: Part) -> &'static str {
    match p {
        Part::Explorer => t!("Проводник не работает в фоне. Со следующего входа в систему.", "Explorer no longer runs in the background. From the next sign-in."),
        Part::Search => t!("Служба поиска Windows отключена. Поиск в Outlook может не работать.", "The Windows Search service is off. Search inside Outlook may stop working."),
        Part::Start | Part::TaskManager => t!("Стандартная программа не запускается.", "Windows' own no longer starts."),
        Part::Widgets | Part::PhoneLink => t!("Не запускается и не работает в фоне.", "It no longer starts or runs in the background."),
    }
}

fn state(p: Part) -> fn() -> Option<bool> {
    match p {
        Part::Explorer => || Some(Part::Explorer.is_off()),
        Part::Start => || Some(Part::Start.is_off()),
        Part::Search => || Some(Part::Search.is_off()),
        Part::TaskManager => || Some(Part::TaskManager.is_off()),
        Part::Widgets => || Some(Part::Widgets.is_off()),
        Part::PhoneLink => || Some(Part::PhoneLink.is_off()),
    }
}

/// The "Serene Shell" page: the updates, then Windows' parts.
pub(crate) fn page() -> Vec<Row> { serene_update_rows().into_iter().chain(rows()).chain(known(&counts(), phone_files())).collect() }

/// How many files and folders the search has of each drive. The service answers in a moment; when it is busy the last answer stays.
fn counts() -> Vec<(char, u64)> {
    use std::{sync::{Mutex, mpsc::channel}, time::Duration};
    static LAST: Mutex<Vec<(char, u64)>> = Mutex::new(vec![]);
    let (tx, rx) = channel();
    std::thread::spawn(move || {
        let all: Vec<_> = serene_common::search::drive_letters().into_iter().filter_map(|d| Some((d, serene_common::search::count(d)?))).collect();
        *LAST.lock().unwrap_or_else(|e| e.into_inner()) = all;
        let _ = tx.send(());
    });
    let _ = rx.recv_timeout(Duration::from_millis(200));
    LAST.lock().unwrap_or_else(|e| e.into_inner()).clone()
}

fn phone_files() -> u64 { serene_common::phone::count().into() }

/// 1234567 -> "1 234 567".
fn grouped(n: u64) -> String {
    let s = n.to_string();
    s.char_indices().map(|(i, c)| if i > 0 && (s.len() - i).is_multiple_of(3) { format!("\u{a0}{c}") } else { c.into() }).collect()
}

/// The section with what the search knows; nothing where it is not installed.
fn known(drives: &[(char, u64)], phone: u64) -> Vec<Row> {
    if drives.is_empty() && phone == 0 { return vec![]; }
    let mut rows = vec![Row::Header(t!("Файлы, которые знает поиск", "Files the search knows", de: "Dateien, die die Suche kennt", es: "Archivos que conoce la búsqueda", fr: "Fichiers connus de la recherche", pt: "Arquivos que a pesquisa conhece", uk: "Файли, які знає пошук", pl: "Pliki znane wyszukiwarce").into())];
    rows.extend(drives.iter().map(|(d, n)| Row::Info(drive_name(*d), grouped(*n))));
    if phone > 0 { rows.push(Row::Info(t!("Телефон", "Phone", de: "Handy", es: "Teléfono", fr: "Téléphone").into(), grouped(phone))); }
    rows
}

pub(crate) fn rows() -> Vec<Row> {
    let mut rows = vec![Row::Header(t!("Части Windows", "Windows parts", de: "Teile von Windows", es: "Partes de Windows", fr: "Éléments de Windows", pt: "Partes do Windows", zh: "Windows 组件", ja: "Windows の機能").into())];
    rows.extend(PARTS.into_iter().map(|p| hinted(Row::Switch(label(p).into(), state(p), Op::WindowsPart(p)), hint(p))));
    rows.push(hinted(
        Row::Cycle(t!("Вернуть всё как в Windows", "Restore Windows", de: "Windows wiederherstellen", es: "Restaurar Windows", fr: "Rétablir Windows", pt: "Restaurar o Windows", zh: "恢复 Windows", ja: "Windows を元に戻す").into(), String::new, Op::WindowsRestore),
        t!("Включает все части Windows обратно. Программы Serene остаются.", "Turns every part of Windows back on. The Serene programs stay installed."),
    ));
    rows
}

pub(crate) fn flip(p: Part) {
    let off = !p.is_off();
    if p == Part::Explorer {
        serene_common::reg::set_dword(REPLACE_KEY, "ReplaceExplorer", u32::from(off));
        return;
    }
    run_serene(match (p, off) {
        (Part::Start, true) => "windows start off",
        (Part::Start, false) => "windows start on",
        (Part::Search, true) => "windows search off",
        (Part::Search, false) => "windows search on",
        (Part::TaskManager, true) => "windows taskmanager off",
        (Part::TaskManager, false) => "windows taskmanager on",
        (Part::Widgets, true) => "windows widgets off",
        (Part::Widgets, false) => "windows widgets on",
        (Part::PhoneLink, true) => "windows phonelink off",
        (Part::PhoneLink | Part::Explorer, _) => "windows phonelink on",
    });
}

pub(crate) fn restore() { run_serene("windows restore"); }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn what_the_search_knows_is_counted_for_each_drive() {
        assert!(known(&[], 0).is_empty());
        assert_eq!(known(&[('C', 1_234_567), ('D', 12)], 20_100).len(), 4);
        assert_eq!((grouped(1_234_567).as_str(), grouped(999).as_str(), grouped(20_100).as_str()), ("1\u{a0}234\u{a0}567", "999", "20\u{a0}100"));
    }

    #[test]
    fn every_part_has_a_switch_and_there_is_a_way_back() {
        let rows = rows();
        assert_eq!(rows.len(), PARTS.len() + 2);
        assert!(matches!(rows.last(), Some(Row::Hint(r, _)) if matches!(**r, Row::Cycle(_, _, Op::WindowsRestore))));
    }
}
