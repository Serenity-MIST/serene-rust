//! serene-desktop: the command line and handing a folder to an open window.
//! (split out of main.rs; shares its items through `super::*`).

use super::*;

const FORWARDED: &str = "--wr-session-child";

/// Keep ordinary folder windows free of admin rights. A process launched from an elevated shell
/// may otherwise start chat clients with elevated rights as well.
/// With UAC off there is no non-elevated session token to borrow: the window then opens in this
/// process, as it does for Windows' own Explorer.
/// Return true whenever this process must stop, even if the handoff failed.
fn stop_for_forwarding() -> bool {
    match forward_file_window_with(admin_membership(), serene_common::launch::uac_disabled(), serene_common::launch::args().skip(1), |args| {
        env::current_exe().is_ok_and(|exe| serene_common::launch::executable_args(&exe, args))
    }) {
        Forward::Continue => false,
        Forward::Launched => true,
        Forward::Failed => {
            crate::actions::warn(ptr::null_mut(), t!("Не удалось открыть папку без повышения прав. Попробуйте открыть её из обычного сеанса рабочего стола.", "Could not open the folder without elevation. Try opening it from your normal desktop session.", ar: "تعذر فتح المجلد دون رفع الصلاحيات. حاول فتحه من جلسة سطح المكتب العادية.", ja: "管理者権限を使わずにフォルダーを開けませんでした。通常のデスクトップセッションから開いてください。", pt: "Não foi possível abrir a pasta sem elevar os privilégios. Tente abri-la na sessão normal da área de trabalho.", zh: "无法在不提升权限的情况下打开文件夹。请尝试从普通桌面会话打开。", cs: "Složku se nepodařilo otevřít bez zvýšení oprávnění. Zkuste ji otevřít z běžné relace plochy.", es: "No se pudo abrir la carpeta sin elevar privilegios. Intente abrirla desde su sesión de escritorio habitual.", de: "Der Ordner konnte nicht ohne erhöhte Rechte geöffnet werden. Versuchen Sie, ihn in Ihrer normalen Desktopsitzung zu öffnen.", fr: "Impossible d’ouvrir le dossier sans élévation de privilèges. Essayez de l’ouvrir depuis votre session de bureau habituelle.", tr: "Klasör yükseltilmiş yetkiler olmadan açılamadı. Normal masaüstü oturumunuzdan açmayı deneyin.", tw: "無法以一般使用者權限開啟資料夾。請嘗試從一般桌面工作階段開啟。", ko: "관리자 권한 없이 폴더를 열 수 없습니다. 일반 데스크톱 세션에서 열어 보세요.", uk: "Не вдалося відкрити папку без підвищення прав. Спробуйте відкрити її зі звичайного сеансу робочого столу.", pl: "Nie udało się otworzyć folderu bez uprawnień administratora. Spróbuj otworzyć go ze zwykłej sesji pulpitu."));
            true
        }
    }
}

/// Query the enabled Administrators SID, as IsUserAnAdmin (used by the session-user launcher) does.
/// The runas basic-user fallback can have TokenElevation=true but a deny-only Administrators SID.
/// A query error is not evidence that the process is safe to continue.
fn admin_membership() -> Option<bool> {
    use windows_sys::Win32::Security::{CheckTokenMembership, CreateWellKnownSid, WinBuiltinAdministratorsSid, SECURITY_MAX_SID_SIZE};
    let mut sid = [0u32; (SECURITY_MAX_SID_SIZE as usize).div_ceil(4)];
    let mut size = std::mem::size_of_val(&sid) as u32;
    let mut member = 0;
    unsafe {
        if CreateWellKnownSid(WinBuiltinAdministratorsSid, ptr::null_mut(), sid.as_mut_ptr().cast(), &mut size) == 0
            || CheckTokenMembership(ptr::null_mut(), sid.as_mut_ptr().cast(), &mut member) == 0 {
            return None;
        }
    }
    Some(member != 0)
}

#[derive(Debug, PartialEq, Eq)]
enum Forward { Continue, Launched, Failed }

fn forward_file_window_with(admin: Option<bool>, uac_off: bool, args: impl Iterator<Item = String>, launch: impl FnOnce(&[&str]) -> bool) -> Forward {
    match admin {
        Some(false) => return Forward::Continue,
        None => return Forward::Failed,
        Some(true) => {}
    }
    // UAC off: every administrator token is elevated and the forwarded child keeps admin rights (#3769), so it would
    // stop at the mark below. Open the folder in this process, as Windows' Explorer does when UAC is off.
    // With UAC on keep forwarding even when no normal token is found: the basic-user fallback still applies then.
    if uac_off { return Forward::Continue; }
    let args: Vec<_> = args.collect();
    // A marked child that still has admin rights must neither keep running nor retry the handoff.
    if args.last().is_some_and(|a| a == FORWARDED) { return Forward::Failed; }
    let mut refs: Vec<_> = args.iter().map(String::as_str).collect();
    refs.push(FORWARDED);
    if launch(&refs) { Forward::Launched } else { Forward::Failed }
}

