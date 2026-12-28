//! Settings for a window drawn by another toolkit (`files/crates/settings`, GPUI).
//!
//! Everything that reads or changes Windows stays here, behind a window that is never shown: it gets the timers, the
//! broadcasts and the results of the threads as the visible one does. The other side draws [`Line`]s and hands clicks back;
//! a click becomes the same message a click in the old window is, so both do exactly the same. What only makes sense as a
//! picture (the displays, wallpapers, colour circles) is painted by the old code into a [`Picture`].
//!
//! All of it on one thread, the one that called [`start`] and runs the message loop.
#![allow(unsafe_op_in_unsafe_fn)]

use super::*;
use std::cell::{Cell, OnceCell};
use windows_sys::Win32::System::DataExchange::COPYDATASTRUCT;

const CLASS: &str = "SereneSettingsHost";
/// The hidden window is this wide at 100 %: the rows are as wide as they get.
const WIDE: i32 = SIDE + COL_MAX + 48;
const HIGH: i32 = 900;

thread_local! {
    static HOST: Cell<isize> = const { Cell::new(0) };
    static CHANGED: OnceCell<Box<dyn Fn(Change)>> = const { OnceCell::new() };
}

/// Why the other side is called.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Change {
    /// Something on the page may read differently.
    Page,
    /// Another start of the program: come to the front (the page is open already).
    Front,
}

/// A page in the list on the left, or a row a search found.
pub struct Place {
    pub page: usize,
    pub title: String,
    /// The section it starts, at the first page of one.
    pub section: Option<&'static str>,
    /// In Segoe Fluent Icons / Segoe MDL2 Assets.
    pub glyph: &'static str,
    /// 0x00BBGGRR.
    pub color: u32,
    /// Where a search result is: "Page › Section". Empty for a page.
    pub path: String,
    found: Option<sidebar::Entry>,
}

#[derive(Clone, PartialEq, Debug)]
pub enum Mood { Good, Todo, Off }

/// The right side of a line.
#[derive(Clone, PartialEq, Debug)]
pub enum Control {
    /// The title of the card that starts here.
    Title,
    Text(String),
    Percent(u8),
    /// None: no such device, it cannot be used.
    Switch(Option<bool>),
    /// A value picked from a list, see [`choices`].
    List(String),
    /// A click does something; the value is only shown.
    Button(String),
    /// None: no such device.
    Slider(Option<f32>),
    State(String, Mood),
    /// `lines` rows drawn as one picture, see [`picture`].
    Picture { lines: usize },
}

