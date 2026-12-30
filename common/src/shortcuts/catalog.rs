//! Tool and action catalog, default bindings, table parsing/formatting, and conflict checks.
use super::{MOD_ALT, MOD_CONTROL, MOD_SHIFT, MOD_WIN, Shortcut, sc};
use crate::t;
use std::path::PathBuf;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tool {
    Search,
    Serenebar,
    Explorer,
    TaskMgr,
}

pub const TOOLS: [Tool; 4] = [Tool::Search, Tool::Serenebar, Tool::Explorer, Tool::TaskMgr];

pub(crate) fn program_file(rel: &str) -> PathBuf {
    PathBuf::from(crate::launch::program_files_dir()).join(rel)
}

pub(crate) fn pf(rel: &str) -> bool {
    program_file(rel).is_file()
}

fn user_bin(exe: &str) -> bool {
    std::env::var_os("LOCALAPPDATA").is_some_and(|p| PathBuf::from(p).join(r"serene-setup\bin").join(exe).is_file())
}

impl Tool {
    pub fn id(self) -> &'static str {
        match self {
            Tool::Search => "serene-search",
            Tool::Serenebar => "serenebar",
            Tool::Explorer => "serene-desktop",
            Tool::TaskMgr => "serene-tasks",
        }
    }
    pub fn from_id(s: &str) -> Option<Tool> {
        TOOLS.into_iter().find(|t| t.id().eq_ignore_ascii_case(s.trim()))
    }
    pub fn name(self) -> &'static str {
        match self {
            Tool::Search => t!("Поиск (serene-search)", "Search (serene-search)", ar: "البحث (serene-search)", ja: "検索 (serene-search)", pt: "Pesquisa (serene-search)", zh: "文件搜索 (serene-search)", es: "Búsqueda (serene-search)", tw: "檔案搜尋 (serene-search)", uk: "Пошук (serene-search)", fr: "Recherche (serene-search)", de: "Suche (serene-search)", tr: "Arama (serene-search)", pl: "Wyszukiwanie (serene-search)"),
            Tool::Serenebar => t!("Панель и рабочий стол (serenebar)", "Bar and desktop (serenebar)", ar: "الشريط وسطح المكتب (serenebar)", ja: "バーとデスクトップ (serenebar)", pt: "Barra e área de trabalho (serenebar)", zh: "任务栏与桌面 (serenebar)", es: "Barra y escritorio (serenebar)", tw: "工作列與桌面 (serenebar)", uk: "Панель і робочий стіл (serenebar)", fr: "Barre et bureau (serenebar)", de: "Leiste und Desktop (serenebar)", tr: "Çubuk ve masaüstü (serenebar)", pl: "Pasek i pulpit (serenebar)"),
            Tool::Explorer => t!("Рабочий стол (serene-desktop)", "Desktop (serene-desktop)", ar: "سطح المكتب (serene-desktop)", ja: "デスクトップ (serene-desktop)", pt: "Área de trabalho (serene-desktop)", zh: "桌面 (serene-desktop)", cs: "Plocha (serene-desktop)", es: "Escritorio (serene-desktop)", de: "Desktop (serene-desktop)", fr: "Bureau (serene-desktop)", tr: "Masaüstü (serene-desktop)", tw: "桌面 (serene-desktop)", ko: "바탕 화면 (serene-desktop)", uk: "Робочий стіл (serene-desktop)", pl: "Pulpit (serene-desktop)"),
            Tool::TaskMgr => t!("Диспетчер задач (serenetasks)", "Task manager (serenetasks)", ar: "إدارة المهام (serenetasks)", ja: "タスクマネージャー (serenetasks)", pt: "Gerenciador de tarefas (serenetasks)", zh: "任务管理器 (serenetasks)", es: "Administrador de tareas (serenetasks)", tw: "工作管理員 (serenetasks)", uk: "Диспетчер завдань (serenetasks)", fr: "Gestionnaire des tâches (serenetasks)", de: "Task-Manager (serenetasks)", tr: "Görev yöneticisi (serenetasks)", pl: "Menedżer zadań (serenetasks)"),
        }
    }
    pub fn glyph(self) -> &'static str {
        match self {
            Tool::Search => "\u{E721}",
            Tool::Serenebar => "\u{E700}",
            Tool::Explorer => "\u{E8B7}",
            Tool::TaskMgr => "\u{E9D9}",
        }
    }
    /// COLORREF, the same as the installer's tiles.
    pub fn color(self) -> u32 {
        let c = |r: u32, g: u32, b: u32| r | g << 8 | b << 16;
        match self {
            Tool::Search => c(10, 132, 255),
            Tool::Serenebar => c(94, 92, 230),
            Tool::Explorer => c(255, 159, 10),
            Tool::TaskMgr => c(48, 209, 88),
        }
    }
    pub fn is_installed(self) -> bool {
        match self {
            Tool::Search => pf(r"serene-index\serene-index.exe") || pf(r"serene-index\serene-launcher.exe"),
            Tool::Serenebar => pf(r"serenebar\serenebar.exe") || user_bin("serenebar.exe") || !crate::proc::pids("serenebar.exe").is_empty(),
            Tool::Explorer => pf(r"serene-desktop\serene-desktop.exe") || user_bin("serene-desktop.exe"),
            Tool::TaskMgr => pf(r"serenetasks\serene-tasks.exe"),
        }
    }
}

