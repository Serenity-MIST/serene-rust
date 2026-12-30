//! Personalization: the accent colour and the bar, over the files in %ProgramData%\Serene that every Serene program reads. The bar creates most of them elevated; it lets users write them (serenebar/src/shared.rs),
//! an older bar does not, and then a change is refused with a note.
use super::*;
use serene_common::style::{self as st, AUTOHIDES, ICON_SIZES, OPACITIES, SIDES};

/// The circles in a row of colours: the accent alone.
pub(super) const SWATCHES: usize = 1;

fn write_denied_note() {
    note(t!("Этот параметр пока закрыт для записи: обновите и перезапустите панель задач Serene.", "This setting cannot be written yet: update and restart the Serene taskbar.", ar: "لا يمكن كتابة هذا الإعداد بعد: حدّث شريط مهام Serene وأعد تشغيله.", ja: "この設定はまだ書き込めません。Serene タスクバーを更新して再起動してください。", pt: "Ainda não é possível gravar: atualize e reinicie a barra Serene.", zh: "暂时无法写入：请更新并重启 Serene 任务栏。", es: "Aún no se puede guardar: actualiza y reinicia la barra de Serene.", de: "Noch nicht speicherbar: Serene-Taskleiste aktualisieren und neu starten.", fr: "Écriture impossible : mettez à jour et relancez la barre Serene.", tr: "Henüz yazılamıyor: Serene çubuğunu güncelleyip yeniden başlatın.", tw: "暫時無法寫入：請更新並重新啟動 Serene 工作列。", ko: "아직 쓸 수 없습니다. Serene 작업 표시줄을 업데이트하고 다시 시작하세요.", uk: "Цей параметр поки закритий для запису: оновіть і перезапустіть панель завдань Serene.", pl: "Tego ustawienia nie można jeszcze zapisać: zaktualizuj i uruchom ponownie pasek zadań Serene.").to_string());
}

fn terminal_switch() -> Option<bool> {
    Some(serene_common::terminal::enabled())
}

/// Where the accent comes from, and the terminal.
pub(super) fn personal_rows() -> Vec<Row> {
    vec![
        Row::Hint(
            Box::new(Row::Switch(
                t!("Цвет акцента с обоев", "Accent color from the wallpaper", de: "Akzentfarbe vom Hintergrundbild", es: "Color de acento del fondo", fr: "Couleur d’accentuation du fond d’écran", pt: "Cor de destaque do papel de parede", zh: "从壁纸获取强调色", ja: "壁紙からアクセント カラーを取得").into(),
                || Some(serene_common::style::accent_follows_wallpaper()),
                Op::AccentWallpaper,
            )),
            t!("Для всех программ Serene, и с Wallpaper Engine. Свой цвет акцента важнее", "In every Serene program, with Wallpaper Engine too. An accent you pick yourself comes first").into(),
        ),
        Row::Hint(
            Box::new(Row::Switch(
                t!("Терминал в стиле Serene", "Serene look in Terminal", ar: "مظهر Serene في الطرفية", ja: "ターミナルを Serene 風に", pt: "Visual Serene no Terminal", zh: "终端使用 Serene 外观", cs: "Vzhled Serene v Terminálu", es: "Estilo Serene en Terminal", de: "Serene-Look im Terminal", fr: "Style Serene dans le Terminal", tr: "Terminalde Serene görünümü", tw: "終端機使用 Serene 外觀", ko: "터미널에 Serene 모양 적용", uk: "Термінал у стилі Serene", pl: "Wygląd Serene w Terminalu").into(),
                terminal_switch,
                Op::Terminal,
            )),
            t!("Windows Terminal: цвета темы для cmd и PowerShell, логотип при открытии cmd. Перезапустите Терминал", "Windows Terminal: theme colors for cmd and PowerShell, the logo when cmd opens. Restart Terminal", ar: "‏Windows Terminal: ألوان السمة لـ cmd وPowerShell، والشعار عند فتح cmd. أعد تشغيل الطرفية", ja: "Windows Terminal: cmd と PowerShell にテーマの色を適用し、cmd を開くとロゴを表示します。ターミナルを再起動してください", pt: "Windows Terminal: cores do tema no cmd e no PowerShell, o logotipo ao abrir o cmd. Reinicie o Terminal", zh: "Windows 终端：为 cmd 和 PowerShell 使用主题颜色，打开 cmd 时显示徽标。请重启终端", cs: "Windows Terminal: barvy motivu pro cmd a PowerShell, logo při otevření cmd. Restartujte Terminál", es: "Windows Terminal: colores del tema para cmd y PowerShell, el logotipo al abrir cmd. Reinicia Terminal", de: "Windows Terminal: Designfarben für cmd und PowerShell, das Logo beim Öffnen von cmd. Terminal neu starten", fr: "Windows Terminal : couleurs du thème pour cmd et PowerShell, le logo à l’ouverture de cmd. Redémarrez le Terminal", tr: "Windows Terminal: cmd ve PowerShell için tema renkleri, cmd açılınca logo. Terminali yeniden başlatın", tw: "Windows 終端機：為 cmd 和 PowerShell 套用佈景主題色彩，開啟 cmd 時顯示標誌。請重新啟動終端機", ko: "Windows 터미널: cmd와 PowerShell에 테마 색을 적용하고 cmd를 열면 로고를 표시합니다. 터미널을 다시 시작하세요", uk: "Windows Terminal: кольори теми для cmd і PowerShell, логотип під час відкриття cmd. Перезапустіть Термінал", pl: "Windows Terminal: kolory motywu dla cmd i PowerShell, logo przy otwieraniu cmd. Uruchom Terminal ponownie").into(),
        ),
    ]
}

