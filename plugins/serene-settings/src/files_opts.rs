//! The options of Serene Files on a page of their own. They are read from its settings file; a change is handed to the
//! program itself, which writes the file and follows it at once when a window is open.
use crate::*;
use std::{path::PathBuf, process::Command};

#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Opt { Switch(usize), Choice(usize), All }

/// The names in the settings file, and what counts while they are not in it.
const SWITCHES: [(&str, bool); 13] = [
    ("show_hidden", false),
    ("show_extensions", true),
    ("show_thumbnails", true),
    ("folder_sizes", true),
    ("show_checkboxes", false),
    ("single_click", false),
    ("double_click_up", false),
    ("archives_as_folders", false),
    ("sidebar_follow", false),
    ("one_tab_per_folder", true),
    ("double_click_closes_tab", false),
    ("confirm_recycle", false),
    ("warn_extension_change", true),
];
/// Lists; the values are in [`values`]. Not in the file: the program's own default.
const CHOICES: [&str; 3] = ["folders", "start_location", "new_tab"];

/// The values of a list as the file has them, and as they are shown.
fn values(key: &str) -> Vec<(&'static str, &'static str)> {
    match key {
        "folders" => vec![("first", t!("По направлению сортировки", "Follow the sort direction", ja: "並べ替えの向きに従う", pt: "Seguir a direção da ordem", zh: "跟随排序方向", cs: "Podle směru řazení", es: "Seguir el sentido del orden", de: "Der Sortierrichtung folgen", fr: "Suivre le sens du tri", tw: "跟著排序方向", ko: "정렬 방향을 따름", uk: "За напрямком сортування", pl: "Zgodnie z kierunkiem sortowania")), ("always_first", t!("Всегда первыми", "Always first", ja: "常に先頭", pt: "Sempre primeiro", zh: "永远在最前面", cs: "Vždy první", es: "Siempre primero", de: "Immer zuerst", fr: "Toujours en premier", tw: "永遠在最前面", ko: "항상 맨 앞", uk: "Завжди першими", pl: "Zawsze na początku")), ("mixed", t!("Вместе с файлами", "Mixed with files", ja: "ファイルと混在", pt: "Misturadas com os arquivos", zh: "和文件一起排", cs: "Smíchané se soubory", es: "Mezcladas con los archivos", de: "Mit Dateien gemischt", fr: "Mêlés aux fichiers", tw: "和檔案一起排", ko: "파일과 섞기", uk: "Разом із файлами", pl: "Wymieszane z plikami"))],
        "start_location" => vec![("home_page", t!("Главная", "Home", ja: "ホーム", pt: "Página Inicial", zh: "主页", cs: "Úvodní stránka", es: "Inicio", de: "Start", fr: "Accueil", tw: "首頁", ko: "홈", uk: "Головна", pl: "Strona główna")), ("home", t!("Папку пользователя", "User folder", ja: "ユーザーフォルダー", pt: "Pasta do usuário", zh: "用户文件夹", cs: "Uživatelská složka", es: "Carpeta de usuario", de: "Benutzerordner", fr: "Dossier utilisateur", tw: "使用者資料夾", ko: "사용자 폴더", uk: "Папка користувача", pl: "Folder użytkownika")), ("last_folder", t!("Последнее расположение", "Last location", ja: "前回の場所", pt: "Último local", zh: "上次的位置", cs: "Poslední umístění", es: "Última ubicación", de: "Letzter Ort", fr: "Dernier emplacement", tw: "上次的位置", ko: "마지막 위치", uk: "Останнє розташування", pl: "Ostatnia lokalizacja")), ("last_session", t!("Вкладки прошлого сеанса", "Last tabs", ja: "前回のタブ", pt: "Últimas guias", zh: "上次的标签页", cs: "Poslední karty", es: "Últimas pestañas", de: "Zuletzt geöffnete Registerkarten", fr: "Derniers onglets", tw: "上次的分頁", ko: "마지막 탭", uk: "Останні вкладки", pl: "Ostatnie karty"))],
        "new_tab" => vec![("go_to_folder", t!("Перейти к папке", "Go to folder", ja: "フォルダーへ移動", pt: "Ir para a pasta", zh: "转到文件夹", cs: "Přejít do složky", es: "Ir a la carpeta", de: "Zu Ordner wechseln", fr: "Aller au dossier", tw: "前往資料夾", ko: "폴더로 이동", uk: "Перейти до папки", pl: "Przejdź do folderu")), ("home", t!("Новая вкладка с главной страницей", "New tab with Home", ja: "ホームで新しいタブ", pt: "Nova guia com a Página Inicial", zh: "新标签页打开主页", cs: "Nová karta s úvodní stránkou", es: "Nueva pestaña con Inicio", de: "Neue Registerkarte mit Start", fr: "Nouvel onglet avec Accueil", tw: "新分頁開首頁", ko: "홈으로 새 탭 열기", uk: "Нова вкладка з Головною", pl: "Nowa karta ze stroną główną"))],
        _ => vec![],
    }
}

