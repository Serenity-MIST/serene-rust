// Serene installer (serene-setup.exe): a small dark Win32 window and a command line that install / remove the plugins.
// The plugin exes are embedded (payload.txt, build.rs); a cargo target\release build reads payload\ two levels up in the repository. Needs admin (see app.manifest).
//   main.rs     the plugin table (PLUGINS) and shared state
//   install/    what each plugin changes in the system and how it is undone
//   cli.rs      the command line;  ui.rs  the window
#![windows_subsystem = "windows"]
#![allow(unsafe_op_in_unsafe_fn)]
#[macro_use]
extern crate serene_common;
use serene_common as i18n;
mod payload;
mod cli;
mod install;
mod notify_ui;
mod selection;
mod task;
mod ui;
mod update;
mod updater_ui;
use {cli::*, install::*, selection::*, ui::*, update::*};
use std::{
    cell::Cell,
    env, fs,
    io::Write,
    mem::{size_of, zeroed},
    os::windows::process::CommandExt,
    path::{Path, PathBuf},
    process::Command,
    ptr::{null, null_mut},
    sync::{
        Mutex,
        atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed},
    },
    thread,
};
use windows_sys::Win32::{
    Foundation::*,
    Graphics::{
        Dwm::DwmSetWindowAttribute,
        Gdi::*,
        GdiPlus::{
            FillModeAlternate, GdipAddPathArc, GdipClosePathFigure, GdipCreateFromHDC, GdipCreatePath, GdipCreatePen1, GdipCreateSolidFill, GdipDeleteBrush, GdipDeleteGraphics, GdipDeletePath, GdipDeletePen, GdipDrawLines, GdipFillPath, GdipFillPolygon,
            GdipSetSmoothingMode, GdiplusStartup, GdiplusStartupInput, GpBrush, GpGraphics, GpPath, GpPen, GpSolidFill, PointF, SmoothingModeAntiAlias, UnitPixel,
        },
    },
    System::{Console::{ATTACH_PARENT_PROCESS, AttachConsole, GetStdHandle, STD_OUTPUT_HANDLE}, LibraryLoader::GetModuleHandleW},
    UI::{Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
};

const BG: u32 = rgb(32, 32, 32); // the dialogs, charcoal
const PANEL: u32 = rgb(40, 40, 40);
const BORDER: u32 = rgb(62, 62, 62);
const TEXT: u32 = rgb(240, 240, 240);
const DIM: u32 = rgb(160, 160, 160);
const ACCENT: u32 = rgb(118, 185, 0);
const GOOD: u32 = serene_common::style::GOOD;
const BAD: u32 = serene_common::style::BAD;
const WM_DONE: u32 = WM_APP + 1;
const WM_MOUSELEAVE: u32 = 0x02A3; // not exported by windows-sys under the enabled features

const fn rgb(r: u8, g: u8, b: u8) -> u32 {
    r as u32 | (g as u32) << 8 | (b as u32) << 16
}

/// A text in all languages (ru, en, ja, pt, zh) for static tables: `.get()` picks the current one.
#[derive(Clone, Copy)]
struct Tr(&'static str, &'static str, &'static str, &'static str, &'static str);
impl Tr {
    fn get(&self) -> &'static str {
        i18n::tables::extra(self.1, t!(self.0, self.1, ja: self.2, pt: self.3, zh: self.4))
    }
}

struct Plugin {
    name: &'static str,
    desc: Tr,
    warn: Tr, // shown in a confirmation box before install
    installed: fn() -> bool,
    actions: Option<(fn() -> Result<(), String>, fn() -> Result<(), String>)>, // (install, uninstall); None = stub
    settings: bool, // shows a gear button that opens the plugin's settings panel
    bulk: bool, // visible in the window and eligible for bulk install; false = command line only
    glyph: &'static str, // Segoe MDL2 Assets icon
    title: Tr,
    group: u8, // the window's section: SHELL, REPLACE or APPS
}
// the window's sections, top down
const SHELL: u8 = 0; // the bar and the Explorer replacement
const REPLACE: u8 = 1; // open in place of Windows programs
const APPS: u8 = 2; // change nothing in Windows
const PLUGINS: &[Plugin] = &[
    Plugin {
        name: "serene-search",
        title: Tr("Поиск файлов", "File search", "ファイル検索", "Pesquisa de arquivos", "文件搜索"), // what the window shows; `name` is for the command line and the log
        group: REPLACE,
        desc: Tr("Быстрый поиск файлов по NTFS (Alt+Space). Заменяет поиск Windows: служба WSearch отключается, SearchHost блокируется.", "Fast NTFS file search (Alt+Space). Replaces Windows Search: the WSearch service is disabled and SearchHost is blocked.", "NTFS の高速ファイル検索 (Alt+Space)。Windows 検索を置き換えます: WSearch サービスは無効になり、SearchHost はブロックされます。", "Pesquisa rápida de arquivos no NTFS (Alt+Espaço). Substitui a Pesquisa do Windows: o serviço WSearch é desativado e o SearchHost é bloqueado.", "基于 NTFS 的快速文件搜索（Alt+Space）。取代 Windows 搜索：停用 WSearch 服务并拦截 SearchHost。"),
        warn: Tr("Служба поиска Windows (WSearch) будет ОТКЛЮЧЕНА, SearchHost.exe заблокирован, строка поиска на панели задач скрыта: поиск в Пуске, Проводнике и Outlook перестанет работать.", "The Windows Search service (WSearch) will be DISABLED, SearchHost.exe blocked and the taskbar search box hidden: search in Start, Explorer and Outlook will stop working.", "Windows Search サービス (WSearch) が無効になり、SearchHost.exe がブロックされ、タスクバーの検索ボックスが非表示になります。スタート、エクスプローラー、Outlook での検索は動作しなくなります。", "O serviço Pesquisa do Windows (WSearch) será DESATIVADO, o SearchHost.exe bloqueado e a caixa de pesquisa da barra de tarefas ocultada: a pesquisa no Iniciar, no Explorer e no Outlook vai parar de funcionar.", "Windows 搜索服务（WSearch）将被停用，SearchHost.exe 被拦截，任务栏搜索框被隐藏：开始菜单、资源管理器和 Outlook 里的搜索将不再可用。"),
        installed: || prog_dir().join("serene-index.exe").is_file(),
        actions: Some((install, uninstall)),
        settings: true,
        bulk: true,
        glyph: "\u{E721}", // search
    },
    Plugin {
        name: "serene-tasks",
        title: Tr("Диспетчер задач", "Task Manager", "タスク マネージャー", "Gerenciador de Tarefas", "任务管理器"),
        group: REPLACE,
        desc: Tr("Диспетчер задач на Rust. Заменяет стандартный: Ctrl+Shift+Esc и запуск taskmgr.exe открывают его.", "A task manager in Rust. Replaces the stock one: Ctrl+Shift+Esc and launching taskmgr.exe open it.", "Rust 製のタスク マネージャー。標準のものを置き換えます: Ctrl+Shift+Esc や taskmgr.exe の起動でこちらが開きます。", "Um gerenciador de tarefas em Rust. Substitui o padrão: Ctrl+Shift+Esc e a execução do taskmgr.exe abrem este.", "用 Rust 写的任务管理器。取代系统自带的：Ctrl+Shift+Esc 和启动 taskmgr.exe 都会打开它。"),
        warn: Tr("Стандартный диспетчер задач будет ЗАМЕНЁН: любой запуск taskmgr.exe откроет serene-tasks.", "The stock Task Manager will be REPLACED: any launch of taskmgr.exe opens serene-tasks.", "標準のタスク マネージャーが置き換えられます: taskmgr.exe を起動すると serene-tasks が開きます。", "O Gerenciador de Tarefas padrão será SUBSTITUÍDO: qualquer execução do taskmgr.exe abre o serene-tasks.", "系统自带的任务管理器将被替换：任何启动 taskmgr.exe 的操作都会打开 serene-tasks。"),
        installed: tm_installed,
        actions: Some((tm_install, tm_uninstall)),
        settings: false,
        bulk: true,
        glyph: "\u{E9D9}", // diagnostic
    },
    Plugin {
        name: "serenebar",
        title: Tr("Панель задач", "Taskbar", "タスクバー", "Barra de tarefas", "任务栏"),
        group: SHELL,
        desc: Tr("Нижняя панель в стиле Windows 11 вместо панели задач: окна, часы, меню. Стандартная панель скрывается. Вместе с ней ставятся хоткеи рабочих столов (Win+Ctrl+1/2/3, Win+`).", "A Windows 11-style bottom bar instead of the taskbar: windows, clock, menus. The stock taskbar is hidden. Desktop hotkeys (Win+Ctrl+1/2/3, Win+`) are installed with it.", "タスクバーの代わりに Windows 11 風の下部バー: ウィンドウ、時計、メニュー。標準のタスクバーは非表示になります。デスクトップのホットキー (Win+Ctrl+1/2/3、Win+`) も一緒にインストールされます。", "Uma barra inferior no estilo do Windows 11 no lugar da barra de tarefas: janelas, relógio, menus. A barra de tarefas padrão fica oculta. Os atalhos da área de trabalho (Win+Ctrl+1/2/3, Win+`) são instalados junto.", "取代任务栏的 Windows 11 风格底部栏：窗口、时钟、菜单。系统任务栏被隐藏。同时装上桌面快捷键（Win+Ctrl+1/2/3、Win+`）。"),
        warn: Tr("Панель задач Windows будет СКРЫТА и заменена панелью внизу экрана. Удаление плагина возвращает её.", "The Windows taskbar will be HIDDEN and replaced by a bar at the bottom of the screen. Uninstalling the plugin brings it back.", "Windows のタスクバーは非表示になり、画面下部のバーに置き換わります。プラグインをアンインストールすると元に戻ります。", "A barra de tarefas do Windows será OCULTADA e substituída por uma barra na parte inferior da tela. Desinstalar o plugin a traz de volta.", "Windows 任务栏将被隐藏，由屏幕底部的一条栏取而代之。卸载这个插件就会恢复。"),
        installed: || bar_dir().join("serenebar.exe").is_file(),
        actions: Some((bar_install, bar_uninstall)),
        settings: true,
        bulk: true,
        glyph: "\u{E700}", // menu
    },
    Plugin {
        name: RUST_EXPLORER,
        title: Tr("Замена Проводника", "Explorer replacement", "エクスプローラーの置き換え", "Substituir o Explorer", "替换资源管理器"),
        group: SHELL,
        desc: Tr("Файловый менеджер на Rust вместо Проводника: папки и диски открываются в нём (Win+E тоже), рабочий стол рисует он сам. Обычный explorer.exe как оболочка ОТКЛЮЧАЕТСЯ. Нужен serenebar.", "A Rust file manager instead of Explorer: folders and drives open in it (Win+E too), and it draws the desktop itself. The regular explorer.exe as the shell is DISABLED. Requires serenebar.", "エクスプローラーの代わりの Rust 製ファイル マネージャー: フォルダーとドライブはこちらで開き (Win+E も)、デスクトップも自分で描画します。シェルとしての通常の explorer.exe は無効になります。serenebar が必要です。", "Um gerenciador de arquivos em Rust no lugar do Explorer: pastas e unidades abrem nele (Win+E também) e ele desenha a área de trabalho. O explorer.exe comum como shell é DESATIVADO. Requer a serenebar.", "取代资源管理器的 Rust 文件管理器：文件夹和驱动器（包括 Win+E）都在它里面打开，桌面也由它绘制。作为外壳的常规 explorer.exe 会被停用。需要 serenebar。"),
        warn: Tr("Проводник Windows перестанет работать в фоне: панель задач, рабочий стол и папки показывает Serene Shell. Удаление всё возвращает.", "Windows Explorer stops running in the background: Serene Shell shows the taskbar, the desktop and folders. Uninstalling brings it back.", "Windows エクスプローラーはバックグラウンドで動作しなくなり、タスクバー、デスクトップ、フォルダーは Serene Shell が表示します。アンインストールすると元に戻ります。", "O Explorador do Windows deixa de rodar em segundo plano: o Serene Shell mostra a barra de tarefas, a área de trabalho e as pastas. A desinstalação restaura tudo.", "Windows 资源管理器不再在后台运行：任务栏、桌面和文件夹由 Serene Shell 显示。卸载后恢复。"),
        installed: rx_installed,
        actions: Some((rx_install, rx_uninstall)),
        settings: false,
        bulk: true,
        glyph: "\u{E8B7}", // folder
    },
    Plugin {
        name: "serene-settings",
        title: Tr("Параметры", "Settings", "設定", "Configurações", "设置"),
        group: APPS,
        desc: Tr("Параметры на Rust: экран (разрешение, частота), звук (громкость), тема, о системе. Win+I и меню панели открывают их, а не Параметры Windows, поэтому Проводник не нужен. Остальные разделы открывают системные.", "Settings in Rust: display (resolution, refresh rate), sound (volume), theme, about. Win+I and the bar menus open it instead of Windows Settings, so Explorer is not needed. Other pages open the system ones.", "Rust 製の設定: ディスプレイ (解像度、リフレッシュ レート)、サウンド (音量)、テーマ、バージョン情報。Win+I とバーのメニューが Windows の設定の代わりにこれを開くため、エクスプローラーは不要です。その他のページはシステムの設定を開きます。", "Configurações em Rust: tela (resolução, taxa de atualização), som (volume), tema, sobre. Win+I e os menus da barra a abrem no lugar das Configurações do Windows, então o Explorer não é necessário. As outras páginas abrem as do sistema.", "用 Rust 写的设置：显示（分辨率、刷新率）、声音（音量）、主题、关于。Win+I 和栏上的菜单会打开它而不是 Windows 设置，因此不需要资源管理器。其它页面仍然打开系统自带的。"),
        warn: Tr("Ничего системного не меняется: файл в Program Files и ярлык «Serene Settings» в меню Пуск. Win+I начинает открывать их; удалите плагин, и всё вернётся.", "Nothing in the system is changed: a file in Program Files and a 'Serene Settings' Start menu shortcut. Win+I starts opening this window; uninstall the plugin and it goes back.", "システムは何も変更されません: Program Files 内のファイルと、スタート メニューの「Serene Settings」ショートカットのみです。Win+I でこのウィンドウが開くようになります。プラグインをアンインストールすると元に戻ります。", "Nada no sistema é alterado: um arquivo em Program Files e um atalho 'Serene Settings' no menu Iniciar. O Win+I passa a abrir esta janela; desinstale o plugin e ele volta ao normal.", "不更改系统里的任何东西：只在 Program Files 里放一个文件，并建一个「Serene Settings」开始菜单快捷方式。Win+I 会开始打开这个窗口；卸载插件后就会恢复原状。"),
        installed: || st_dir().join("serene-settings.exe").is_file(),
        actions: Some((st_install, st_uninstall)),
        settings: false,
        bulk: true,
        glyph: "\u{E713}", // settings
    },
    Plugin {
        name: "serene-files",
        title: Tr("Файловый менеджер", "File manager", "ファイル マネージャー", "Gerenciador de arquivos", "文件管理器"),
        group: SHELL,
        desc: Tr("Файловый менеджер Serene Files: вкладки, два окна рядом, быстрый просмотр, теги и поиск. Основан на Arke.", "The Serene Files file manager: tabs, split view, quick look, tags and search. Based on Arke.", "ファイル マネージャー Serene Files: タブ、分割表示、クイック ルック、タグ、検索。Arke がベースです。", "O gerenciador de arquivos Serene Files: abas, tela dividida, visualização rápida, tags e pesquisa. Baseado no Arke.", "文件管理器 Serene Files：标签页、双窗格、快速预览、标签和搜索。基于 Arke。"),
        warn: Tr("Ничего системного не меняется: файл в Program Files и ярлык в меню Пуск.", "Nothing in the system changes: a file in Program Files and a Start menu shortcut.", "システムは何も変更しません: Program Files のファイルとスタート メニューのショートカットだけです。", "Nada no sistema muda: um arquivo em Arquivos de Programas e um atalho no menu Iniciar.", "不更改任何系统设置：仅在 Program Files 中放置文件并添加开始菜单快捷方式。"),
        installed: || files_dir().join(FILES_EXE).is_file(),
        actions: Some((files_install, files_uninstall)),
        settings: false,
        bulk: true,
        glyph: "\u{E8B7}", // folder
    },
];

static BUSY: AtomicBool = AtomicBool::new(false);
static JOB: AtomicUsize = AtomicUsize::new(usize::MAX); // what BUSY is working on: plugin index, or PLUGINS.len() = rollback
static INSTALLED: [AtomicBool; PLUGINS.len()] = [const { AtomicBool::new(false) }; PLUGINS.len()];
/// Installed components whose files differ from the copies this installer carries: the Update page offers only these (#1411).
static STALE: [AtomicBool; PLUGINS.len()] = [const { AtomicBool::new(false) }; PLUGINS.len()];
fn refresh() {
    let mut check = update::StaleCheck::new();
    for ((p, f), stale) in PLUGINS.iter().zip(&INSTALLED).zip(&STALE) {
        let on = (p.installed)();
        f.store(on, Relaxed);
        stale.store(on && p.actions.is_some() && check.is_stale(p.name), Relaxed);
    }
}
// Initialized when the window opens. Refreshing installed state preserves the user's checkbox choices.
static SELECTED: [AtomicBool; PLUGINS.len()] = [const { AtomicBool::new(false) }; PLUGINS.len()];
static MSG: Mutex<(String, bool)> = Mutex::new((String::new(), true));
thread_local! { static SETTINGS: Cell<Option<usize>> = const { Cell::new(None) }; } // plugin whose settings panel is open
thread_local! { static HOVER: Cell<Option<usize>> = const { Cell::new(None) }; }

fn main() {
    serene_common::launch::trust_env();
    let args: Vec<String> = serene_common::launch::args().skip(1).collect();
    if notify_ui::handle_mode_args(&args) {
        return;
    }
    if args == ["admin-request"] {
        std::process::exit(admin_request());
    }
    if !args.is_empty() {
        std::process::exit(cli(&args));
    }
    refresh();
    reset_selection();
    unsafe {
        let (mut token, mut input): (usize, GdiplusStartupInput) = (0, zeroed());
        input.GdiplusVersion = 1;
        GdiplusStartup(&mut token, &input, null_mut());
        let hi = GetModuleHandleW(null());
        let cls = wide("Serene");
        let wc = WNDCLASSW { lpfnWndProc: Some(proc), hInstance: hi, hCursor: LoadCursorW(null_mut(), IDC_ARROW), lpszClassName: cls.as_ptr(), ..zeroed() };
        RegisterClassW(&wc);
        let s = ui::scale();
        let style = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX;
        let mut r = RECT { left: 0, top: 0, right: (WIN_W * s) as i32, bottom: (WIN_H * s) as i32 };
        AdjustWindowRect(&mut r, style, 0);
        let title = wide("Serene");
        // in the middle of the room above the taskbar: Windows' own cascade put the Install button below a 768 px screen
        let mut wa: RECT = zeroed();
        let (x, y) = if SystemParametersInfoW(SPI_GETWORKAREA, 0, &mut wa as *mut _ as *mut _, 0) != 0 {
            (wa.left + ((wa.right - wa.left - (r.right - r.left)) / 2).max(0), wa.top + ((wa.bottom - wa.top - (r.bottom - r.top)) / 2).max(0))
        } else {
            (CW_USEDEFAULT, CW_USEDEFAULT)
        };
        let hwnd = CreateWindowExW(0, cls.as_ptr(), title.as_ptr(), style | WS_VISIBLE, x, y, r.right - r.left, r.bottom - r.top, null_mut(), null_mut(), hi, null());
        serene_common::icons::apply(hwnd, 1);
        let h = hwnd as isize;
        thread::spawn(move || {
            if update::look_for_update().is_some() {
                InvalidateRect(h as HWND, null(), 0);
            }
        });
        DwmSetWindowAttribute(hwnd, 20, &1i32 as *const i32 as *const _, 4); // dark title bar
        DwmSetWindowAttribute(hwnd, 35, &ui::HEAD as *const u32 as *const _, 4); // caption colour = the header's (Win11; ignored on Win10)
        let mut m: MSG = zeroed();
        while serene_common::msg::next(&mut m) {
            TranslateMessage(&m);
            DispatchMessageW(&m);
        }
    }
}