pub(super) fn serenebar_hwnd() -> HWND {
    unsafe { FindWindowW(wide("serenebar").as_ptr(), wide("serenebar").as_ptr()) }
}

/// Core taskbar rows: shared %ProgramData%\Serene settings (`Op::Look(0..=6)`).
pub(super) fn serenebar_core_rows() -> Vec<Row> {
    fn row(label: &str, value: fn() -> String, id: u8) -> Row {
        Row::Cycle(label.into(), value, Op::Look(id))
    }
    let hinted = |r: Row, h: &str| Row::Hint(Box::new(r), h.into());
    vec![
        Row::Header(t!("Положение панели задач", "Taskbar position", ar: "موضع شريط المهام", ja: "タスクバーの位置", pt: "Posição da barra", zh: "任务栏位置", es: "Posición de la barra", tw: "工作列位置", uk: "Положення панелі завдань", fr: "Position de la barre des tâches", de: "Position der Taskleiste", tr: "Görev çubuğunun konumu", pl: "Położenie paska zadań").into()),
        Row::BarPosition(0),
        Row::BarPosition(1),
        Row::Header(t!("Внешний вид и поведение", "Appearance & behavior", ar: "المظهر والسلوك", ja: "外観と動作", pt: "Aparência e comportamento", zh: "外观与行为", es: "Apariencia y comportamiento", tw: "外觀與行為", uk: "Вигляд і поведінка", fr: "Apparence et comportement", de: "Aussehen und Verhalten", tr: "Görünüm ve davranış", pl: "Wygląd i zachowanie").into()),
        hinted(row(t!("Прятать панель, пока она не нужна", "Hide the bar until needed", ar: "إخفاء الشريط حتى الحاجة إليه", ja: "必要なときだけバーを表示", pt: "Esconder a barra até ser necessária", zh: "不用时隐藏任务栏", es: "Ocultar la barra hasta que haga falta", de: "Leiste ausblenden, bis sie gebraucht wird", fr: "Masquer la barre jusqu’à ce qu’elle soit nécessaire", tr: "Gerekene kadar çubuğu gizle", tw: "不使用時自動隱藏工作列", ko: "필요할 때까지 작업 표시줄 숨기기", uk: "Ховати панель, доки вона не потрібна", pl: "Ukrywaj pasek, gdy nie jest potrzebny"), value::<1>, 1),
            t!("«Под окном» скрывает панель, только когда окно её перекрывает", "Under windows hides the bar only when a window overlaps it", ar: "خيار «أسفل النوافذ» يخفي الشريط فقط عندما تتداخل معه نافذة", zh: "“被遮挡时”仅在窗口覆盖任务栏时隐藏", tw: "「被遮擋時」僅在視窗遮住工作列時隱藏", es: "Bajo ventanas oculta la barra solo cuando una ventana la cubre", ja: "「重なる時」はウィンドウが重なったときだけ隠します", pt: "Sob janelas oculta a barra só quando uma janela a cobre", uk: "«Під вікном» ховає панель, лише коли вікно її перекриває", fr: "« Sous les fenêtres » ne masque la barre que si une fenêtre la recouvre", de: "„Unter Fenstern“ blendet die Leiste nur aus, wenn ein Fenster sie überdeckt", tr: "\"Pencerelerin altında\" çubuğu yalnızca bir pencere üstüne gelince gizler", pl: "„Pod oknami” ukrywa pasek tylko wtedy, gdy zachodzi na niego okno")),
        row(t!("Размер панели", "Bar size", ar: "حجم الشريط", ja: "バーのサイズ", pt: "Tamanho da barra", zh: "任务栏大小", es: "Tamaño de la barra", de: "Größe der Leiste", fr: "Taille de la barre", tr: "Çubuk boyutu", tw: "工作列大小", ko: "작업 표시줄 크기", uk: "Розмір панелі", pl: "Rozmiar paska"), value::<2>, 2),
        hinted(row(t!("Размер значков", "Icon size", ar: "حجم الأيقونة", ja: "アイコンのサイズ", pt: "Tamanho dos ícones", zh: "图标大小", es: "Tamaño de los iconos", de: "Symbolgröße", fr: "Taille des icônes", tr: "Simge boyutu", tw: "圖示大小", ko: "아이콘 크기", uk: "Розмір значків", pl: "Rozmiar ikon"), value::<3>, 3),
            t!("Масштабирует все значки панели в процентах", "Scales all bar icons as a percentage", ar: "يغيّر حجم جميع أيقونات الشريط بنسبة مئوية", zh: "按百分比缩放任务栏中的所有图标", tw: "依百分比縮放工作列中的所有圖示", es: "Escala todos los iconos de la barra en porcentaje", ja: "バー上のすべてのアイコンを倍率で調整します", pt: "Dimensiona todos os ícones da barra em porcentagem", uk: "Масштабує всі значки панелі у відсотках", fr: "Agrandit ou réduit toutes les icônes de la barre, en pourcentage", de: "Skaliert alle Symbole der Leiste in Prozent", tr: "Çubuktaki tüm simgeleri yüzde olarak ölçekler", pl: "Skaluje procentowo wszystkie ikony paska")),
        row(t!("Непрозрачность панели", "Bar opacity", ar: "عتامة الشريط", ja: "バーの不透明度", pt: "Opacidade da barra", zh: "任务栏不透明度", es: "Opacidad de la barra", de: "Deckkraft der Leiste", fr: "Opacité de la barre", tr: "Çubuk opaklığı", tw: "工作列不透明度", ko: "작업 표시줄 불투명도", uk: "Непрозорість панелі", pl: "Krycie paska"), value::<4>, 4),

        hinted(Row::Switch(t!("Скрыть линию перед областью уведомлений", "Hide the line before the tray", ar: "إخفاء الخط قبل علبة النظام", ja: "トレイの前の線を隠す", pt: "Ocultar a linha antes da bandeja", zh: "隐藏托盘前的分隔线", cs: "Skrýt čáru před oznamovací oblastí", es: "Ocultar la línea antes de la bandeja", de: "Linie vor dem Infobereich ausblenden", fr: "Masquer le trait avant la zone de notification", tr: "Tepsiden önceki çizgiyi gizle", tw: "隱藏系統匣前的分隔線", ko: "트레이 앞의 선 숨기기", uk: "Приховати лінію перед областю сповіщень", pl: "Ukryj linię przed zasobnikiem").into(), serenebar_opts::flag_fn::<110>, Op::BarFlag(110)), t!("Убирает тонкую линию между кнопками программ и значками в трее", "Removes the thin line between the app buttons and the tray icons", ar: "يزيل الخط الرفيع بين أزرار التطبيقات وأيقونات علبة النظام", ja: "アプリのボタンとトレイ アイコンの間の細い線を消します", pt: "Remove a linha fina entre os botões dos aplicativos e os ícones da bandeja", zh: "移除应用按钮与托盘图标之间的细线", cs: "Odstraní tenkou čáru mezi tlačítky aplikací a ikonami v oznamovací oblasti", es: "Quita la línea fina entre los botones de las apps y los iconos de la bandeja", de: "Entfernt die feine Linie zwischen den App-Schaltflächen und den Symbolen im Infobereich", fr: "Retire le trait fin entre les boutons des applications et les icônes de la zone de notification", tr: "Uygulama düğmeleri ile tepsi simgeleri arasındaki ince çizgiyi kaldırır", tw: "移除應用程式按鈕與系統匣圖示之間的細線", ko: "앱 버튼과 트레이 아이콘 사이의 가는 선을 없앱니다", uk: "Прибирає тонку лінію між кнопками програм і значками в треї", pl: "Usuwa cienką linię między przyciskami aplikacji a ikonami w zasobniku")),
        row(t!("Кнопки программ", "App buttons", ar: "أزرار التطبيقات", ja: "アプリのボタン", pt: "Botões dos aplicativos", zh: "应用按钮", es: "Botones de las apps", de: "App-Schaltflächen", fr: "Boutons des applications", tr: "Uygulama düğmeleri", tw: "應用程式按鈕", ko: "앱 버튼", uk: "Кнопки програм", pl: "Przyciski aplikacji"), value::<5>, 5),
        row(t!("Кнопка Пуск", "Start button", ar: "زر ابدأ", ja: "スタート ボタン", pt: "Botão Iniciar", zh: "开始按钮", es: "Botón Inicio", de: "Start-Schaltfläche", fr: "Bouton Démarrer", tr: "Başlat düğmesi", tw: "「開始」按鈕", ko: "시작 버튼", uk: "Кнопка «Пуск»", pl: "Przycisk Start"), value::<6>, 6),
    ]
}