fn exe() -> PathBuf { PathBuf::from(serene_common::launch::program_files_dir()).join(r"serene-files\serene-files.exe") }

pub(crate) fn installed() -> bool { exe().is_file() }

/// What the settings file says about `key`. A key of a deeper level is not one of ours, but a list of ours never has the same name.
fn saved(key: &str) -> Option<String> {
    let file = PathBuf::from(std::env::var_os("APPDATA")?).join(r"Serene Files\settings.json");
    value_of(&std::fs::read_to_string(file).ok()?, key)
}

/// The value of a top-level `"key": value` in the text, without quotes: the file has one line for each.
fn value_of(json: &str, key: &str) -> Option<String> {
    let start = format!("  \"{key}\":");
    let line = json.lines().find_map(|l| l.strip_prefix(&start))?;
    Some(line.trim().trim_end_matches(',').trim_matches('"').to_string())
}

fn is_on<const I: usize>() -> Option<bool> {
    let (key, default) = SWITCHES[I];
    installed().then(|| saved(key).map_or(default, |v| v == "true"))
}

fn at(key: &str) -> Option<usize> {
    let now = saved(key);
    let all = values(key);
    match now {
        Some(now) => all.iter().position(|v| v.0 == now),
        None => all.iter().position(|v| v.0 == "home" && key == "start_location").or(Some(0)),
    }
}

fn chosen<const I: usize>() -> String { at(CHOICES[I]).map(|i| values(CHOICES[I])[i].1.to_string()).unwrap_or_default() }

pub(crate) fn choices(opt: Opt) -> Option<(Vec<String>, Option<usize>)> {
    let Opt::Choice(i) = opt else { return None };
    Some((values(CHOICES[i]).iter().map(|v| v.1.to_string()).collect(), at(CHOICES[i])))
}

/// A click: `pick` is the entry of a list.
pub(crate) fn apply(opt: Opt, pick: Option<usize>) {
    let args = match opt {
        Opt::Switch(i) => {
            let (key, default) = SWITCHES[i];
            vec!["--set".to_string(), key.into(), (!saved(key).map_or(default, |v| v == "true")).to_string()]
        }
        Opt::Choice(i) => {
            let Some(value) = pick.and_then(|p| values(CHOICES[i]).into_iter().nth(p)) else { return };
            vec!["--set".to_string(), CHOICES[i].into(), value.0.into()]
        }
        Opt::All => vec!["--settings".into()],
    };
    std::thread::spawn(move || {
        if opt == Opt::All {
            let _ = serene_common::launch::executable_args(&exe(), &["--settings"]);
            return;
        }
        let done = Command::new(exe()).args(&args).status();
        if !done.is_ok_and(|s| s.success()) {
            note(t!("Файловый менеджер не ответил", "The file manager did not answer", ar: "لم يستجب مدير الملفات", ja: "ファイル マネージャーが応答しませんでした", pt: "O gerenciador de arquivos não respondeu", zh: "文件管理器没有响应", cs: "Správce souborů neodpověděl", es: "El administrador de archivos no respondió", de: "Der Dateimanager hat nicht geantwortet", fr: "Le gestionnaire de fichiers n'a pas répondu", tr: "Dosya yöneticisi yanıt vermedi", tw: "檔案管理員沒有回應", ko: "파일 관리자가 응답하지 않았습니다", uk: "Файловий менеджер не відповів", pl: "Menedżer plików nie odpowiedział").into());
        }
        ping_page();
    });
}

