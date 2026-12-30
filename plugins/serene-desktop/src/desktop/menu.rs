//! Desktop background right-click menu.
use crate::*;
use super::{names, desktop_label_size, desktop_scale, icons_hidden, set_desktop_label_size, set_desktop_scale, set_icons_hidden, toggle_bin_hidden, DESKTOP_SIZES, LABEL_SIZES};

/// Opens Windows' own background menu of the desktop. `true` if it ran, `false` if busy or refused, so that Serene's comes.
unsafe fn full_menu(h: HWND, dir: &Path, at: Option<POINT>) -> bool {
    if sh::is_busy() { return false; }
    match sh::show(h, &[], &[(MENU_BG_FULL, full_menu_label())], at, false) {
        Ok(sh::MenuChoice::Custom(id)) if id == MENU_BG_FULL => flip_marker(&full_menu_marker()),
        Ok(sh::MenuChoice::Custom(id)) if id == MENU_PROPERTIES => properties(&dir.to_path_buf()),
        Ok(sh::MenuChoice::Paste) => { paste(h, &dir.to_path_buf()); reload(); }
        Ok(sh::MenuChoice::Shell { mutates: true }) => { record_unsupported(); reload(); }
        Ok(_) => {}
        Err(_) => return false,
    }
    true
}

/// Menu ids of the switches whose names stand in their own modules.
const ICONS_ONLY: i32 = 210;
const SHORTCUT_ARROWS: i32 = 211;