/// What stands before the label.
#[derive(Clone, PartialEq, Debug)]
pub enum Lead {
    None,
    /// Signal bars, 0 to 4 lit, and whether it is the one in use.
    Signal(u32, bool),
    Glyph(&'static str, bool),
    /// The icon of a program: file and index.
    Program(String, i32),
}

#[derive(Clone, PartialEq, Debug)]
pub struct Line {
    pub row: usize,
    pub label: String,
    pub hint: String,
    pub control: Control,
    pub lead: Lead,
    /// Has a button that removes it.
    pub bin: bool,
    /// Clicking the line itself (not its switch) opens something below it: whether that is open.
    pub folds: Option<bool>,
    /// A detail of the line above.
    pub detail: bool,
    /// The row a search opened.
    pub found: bool,
}

/// Pixels, top row first, four bytes each: blue, green, red, opacity.
pub struct Picture { pub wide: u32, pub high: u32, pub bgra: Vec<u8> }

/// What the bottom bar asks for or says.
pub enum Bar {
    None,
    Says(String),
    /// A field to fill in.
    Asks { label: String, text: String, secret: bool, wrong: Option<String> },
    /// A display change that goes back by itself.
    Confirm { seconds: u32 },
}

fn host() -> HWND { HOST.get() as HWND }

fn tell(c: Change) { CHANGED.with(|f| if let Some(f) = f.get() { f(c) }) }

/// The elevated helpers and the other jobs that need no window. True: done, the program ends.
pub fn helper() -> bool {
    if cli_job() { return true; }
    serene_common::style::set_own_style(serene_common::style::tools_style());
    serene_common::crash::log_panics("serene-settings");
    false
}

/// Opens the hidden window. False: another one runs and was told what to open. `changed` is called on this thread, from
/// inside the message loop.
pub fn start(changed: impl Fn(Change) + 'static) -> bool {
    let args: Vec<String> = serene_common::launch::args().collect();
    let arg = args.get(1).map(String::as_str);
    let page = start_page(arg);
    let update = arg.and_then(serene_common::install::parse_apply_uri);
    unsafe {
        let class = wide(CLASS);
        let old = FindWindowW(class.as_ptr(), null());
        if !old.is_null() {
            let mut pid = 0;
            GetWindowThreadProcessId(old, &mut pid);
            AllowSetForegroundWindow(pid);
            let data = COPYDATASTRUCT { dwData: page.map_or(0, |p| p + 1), cbData: 0, lpData: null_mut() };
            SendMessageTimeoutW(old, WM_COPYDATA, 0, (&raw const data) as LPARAM, SMTO_ABORTIFHUNG, 2000, null_mut());
            return false;
        }
        CHANGED.with(|f| _ = f.set(Box::new(changed)));
        audio::init();
        let (mut token, mut input): (usize, windows_sys::Win32::Graphics::GdiPlus::GdiplusStartupInput) = (0, std::mem::zeroed());
        input.GdiplusVersion = 1;
        windows_sys::Win32::Graphics::GdiPlus::GdiplusStartup(&mut token, &input, null_mut());
        let (pages, layout) = (pages_for(|i| i == page.unwrap_or(0)), display::layout()); // before the borrow: COM can run the window procedure
        APP.with_borrow_mut(|a| (a.pages, a.page, a.home, a.dpi, a.layout) = (pages, page.unwrap_or(0), false, 96, layout));
        refresh_fonts();
        let inst = GetModuleHandleW(null());
        let wc = WNDCLASSW { lpfnWndProc: Some(host_proc), hInstance: inst, lpszClassName: class.as_ptr(), ..std::mem::zeroed() };
        RegisterClassW(&wc);
        // a tool window without a title: in no list of windows. Not a message-only one, those get no broadcasts
        let hwnd = CreateWindowExW(WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE, class.as_ptr(), null(), WS_POPUP, 0, 0, WIDE, HIGH, null_mut(), null_mut(), inst, null());
        HOST.set(hwnd as isize);
        MAIN.store(hwnd as isize, std::sync::atomic::Ordering::Relaxed);
        bright::refresh(ping);
        wifi::watch(hwnd);
        bt::refresh(ping);
        open(page.unwrap_or(0));
        // a notification's "Update" button
        if let Some(v) = update.filter(|v| offered(v)) { run_serene_apply(v); }
        SetTimer(hwnd, 2, 4000, None);
        SetTimer(hwnd, FILL_TIMER, 400, None);
    }
    true
}

unsafe extern "system" fn host_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_CLOSE => return 0, // it lives as long as the program
        WM_COPYDATA => {
            let page = (*(lp as *const COPYDATASTRUCT)).dwData;
            if page > 0 && page <= PAGE_KEYS.len() { open(page - 1); }
            tell(Change::Front);
            return 1;
        }
        _ => {}
    }
    let r = proc(hwnd, msg, wp, lp);
    let shows = matches!(msg, WM_NOTE | WM_REFRESH | WM_SETTINGCHANGE | WM_DISPLAYCHANGE | WM_COMMAND | netdata::WM_NET | wifi::WM_WIFI)
        || msg == serene_common::shortcuts::msg() || msg == serene_common::style::msg()
        // the page fills behind the scenes, which shows nowhere
        || msg == WM_TIMER && wp != FILL_TIMER && wp != 4;
    if shows && hwnd == host() { tell(Change::Page); }
    r
}

/// The colours of the suite: white or black, and the accent (0x00BBGGRR).
pub fn dark() -> bool { !serene_common::style::style().light() }
pub fn accent() -> u32 { serene_common::style::shared_accent() }