fn value<const N: u8>() -> String {
    let (mut list, cur) = choices(N);
    cur.filter(|&i| i < list.len()).map(|i| list.swap_remove(i)).unwrap_or_default()
}

/// The values of bar setting `id` and the current one.
pub(super) fn choices(id: u8) -> (Vec<String>, Option<usize>) {
    let off = || t!("Нет", "Off", ar: "إيقاف", ja: "オフ", pt: "Não", zh: "关闭", es: "No", de: "Aus", fr: "Non", tr: "Kapalı", tw: "關閉", ko: "끔", uk: "Вимк.", pl: "Wył.").to_string();
    let always = || t!("Всегда", "Always", ar: "دائمًا", ja: "常に", pt: "Sempre", zh: "始终", es: "Siempre", de: "Immer", fr: "Toujours", tr: "Her zaman", tw: "一律", ko: "항상", uk: "Завжди", pl: "Zawsze").to_string();
    let pct = |v: &[u8]| v.iter().map(|v| format!("{v} %")).collect::<Vec<_>>();
    match id {
        0 => (vec![
            t!("Снизу", "Bottom", ar: "الأسفل", ja: "下", pt: "Embaixo", zh: "底部", es: "Abajo", de: "Unten", fr: "Bas", tr: "Alt", tw: "底部", ko: "아래", uk: "Знизу", pl: "Dół").into(),
            t!("Сверху", "Top", ar: "الأعلى", ja: "上", pt: "Em cima", zh: "顶部", es: "Arriba", de: "Oben", fr: "Haut", tr: "Üst", tw: "頂端", ko: "위", uk: "Зверху", pl: "Góra").into(),
            t!("Слева", "Left", ar: "اليسار", ja: "左", pt: "Esquerda", zh: "左侧", es: "Izquierda", de: "Links", fr: "Gauche", tr: "Sol", tw: "左側", ko: "왼쪽", uk: "Ліворуч", pl: "Lewo").into(),
            t!("Справа", "Right", ar: "اليمين", ja: "右", pt: "Direita", zh: "右侧", es: "Derecha", de: "Rechts", fr: "Droite", tr: "Sağ", tw: "右側", ko: "오른쪽", uk: "Праворуч", pl: "Prawo").into(),
        ], SIDES.iter().position(|&s| s == st::side())),
        1 => (vec![off(), t!("Под окном", "Under windows", ar: "أسفل النوافذ", ja: "重なる時", pt: "Sob janelas", zh: "被遮挡时", es: "Bajo ventanas", de: "Unter Fenstern", fr: "Sous fenêtre", tr: "Pencerede", tw: "被遮擋時", ko: "창에 가릴 때", uk: "Під вікном", pl: "Pod oknami").into(), always()], AUTOHIDES.iter().position(|&h| h == st::autohide_mode())),
        2 => (vec![
            t!("Очень маленькая", "Very small", ar: "صغير جدًا", ja: "極小", pt: "Muito pequena", zh: "极小", es: "Muy pequeña", de: "Sehr klein", fr: "Très petit", tr: "Çok küçük", tw: "極小", ko: "아주 작게", uk: "Дуже мала", pl: "Bardzo mały").into(),
            t!("Маленькая", "Small", ar: "صغير", ja: "小", pt: "Pequena", zh: "小", es: "Pequeña", de: "Klein", fr: "Petit", tr: "Küçük", tw: "小", ko: "작게", uk: "Мала", pl: "Mały").into(),
            t!("Обычная", "Normal", ar: "عادي", ja: "通常", pt: "Normal", zh: "正常", es: "Normal", tw: "標準", ko: "보통", uk: "Звичайна", fr: "Normal", de: "Normal", tr: "Normal", pl: "Normalny").into(),
            t!("Большая", "Large", ar: "كبير", ja: "大", pt: "Grande", zh: "大", es: "Grande", de: "Groß", fr: "Grand", tr: "Büyük", tw: "大", ko: "크게", uk: "Велика", pl: "Duży").into(),
        ], st::BAR_SIZES.iter().position(|&v| v == st::bar_size())),
        3 => (pct(&ICON_SIZES), ICON_SIZES.iter().position(|&v| v == st::icon_size())),
        4 => (pct(&OPACITIES), OPACITIES.iter().position(|&v| v == st::bar_opacity())),
        5 => (vec![t!("По центру", "Centered", ar: "في الوسط", ja: "中央", pt: "No centro", zh: "居中", es: "Al centro", de: "Zentriert", fr: "Au centre", tr: "Ortada", tw: "置中", ko: "가운데", uk: "По центру", pl: "Wyśrodkowane").into(), t!("Слева", "Left", ar: "اليسار", ja: "左", pt: "Esquerda", zh: "左侧", es: "Izquierda", de: "Links", fr: "Gauche", tr: "Sol", tw: "左側", ko: "왼쪽", uk: "Ліворуч", pl: "Lewo").into()], Some(st::align_left() as usize)),
        _ => (vec![t!("Вместе с программами", "With the apps", ar: "مع التطبيقات", ja: "アプリと一緒", pt: "Com os aplicativos", zh: "与应用在一起", es: "Con las apps", de: "Bei den Apps", fr: "Avec les applications", tr: "Uygulamalarla", tw: "與應用程式一起", ko: "앱과 함께", uk: "Разом із програмами", pl: "Razem z aplikacjami").into(), t!("В самом углу", "In the corner", ar: "في الزاوية", ja: "隅に配置", pt: "No canto", zh: "放在角落", es: "En la esquina", de: "In der Ecke", fr: "Dans le coin", tr: "Köşede", tw: "放在角落", ko: "모서리", uk: "У самому кутку", pl: "W narożniku").into()], Some(st::start_left() as usize)),
    }
}