macro_rules! actions {
    ($( $v:ident, $id:literal, $tool:ident, $global:literal, ($m:expr, $k:expr), ($ru:literal, $en:literal, $ja:literal, $pt:literal, $zh:literal, $tw:literal, $uk:literal, $es:literal, $fr:literal, $de:literal, $tr:literal, $ar:literal, $pl:literal); )*) => {
        #[derive(Clone, Copy, PartialEq, Eq, Debug)]
        #[repr(usize)]
        pub enum Action { $($v),* }
        pub const ALL: [Action; [$(Action::$v),*].len()] = [$(Action::$v),*];
        impl Action {
            pub fn id(self) -> &'static str { match self { $(Action::$v => $id),* } }
            pub fn tool(self) -> Tool { match self { $(Action::$v => Tool::$tool),* } }
            /// A system-wide hotkey (else it works in the program's window only).
            pub fn global(self) -> bool { match self { $(Action::$v => $global),* } }
            pub fn default(self) -> Shortcut { match self { $(Action::$v => sc($m, $k)),* } }
            pub fn label(self) -> &'static str { match self { $(Action::$v => t!($ru, $en, ja: $ja, pt: $pt, zh: $zh, es: $es, tw: $tw, uk: $uk, fr: $fr, de: $de, tr: $tr, ar: $ar, pl: $pl)),* } }
        }
    };
}

use {MOD_ALT as A, MOD_CONTROL as C, MOD_SHIFT as S, MOD_WIN as W};