#[allow(unsafe_op_in_unsafe_fn)]
pub(crate) unsafe fn bg_menu(h: HWND, at: Option<POINT>) {
    let dir = cur_dir();
    if full_menu_marker().exists() && full_menu(h, &dir, at) { return; }
    let menu_at = at.or_else(|| { let mut pt = POINT::default(); GetCursorPos(&mut pt); Some(pt) });
    let m = CreatePopupMenu();
    let mut layouts_menu = layouts::Menu::default();
    let mut apps = super::app_menu::Menu::default();
    // One row per family: two kinds of "new", five ways to open a terminal here, six switches of how the desktop looks.
    // A column of nineteen equal rows is read from the top every time; each family is a submenu now.
    let paste_lbl = t!("Вставить", "Paste", ar: "لصق", ja: "貼り付け", pt: "Colar", zh: "粘贴", es: "Pegar", de: "Einfügen", fr: "Coller", tr: "Yapıştır", tw: "貼上", uk: "Вставити", pl: "Wklej");
    let new = CreatePopupMenu();
    let choices = newfile::populate(new);
    menu::submenu(m, "\u{E710}", new_label(), new);
    // Nothing usable on the clipboard: omit the paste rows instead of leaving dead grey entries at the top.
    if sh::can_paste() { menu::item(m, 3, "\u{E77F}", paste_lbl, false); }
    // Explorer's "Paste shortcut": a .lnk to each copied file or folder, right under Paste
    if sh::can_paste_link() { menu::item(m, 48, "\u{E71B}", paste_shortcut_label(), false); }
    super::undo::menu::append(m);
    if console_dir(&cur_dir()) {
        let term = CreatePopupMenu();
        menu::item(term, 17, "\u{E756}", t!("Открыть командную строку здесь", "Open cmd here", ar: "فتح cmd هنا", ja: "ここでコマンド プロンプトを開く", pt: "Abrir cmd aqui", zh: "在此处打开命令提示符", es: "Abrir cmd aquí", de: "Eingabeaufforderung hier öffnen", fr: "Ouvrir l’invite de commandes ici", tr: "cmd'yi burada aç", tw: "在此處開啟命令提示字元", uk: "Відкрити командний рядок тут", pl: "Otwórz tutaj cmd"), false);
        menu::item(term, 33, "\u{E7EF}", cmd_admin_label(), false);
        menu::item(term, 34, "\u{E7EF}", ps_admin_label(), false);
        if wt().is_some() { menu::item(term, 18, "\u{E756}", term_label(), false); }
        if code().is_some() { menu::item(term, 19, "\u{E943}", code_label(), false); }
        menu::submenu(m, "\u{E756}", t!("Терминал", "Terminal", ar: "الوحدة الطرفية", ja: "ターミナル", pt: "Terminal", zh: "在终端中打开", es: "Terminal", de: "Terminal", fr: "Terminal", tr: "Terminal", tw: "在終端機中開啟", uk: "Термінал", pl: "Terminal"), term);
    }
    menu::sep(m);
    let sort = CreatePopupMenu();
    menu::item(sort, 8, "\u{E8D2}", t!("Упорядочить значки по имени", "Sort icons by name", ar: "فرز الرموز حسب الاسم", ja: "名前順にアイコンを並べ替え", pt: "Classificar ícones por nome", zh: "按名称排列图标", es: "Ordenar íconos por nombre", de: "Symbole nach Name sortieren", fr: "Trier les icônes par nom", tr: "Simgeleri ada göre sırala", tw: "依名稱排列圖示", uk: "Упорядкувати значки за назвою", pl: "Sortuj ikony według nazwy"), false);
    menu::item(sort, 9, "\u{E787}", t!("Упорядочить значки по дате", "Sort icons by date", ar: "فرز الرموز حسب التاريخ", ja: "日付順にアイコンを並べ替え", pt: "Classificar ícones por data", zh: "按日期排列图标", es: "Ordenar íconos por fecha", de: "Symbole nach Datum sortieren", fr: "Trier les icônes par date", tr: "Simgeleri tarihe göre sırala", tw: "依日期排列圖示", uk: "Упорядкувати значки за датою", pl: "Sortuj ikony według daty"), false);
    menu::item(sort, 12, "\u{E7C3}", t!("Упорядочить значки по типу", "Sort icons by type", ar: "فرز الرموز حسب النوع", ja: "種類順にアイコンを並べ替え", pt: "Classificar ícones por tipo", zh: "按类型排列图标", cs: "Seřadit ikony podle typu", es: "Ordenar íconos por tipo", de: "Symbole nach Typ sortieren", fr: "Trier les icônes par type", tr: "Simgeleri türe göre sırala", tw: "依類型排列圖示", ko: "종류별로 아이콘 정렬", uk: "Упорядкувати значки за типом", pl: "Sortuj ikony według typu"), false);
    menu::item(sort, 10, "\u{E9D9}", t!("Упорядочить значки по размеру", "Sort icons by size", ar: "فرز الرموز حسب الحجم", ja: "サイズ順にアイコンを並べ替え", pt: "Classificar ícones por tamanho", zh: "按大小排列图标", es: "Ordenar íconos por tamaño", de: "Symbole nach Größe sortieren", fr: "Trier les icônes par taille", tr: "Simgeleri boyuta göre sırala", tw: "依大小排列圖示", uk: "Упорядкувати значки за розміром", pl: "Sortuj ikony według rozmiaru"), false);
    menu::submenu(m, "\u{E8CB}", t!("Сортировка", "Sort by", ar: "فرز حسب", ja: "並べ替え", pt: "Classificar por", zh: "排序方式", es: "Ordenar por", de: "Sortieren nach", fr: "Trier par", tr: "Sırala", tw: "排序方式", uk: "Сортування", pl: "Sortuj według"), sort);
    let view = CreatePopupMenu();
    let sizes = CreatePopupMenu();
    // Explorer's three names, plus the step between that only we have
    for (id, size, name) in [(43usize, 125, Some(large_label())), (42, 100, Some(medium_label())), (41, 85, None), (40, 75, Some(small_label()))] {
        menu::item(sizes, id, "\u{E8A9}", &name.map_or_else(|| format!("{size}%"), |n| format!("{n} ({size}%)")), desktop_scale() == size);
    }
    menu::submenu(view, "\u{E8A9}", t!("Размер значков рабочего стола", "Desktop icon size", ar: "حجم رموز سطح المكتب", ja: "デスクトップ アイコンのサイズ", pt: "Tamanho dos ícones da área de trabalho", zh: "桌面图标大小", es: "Tamaño de los iconos del escritorio", de: "Größe der Desktopsymbole", fr: "Taille des icônes du bureau", tr: "Masaüstü simge boyutu", tw: "桌面圖示大小", uk: "Розмір значків робочого стола", pl: "Rozmiar ikon pulpitu"), sizes);
    let labels = CreatePopupMenu();
    for (id, size, name) in [
        (62usize, 125, t!("Крупный", "Large", ar: "كبير", ja: "大", pt: "Grande", zh: "大", cs: "Velká", es: "Grande", de: "Groß", fr: "Grande", tr: "Büyük", tw: "大", ko: "크게", uk: "Великий", pl: "Duży")),
        (61, 100, t!("Обычный", "Normal", ar: "عادي", ja: "標準", pt: "Normal", zh: "正常", cs: "Normální", es: "Normal", de: "Normal", fr: "Normale", tr: "Normal", tw: "標準", ko: "보통", uk: "Звичайний", pl: "Normalny")),
        (60, 85, t!("Мелкий", "Small", ar: "صغير", ja: "小", pt: "Pequeno", zh: "小", cs: "Malá", es: "Pequeño", de: "Klein", fr: "Petite", tr: "Küçük", tw: "小", ko: "작게", uk: "Дрібний", pl: "Mały")),
    ] {
        menu::item(labels, id, "\u{E8D2}", name, desktop_label_size() == size);
    }
    menu::submenu(view, "\u{E8D2}", t!("Размер подписей значков", "Icon label size", ar: "حجم تسمية الرمز", ja: "アイコン名の文字サイズ", pt: "Tamanho do texto dos ícones", zh: "图标文字大小", cs: "Velikost popisků ikon", es: "Tamaño del texto de los iconos", de: "Größe der Symbolbeschriftung", fr: "Taille du texte des icônes", tr: "Simge yazısı boyutu", tw: "圖示文字大小", ko: "아이콘 글자 크기", uk: "Розмір підписів значків", pl: "Rozmiar podpisów ikon"), labels);
    menu::item(view, 71, "\u{E8AC}", names::names_label(), names::names_shown());
    if !names::names_shown() {
        let gaps = CreatePopupMenu();
        for (i, name) in names::gap_names().into_iter().enumerate() {
            menu::item(gaps, 72 + i, "\u{E8A9}", name, names::gap() == names::GAPS[i]);
        }
        menu::submenu(view, "\u{E8A9}", names::gap_label(), gaps);
    }
    menu::item(view, 67, "\u{E8D2}", super::shadow::label(), super::shadow::desktop_label_shadows());
    menu::item(view, 11, "\u{E80A}", t!("Выровнять значки", "Arrange icons", ar: "ترتيب الرموز", ja: "アイコンの整列", pt: "Alinhar ícones", zh: "排列图标", es: "Organizar íconos", de: "Symbole anordnen", fr: "Organiser les icônes", tr: "Simgeleri düzenle", tw: "排列圖示", uk: "Упорядкувати значки", pl: "Rozmieść ikony"), false);
    menu::item(view, 69, "\u{E8CB}", t!("Динамическая автосортировка", "Dynamic auto-sort", de: "Dynamische automatische Sortierung", es: "Orden automático dinámico", zh: "动态自动排序", tw: "動態自動排序", pl: "Dynamiczne sortowanie automatyczne"), desk::autosort::enabled());
    let lbl = if icons_hidden() { t!("Показать значки рабочего стола", "Show desktop icons", ar: "إظهار رموز سطح المكتب", ja: "デスクトップ アイコンを表示", pt: "Mostrar ícones da área de trabalho", zh: "显示桌面图标", es: "Mostrar íconos del escritorio", de: "Desktopsymbole anzeigen", fr: "Afficher les icônes du bureau", tr: "Masaüstü simgelerini göster", tw: "顯示桌面圖示", uk: "Показувати значки робочого стола", pl: "Pokaż ikony pulpitu") } else { t!("Скрыть значки рабочего стола", "Hide desktop icons", ar: "إخفاء رموز سطح المكتب", ja: "デスクトップ アイコンを非表示", pt: "Ocultar ícones da área de trabalho", zh: "隐藏桌面图标", es: "Ocultar íconos del escritorio", de: "Desktopsymbole ausblenden", fr: "Masquer les icônes du bureau", tr: "Masaüstü simgelerini gizle", tw: "隱藏桌面圖示", uk: "Приховати значки робочого стола", pl: "Ukryj ikony pulpitu") };
    menu::item(view, 7, "\u{E7B3}", lbl, false);
    menu::item(view, 45, "\u{E74D}", t!("Показать корзину", "Show Recycle Bin", ar: "إظهار سلة المحذوفات", ja: "ごみ箱を表示", pt: "Mostrar Lixeira", zh: "显示回收站", es: "Mostrar Papelera de reciclaje", de: "Papierkorb anzeigen", fr: "Afficher la Corbeille", tr: "Geri Dönüşüm Kutusu'nu göster", tw: "顯示資源回收筒", ko: "휴지통 표시", uk: "Показати Кошик", pl: "Pokaż Kosz"), bin_shown());
    menu::item(view, 68, "\u{E7F4}", t!("Показать системные значки", "Show system icons", ja: "システム アイコンを表示", pt: "Mostrar ícones do sistema", zh: "显示系统图标", es: "Mostrar iconos del sistema", de: "Systemsymbole anzeigen", fr: "Afficher les icônes système", tr: "Sistem simgelerini göster", tw: "顯示系統圖示", ko: "시스템 아이콘 표시", uk: "Показати системні значки", pl: "Pokaż ikony systemowe"), system_icons_shown());
    menu::item(view, 63, "\u{E74D}", ask_delete::label(), ask_delete::on());
    menu::item(view, 70, "\u{E74D}", ask_delete::permanent_default_label(), ask_delete::permanent_default_yes());
    menu::item(view, ICONS_ONLY as usize, "\u{E8A5}", icons_only::label(), icons_only::on());
    menu::item(view, SHORTCUT_ARROWS as usize, "\u{E8A7}", desk_arrow::label(), desk_arrow::shown());
    let program = folder_program();
    menu::item(view, 64, "\u{E8B7}", &folder_program_label(program.as_deref()), program.is_some());
    menu::item(view, 57, "\u{E712}", full_menu_label(), full_menu_marker().exists());
    menu::submenu(m, "\u{E890}", t!("Просмотр", "View", ar: "عرض", ja: "表示", pt: "Exibir", zh: "查看", es: "Ver", de: "Ansicht", fr: "Affichage", tr: "Görünüm", tw: "檢視", uk: "Перегляд", pl: "Widok"), view);
    layouts_menu.append(m, layouts::Store::local());
    apps.append(m);
    menu::sep(m);
    menu::item(m, 4, "\u{E72C}", t!("Обновить", "Refresh", ar: "التحديث", ja: "最新の情報に更新", pt: "Atualizar", zh: "刷新", es: "Actualizar", de: "Aktualisieren", fr: "Actualiser", tr: "Yenile", tw: "重新整理", uk: "Оновити", pl: "Odśwież"), false);
    menu::item(m, 5, "\u{E946}", t!("Свойства", "Properties", ar: "خصائص", ja: "プロパティ", pt: "Propriedades", zh: "属性", es: "Propiedades", de: "Eigenschaften", fr: "Propriétés", tr: "Özellikler", tw: "內容", uk: "Властивості", pl: "Właściwości"), false);
    menu::sep(m);
    menu::item(m, 56, "\u{E710}", t!("Создать группу", "New fence", ja: "フェンスを新規作成", pt: "Nova cerca", zh: "新建收纳格", es: "Nueva valla", de: "Neuer Fence", fr: "Nouvelle fence", tr: "Yeni çit", tw: "新建收納格", ko: "새 펜스", uk: "Новий фенс", pl: "Nowa zagroda"), false);
    menu::sep(m);
    menu::item(m, 35, "\u{E7F4}", t!("Параметры экрана", "Display settings", ar: "إعدادات العرض", ja: "ディスプレイ設定", pt: "Configurações de exibição", zh: "显示设置", es: "Configuración de pantalla", de: "Anzeigeeinstellungen", fr: "Paramètres d’affichage", tr: "Ekran ayarları", tw: "顯示設定", uk: "Параметри екрана", pl: "Ustawienia ekranu"), false);
    menu::item(m, 36, "\u{E771}", t!("Персонализация", "Personalize", ar: "إضفاء طابع شخصي", ja: "個人用設定", pt: "Personalizar", zh: "个性化", es: "Personalizar", de: "Anpassen", fr: "Personnaliser", tr: "Kişiselleştir", tw: "個人化", uk: "Персоналізація", pl: "Personalizuj"), false);
    let id = menu::track_at(h, m, at);
    if apps.run(h, id) || choices.run_at(h, id, at) { return; }
    let dir = cur_dir();
    match id {
        90 | 91 | 1000.. => return layouts_menu.run(h, id),
        69 => {
            if desk::autosort::enabled() { desk::autosort::disable(); return; }
            let list = ST.with_borrow(|st| st.list);
            let before = desk::snapshot(list).0;
            if !layouts::before_arrange(h) { return; }
            let rule = desk::autosort::enable();
            SORT_COL.store(rule.col, Relaxed);
            SORT_ASC.store(rule.asc, Relaxed);
            reload();
            let after = desk::snapshot(list).0;
            super::undo::record_layout(before, after);
            return;
        }
        7 => return set_icons_hidden(!icons_hidden()), // the list is still filled: no reload (#267)
        45 => toggle_bin_hidden(), // the reload below adds or removes the Recycle Bin row (#1073)
        68 => toggle_sysicons(), // the reload below adds or removes the system rows
        56 => { fences::create(h, Some(at)); return; } // a new fence next to the pointer
        63 => return ask_delete::flip(),
        70 => return ask_delete::flip_permanent_default(),
        ICONS_ONLY => return icons_only::flip(),
        SHORTCUT_ARROWS => return desk_arrow::flip(h),
        57 => return flip_marker(&full_menu_marker()),
        64 => return switch_folder_program(h),
        17 => open_cmd(&dir),
        33 | 34 => return open_admin(h, &dir, id == 34),
        35 => return serene_common::settings::open("ms-settings:display"),
        36 => return serene_common::settings::open("ms-settings:personalization"),
        18 => open_term(h, &dir),
        19 => open_code(h, std::slice::from_ref(&dir)),
        40..=43 => set_desktop_scale(DESKTOP_SIZES[id as usize - 40]), // keep saved icon positions, mapped to the new grid
        60..=62 => set_desktop_label_size(LABEL_SIZES[id as usize - 60]),
        71 => names::toggle_names(),
        72..=74 => names::set_gap(names::GAPS[id as usize - 72]),
        67 => return super::shadow::toggle(h, ST.with_borrow(|st| st.list)),
        8..=12 => { // the saved cells are dropped: reload lays every icon out again, down the columns in sort order
            let list = ST.with_borrow(|st| st.list);
            let before = desk::snapshot(list).0;
            if !layouts::before_arrange(h) { return; }
            if let Some(col) = listing::desk_sort_col(id) { SORT_COL.store(col, Relaxed); SORT_ASC.store(true, Relaxed); }
            desk::autosort::note_sort(listing::desk_sort_col(id), true);
            reload();
            let after = desk::snapshot(list).0;
            super::undo::record_layout(before, after);
            return;
        }
        3 => return paste_here(h, &dir),
        48 => {
            paste_shortcuts(h, &dir);
            reload();
            return;
        }
        28 => return undo_last(h),
        29 => return redo_last(h),
        5 => properties(&dir),
        _ => {}
    }
    if id != 0 { reload(); }
}