pub(crate) fn title() -> &'static str {
    t!("Файлы", "Files", ar: "الملفات", ja: "ファイル", pt: "Arquivos", zh: "文件", cs: "Soubory", es: "Archivos", de: "Dateien", fr: "Fichiers", tr: "Dosyalar", tw: "檔案", ko: "파일", uk: "Файли", pl: "Pliki")
}

pub(crate) fn rows() -> Vec<Row> {
    vec![
        Row::Header(t!("Показываемые элементы", "Shown items", ja: "表示する項目", pt: "Itens exibidos", zh: "显示的项目", cs: "Zobrazené položky", es: "Elementos mostrados", de: "Angezeigte Elemente", fr: "Éléments affichés", tw: "顯示的項目", ko: "표시할 항목", uk: "Показані елементи", pl: "Pokazywane elementy").into()),
        Row::Cycle(t!("Папки", "Folders", ja: "フォルダー", pt: "Pastas", zh: "文件夹", cs: "Složky", es: "Carpetas", de: "Ordner", fr: "Dossiers", tw: "資料夾", ko: "폴더", uk: "Папки", pl: "Foldery").into(), chosen::<0>, Op::Files(Opt::Choice(0))),
        Row::Switch(t!("Показывать скрытые элементы", "Show hidden items", ja: "隠しファイルを表示", pt: "Mostrar itens ocultos", zh: "显示隐藏的项目", cs: "Zobrazit skryté položky", es: "Mostrar elementos ocultos", de: "Ausgeblendete Elemente anzeigen", fr: "Afficher les éléments masqués", tw: "顯示隱藏的項目", ko: "숨김 항목 표시", uk: "Показувати приховані елементи", pl: "Pokaż ukryte elementy").into(), is_on::<0>, Op::Files(Opt::Switch(0))),
        Row::Switch(t!("Показывать расширения имен файлов", "Show file name extensions", ja: "ファイル名拡張子を表示", pt: "Mostrar extensões de nomes de arquivos", zh: "显示文件扩展名", cs: "Zobrazit přípony názvů souborů", es: "Mostrar extensiones de nombre de archivo", de: "Dateinamenerweiterungen anzeigen", fr: "Afficher les extensions de noms de fichiers", tw: "顯示副檔名", ko: "파일 확장명 표시", uk: "Показувати розширення імен файлів", pl: "Pokaż rozszerzenia nazw plików").into(), is_on::<1>, Op::Files(Opt::Switch(1))),
        hinted(Row::Switch(t!("Показывать эскизы", "Show thumbnails", ja: "縮小表示を表示", pt: "Mostrar miniaturas", zh: "显示缩略图", cs: "Zobrazit miniatury", es: "Mostrar miniaturas", de: "Miniaturansichten anzeigen", fr: "Afficher les miniatures", tw: "顯示縮圖", ko: "미리 보기 그림 표시", uk: "Відображати ескізи", pl: "Pokaż miniatury").into(), is_on::<2>, Op::Files(Opt::Switch(2))), t!("Для изображений в виде «Крупные значки»", "For pictures in Large icons view", ja: "大アイコン表示の画像用", pt: "Para imagens na exibição de ícones grandes", zh: "大图标视图中的图片", cs: "U obrázků v zobrazení Velké ikony", es: "Para imágenes en la vista Iconos grandes", de: "Für Bilder in der Ansicht „Große Symbole“", fr: "Pour les images en affichage Grandes icônes", tw: "大圖示檢視中的圖片", ko: "큰 아이콘 보기의 사진용", uk: "Для зображень у поданні «Великі значки»", pl: "Dla obrazów w widoku dużych ikon")),
        hinted(Row::Switch(t!("Вычислять размеры папок", "Calculate folder sizes", ja: "フォルダー サイズを計算", pt: "Calcular tamanhos de pastas", zh: "计算文件夹大小", cs: "Vypočítat velikosti složek", es: "Calcular tamaños de carpeta", de: "Ordnergrößen berechnen", fr: "Calculer la taille des dossiers", tw: "計算資料夾大小", ko: "폴더 크기 계산", uk: "Обчислити розмір папки", pl: "Oblicz rozmiar folderu").into(), is_on::<3>, Op::Files(Opt::Switch(3))), t!("Только локальные диски", "Local drives only", ja: "ローカル ドライブのみ", pt: "Somente unidades locais", zh: "仅限本地磁盘", cs: "Pouze místní disky", es: "Solo unidades locales", de: "Nur lokale Laufwerke", fr: "Lecteurs locaux uniquement", tw: "只計算本機磁碟", ko: "로컬 드라이브만", uk: "Лише локальні диски", pl: "Tylko dyski lokalne")),
        hinted(Row::Switch(t!("Флажки элементов", "Item check boxes", ja: "項目のチェック ボックス", pt: "Caixas de seleção de itens", zh: "显示复选框", cs: "Zaškrtávací políčka položek", es: "Casillas de elementos", de: "Kontrollkästchen für Elemente", fr: "Cases à cocher des éléments", tw: "顯示核取方塊", ko: "항목 확인란", uk: "Прапорці вибору", pl: "Pola wyboru elementów").into(), is_on::<4>, Op::Files(Opt::Switch(4))), t!("Выбор нескольких элементов без удержания Ctrl", "Select several items without holding Ctrl", ja: "Ctrl キーを押さずに複数の項目を選択", pt: "Selecione vários itens sem segurar Ctrl", zh: "不按 Ctrl 也能用鼠标多选", cs: "Vybírejte více položek bez přidržení Ctrl", es: "Seleccione varios elementos sin mantener presionada la tecla Ctrl", de: "Mehrere Elemente ohne Strg auswählen", fr: "Sélectionnez plusieurs éléments sans maintenir Ctrl", tw: "不按 Ctrl 也能用滑鼠多選", ko: "Ctrl 키를 누르지 않고 여러 항목 선택", uk: "Вибирайте кілька елементів, не утримуючи Ctrl", pl: "Zaznaczaj wiele elementów bez przytrzymywania Ctrl")),
        Row::Header(t!("Щелчки и навигация", "Clicking and navigating", ja: "クリックと移動", pt: "Clique e navegação", zh: "点击与导航", cs: "Klikání a navigace", es: "Clic y navegación", de: "Klicken und Navigieren", fr: "Clics et navigation", tw: "點按與導覽", ko: "클릭 및 이동", uk: "Клацання й навігація", pl: "Klikanie i nawigacja").into()),
        hinted(Row::Switch(t!("Открывать элементы одним щелчком", "Open items with a single click", ja: "1 回のクリックで項目を開く", pt: "Abrir itens com um único clique", zh: "单击即可打开", cs: "Otevírat položky jedním kliknutím", es: "Abrir elementos con un solo clic", de: "Elemente mit einem Klick öffnen", fr: "Ouvrir les éléments d'un seul clic", tw: "按一下就開啟", ko: "한 번 클릭하여 항목 열기", uk: "Відкривати елементи одним клацанням", pl: "Otwórz elementy jednym kliknięciem").into(), is_on::<5>, Op::Files(Opt::Switch(5))), t!("Для выделения — щелчок с Ctrl или Shift", "Ctrl+click or Shift+click to select", ja: "Ctrl+クリックまたは Shift+クリックで選択", pt: "Ctrl+clique ou Shift+clique para selecionar", zh: "按住 Ctrl 或 Shift 单击来选择", cs: "Výběr pomocí Ctrl+kliknutí nebo Shift+kliknutí", es: "Ctrl+clic o Mayús+clic para seleccionar", de: "Strg+Klick oder Umschalt+Klick zum Auswählen", fr: "Ctrl+clic ou Shift+clic pour sélectionner", tw: "按住 Ctrl 或 Shift 再按一下即可選取", ko: "Ctrl+클릭 또는 Shift+클릭으로 선택", uk: "Ctrl+клацання або Shift+клацання — для вибору", pl: "Ctrl+kliknięcie lub Shift+kliknięcie, aby zaznaczyć")),
        Row::Switch(t!("Двойной щелчок по пустому месту — вверх", "Double-click empty space to go up", ja: "空白部分をダブルクリックして上の階層へ", pt: "Clique duas vezes no espaço vazio para subir um nível", zh: "双击空白处返回上一级", cs: "Dvojitým kliknutím na prázdné místo přejít o úroveň výš", es: "Doble clic en espacio vacío para subir", de: "Doppelklick auf leere Fläche geht nach oben", fr: "Double-cliquer sur un espace vide pour remonter", tw: "在空白處按兩下回到上一層", ko: "빈 공간을 두 번 클릭하여 위로 이동", uk: "Подвійне клацання на порожньому місці — на рівень вище", pl: "Kliknij dwukrotnie puste miejsce, aby przejść w górę").into(), is_on::<6>, Op::Files(Opt::Switch(6))),
        hinted(Row::Switch(t!("Открывать архивы как папки", "Open archives as folders", ja: "アーカイブをフォルダーとして開く", pt: "Abrir arquivos compactados como pastas", zh: "把压缩文件作为文件夹打开", cs: "Otevírat archivy jako složky", es: "Abrir los archivos comprimidos como carpetas", de: "Archive als Ordner öffnen", fr: "Ouvrir les archives comme des dossiers", tw: "把壓縮檔當成資料夾開啟", ko: "압축 파일을 폴더로 열기", uk: "Відкривати архіви як папки", pl: "Otwieraj archiwa jako foldery").into(), is_on::<7>, Op::Files(Opt::Switch(7))), t!("Даже если по умолчанию их открывает другая программа", "Even when another program is their default", ja: "既定のアプリが別のプログラムの場合も", pt: "Mesmo quando outro programa é o padrão deles", zh: "即使默认由其他程序打开", cs: "I když je jejich výchozím programem jiný program", es: "Aunque su programa predeterminado sea otro", de: "Auch wenn ein anderes Programm der Standard dafür ist", fr: "Même si un autre programme les ouvre par défaut", tw: "即使預設由其他程式開啟", ko: "기본 앱이 다른 프로그램이어도 적용", uk: "Навіть якщо типово їх відкриває інша програма", pl: "Nawet gdy domyślnie otwiera je inny program")),
        Row::Switch(t!("Раскрывать «Этот компьютер» до текущей папки", "Open This PC to the current folder", ja: "PC を現在のフォルダーまで展開する", pt: "Expandir Este Computador até a pasta atual", zh: "此电脑随当前文件夹展开", cs: "Rozbalit Tento počítač až k aktuální složce", es: "Expandir Este equipo hasta la carpeta actual", de: "Dieser PC bis zum aktuellen Ordner aufklappen", fr: "Ouvrir Ce PC sur le dossier actuel", tw: "此電腦跟著目前資料夾展開", ko: "내 PC를 현재 폴더까지 펼치기", uk: "Розгортати «Цей ПК» до поточної папки", pl: "Rozwijaj Ten komputer do bieżącego folderu").into(), is_on::<8>, Op::Files(Opt::Switch(8))),
        Row::Header(t!("Вкладки", "Tabs", ja: "タブ", pt: "Guias", zh: "标签页", cs: "Karty", es: "Pestañas", de: "Registerkarten", fr: "Onglets", tw: "分頁", ko: "탭", uk: "Вкладки", pl: "Karty").into()),
        Row::Cycle(t!("При открытии окна показывать", "New windows open to", ja: "新しいウィンドウで開く場所", pt: "Novas janelas abrem em", zh: "新窗口打开位置", cs: "Nová okna se otevírají v", es: "Las ventanas nuevas se abren en", de: "Neue Fenster öffnen", fr: "Les nouvelles fenêtres s'ouvrent sur", tw: "新視窗開啟位置", ko: "새 창에서 열 위치", uk: "Нові вікна відкриваються на", pl: "Nowe okna otwierają się w").into(), chosen::<1>, Op::Files(Opt::Choice(1))),
        Row::Cycle(t!("При открытии новой вкладки", "When you open a new tab", ja: "新しいタブを開いたとき", pt: "Ao abrir uma nova guia", zh: "打开新标签页时", cs: "Při otevření nové karty", es: "Al abrir una pestaña nueva", de: "Beim Öffnen eines neuen Tabs", fr: "À l'ouverture d'un nouvel onglet", tw: "開啟新分頁時", ko: "새 탭을 열 때", uk: "Під час відкриття нової вкладки", pl: "Po otwarciu nowej karty").into(), chosen::<2>, Op::Files(Opt::Choice(2))),
        Row::Switch(t!("Одна вкладка на папку", "One tab per folder", ja: "フォルダーごとに 1 タブ", pt: "Uma guia por pasta", zh: "每个文件夹只开一个标签页", cs: "Jedna karta na složku", es: "Una pestaña por carpeta", de: "Eine Registerkarte pro Ordner", fr: "Un onglet par dossier", tw: "每個資料夾只開一個分頁", ko: "폴더당 탭 1개", uk: "Одна вкладка на папку", pl: "Jedna karta na folder").into(), is_on::<9>, Op::Files(Opt::Switch(9))),
        Row::Switch(t!("Закрывать вкладку двойным щелчком", "Double-click a tab to close it", ja: "タブをダブルクリックして閉じる", pt: "Fechar uma guia com clique duplo", zh: "双击标签页即可关闭", cs: "Dvojitým kliknutím na kartu ji zavřít", es: "Cerrar una pestaña con doble clic", de: "Registerkarte per Doppelklick schließen", fr: "Fermer un onglet par double-clic", tw: "按兩下分頁即可關閉", ko: "탭을 두 번 클릭하여 닫기", uk: "Закривати вкладку подвійним клацанням", pl: "Dwukrotne kliknięcie karty zamyka ją").into(), is_on::<10>, Op::Files(Opt::Switch(10))),
        Row::Header(t!("Удаление и переименование", "Delete and rename", ja: "削除と名前の変更", pt: "Excluir e renomear", zh: "删除与重命名", cs: "Odstranění a přejmenování", es: "Eliminar y cambiar nombre", de: "Löschen und Umbenennen", fr: "Suppression et renommage", tw: "刪除與重新命名", ko: "삭제 및 이름 바꾸기", uk: "Видалення й перейменування", pl: "Usuwanie i zmiana nazwy").into()),
        hinted(Row::Switch(t!("Спрашивать перед перемещением в корзину", "Ask before moving to the Recycle Bin", ja: "ごみ箱に移動する前に確認", pt: "Perguntar antes de mover para a Lixeira", zh: "移到回收站前先确认", cs: "Zeptat se před přesunem do Koše", es: "Preguntar antes de mover a la Papelera de reciclaje", de: "Vor dem Verschieben in den Papierkorb fragen", fr: "Demander avant de déplacer vers la Corbeille", tw: "移到資源回收筒前先確認", ko: "휴지통으로 이동하기 전에 확인", uk: "Питати перед переміщенням до кошика", pl: "Pytaj przed przeniesieniem do Kosza").into(), is_on::<11>, Op::Files(Opt::Switch(11))), t!("Окончательное удаление всегда требует подтверждения", "Permanent deletion always needs confirmation", ja: "完全に削除する場合は常に確認します", pt: "A exclusão permanente sempre exige confirmação", zh: "永久删除始终会先确认", cs: "Trvalé odstranění vždy vyžaduje potvrzení", es: "La eliminación permanente siempre requiere confirmación", de: "Endgültiges Löschen erfordert immer eine Bestätigung", fr: "La suppression définitive demande toujours une confirmation", tw: "永久刪除一律會先確認", ko: "영구 삭제는 항상 확인이 필요합니다", uk: "Безповоротне видалення завжди потребує підтвердження", pl: "Trwałe usunięcie zawsze wymaga potwierdzenia")),
        Row::Switch(t!("Предупреждать при изменении расширения файла", "Warn when changing a file extension", ja: "ファイル拡張子を変更するときに警告", pt: "Avisar ao alterar a extensão de um arquivo", zh: "更改扩展名时先提醒", cs: "Upozornit při změně přípony souboru", es: "Avisar al cambiar la extensión de un archivo", de: "Warnen, wenn eine Dateinamenerweiterung geändert wird", fr: "Avertir lors de la modification d'une extension de fichier", tw: "變更副檔名時先提醒", ko: "파일 확장명을 바꿀 때 경고", uk: "Попереджати під час зміни розширення файлу", pl: "Ostrzegaj przy zmianie rozszerzenia pliku").into(), is_on::<12>, Op::Files(Opt::Switch(12))),
        Row::Header(title().into()),
        Row::Cycle(t!("Все параметры файлового менеджера", "All options of the file manager", ar: "كل خيارات مدير الملفات", ja: "ファイル マネージャーのすべてのオプション", pt: "Todas as opções do gerenciador de arquivos", zh: "文件管理器的所有选项", cs: "Všechny možnosti správce souborů", es: "Todas las opciones del administrador de archivos", de: "Alle Optionen des Dateimanagers", fr: "Toutes les options du gestionnaire de fichiers", tr: "Dosya yöneticisinin tüm seçenekleri", tw: "檔案管理員的所有選項", ko: "파일 관리자의 모든 옵션", uk: "Усі параметри файлового менеджера", pl: "Wszystkie opcje menedżera plików").into(), String::new, Op::Files(Opt::All)),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values_come_from_the_top_level_of_the_file() {
        let json = "{\n  \"version\": 4,\n  \"show_hidden\": true,\n  \"other\": {\n    \"folders\": \"mixed\"\n  },\n  \"folders\": \"always_first\"\n}";
        assert_eq!(value_of(json, "show_hidden").as_deref(), Some("true"));
        assert_eq!(value_of(json, "folders").as_deref(), Some("always_first"));
        assert_eq!(value_of(json, "hidden"), None);
    }

    #[test]
    fn every_option_has_its_row_once() {
        let rows = rows();
        let ops: Vec<Opt> = rows.iter().filter_map(|r| match if let Row::Hint(inner, _) = r { inner } else { r } {
            Row::Switch(_, _, Op::Files(o)) | Row::Cycle(_, _, Op::Files(o)) => Some(*o),
            _ => None,
        }).collect();
        for want in (0..SWITCHES.len()).map(Opt::Switch).chain((0..CHOICES.len()).map(Opt::Choice)).chain([Opt::All]) {
            assert_eq!(ops.iter().filter(|o| **o == want).count(), 1, "{want:?}");
        }
        for key in CHOICES { assert!(values(key).len() > 1, "{key}"); }
    }
}