/// The pages, or what `search` finds.
pub fn places(search: &str) -> Vec<Place> {
    if !search.trim().is_empty() { serenebar_opts::refresh_index(); }
    let entries = APP.with_borrow(|a| sidebar::entries(&a.pages, search));
    let mut section = None;
    let mut out = vec![];
    for e in entries {
        let hit = match &e {
            sidebar::Entry::Group(g) => { section = Some(g.title()); continue }
            sidebar::Entry::Item(hit) => hit,
        };
        let page = hit.page;
        let title = APP.with_borrow(|a| a.pages.get(page).map(|p| p.title.clone()).unwrap_or_default());
        let (glyph, color) = ICONS[page];
        let (title, path) = if hit.name.is_empty() { (title, String::new()) } else if hit.section.is_empty() { (hit.name.clone(), title) } else { (hit.name.clone(), format!("{title} › {}", hit.section)) };
        out.push(Place { page, title, section: section.take(), glyph, color, path, found: Some(e) });
    }
    out
}

/// Opens what [`places`] listed.
pub fn go(place: &Place) {
    match &place.found {
        Some(sidebar::Entry::Item(hit)) if !hit.name.is_empty() => unsafe { find::open(host(), hit.page, hit.section.clone(), hit.name.clone()) },
        _ => open(place.page),
    }
    tell(Change::Page);
}

pub fn open(page: usize) { unsafe { goto(host(), page) } }

/// One level up, inside Security and Taskbar. False: there is none.
pub fn back() -> bool {
    let done = unsafe { close_subview(host()) };
    if done { tell(Change::Page); }
    done
}

/// The open page, its title, and whether it is inside another one.
pub fn page() -> (usize, String, bool) {
    let (page, title) = APP.with_borrow(|a| (a.page, a.pages.get(a.page).map(|p| p.title.clone()).unwrap_or_default()));
    let inside = page == SECURITY_PAGE && !security::is_home() || page == SERENEBAR_PAGE && !serenebar_opts::is_home();
    let sub = if !inside { String::new() } else if page == SERENEBAR_PAGE { serenebar_opts::page_title() } else { security::page_title() };
    (page, if sub.is_empty() { title } else { sub }, inside)
}

/// The cards a page opens with instead of lines: title, text, glyph, colour (0x00BBGGRR).
pub fn cards() -> Vec<(String, String, &'static str, u32)> {
    match APP.with_borrow(|a| a.page) {
        SECURITY_PAGE if security::is_home() => security::card_texts(),
        SERENEBAR_PAGE if serenebar_opts::is_home() => serenebar_opts::card_texts(),
        _ => vec![],
    }
}

pub fn press_card(i: usize) {
    let opened = match APP.with_borrow(|a| a.page) {
        SECURITY_PAGE => security::click_card(host(), i),
        SERENEBAR_PAGE => serenebar_opts::click_card(i),
        _ => false,
    };
    if opened {
        APP.with_borrow_mut(|a| (a.scroll, a.armed) = (0, None));
        unsafe { refresh_page(host()) };
    }
    tell(Change::Page);
}

fn text_of(row: &Row) -> (String, Control, Lead) {
    let plain = |l: &String, c| (l.clone(), c, Lead::None);
    match row {
        Row::Header(s) => plain(s, Control::Title),
        Row::Info(l, v) => plain(l, Control::Text(v.clone())),
        Row::Progress(l, p) => plain(l, Control::Percent(*p)),
        Row::Toggle { label, key, name, on_when, default } => plain(label, Control::Switch(Some(is_on(sys::dword(HKEY_CURRENT_USER, key, name), *on_when, *default)))),
        Row::Switch(l, value, _) => plain(l, Control::Switch(value())),
        Row::Optional(_, title, on) => plain(title, Control::Switch(Some(*on))),
        Row::Cycle(l, value, op) => {
            let v = if let Op::AppOut(pid) = op { audio::app_out::text(*pid) } else { value() };
            plain(l, if listed(*op) { Control::List(v) } else if matches!(op, Op::Nop) { Control::Text(v) } else { Control::Button(v) })
        }
        Row::Slider(l, dial, icon) => (l.clone(), Control::Slider(dial.level()), icon.clone().map_or(Lead::None, |(f, i)| Lead::Program(f, i))),
        Row::Item(l, v, cmd) => {
            let lead = if let Cmd::Uninstall(_, Some((f, i))) = cmd { Lead::Program(f.clone(), *i) } else { Lead::None };
            (l.clone(), Control::Button(v.clone()), lead)
        }
        Row::State(l, v, tone) => plain(l, Control::State(v.clone(), match tone { Tone::Good => Mood::Good, Tone::Todo => Mood::Todo, Tone::Off => Mood::Off })),
        Row::Wifi(n, note) => (n.ssid.clone(), Control::Button(note.clone()), Lead::Signal(bars(n.quality), n.connected)),
        Row::Adapter(ad, _) => (ad.name.clone(), Control::Button(ad.status()), Lead::Glyph(if ad.wifi { "\u{E701}" } else { "\u{E839}" }, ad.up)),
        Row::Menu(e) => plain(&e.name, Control::Switch(Some(e.on))),
        Row::Detail(menu::Detail::Info(l, v)) => plain(l, Control::Text(v.clone())),
        Row::Detail(menu::Detail::File { label, path }) => plain(label, Control::Button(path.clone())),
        Row::Hint(inner, _) => text_of(inner),
        Row::Arrange(_) | Row::Styles(_) | Row::Walls(..) | Row::Swatches(_) | Row::Preview(_) | Row::BarPreview(..) | Row::BarPosition(_) | Row::PowerOrder | Row::BarMenuItem(..) => plain(&String::new(), Control::Picture { lines: 1 }),
    }
}