fn large_label() -> &'static str { t!("Крупные значки", "Large icons", ar: "أيقونات كبيرة", ja: "大きいアイコン", pt: "Ícones grandes", zh: "大图标", es: "Íconos grandes", de: "Große Symbole", fr: "Grandes icônes", tr: "Büyük simgeler", tw: "大圖示", ko: "큰 아이콘", uk: "Великі значки", pl: "Duże ikony") }
fn medium_label() -> &'static str { t!("Обычные значки", "Medium icons", ar: "أيقونات متوسطة", ja: "中アイコン", pt: "Ícones médios", zh: "中等图标", es: "Íconos medianos", de: "Mittelgroße Symbole", fr: "Icônes moyennes", tr: "Orta boy simgeler", tw: "中圖示", ko: "보통 아이콘", uk: "Звичайні значки", pl: "Średnie ikony") }
fn small_label() -> &'static str { t!("Мелкие значки", "Small icons", ar: "أيقونات صغيرة", ja: "小さいアイコン", pt: "Ícones pequenos", zh: "小图标", es: "Íconos pequeños", de: "Kleine Symbole", fr: "Petites icônes", tr: "Küçük simgeler", tw: "小圖示", ko: "작은 아이콘", uk: "Дрібні значки", pl: "Małe ikony") }