pub(super) fn choose(id: u8, i: usize) {
    let res = match id {
        0 => SIDES.get(i).copied().map_or(Ok(()), st::try_set_side),
        1 => AUTOHIDES.get(i).copied().map_or(Ok(()), st::try_set_autohide_mode),
        2 => st::BAR_SIZES.get(i).copied().map_or(Ok(()), st::try_set_bar_size),
        3 => ICON_SIZES.get(i).copied().map_or(Ok(()), st::try_set_icon_size),
        4 => OPACITIES.get(i).copied().map_or(Ok(()), st::try_set_bar_opacity),
        5 => st::try_set_align_left(i == 1),
        6 => st::try_set_start_left(i == 1),
        _ => return,
    };
    if res.is_err() {
        write_denied_note();
    } else {
        st::broadcast();
    }
}

/// The column of `n` under `x` in a band from `left` to `right`.
pub(super) fn column(x: i32, left: i32, right: i32, n: usize) -> Option<usize> {
    (x >= left && x < right).then(|| ((x - left) as i64 * n as i64 / (right - left) as i64) as usize)
}

/// A click on the accent's circle: Windows' colour dialog, starting at the colour shown.
pub(super) unsafe fn pick_color(hwnd: HWND) {
    if !st::is_writable("colors.txt") {
        write_denied_note();
        return;
    }
    if sys::pick_color(hwnd, st::shared_accent()).is_some_and(|c| st::try_set_custom_accent(Some(c)).is_err()) {
        write_denied_note();
    }
}