actions! {
    SearchOpen, "search.open", Search, true, (A, 0x20), ("Открыть поиск", "Open search", "検索を開く", "Abrir pesquisa", "打开文件搜索", "開啟檔案搜尋", "Відкрити пошук", "Abrir búsqueda", "Ouvrir la recherche", "Suche öffnen", "Aramayı aç", "فتح البحث", "Otwórz wyszukiwanie");
    SearchWinS, "search.win_s", Search, true, (W, 0x53), ("Поиск (второй вариант)", "Open search (alternative)", "検索を開く（予備）", "Abrir pesquisa (alternativa)", "打开搜索（备用）", "開啟搜尋（備用）", "Відкрити пошук (запасний)", "Abrir búsqueda (alternativa)", "Ouvrir la recherche (autre)", "Suche öffnen (alternativ)", "Aramayı aç (alternatif)", "فتح البحث (بديل)", "Otwórz wyszukiwanie (alternatywnie)");
    SearchRun, "search.run", Search, true, (W, 0x52), ("Окно «Выполнить»", "Open Run", "「ファイル名を指定して実行」を開く", "Abrir Executar", "打开运行框", "開啟「執行」視窗", "Вікно «Виконати»", "Abrir Ejecutar", "Ouvrir Exécuter", "Ausführen öffnen", "Çalıştır'ı aç", "فتح «تشغيل»", "Otwórz okno Uruchamianie");
    SearchCopyPath, "search.copy_path", Search, false, (C | S, 0x43), ("Копировать путь", "Copy path", "パスをコピー", "Copiar caminho", "复制路径", "複製路徑", "Копіювати шлях", "Copiar ruta", "Copier le chemin", "Pfad kopieren", "Yolu kopyala", "نسخ المسار", "Kopiuj ścieżkę");
    SearchIndex, "search.index", Search, false, (C | S, 0x49), ("Добавить диск в индекс", "Index a drive", "ドライブにインデックスを作成", "Indexar unidade", "为驱动器创建索引", "為磁碟機建立索引", "Індексувати диск", "Indexar unidad", "Indexer un lecteur", "Laufwerk indizieren", "Sürücüyü dizine ekle", "فهرسة محرك أقراص", "Indeksuj dysk");
    ShellOpenFiles, "shell.open_files", Serenebar, true, (W, 0x45), ("Открыть файловый менеджер", "Open the file manager", "ファイルマネージャーを開く", "Abrir gerenciador de arquivos", "打开文件管理器", "開啟檔案管理員", "Відкрити файловий менеджер", "Abrir el administrador de archivos", "Ouvrir le gestionnaire de fichiers", "Dateimanager öffnen", "Dosya yöneticisini aç", "فتح مدير الملفات", "Otwórz menedżera plików");
    ShellShowDesktop, "shell.show_desktop", Serenebar, true, (W, 0x44), ("Показать рабочий стол", "Show the desktop", "デスクトップを表示", "Mostrar área de trabalho", "显示桌面", "顯示桌面", "Показати робочий стіл", "Mostrar el escritorio", "Afficher le bureau", "Desktop anzeigen", "Masaüstünü göster", "إظهار سطح المكتب", "Pokaż pulpit");
    ShellOpenSettings, "shell.open_settings", Serenebar, true, (W, 0x49), ("Открыть параметры", "Open settings", "設定を開く", "Abrir configurações", "打开设置", "開啟設定", "Відкрити параметри", "Abrir configuración", "Ouvrir les paramètres", "Einstellungen öffnen", "Ayarları aç", "فتح الإعدادات", "Otwórz ustawienia");
    ShellOpenTerminal, "shell.open_terminal", Serenebar, true, (W, 0x54), ("Открыть терминал", "Open terminal", "ターミナルを開く", "Abrir terminal", "打开终端", "開啟終端機", "Відкрити термінал", "Abrir terminal", "Ouvrir le terminal", "Terminal öffnen", "Terminali aç", "فتح الوحدة الطرفية", "Otwórz terminal");
    BarScreenshot, "serenebar.screenshot", Serenebar, true, (0, 0x2C), ("Снимок экрана", "Screenshot", "スクリーンショット", "Captura de tela", "屏幕截图", "螢幕擷取畫面", "Знімок екрана", "Captura de pantalla", "Capture d’écran", "Bildschirmfoto", "Ekran görüntüsü", "لقطة الشاشة", "Zrzut ekranu");
    BarSnip, "serenebar.snip", Serenebar, true, (W | S, 0x53), ("Снимок области экрана", "Screen region snip", "画面の領域切り取り", "Captura de área da tela", "区域截图", "區域螢幕擷取", "Знімок ділянки екрана", "Captura de región de pantalla", "Capture d’une zone de l’écran", "Bildschirmausschnitt", "Ekran alanı yakalama", "قص منطقة من الشاشة", "Wycinek ekranu");
    BarPinClipboard, "serenebar.pinclip", Serenebar, true, (0, 0), ("Закрепить из буфера", "Pin clipboard", "貼り付けを固定", "Fixar área de transferência", "剪贴板贴图", "貼出剪貼簿內容", "Закріпити вміст буфера обміну", "Fijar portapapeles", "Épingler le presse-papiers", "Zwischenablage anheften", "Panoyu sabitle", "تثبيت الحافظة", "Przypnij schowek");
    BarPinsVisible, "serenebar.pinsvisible", Serenebar, true, (0, 0), ("Показать или скрыть снимки", "Show or hide pins", "貼り付けの表示", "Mostrar ou ocultar imagens", "隐藏或显示全部贴图", "顯示或隱藏所有貼圖", "Показати або приховати закріплені знімки", "Mostrar u ocultar imágenes fijadas", "Afficher ou masquer les épingles", "Angeheftetes ein- oder ausblenden", "Sabitlenenleri göster veya gizle", "إظهار العناصر المثبّتة أو إخفاؤها", "Pokaż lub ukryj przypięte");
    BarPinsPass, "serenebar.pinspass", Serenebar, true, (0, 0), ("Пропускать щелчки", "Toggle pin click-through", "クリック透過", "Ignorar cliques", "切换贴图鼠标穿透", "切換貼圖滑鼠穿透", "Увімкнути або вимкнути пропускання клацань", "Alternar clics a través en imágenes fijadas", "Clics à travers les épingles", "Durch Angeheftetes klicken", "Sabitlenenlerin içinden tıklama", "تبديل النقر عبر العنصر المثبت", "Przełącz przepuszczanie kliknięć przez przypięte");
    BarRecord, "serenebar.record", Serenebar, true, (W | S, 0x52), ("Запись экрана", "Screen recording", "画面録画", "Gravação de tela", "屏幕录制", "螢幕錄製", "Запис екрана", "Grabación de pantalla", "Enregistrement de l’écran", "Bildschirmaufnahme", "Ekran kaydı", "تسجيل الشاشة", "Nagrywanie ekranu");
    BarClip, "serenebar.clipboard", Serenebar, true, (W, 0x56), ("История буфера обмена", "Clipboard history", "クリップボード履歴", "Histórico da área de transferência", "剪贴板历史", "剪貼簿歷程記錄", "Історія буфера обміну", "Historial del portapapeles", "Historique du presse-papiers", "Zwischenablageverlauf", "Pano geçmişi", "سجل الحافظة", "Historia schowka");
    BarEmoji, "serenebar.emoji", Serenebar, true, (W, 0xBE), ("Панель эмодзи", "Emoji picker", "絵文字ピッカー", "Seletor de emojis", "表情符号面板", "表情符號面板", "Панель емоджі", "Selector de emojis", "Sélecteur d’emojis", "Emoji-Auswahl", "Emoji seçici", "منتقي الرموز التعبيرية", "Selektor emoji");
    BarPowerMenu, "serenebar.power_menu", Serenebar, true, (W, 0x58), ("Меню опытного пользователя", "Power-user menu", "パワーユーザーメニュー", "Menu avançado", "高级用户菜单", "進階使用者選單", "Меню досвідченого користувача", "Menú de usuario avanzado", "Menu Win+X", "Win+X-Menü", "Win+X menüsü", "قائمة المستخدم المتقدم", "Menu użytkownika zaawansowanego");
    BarToggle, "serenebar.toggle", Serenebar, true, (0, 0), ("Показать или скрыть панель задач", "Show or hide the taskbar", "タスクバーの表示 / 非表示", "Mostrar ou ocultar a barra de tarefas", "显示或隐藏任务栏", "顯示或隱藏工作列", "Показати або приховати панель завдань", "Mostrar u ocultar la barra de tareas", "Afficher ou masquer la barre des tâches", "Taskleiste ein- oder ausblenden", "Görev çubuğunu göster veya gizle", "إظهار شريط المهام أو إخفاؤه", "Pokaż lub ukryj pasek zadań");
    BarTile, "serenebar.tile", Serenebar, true, (W | A, 0x54), ("Разложить окна плиткой", "Tile the open windows", "開いているウィンドウを並べる", "Organizar janelas lado a lado", "平铺打开的窗口", "並排開啟的視窗", "Розкласти вікна плиткою", "Organizar en mosaico las ventanas abiertas", "Répartir les fenêtres ouvertes", "Offene Fenster anordnen", "Açık pencereleri döşe", "ترتيب النوافذ المفتوحة جنبًا إلى جنب", "Ułóż otwarte okna w kafelki");
    BarAlwaysOnTop, "serenebar.always_on_top", Serenebar, true, (W | C, 0x54), ("Поверх всех окон", "Always on top", "常に手前に表示", "Sempre no topo", "窗口置顶", "視窗置頂", "Поверх усіх вікон", "Siempre visible", "Toujours au premier plan", "Immer im Vordergrund", "Her zaman üstte", "دائمًا في المقدمة", "Zawsze na wierzchu");
    BarSnapLeft, "serenebar.snap_left", Serenebar, true, (W, 0x25), ("Закрепить окно слева", "Snap window left", "ウィンドウを左にスナップ", "Ajustar janela à esquerda", "将窗口贴靠到左侧", "將視窗貼齊左側", "Закріпити вікно ліворуч", "Acoplar ventana a la izquierda", "Ancrer la fenêtre à gauche", "Fenster links andocken", "Pencereyi sola yasla", "إرساء النافذة لليسار", "Przyciągnij okno do lewej");
    BarSnapRight, "serenebar.snap_right", Serenebar, true, (W, 0x27), ("Закрепить окно справа", "Snap window right", "ウィンドウを右にスナップ", "Ajustar janela à direita", "将窗口贴靠到右侧", "將視窗貼齊右側", "Закріпити вікно праворуч", "Acoplar ventana a la derecha", "Ancrer la fenêtre à droite", "Fenster rechts andocken", "Pencereyi sağa yasla", "إرساء النافذة لليمين", "Przyciągnij okno do prawej");
    BarSnapUp, "serenebar.snap_up", Serenebar, true, (W, 0x26), ("Развернуть / вверх", "Snap window up / maximize", "ウィンドウを上にスナップ / 最大化", "Ajustar janela acima / maximizar", "将窗口贴靠到上方 / 最大化", "將視窗貼齊上方 / 最大化", "Розгорнути / вгору", "Acoplar ventana arriba / maximizar", "Ancrer la fenêtre en haut / agrandir", "Fenster oben andocken / maximieren", "Pencereyi yukarı yasla / büyüt", "إرساء النافذة لأعلى / تكبير", "Przyciągnij okno do góry / maksymalizuj");
    BarSnapDown, "serenebar.snap_down", Serenebar, true, (W, 0x28), ("Свернуть / вниз", "Snap window down / minimize", "ウィンドウを下にスナップ / 最小化", "Ajustar janela abaixo / minimizar", "将窗口贴靠到下方 / 最小化", "將視窗貼齊下方 / 最小化", "Згорнути / вниз", "Acoplar ventana abajo / minimizar", "Ancrer la fenêtre en bas / réduire", "Fenster unten andocken / minimieren", "Pencereyi aşağı yasla / küçült", "إرساء النافذة لأسفل / تصغير", "Przyciągnij okno do dołu / minimalizuj");
    BarMoveLeftMonitor, "serenebar.move_monitor_left", Serenebar, true, (W | S, 0x25), ("Переместить окно на левый монитор", "Move window to left monitor", "ウィンドウを左のモニターへ移動", "Mover janela para o monitor à esquerda", "将窗口移至左侧显示器", "將視窗移至左側顯示器", "Перемістити вікно на лівий монітор", "Mover la ventana al monitor izquierdo", "Déplacer la fenêtre vers l’écran de gauche", "Fenster auf den linken Monitor verschieben", "Pencereyi soldaki ekrana taşı", "نقل النافذة إلى الشاشة اليسرى", "Przenieś okno na lewy monitor");
    BarMoveRightMonitor, "serenebar.move_monitor_right", Serenebar, true, (W | S, 0x27), ("Переместить окно на правый монитор", "Move window to right monitor", "ウィンドウを右のモニターへ移動", "Mover janela para o monitor à direita", "将窗口移至右侧显示器", "將視窗移至右側顯示器", "Перемістити вікно на правий монітор", "Mover la ventana al monitor derecho", "Déplacer la fenêtre vers l’écran de droite", "Fenster auf den rechten Monitor verschieben", "Pencereyi sağdaki ekrana taşı", "نقل النافذة إلى الشاشة اليمنى", "Przenieś okno na prawy monitor");
    BarMinimizeAll, "serenebar.minimize_all", Serenebar, true, (W, 0x4D), ("Свернуть все окна", "Minimize all windows", "すべてのウィンドウを最小化", "Minimizar todas as janelas", "最小化所有窗口", "最小化所有視窗", "Згорнути всі вікна", "Minimizar todas las ventanas", "Réduire toutes les fenêtres", "Alle Fenster minimieren", "Tüm pencereleri küçült", "تصغير جميع النوافذ", "Zminimalizuj wszystkie okna");
    BarRestoreAll, "serenebar.restore_all", Serenebar, true, (W | S, 0x4D), ("Восстановить свёрнутые окна", "Restore minimized windows", "最小化したウィンドウを元に戻す", "Restaurar janelas minimizadas", "还原已最小化的窗口", "還原已最小化的視窗", "Відновити згорнуті вікна", "Restaurar ventanas minimizadas", "Restaurer les fenêtres réduites", "Minimierte Fenster wiederherstellen", "Küçültülen pencereleri geri yükle", "استعادة النوافذ المصغرة", "Przywróć zminimalizowane okna");
    BarMinimizeOthers, "serenebar.minimize_others", Serenebar, true, (W, 0x24), ("Свернуть остальные окна", "Minimize all other windows", "他のすべてのウィンドウを最小化", "Minimizar todas as outras janelas", "最小化其他所有窗口", "最小化其他所有視窗", "Згорнути решту вікон", "Minimizar las demás ventanas", "Réduire toutes les autres fenêtres", "Alle anderen Fenster minimieren", "Diğer tüm pencereleri küçült", "تصغير جميع النوافذ الأخرى", "Zminimalizuj wszystkie inne okna");
    BarHdr, "serenebar.hdr", Serenebar, true, (W | A, 0x42), ("Включить или выключить HDR", "Turn HDR on or off", "HDR のオン/オフ", "Ativar ou desativar o HDR", "打开或关闭 HDR", "開啟或關閉 HDR", "Увімкнути або вимкнути HDR", "Activar o desactivar HDR", "Activer ou désactiver le HDR", "HDR ein- oder ausschalten", "HDR'yi aç veya kapat", "تشغيل HDR أو إيقافه", "Włącz lub wyłącz HDR");
    Desktop1, "shell.desktop_1", Serenebar, true, (W | C, 0x31), ("Рабочий стол 1", "Switch to desktop 1", "デスクトップ 1 に切り替え", "Ir para área de trabalho 1", "切换到桌面 1", "切換至桌面 1", "Робочий стіл 1", "Cambiar al escritorio 1", "Aller au bureau 1", "Zu Desktop 1 wechseln", "Masaüstü 1'e geç", "التبديل إلى سطح المكتب 1", "Przełącz na pulpit 1");
    Desktop2, "shell.desktop_2", Serenebar, true, (W | C, 0x32), ("Рабочий стол 2", "Switch to desktop 2", "デスクトップ 2 に切り替え", "Ir para área de trabalho 2", "切换到桌面 2", "切換至桌面 2", "Робочий стіл 2", "Cambiar al escritorio 2", "Aller au bureau 2", "Zu Desktop 2 wechseln", "Masaüstü 2'ye geç", "التبديل إلى سطح المكتب 2", "Przełącz na pulpit 2");
    Desktop3, "shell.desktop_3", Serenebar, true, (W | C, 0x33), ("Рабочий стол 3", "Switch to desktop 3", "デスクトップ 3 に切り替え", "Ir para área de trabalho 3", "切换到桌面 3", "切換至桌面 3", "Робочий стіл 3", "Cambiar al escritorio 3", "Aller au bureau 3", "Zu Desktop 3 wechseln", "Masaüstü 3'e geç", "التبديل إلى سطح المكتب 3", "Przełącz na pulpit 3");
    DesktopPrev, "shell.desktop_prev", Serenebar, true, (W, 0xC0), ("Предыдущий рабочий стол", "Previous desktop", "前のデスクトップ", "Área de trabalho anterior", "上一个桌面", "上一個桌面", "Попередній робочий стіл", "Escritorio anterior", "Bureau précédent", "Vorheriger Desktop", "Önceki masaüstü", "سطح المكتب السابق", "Poprzedni pulpit");
    TilerToggle, "tiler.toggle", Serenebar, true, (W | A, 0x59), ("Тайлер: включить или выключить", "Tiler: on or off", "タイラー：オン / オフ", "Mosaico: ligar ou desligar", "自动平铺：开 / 关", "自動並排：開 / 關", "Тайлер: увімкнути або вимкнути", "Mosaico: activar o desactivar", "Mosaïque : activer ou désactiver", "Kacheln: ein oder aus", "Döşeme: aç veya kapat", "التبليط: تشغيل أو إيقاف", "Kafelki: włącz lub wyłącz");
    TilerLayout, "tiler.layout", Serenebar, true, (W | A, 0x20), ("Тайлер: сменить раскладку", "Tiler: next layout", "タイラー：レイアウト切替", "Mosaico: trocar layout", "自动平铺：切换布局", "自動並排：切換版面", "Тайлер: інше розташування", "Mosaico: cambiar diseño", "Mosaïque : disposition suivante", "Kacheln: nächste Anordnung", "Döşeme: sonraki düzen", "التبليط: التخطيط التالي", "Kafelki: następny układ");
    TilerFloat, "tiler.float", Serenebar, true, (W | A, 0x46), ("Тайлер: плавающее окно", "Tiler: float the window", "タイラー：ウィンドウを浮かせる", "Mosaico: janela flutuante", "自动平铺：窗口浮动", "自動並排：視窗浮動", "Тайлер: плаваюче вікно", "Mosaico: ventana flotante", "Mosaïque : fenêtre flottante", "Kacheln: Fenster schwebend", "Döşeme: pencereyi yüzdür", "التبليط: تعويم النافذة", "Kafelki: okno pływające");
    TilerFocusLeft, "tiler.focus_left", Serenebar, true, (W | A, 0x25), ("Тайлер: фокус влево", "Tiler: focus left", "タイラー：左へ移る", "Mosaico: foco à esquerda", "自动平铺：焦点左移", "自動並排：焦點左移", "Тайлер: фокус ліворуч", "Mosaico: foco a la izquierda", "Mosaïque : focus à gauche", "Kacheln: Fokus nach links", "Döşeme: odak sola", "التبليط: التركيز لليسار", "Kafelki: fokus w lewo");
    TilerFocusRight, "tiler.focus_right", Serenebar, true, (W | A, 0x27), ("Тайлер: фокус вправо", "Tiler: focus right", "タイラー：右へ移る", "Mosaico: foco à direita", "自动平铺：焦点右移", "自動並排：焦點右移", "Тайлер: фокус праворуч", "Mosaico: foco a la derecha", "Mosaïque : focus à droite", "Kacheln: Fokus nach rechts", "Döşeme: odak sağa", "التبليط: التركيز لليمين", "Kafelki: fokus w prawo");
    TilerFocusUp, "tiler.focus_up", Serenebar, true, (W | A, 0x26), ("Тайлер: фокус вверх", "Tiler: focus up", "タイラー：上へ移る", "Mosaico: foco acima", "自动平铺：焦点上移", "自動並排：焦點上移", "Тайлер: фокус вгору", "Mosaico: foco arriba", "Mosaïque : focus en haut", "Kacheln: Fokus nach oben", "Döşeme: odak yukarı", "التبليط: التركيز لأعلى", "Kafelki: fokus w górę");
    TilerFocusDown, "tiler.focus_down", Serenebar, true, (W | A, 0x28), ("Тайлер: фокус вниз", "Tiler: focus down", "タイラー：下へ移る", "Mosaico: foco abaixo", "自动平铺：焦点下移", "自動並排：焦點下移", "Тайлер: фокус вниз", "Mosaico: foco abajo", "Mosaïque : focus en bas", "Kacheln: Fokus nach unten", "Döşeme: odak aşağı", "التبليط: التركيز لأسفل", "Kafelki: fokus w dół");
    TilerMoveLeft, "tiler.move_left", Serenebar, true, (W | A | S, 0x25), ("Тайлер: окно влево", "Tiler: move window left", "タイラー：ウィンドウを左へ", "Mosaico: mover para a esquerda", "自动平铺：窗口左移", "自動並排：視窗左移", "Тайлер: вікно ліворуч", "Mosaico: mover a la izquierda", "Mosaïque : déplacer à gauche", "Kacheln: Fenster nach links", "Döşeme: pencereyi sola taşı", "التبليط: نقل النافذة لليسار", "Kafelki: przenieś okno w lewo");
    TilerMoveRight, "tiler.move_right", Serenebar, true, (W | A | S, 0x27), ("Тайлер: окно вправо", "Tiler: move window right", "タイラー：ウィンドウを右へ", "Mosaico: mover para a direita", "自动平铺：窗口右移", "自動並排：視窗右移", "Тайлер: вікно праворуч", "Mosaico: mover a la derecha", "Mosaïque : déplacer à droite", "Kacheln: Fenster nach rechts", "Döşeme: pencereyi sağa taşı", "التبليط: نقل النافذة لليمين", "Kafelki: przenieś okno w prawo");
    TilerMoveUp, "tiler.move_up", Serenebar, true, (W | A | S, 0x26), ("Тайлер: окно вверх", "Tiler: move window up", "タイラー：ウィンドウを上へ", "Mosaico: mover para cima", "自动平铺：窗口上移", "自動並排：視窗上移", "Тайлер: вікно вгору", "Mosaico: mover arriba", "Mosaïque : déplacer en haut", "Kacheln: Fenster nach oben", "Döşeme: pencereyi yukarı taşı", "التبليط: نقل النافذة لأعلى", "Kafelki: przenieś okno w górę");
    TilerMoveDown, "tiler.move_down", Serenebar, true, (W | A | S, 0x28), ("Тайлер: окно вниз", "Tiler: move window down", "タイラー：ウィンドウを下へ", "Mosaico: mover para baixo", "自动平铺：窗口下移", "自動並排：視窗下移", "Тайлер: вікно вниз", "Mosaico: mover abajo", "Mosaïque : déplacer en bas", "Kacheln: Fenster nach unten", "Döşeme: pencereyi aşağı taşı", "التبليط: نقل النافذة لأسفل", "Kafelki: przenieś okno w dół");
    TilerGapMore, "tiler.gap_more", Serenebar, true, (W | A, 0xBB), ("Тайлер: отступы больше", "Tiler: wider gaps", "タイラー：間隔を広げる", "Mosaico: aumentar espaços", "自动平铺：增大间距", "自動並排：加大間距", "Тайлер: більші відступи", "Mosaico: más separación", "Mosaïque : augmenter les marges", "Kacheln: größere Abstände", "Döşeme: boşlukları artır", "التبليط: مسافات أوسع", "Kafelki: większe odstępy");
    TilerGapLess, "tiler.gap_less", Serenebar, true, (W | A, 0xBD), ("Тайлер: отступы меньше", "Tiler: narrower gaps", "タイラー：間隔を狭める", "Mosaico: reduzir espaços", "自动平铺：减小间距", "自動並排：縮小間距", "Тайлер: менші відступи", "Mosaico: menos separación", "Mosaïque : réduire les marges", "Kacheln: kleinere Abstände", "Döşeme: boşlukları azalt", "التبليط: مسافات أضيق", "Kafelki: mniejsze odstępy");
    TilerPromote, "tiler.promote", Serenebar, true, (W | A, 0x0D), ("Тайлер: сделать главным", "Tiler: make it the main window", "タイラー：メインにする", "Mosaico: tornar principal", "自动平铺：设为主窗口", "自動並排：設為主視窗", "Тайлер: зробити головним", "Mosaico: hacer principal", "Mosaïque : définir comme principale", "Kacheln: zum Hauptfenster machen", "Döşeme: ana pencere yap", "التبليط: جعلها النافذة الرئيسية", "Kafelki: ustaw jako okno główne");
    TilerWider, "tiler.wider", Serenebar, true, (W | A, 0xDD), ("Тайлер: главное окно шире", "Tiler: larger main window", "タイラー：メインを広げる", "Mosaico: aumentar a principal", "自动平铺：扩大主窗口", "自動並排：放大主視窗", "Тайлер: ширше головне вікно", "Mosaico: agrandar la principal", "Mosaïque : agrandir la principale", "Kacheln: Hauptfenster größer", "Döşeme: ana pencereyi büyüt", "التبليط: تكبير النافذة الرئيسية", "Kafelki: większe okno główne");
    TilerNarrower, "tiler.narrower", Serenebar, true, (W | A, 0xDB), ("Тайлер: главное окно уже", "Tiler: smaller main window", "タイラー：メインを狭める", "Mosaico: reduzir a principal", "自动平铺：缩小主窗口", "自動並排：縮小主視窗", "Тайлер: вужче головне вікно", "Mosaico: reducir la principal", "Mosaïque : réduire la principale", "Kacheln: Hauptfenster kleiner", "Döşeme: ana pencereyi küçült", "التبليط: تصغير النافذة الرئيسية", "Kafelki: mniejsze okno główne");
    ExplorerNewFolder, "explorer.new_folder", Explorer, false, (C | S, 0x4E), ("Новая папка", "New folder", "新しいフォルダー", "Nova pasta", "新建文件夹", "新增資料夾", "Нова тека", "Nueva carpeta", "Nouveau dossier", "Neuer Ordner", "Yeni klasör", "مجلد جديد", "Nowy folder");
    ExplorerRename, "explorer.rename", Explorer, false, (0, 0x71), ("Переименовать", "Rename", "名前の変更", "Renomear", "重命名", "重新命名", "Перейменувати", "Renombrar", "Renommer", "Umbenennen", "Yeniden adlandır", "إعادة تسمية", "Zmień nazwę");
    ExplorerDelete, "explorer.delete", Explorer, false, (0, 0x2E), ("Удалить", "Delete", "削除", "Excluir", "删除", "刪除", "Видалити", "Eliminar", "Supprimer", "Löschen", "Sil", "حذف", "Usuń");
    ExplorerUndo, "explorer.undo", Explorer, false, (C, 0x5A), ("Отменить действие", "Undo", "元に戻す", "Desfazer", "撤销", "復原", "Скасувати дію", "Deshacer", "Annuler", "Rückgängig", "Geri al", "تراجع", "Cofnij");
    ExplorerRedo, "explorer.redo", Explorer, false, (C, 0x59), ("Повторить действие", "Redo", "やり直す", "Refazer", "重做", "重做", "Повторити дію", "Rehacer", "Rétablir", "Wiederholen", "Yinele", "إعادة", "Ponów");
    ExplorerCopyPath, "explorer.copy_path", Explorer, false, (C | S, 0x43), ("Копировать путь", "Copy path", "パスをコピー", "Copiar caminho", "复制路径", "複製路徑", "Копіювати шлях", "Copiar ruta", "Copier le chemin", "Pfad kopieren", "Yolu kopyala", "نسخ المسار", "Kopiuj ścieżkę");
    ExplorerPasteShortcut, "explorer.paste_shortcut", Explorer, false, (C | S, 0x56), ("Вставить ярлык", "Paste shortcut", "ショートカットの貼り付け", "Colar atalho", "粘贴快捷方式", "貼上捷徑", "Вставити ярлик", "Pegar acceso directo", "Coller le raccourci", "Verknüpfung einfügen", "Kısayol yapıştır", "لصق الاختصار", "Wklej skrót");
    ExplorerRefresh, "explorer.refresh", Explorer, false, (0, 0x74), ("Обновить", "Refresh", "更新", "Atualizar", "刷新", "重新整理", "Оновити", "Actualizar", "Actualiser", "Aktualisieren", "Yenile", "التحديث", "Odśwież");
    ExplorerProperties, "explorer.properties", Explorer, false, (A, 0x0D), ("Свойства", "Properties", "プロパティ", "Propriedades", "属性", "內容", "Властивості", "Propiedades", "Propriétés", "Eigenschaften", "Özellikler", "خصائص", "Właściwości");
    TaskmgrToggle, "taskmgr.toggle", TaskMgr, true, (C | A, 0x54), ("Показать диспетчер задач", "Show the task manager", "タスクマネージャーを表示", "Mostrar gerenciador de tarefas", "唤起任务管理器", "顯示工作管理員", "Показати диспетчер завдань", "Mostrar el administrador de tareas", "Afficher le gestionnaire des tâches", "Task-Manager anzeigen", "Görev yöneticisini göster", "إظهار إدارة المهام", "Pokaż menedżera zadań");
    TaskmgrSearch, "taskmgr.search", TaskMgr, false, (C, 0x46), ("Поиск процесса", "Search", "プロセス検索", "Pesquisar processo", "搜索进程", "搜尋處理程序", "Пошук процесу", "Buscar proceso", "Rechercher", "Suchen", "Ara", "البحث", "Szukaj");
    TaskmgrEndTask, "taskmgr.end_task", TaskMgr, false, (0, 0x2E), ("Снять задачу", "End task", "タスクの終了", "Finalizar tarefa", "结束任务", "結束工作", "Зняти завдання", "Finalizar tarea", "Fin de tâche", "Task beenden", "Görevi sonlandır", "إنهاء المهمة", "Zakończ zadanie");
    TaskmgrRefresh, "taskmgr.refresh", TaskMgr, false, (0, 0x74), ("Обновить", "Refresh", "更新", "Atualizar", "刷新", "重新整理", "Оновити", "Actualizar", "Actualiser", "Aktualisieren", "Yenile", "التحديث", "Odśwież");
}