/// Options of the other window's own looks, and those of a style that is not chosen (they only said which one it takes).
fn of_the_old_window(row: &Row) -> bool {
    match row {
        Row::Hint(inner, _) => of_the_old_window(inner),
        Row::Switch(_, _, Op::Appearance(_)) => serene_common::style::atmos::current().is_none(),
        Row::Cycle(_, _, op @ Op::Appearance(_)) => !listed(*op),
        Row::Switch(_, _, op) => matches!(op, Op::MiniButton | Op::Aurora),
        _ => false,
    }
}

/// How many rows from `i` on are one picture; 0: this one is none.
fn picture_rows(rows: &[Row], i: usize) -> usize {
    let part = |r: &Row| match r {
        Row::Arrange(k) | Row::Preview(k) => Some((4, *k as usize)),
        Row::Styles(k) => Some((2, *k as usize % 2)),
        Row::Swatches(k) | Row::Walls(_, k) | Row::BarPreview(_, k) | Row::BarPosition(k) => Some((2, *k as usize % 2)),
        Row::PowerOrder | Row::BarMenuItem(..) => Some((1, 0)),
        _ => None,
    };
    let Some((n, 0)) = part(&rows[i]) else { return 0 };
    n.min(rows.len() - i)
}

/// The page as lines, every value read now.
pub fn lines() -> Vec<Line> {
    stale();
    if !cards().is_empty() { return vec![]; }
    let (page, rows) = APP.with_borrow_mut(|a| { let i = a.page; (i, a.pages.get_mut(i).map(|p| std::mem::take(&mut p.rows)).unwrap_or_default()) });
    // read outside the borrow: a COM call can run the window procedure
    let found = APP.with_borrow(find::marked_row).filter(|&i| i < rows.len());
    let (mut out, mut i) = (Vec::with_capacity(rows.len()), 0);
    while i < rows.len() {
        if of_the_old_window(&rows[i]) { i += 1; continue; }
        let line = |label, hint, control, lead| Line { row: i, label, hint, control, lead, bin: false, folds: None, detail: false, found: found == Some(i) };
        let n = picture_rows(&rows, i);
        if n > 0 {
            out.push(line(String::new(), String::new(), Control::Picture { lines: n }, Lead::None));
            i += n;
            continue;
        }
        let (inner, hint) = match &rows[i] { Row::Hint(inner, h) => (inner.as_ref(), h.clone()), r => (r, String::new()) };
        let (label, control, lead) = text_of(inner);
        let mut l = line(label, hint, control, lead);
        match inner {
            Row::Item(_, _, Cmd::BtDevice(_)) => l.bin = true,
            Row::Menu(e) => { l.hint = e.subtitle.clone(); l.folds = Some(menu::is_open(&e.clsid)); }
            Row::Adapter(ad, open) => { l.hint = ad.summary(); l.folds = Some(*open); }
            Row::Detail(_) => l.detail = true,
            _ => {}
        }
        out.push(l);
        i += 1;
    }
    APP.with_borrow_mut(|a| if let Some(p) = a.pages.get_mut(page) { if p.rows.is_empty() { p.rows = rows; } });
    out
}