/// Started with a folder: Serene Files shows it. Every way in (folder verbs, Win+E, the bar, the desktop) starts this program,
/// so this is the one place that hands them on. Without Serene Files, Windows' own Explorer shows the folder.
pub(super) fn open_folder() {
    if stop_for_forwarding() || hand_to_serene_files() { return; }
    let (path, select) = parse_start_path(start_args());
    let folder = if select || path.is_file() { path.parent().map(Path::to_path_buf).unwrap_or(path) } else { path };
    let address = if folder.as_os_str().is_empty() { "shell:MyComputerFolder".into() } else { folder.to_string_lossy() };
    explore(&address);
}

/// Opens `address` in a real Explorer window. Only the "open" verb of folders is ours, "explore" still has Explorer's own
/// handler. The hop mark stops any loop that remains.
pub(super) fn explore(address: &str) {
    if env::var_os("RX_NS_HOP").is_some() { return; }
    unsafe { env::set_var("RX_NS_HOP", "1") }; // inherited by whatever the shell starts from here
    let (f, v) = (w(address), w("explore"));
    let mut sei: SHELLEXECUTEINFOW = unsafe { std::mem::zeroed() };
    sei.cbSize = size_of::<SHELLEXECUTEINFOW>() as u32;
    sei.fMask = 0x0000_0100 | 0x0000_0400; // SEE_MASK_NOASYNC (we exit right after) | SEE_MASK_FLAG_NO_UI
    sei.lpVerb = v.as_ptr();
    sei.lpFile = f.as_ptr();
    sei.nShow = SW_SHOWNORMAL;
    unsafe { ShellExecuteExW(&mut sei) };
}

fn hand_to_serene_files() -> bool {
    let exe = PathBuf::from(serene_common::launch::program_files_dir()).join(r"serene-files\serene-files.exe");
    if !exe.is_file() { return false; }
    std::process::Command::new(&exe).args(files_args(start_args())).spawn().is_ok()
}

/// Our arguments as Serene Files takes them: a path, `--select` before one that is to be selected in its folder.
fn files_args(args: impl Iterator<Item = String>) -> Vec<std::ffi::OsString> {
    let args: Vec<String> = args.collect();
    let new_window = args.iter().any(|a| a == "--new-window");
    let (p, select) = parse_start_path(args.into_iter());
    let mut out: Vec<std::ffi::OsString> = vec![];
    if new_window { out.push("--new-window".into()); }
    if !p.as_os_str().is_empty() {
        if select { out.push("--select".into()); }
        out.push(p.into());
    }
    out
}

/// `--choose-app <file>`: only the window that asks which program is to open a file, for Serene Files and for our own desktop
/// where nothing is known to open it. Windows' own (`OpenWith.exe`) runs but stays invisible while Explorer is not the shell.
pub(crate) fn choose_app() -> bool {
    let mut args = env::args_os().skip(1);
    if args.next().is_none_or(|a| a != "--choose-app") { return false; }
    let Some(file) = args.next().map(PathBuf::from) else { return true };
    sh::init();
    unsafe {
        ui::init_scale();
        ui::gdiplus_start();
        ui::dark_mode();
        appchooser::choose(ptr::null_mut(), &file);
    }
    true
}

/// Asks for `file` in a process of its own, so that the desktop goes on. False: ask Windows.
pub(crate) fn ask_app(file: &Path) -> bool {
    !serene_common::settings::explorer_ready() && file.is_file()
        && env::current_exe().is_ok_and(|me| std::process::Command::new(me).arg("--choose-app").arg(file).spawn().is_ok())
}