pub(super) fn reset_accent() {
    if st::try_set_custom_accent(None).is_err() {
        write_denied_note();
    }
}

/// The accent, its name, and whether it is the user's own.
pub(super) fn circles() -> Vec<(u32, &'static str, bool)> {
    vec![(st::shared_accent(), t!("Акцент", "Accent", ar: "لون التمييز", ja: "アクセント", pt: "Destaque", zh: "强调色", es: "Énfasis", de: "Akzent", fr: "Accent", tr: "Vurgu", tw: "強調色", ko: "강조색", uk: "Акцент", pl: "Akcent"), st::custom_accent().is_some())]
}

/// The accent colour on Personalization.
pub(super) fn accent_rows() -> Vec<Row> {
    vec![
        Row::Header(circles()[0].1.into()),
        Row::Swatches(0),
        Row::Swatches(1),
        Row::Item(t!("Акцент Serene", "Serene's accent", ar: "لون Serene", ja: "Serene のアクセント", pt: "Destaque do Serene", zh: "Serene 的强调色", cs: "Zvýraznění Serene", es: "Énfasis de Serene", de: "Akzent von Serene", fr: "Accent de Serene", tr: "Serene vurgusu", tw: "Serene 的強調色", ko: "Serene 강조색", uk: "Акцент Serene", pl: "Akcent Serene").into(), t!("Вернуть", "Reset", ar: "إعادة تعيين", ja: "リセット", pt: "Restaurar", zh: "重置", cs: "Obnovit", es: "Restablecer", de: "Zurücksetzen", fr: "Réinitialiser", tr: "Sıfırla", tw: "重設", ko: "초기화", uk: "Скинути", pl: "Przywróć").into(), Cmd::ResetAccent),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn columns() {
        assert_eq!(column(0, 0, 400, 4), Some(0));
        assert_eq!(column(399, 0, 400, 4), Some(3));
        assert_eq!(column(400, 0, 400, 4), None);
    }

    #[test]
    fn the_accent_is_the_only_colour_to_pick() {
        assert_eq!(circles().len(), SWATCHES);
        assert_eq!(accent_rows().iter().filter(|r| matches!(r, Row::Swatches(_))).count(), 2);
    }
}