/// Client x and y of a row in the hidden window, scrolled so that the row is in its upper part, and the row's height.
fn spot(row: usize) -> Option<(i32, i32, i32)> {
    APP.with_borrow_mut(|a| {
        let rows = &a.pages.get(a.page)?.rows;
        let (top, high) = (row_top(rows, row), row_height(rows.get(row)?));
        a.scroll = top;
        Some((col(WIDE * a.dpi / 96, a.dpi).0, ROWS_TOP * a.dpi / 96, high * a.dpi / 96))
    })
}

fn at(x: i32, y: i32) -> LPARAM { ((y as u32) << 16 | (x as u32 & 0xFFFF)) as LPARAM }

/// Which part of a line was clicked.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Part { Label, End }

/// A click on a line.
pub fn press(row: usize, part: Part) {
    let Some((l, y, high)) = spot(row) else { return };
    let r = col(WIDE * APP.with_borrow(|a| a.dpi) / 96, APP.with_borrow(|a| a.dpi)).1;
    let x = if part == Part::End { r - 22 } else { l + 60 };
    unsafe {
        SendMessageW(host(), WM_LBUTTONDOWN, 0, at(x, y + high / 2));
        SendMessageW(host(), WM_LBUTTONUP, 0, at(x, y + high / 2));
    }
    APP.with_borrow_mut(|a| a.pick = None); // the other window opens its own list
    tell(Change::Page);
}

/// The menu of a line (a network, a Bluetooth device), at the pointer.
pub fn menu(row: usize) {
    let Some((l, y, high)) = spot(row) else { return };
    unsafe {
        let mut p = POINT { x: 0, y: 0 };
        GetCursorPos(&mut p);
        // the menu opens where the click was: the hidden window moves under the pointer
        SetWindowPos(host(), null_mut(), p.x - l - 60, p.y - y - high / 2, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE);
        SendMessageW(host(), WM_RBUTTONUP, 0, at(l + 60, y + high / 2));
    }
    tell(Change::Page);
}

fn op_of(row: usize) -> Option<Op> {
    APP.with_borrow(|a| {
        let r = a.pages.get(a.page)?.rows.get(row)?;
        match if let Row::Hint(inner, _) = r { inner.as_ref() } else { r } { Row::Cycle(_, _, op) => Some(*op), _ => None }
    })
}

/// The values of a [`Control::List`] and the one it has.
pub fn choices(row: usize) -> Option<(Vec<String>, Option<usize>)> { labels::choices(op_of(row)?) }

pub fn choose(row: usize, i: usize) {
    if let Some(op) = op_of(row) { unsafe { labels::choose(host(), op, i) } }
    unsafe { refresh_page(host()) };
    tell(Change::Page);
}

/// Moves the slider of a line, 0 to 1. The page is not read again: this comes many times a second.
pub fn slide(row: usize, to: f32) {
    let dial = APP.with_borrow(|a| match a.pages.get(a.page)?.rows.get(row)? { Row::Slider(_, d, _) => Some(*d), _ => None });
    if let Some(d) = dial { d.set((to.clamp(0.0, 1.0) * 100.0).round() / 100.0); }
}

/// The filter of the list of programs; None on every other page.
pub fn filter() -> Option<String> { APP.with_borrow(|a| (a.page == APPS_PAGE).then(|| a.app_query.clone())) }

pub fn set_filter(text: &str) {
    APP.with_borrow_mut(|a| filter_apps(a, text));
    unsafe { refresh_page(host()) };
    tell(Change::Page);
}

pub fn bar_now() -> Bar {
    let (pending, msg, edit) = APP.with_borrow(|a| (a.pending, a.msg.clone(), a.prompt.as_ref().map(|p| (prompt_label(p), matches!(p, Prompt::Key(..) | Prompt::EapPass(..) | Prompt::HotPass), a.edit))));
    if pending > 0 { return Bar::Confirm { seconds: pending }; }
    match (edit, msg) {
        (Some((label, secret, edit)), wrong) => Bar::Asks { label, text: if secret { String::new() } else { unsafe { edit_text(edit) } }, secret, wrong },
        (None, Some(m)) => Bar::Says(m),
        (None, None) => Bar::None,
    }
}