#[cfg(test)]
#[test]
fn serene_files_gets_the_path_and_what_to_select() {
    let of = |a: &[&str]| files_args(a.iter().map(|s| s.to_string()));
    assert_eq!(of(&[]), Vec::<std::ffi::OsString>::new());
    assert_eq!(of(&[r"C:\Windows"]), [r"C:\Windows"]);
    assert_eq!(of(&["--select", r"C:\a b\c.txt"]), ["--select", r"C:\a b\c.txt"]);
    assert_eq!(of(&[r"/select,C:\a b\c.txt"]), ["--select", r"C:\a b\c.txt"]);
    assert_eq!(of(&["--new-window", r"D:\"]), ["--new-window", r"D:\"]);
}

fn start_args() -> impl Iterator<Item = String> { serene_common::launch::args().skip(1).filter(|a| a != FORWARDED) }

/// The path on the command line (empty: none), and whether it is to be selected in its folder. Understands `/select,"C:\a\b.txt"`
/// (what browsers and other apps pass for "show in folder") and the other ways Explorer is started.
pub(super) fn parse_start_path(args: impl Iterator<Item = String>) -> (PathBuf, bool) {
    let mut explicit_select = false;
    let mut rest: Vec<String> = Vec::new();
    for raw in args.filter(|arg| arg != "--new-window") {
        if !rest.is_empty() {
            let t = raw.trim().trim_matches('"');
            if !t.is_empty() {
                rest.push(t.to_string());
            }
            continue;
        }
        let mut s = raw.trim();
        loop {
            let low = s.to_ascii_lowercase();
            if let Some(after) = low
                .strip_prefix("/n,")
                .or_else(|| low.strip_prefix("/e,"))
                .or_else(|| low.strip_prefix("/separate,"))
                .or_else(|| low.strip_prefix("/reuse,"))
            {
                let cut = s.len() - after.len();
                s = s[cut..].trim_start();
                continue;
            }
            if matches!(low.as_str(), "/n" | "/e" | "/separate" | "/reuse") {
                s = "";
                break;
            }
            if low.starts_with("/select,") || low.starts_with("--select,") || low.starts_with("--select=") {
                explicit_select = true;
                s = s.get(if low.starts_with("/select,") { 8 } else { 9 }..).unwrap_or("").trim_start();
                break;
            }
            if matches!(low.as_str(), "/select" | "--select") {
                explicit_select = true;
                s = "";
                break;
            }
            if let Some(after) = low.strip_prefix("/root,") {
                let cut = s.len() - after.len();
                s = s[cut..].trim_start();
                break;
            }
            break;
        }
        let clean = s.trim_matches('"');
        if !clean.is_empty() {
            rest.push(clean.to_string());
        }
    }
    let p = normalize_launch_path(&rest.join(" "));
    let select = explicit_select && !p.as_os_str().is_empty();
    (p, select)
}

fn normalize_launch_path(raw: &str) -> PathBuf {
    let trimmed = raw.trim().trim_matches('"');
    let without_sep = trimmed.trim_end_matches(['\\', '/']);
    if without_sep.strip_prefix(r"\\?\").unwrap_or(without_sep).as_bytes().get(1..) == Some(b":") {
        PathBuf::from(format!("{without_sep}\\"))
    } else if !without_sep.is_empty() {
        PathBuf::from(without_sep)
    } else {
        PathBuf::from(trimmed)
    }
}

/// Another app asked the shell to show `path` in a folder (`SHOpenFolderAndSelectItems`): a window opens on it.
pub(super) fn on_resident_select(path: &Path) -> windows::core::Result<()> {
    use std::os::windows::process::CommandExt;
    let exe = std::env::current_exe().map_err(|_| windows::Win32::Foundation::E_FAIL)?;
    std::process::Command::new(exe).raw_arg(format!("/select,\"{}\"", path.display())).spawn().map_err(|_| windows::Win32::Foundation::E_FAIL)?;
    Ok(())
}

#[cfg(test)]
mod forward_tests {
    use super::*;

    #[test]
    fn actual_membership_agrees_with_launcher_predicate() {
        assert_eq!(admin_membership(), Some(unsafe { IsUserAnAdmin() != 0 }));
    }

    #[test]
    fn normal_process_continues_without_relaunching() {
        assert_eq!(forward_file_window_with(Some(false), false, std::iter::empty(), |_| panic!("unexpected relaunch")), Forward::Continue);
    }

    #[test]
    fn restricted_basic_user_child_continues_without_relaunching() {
        // High integrity/TokenElevation=true does not make a deny-only Administrators SID a member.
        assert_eq!(forward_file_window_with(Some(false), false, [FORWARDED.to_string()].into_iter(), |_| panic!("unexpected relaunch")), Forward::Continue);
    }

    #[test]
    fn unknown_admin_membership_stops_without_relaunching() {
        assert_eq!(forward_file_window_with(None, false, std::iter::empty(), |_| panic!("unexpected relaunch")), Forward::Failed);
    }

    #[test]
    fn elevated_process_stops_after_forwarding_arguments() {
        let args = [r"C:\測試 folder", "--new-window"];
        assert_eq!(forward_file_window_with(Some(true), false, args.into_iter().map(String::from), |args| {
            assert_eq!(args, [r"C:\測試 folder", "--new-window", FORWARDED]);
            true
        }), Forward::Launched);
    }

    #[test]
    fn failed_relaunch_is_not_permission_to_continue() {
        assert_eq!(forward_file_window_with(Some(true), false, std::iter::empty(), |_| false), Forward::Failed);
    }

    #[test]
    fn still_admin_child_stops_without_relaunching_again() {
        assert_eq!(forward_file_window_with(Some(true), false, [FORWARDED.to_string()].into_iter(), |_| panic!("unexpected relaunch")), Forward::Failed);
    }

    #[test]
    fn uac_off_opens_the_folder_in_the_elevated_process() {
        // No non-elevated token exists with UAC off (#3492): a forwarded child would be admin again and stop at the mark.
        assert_eq!(forward_file_window_with(Some(true), true, std::iter::empty(), |_| panic!("unexpected relaunch")), Forward::Continue);
        assert_eq!(forward_file_window_with(Some(true), true, [FORWARDED.to_string()].into_iter(), |_| panic!("unexpected relaunch")), Forward::Continue);
    }
}