pub type Table = [Shortcut; ALL.len()];

pub fn defaults() -> Table {
    ALL.map(Action::default)
}

/// The defaults with the lines of `text` laid over them. Junk lines and impossible combinations are skipped.
pub fn parse_table(text: &str) -> Table {
    let mut t = defaults();
    for l in text.lines() {
        let l = l.trim().trim_start_matches('\u{FEFF}');
        if l.starts_with('#') {
            continue;
        }
        let Some((id, v)) = l.split_once('=') else { continue };
        if let Some(a) = ALL.into_iter().find(|a| a.id() == id.trim()) {
            if let Some(s) = Shortcut::parse(v, a.global()) {
                t[a as usize] = s;
            }
        }
    }
    t
}

/// Only what differs from the defaults.
pub fn format_table(t: &Table) -> String {
    ALL.into_iter().filter(|a| t[*a as usize] != a.default()).map(|a| format!("{} = {}\n", a.id(), t[a as usize].format())).collect()
}

/// The shortcut that `sc` for `act` would collide with: another one on the same key that can fire at the same time
/// (a global one, or one of the same program).
pub fn conflict_for(act: Action, s: Shortcut, t: &Table, only_installed: bool) -> Option<Action> {
    if s.is_none() {
        return None;
    }
    ALL.into_iter().find(|&o| o != act && t[o as usize] == s && (act.global() || o.global() || act.tool() == o.tool()) && (!only_installed || o.tool().is_installed()))
}