/// Enter in the field of [`Bar::Asks`]; None gives up.
pub fn answer(text: Option<&str>) {
    unsafe {
        let edit = APP.with_borrow(|a| a.edit);
        if let (Some(t), true) = (text, edit != 0) { SetWindowTextW(edit as HWND, wide(t).as_ptr()); }
        SendMessageW(host(), WM_EDIT_KEY, if text.is_some() { VK_RETURN } else { VK_ESCAPE } as usize, 0);
    }
    tell(Change::Page);
}

/// Keeps the changed display mode, or takes it back.
pub fn confirm(keep: bool) {
    unsafe { finish_confirm(host(), keep) };
    tell(Change::Page);
}

/// Whether a line waits for the keys of a shortcut: the next key goes to [`key`].
pub fn wants_keys() -> bool { shortcut_keys::waiting() }

/// A key pressed while [`wants_keys`]: its virtual key code. Ctrl, Alt, Shift and Win are read from the keyboard.
pub fn key(vk: u32) {
    unsafe { SendMessageW(host(), WM_KEYDOWN, vk as usize, 0) };
    tell(Change::Page);
}

/// Draws the picture that starts at `row`, `scale` 1.0 at 100 %.
pub fn picture(row: usize, scale: f32) -> Option<Picture> {
    let dpi = (96.0 * scale).round() as i32;
    let before = APP.with_borrow(|a| a.dpi);
    let used = |dpi: i32| {
        APP.with_borrow_mut(|a| a.dpi = dpi);
        refresh_fonts();
    };
    used(dpi);
    let pic = APP.with_borrow(|a| {
        let rows = &a.pages.get(a.page)?.rows;
        let n = picture_rows(rows, row).max(1);
        let p = |v: i32| v * dpi / 96;
        let (l, r) = col(p(WIDE), dpi);
        let top = p(ROWS_TOP + row_top(rows, row));
        let high = p(rows[row..row + n].iter().map(row_height).sum());
        let t = theme();
        paint_alpha(p(WIDE), high, l..r, t.card, |dc| unsafe {
            let view = RECT { left: 0, top: 0, right: p(WIDE), bottom: high };
            let mut ink = Ink::new(view, 1.0);
            paint_rows(dc, a, t, view, top, None, &mut ink);
            ink.flush(dc, view, a);
        })
    });
    used(before);
    pic
}

/// A click in the picture at `x`, `y`, as parts of its width and height.
pub fn press_picture(row: usize, x: f32, y: f32, event: Mouse) {
    let Some((l, top, _)) = spot(row) else { return };
    let (dpi, high) = APP.with_borrow(|a| (a.dpi, a.pages.get(a.page).map_or(0, |p| p.rows[row..row + picture_rows(&p.rows, row).max(1)].iter().map(row_height).sum::<i32>())));
    let r = col(WIDE * dpi / 96, dpi).1;
    let lp = at(l + ((r - l) as f32 * x) as i32, top + ((high * dpi / 96) as f32 * y) as i32);
    let msg = match event { Mouse::Down => WM_LBUTTONDOWN, Mouse::Move => WM_MOUSEMOVE, Mouse::Up => WM_LBUTTONUP };
    unsafe { SendMessageW(host(), msg, 0, lp) };
    tell(Change::Page);
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mouse { Down, Move, Up }

/// The icon of a program, `size` pixels. Reads the file, so from a thread of its own.
pub fn program_picture(file: &str, index: i32, size: i32) -> Option<Picture> {
    let mut icon: HICON = null_mut();
    if unsafe { windows_sys::Win32::UI::Shell::SHDefExtractIconW(wide(file).as_ptr(), index, 0, &mut icon, null_mut(), size as u32 & 0xFFFF) } != 0 || icon.is_null() { return None; }
    let on = |ground: u32| dib_of(size, size, ground, |dc| unsafe { _ = DrawIconEx(dc, 0, 0, icon, size, size, 0, null_mut(), DI_NORMAL) });
    let both = (on(0), on(0xFF_FFFF));
    unsafe { DestroyIcon(icon) };
    Some(Picture { wide: size as u32, high: size as u32, bgra: cut_out(&both.0?, &both.1?) })
}

/// What `draw` paints on a ground of `ground` (0x00BBGGRR), as pixels.
fn dib_of(w: i32, h: i32, ground: u32, draw: impl FnOnce(HDC)) -> Option<Vec<u8>> {
    unsafe {
        let screen = GetDC(null_mut());
        let mem = CreateCompatibleDC(screen);
        let made = glass::dib(screen, w.max(1), h.max(1));
        ReleaseDC(null_mut(), screen);
        let Some((bmp, bits)) = made else { DeleteDC(mem); return None };
        let old = SelectObject(mem, bmp as _);
        let brush = CreateSolidBrush(ground);
        FillRect(mem, &RECT { left: 0, top: 0, right: w, bottom: h }, brush);
        DeleteObject(brush as _);
        draw(mem);
        GdiFlush();
        let px = std::slice::from_raw_parts(bits as *const u8, (w * h * 4) as usize).to_vec();
        SelectObject(mem, old);
        DeleteObject(bmp as _);
        DeleteDC(mem);
        Some(px)
    }
}

/// The same drawing on black and on white: how much of the ground shows through is the opacity.
fn cut_out(black: &[u8], white: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(black.len());
    for (b, w) in black.as_chunks::<4>().0.iter().zip(white.as_chunks::<4>().0) {
        let through = (0..3).map(|i| w[i].saturating_sub(b[i])).max().unwrap_or(0);
        let a = 255 - through;
        let full = |c: u8| if a == 0 { 0 } else { (u32::from(c) * 255 / u32::from(a)).min(255) as u8 };
        out.extend([full(b[0]), full(b[1]), full(b[2]), a]);
    }
    out
}

/// The columns `cut` of `draw` on the colour of a card, which becomes transparent where nothing else was painted.
fn paint_alpha(w: i32, h: i32, cut: std::ops::Range<i32>, card: u32, draw: impl FnOnce(HDC)) -> Option<Picture> {
    let px = dib_of(w, h, card, draw)?;
    let ground = [(card >> 16) as u8, (card >> 8) as u8, card as u8];
    let mut bgra = Vec::with_capacity(((cut.end - cut.start) * h * 4) as usize);
    for line in px.chunks_exact(w as usize * 4) {
        for p in line[cut.start as usize * 4..cut.end as usize * 4].as_chunks::<4>().0 {
            bgra.extend(if [p[0], p[1], p[2]] == ground { [0; 4] } else { [p[0], p[1], p[2], 255] });
        }
    }
    Some(Picture { wide: (cut.end - cut.start) as u32, high: h as u32, bgra })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pictures_take_their_rows_together() {
        let rows = [Row::Header("a".into()), Row::Preview(0), Row::Preview(1), Row::Preview(2), Row::Preview(3), Row::Swatches(0), Row::Swatches(1), Row::PowerOrder, Row::Info("b".into(), "c".into())];
        assert_eq!((0..rows.len()).map(|i| picture_rows(&rows, i)).collect::<Vec<_>>(), [0, 4, 0, 0, 0, 2, 0, 1, 0]);
        assert_eq!(picture_rows(&[Row::Arrange(0), Row::Arrange(1)], 0), 2, "cut off");
    }

    #[test]
    fn a_drawing_on_black_and_white_gives_its_opacity() {
        // nothing drawn, a solid red (BGRA), half a white
        let out = cut_out(&[0, 0, 0, 0, 0, 0, 255, 0, 128, 128, 128, 0], &[255, 255, 255, 0, 0, 0, 255, 0, 255, 255, 255, 0]);
        assert_eq!(out, [0, 0, 0, 0, 0, 0, 255, 255, 255, 255, 255, 128]);
    }

    #[test]
    fn a_click_keeps_both_coordinates() {
        let lp = at(300, 120);
        assert_eq!(((lp & 0xFFFF) as i16 as i32, ((lp >> 16) & 0xFFFF) as i16 as i32), (300, 120));
    }
}
