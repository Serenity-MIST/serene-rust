//! serenebar: the bottom bar instead of the taskbar, plus serenekeys hotkeys and the PowerShell profile block.
use super::lyrics;
use crate::*;

pub(crate) fn bar_dir() -> PathBuf {
    program_files().join("serenebar")
}

/// The View Bar Spotify widget lives in the signed-in user's profile, so its settings.ini is writable even though the installer
/// runs elevated. Everything in that profile is done `launch::as_user`. None when nobody is signed in.
pub(crate) fn vbs_exe() -> Option<PathBuf> {
    user_local_appdata().map(|d| d.join(r"Serene\spotify-widget\view-bar-spotify.exe"))
}

pub(crate) fn user_local_appdata() -> Option<PathBuf> {
    serene_common::launch::user_profile().map(|p| p.join(r"AppData\Local"))
}

pub(crate) fn user_roaming_appdata() -> Option<PathBuf> {
    serene_common::launch::user_profile().map(|p| p.join(r"AppData\Roaming"))
}

pub(crate) const RUN_KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";

// serenebar.cfg next to serenebar.exe (the bar re-reads it every few seconds). Missing file = OneDrive hidden.
pub(crate) fn cfg_path() -> PathBuf {
    bar_dir().join("serenebar.cfg")
}

pub(crate) fn od_hidden() -> bool {
    fs::read_to_string(cfg_path()).map_or(true, |c| !c.contains("hide_onedrive=0"))
}

pub(crate) fn set_od_hidden(v: bool) -> Result<(), String> {
    fs::create_dir_all(bar_dir()).and_then(|_| serene_common::files::save(cfg_path(), format!("hide_onedrive={}\n", v as u8))).map_err(|e| e.to_string())
}

// Optional reversible HKLM policy to disable Windows Feeds (Win10 19041..21999) or Widgets (Win11 22000+).
// Recorded in serenebar's change journal so uninstall deletes the policy value if it was absent beforehand.
const FEEDS_PREF_KEY: &str = r"HKLM\SOFTWARE\serene-setup";
const HIDE_FEEDS: &str = "HideFeedsWidgets";

pub(crate) fn serenebar_journal() -> Result<Journal, String> {
    Journal::open("serenebar", Vec::new)
}

pub(crate) fn feeds_policy_supported() -> bool {
    i18n::shell_block::feeds_policy_for_build(i18n::windows_build()).is_some()
}

pub(crate) fn feeds_hidden() -> bool {
    i18n::reg::get_dword(FEEDS_PREF_KEY, HIDE_FEEDS) == Some(1)
}

fn apply_feeds_policy(j: &Journal) -> Result<(), String> {
    if let Some((key, name)) = i18n::shell_block::feeds_policy_for_build(i18n::windows_build()) {
        j.set_reg(key, name, "REG_DWORD", "0")?;
    }
    Ok(())
}

/// Toggles the opt-in HKLM Feeds/Widgets policy. When serenebar is installed, applies or restores the journal entry at once.
pub(crate) fn set_feeds_hidden(hide: bool) -> Result<(), String> {
    if bar_dir().join("serenebar.exe").is_file() {
        let j = serenebar_journal()?;
        if hide {
            apply_feeds_policy(&j)?;
        } else {
            j.give_back()?;
        }
    }
    reg_add_dword(FEEDS_PREF_KEY, HIDE_FEEDS, u32::from(hide))?;
    log(&format!("serenebar: {HIDE_FEEDS}={}", hide as u8));
    Ok(())
}

// PowerShell profile block (profile.ps1 next to this file: zoxide, grep->rg, ll->eza, cat->bat) that lives exactly as long as serenebar is installed.
// Written to Windows PowerShell 5.1 and, if installed, pwsh 7 (each has its own $PROFILE).
// The profile is the signed-in user's (session.rs), also when UAC was answered with another administrator.
// $o = the profile as it is, $t = without our block, $c = the encoding to write it back with. PowerShell 5.1's Get-Content takes
// UTF-8 without a BOM for ANSI, so the file is read through .NET: UTF-8 or a BOM; anything else byte for byte as Latin-1.
pub(crate) fn ps_strip() -> String {
    format!(r"$ErrorActionPreference='Stop'; {} $c=New-Object Text.UTF8Encoding($true,$true); $o=''; if(Test-Path -LiteralPath $p){{try{{$r=New-Object IO.StreamReader($p,$c,$true); try{{$o=$r.ReadToEnd(); $c=$r.CurrentEncoding}}finally{{$r.Close()}}}}catch{{$c=[Text.Encoding]::GetEncoding(28591); $o=[IO.File]::ReadAllText($p,$c)}}}}; $t=[regex]::Replace($o,'(?s)# >>> serenebar >>>.*?# <<< serenebar <<<\r?\n?','');", profile_path())
}
pub(crate) const PS_BLOCK: &str = include_str!("profile.ps1");
pub(crate) const SHELLS: [&str; 2] = ["powershell", "pwsh"];

// Where scripts are not allowed (the Windows default is Restricted) a profile only prints an error in every new window, so
// there the block is not written and an earlier one is taken out. Process scope is ours, not the user's: skipped.
pub(crate) fn profile_install() -> Result<(), String> {
    let add = "New-Item -Force -ItemType Directory (Split-Path $p) | Out-Null; [IO.File]::WriteAllText($p, $t.TrimEnd() + [Environment]::NewLine + $b + [Environment]::NewLine, $c)";
    let remove = "if($t.Trim()){[IO.File]::WriteAllText($p, $t, $c)}else{Remove-Item -LiteralPath $p}";
    shells_run(&format!("{}$b=@'\n{PS_BLOCK}'@; $e=Get-ExecutionPolicy -List | Where-Object {{$_.Scope -ne 'Process' -and $_.ExecutionPolicy -ne 'Undefined'}} | Select-Object -First 1; if([string]$e.ExecutionPolicy -match '^(RemoteSigned|Unrestricted|Bypass)$'){{{add}}}elseif($o.Contains('# >>> serenebar >>>')){{{remove}}}", ps_strip()))
}

pub(crate) fn profile_uninstall() -> Result<(), String> {
    // a profile without our block is left as it is; one with nothing but the block is deleted
    shells_run(&format!("{} if($t -ne $o){{if($t.Trim()){{[IO.File]::WriteAllText($p, $t, $c)}}else{{Remove-Item -LiteralPath $p}}}}", ps_strip()))
}

/// Runs `script` in every shell. Only the first (always present) can fail the call: a missing pwsh is not an error.
pub(crate) fn shells_run(script: &str) -> Result<(), String> {
    let r = run(&serene_common::launch::system_program(SHELLS[0]), &["-NoProfile", "-Command", script]);
    let _ = run(&serene_common::launch::system_program(SHELLS[1]), &["-NoProfile", "-Command", script]);
    r
}

/// Rusty lyrics: next to the bar. It ends at once until the user switches it on ("Rusty lyrics: on" in the search).
fn lyrics_install(payload: &Path) {
    let exe = bar_dir().join("rusty-lyrics.exe");
    let _ = run("taskkill", &["/f", "/im", "rusty-lyrics.exe"]);
    soft("rusty-lyrics", put(&payload.join("rusty-lyrics.exe"), &exe));
    if user_roaming_appdata().is_some_and(|d| serene_common::launch::as_user(|| lyrics::add(&d.join(r"Serene\mods"))) == Some(true)) {
        let _ = serene_common::launch::program(&exe.to_string_lossy());
    }
}

/// View Bar Spotify, its mod file and the `viewbar` command, all in the signed-in user's profile.
fn widget_install(src: &Path) {
    let (Some(exe), Some(la), Some(ra)) = (vbs_exe(), user_local_appdata(), user_roaming_appdata()) else { return };
    let _ = run("taskkill", &["/f", "/im", "view-bar-spotify.exe"]);
    let placed = serene_common::launch::as_user(|| {
        let _ = fs::create_dir_all(exe.parent().unwrap());
        let mods = ra.join(r"Serene\mods");
        let _ = fs::create_dir_all(&mods);
        let _ = fs::write(mods.join("view-bar-spotify.txt"), include_str!("../../mods/view-bar-spotify.txt"));
        let wa = la.join(r"Microsoft\WindowsApps");
        let _ = fs::create_dir_all(&wa);
        let _ = fs::write(wa.join("viewbar.cmd"), format!("@echo off\r\nrem View Bar Spotify\r\nset \"how=\"\r\nif /i \"%~1\"==\"off\" set \"how=--close\"\r\nstart \"\" \"{}\" %how%\r\n", exe.display()));
        put(src, &exe)
    });
    soft("view-bar-spotify", placed.unwrap_or(Ok(())));
    let _ = serene_common::launch::program(&exe.to_string_lossy());
}

pub(crate) fn bar_install() -> Result<(), String> {
    // our bar brings Start: Windows' own, and Widgets, stop running on a first install. An update keeps the choice (Settings, "Windows parts").
    let first = !bar_dir().join("serenebar.exe").is_file();
    bar_files()?;
    if first {
        for part in [i18n::parts::Part::Start, i18n::parts::Part::Widgets] {
            soft(part.name(), windows_part(part, true));
        }
    }
    Ok(())
}

/// Lets the phone reach Serene Link, from the home network and nowhere else; None takes that back.
pub(crate) fn phone_rule(exe: Option<&Path>) -> Result<(), String> {
    const NAME: &str = "name=Serene Link";
    let _ = run("netsh", &["advfirewall", "firewall", "delete", "rule", NAME]);
    let Some(exe) = exe else { return Ok(()) };
    run("netsh", &["advfirewall", "firewall", "add", "rule", NAME, "dir=in", "action=allow", &format!("program={}", exe.display()), "remoteip=localsubnet", "profile=any"])
}

fn bar_files() -> Result<(), String> {
    with_payload(&["serenebar.exe", "serene-clean.exe", "serenekeys.exe", "serene-link.exe", "oxid-settings.exe", "view-bar-spotify.exe", "rusty-lyrics.exe"], |d| {
        fs::create_dir_all(bar_dir()).map_err(|e| e.to_string())?;
        let _ = run("taskkill", &["/f", "/im", "oxid-settings.exe"]);
        put(&d.join("oxid-settings.exe"), &bar_dir().join("oxid-settings.exe"))?;
        widget_install(&d.join("view-bar-spotify.exe"));
        let dst = bar_dir().join("serenebar.exe");
        let _ = run("taskkill", &["/f", "/im", "serenebar.exe"]);
        put(&d.join("serenebar.exe"), &dst)?;
        fs::create_dir_all(tm_dir()).map_err(|e| e.to_string())?;
        put(&d.join("serene-clean.exe"), &tm_dir().join("serene-clean.exe"))?; // serenebar menu "Чистильщик диска"
        // the connection to the phone: the taskbar starts it when there is a phone
        let link = bar_dir().join("serene-link.exe");
        let _ = run("taskkill", &["/f", "/im", "serene-link.exe"]);
        put(&d.join("serene-link.exe"), &link)?;
        soft("firewall", phone_rule(Some(&link)));
        let rsh = bar_dir().join("serenekeys.exe"); // Win+1/2/3 desktop hotkeys, no args = hotkeys
        let _ = run("taskkill", &["/f", "/im", "serenekeys.exe"]);
        put(&d.join("serenekeys.exe"), &rsh)?;
        if logon_task("serenekeys", &rsh) {
            let _ = reg_del_val(RUN_KEY, "serenekeys");
        } else {
            reg_add_str(RUN_KEY, "serenekeys", &format!("\"{}\"", rsh.display()))?; // fallback
        }
        let _ = serene_common::launch::program(&rsh.to_string_lossy());
        run(dst.to_str().unwrap(), &["--restore"])?; // clean state in case a killed instance left the taskbar hidden
        // The bar runs elevated (a task with the highest run level starts it at logon without a UAC prompt): that lets it close
        // elevated windows and click elevated apps' tray icons. It starts everything else through explorer, i.e. unelevated.
        // Fallback when the task cannot be made: the plain Run key and a normal-rights bar.
        if user_task("serenebar", &dst, "", true, crate::task::When::Logon).is_ok() && crate::task::run("serenebar").is_ok() {
            let _ = reg_del_val(RUN_KEY, "serenebar");
        } else {
            WARN.lock().unwrap().push(t!("задача serenebar не создана: запуск через Run, без прав администратора", "serenebar task was not created: it starts via Run, without administrator rights", ar: "لم تُنشأ مهمة serenebar: فهي تبدأ عبر Run، دون صلاحيات المسؤول", ja: "serenebar タスクを作成できませんでした: 管理者権限なしで Run 経由で起動します", pt: "a tarefa serenebar não foi criada: ela inicia pelo Run, sem direitos de administrador", zh: "serenebar 计划任务未创建：它将通过 Run 启动，没有管理员权限", es: "no se creó la tarea serenebar: se inicia mediante Run, sin permisos de administrador", de: "Aufgabe serenebar wurde nicht erstellt: Start über Run, ohne Administratorrechte", fr: "la tâche serenebar n’a pas été créée : elle démarre via Run, sans droits d’administrateur", tr: "serenebar görevi oluşturulamadı: yönetici izni olmadan Çalıştır üzerinden başlayacak", tw: "未建立 serenebar 排程工作：它將透過 Run 機碼啟動，且不具系統管理員權限", uk: "завдання serenebar не створено: запуск через Run, без прав адміністратора", pl: "nie utworzono zadania serenebar: uruchamia się przez Run, bez uprawnień administratora").into());
            reg_add_str(RUN_KEY, "serenebar", &format!("\"{}\"", dst.display()))?;
            let _ = serene_common::launch::program(&dst.to_string_lossy()); // normal user token, like serene-launcher
        }
        lyrics_install(d);
        if feeds_hidden() {
            if let Ok(j) = serenebar_journal() {
                soft("feeds-policy", apply_feeds_policy(&j));
            }
        }
        soft(t!("профиль PowerShell не записан", "PowerShell profile was not written", ar: "لم يُكتب ملف تعريف PowerShell", ja: "PowerShell プロファイルを書き込めませんでした", pt: "o perfil do PowerShell não foi gravado", zh: "PowerShell 配置文件未写入", es: "no se escribió el perfil de PowerShell", de: "Das PowerShell-Profil wurde nicht geschrieben", fr: "le profil PowerShell n’a pas été écrit", tr: "PowerShell profili yazılamadı", tw: "未寫入 PowerShell 設定檔", uk: "профіль PowerShell не записано", pl: "nie zapisano profilu PowerShell"), profile_install()); // a shell nicety, must not fail the bar install
        Ok(())
    })
}

/// The task manager's Speed page can block the Windows Start menu and widgets (boost/shell.rs), but only while the bar stands in
/// for them: without the bar there would be no Start menu at all. Only our own value goes, not another program's debugger.
pub(crate) fn unblock_start() {
    for exe in i18n::shell_block::SHELL_EXES {
        let key = i18n::shell_block::ifeo_key(exe);
        if i18n::reg::get_text(&key, "Debugger").is_some_and(|d| i18n::shell_block::is_noop_debugger(&d)) {
            soft(exe, reg_del_val(&key, "Debugger"));
        }
    }
}

/// Windows gives up on its Start menu for minutes after it was ended a few times, also once nothing blocks it any more:
/// Explorer then waits half a minute for it before it draws a taskbar, and Start does not open. Who gave up is this user's
/// `sihost.exe`; Windows starts a new one at once, which knows nothing of it. Measured: 67 seconds became 4.
pub(crate) fn fresh_shell_host() {
    use windows_sys::Win32::System::RemoteDesktop::ProcessIdToSessionId;
    let session = |pid| { let mut s = 0; (unsafe { ProcessIdToSessionId(pid, &mut s) } != 0).then_some(s) };
    let mine = session(std::process::id());
    // ended, but maybe not gone yet: an Explorer that meets their windows does not become the shell
    wait_for(4_000, || {
        let gone = |n| i18n::proc::pids(n).is_empty();
        gone("serenebar.exe") && (gone("serene-desktop.exe") || !gone("serene-session.exe")) // with the session our desktop stays
    });
    let hosts = || i18n::proc::pids("sihost.exe").into_iter().filter(|&p| mine.is_some() && session(p) == mine).collect::<Vec<_>>();
    let old = hosts();
    if old.is_empty() { return; }
    old.iter().copied().for_each(i18n::proc::kill);
    // an Explorer that starts before the new one is there finds no Start again
    let came = wait_for(10_000, || hosts().iter().any(|p| !old.contains(p)));
    std::thread::sleep(std::time::Duration::from_millis(700));
    log(&format!("Windows' shell host was ended{}", if came { ", a new one runs" } else { " and did not come back in 10 s" }));
}

fn wait_for(ms: u64, mut done: impl FnMut() -> bool) -> bool {
    let end = std::time::Instant::now() + std::time::Duration::from_millis(ms);
    while std::time::Instant::now() < end {
        if done() { return true; }
        std::thread::sleep(std::time::Duration::from_millis(200));
    }
    done()
}

/// Explorer's taskbar window. Ours has the same class while it runs: it is stopped by the time this is asked.
fn taskbar() -> Option<HWND> {
    let w = unsafe { FindWindowW(wide("Shell_TrayWnd").as_ptr(), null()) };
    (!w.is_null()).then_some(w)
}

/// Shown, and on the screen: one that hides itself keeps only a line of itself there. Windows 11 makes the window first
/// and what is seen in it (the content bridge) later.
fn taskbar_stands() -> bool {
    taskbar().is_some_and(|w| unsafe {
        let mut r: RECT = zeroed();
        if i18n::win11() && FindWindowExW(w, null_mut(), wide("Windows.UI.Composition.DesktopWindowContentBridge").as_ptr(), null()).is_null() {
            return false;
        }
        IsWindowVisible(w) != 0 && GetWindowRect(w, &mut r) != 0 && r.top < GetSystemMetrics(SM_CYSCREEN) - 10 && r.bottom > 10 && r.left < GetSystemMetrics(SM_CXSCREEN) - 10 && r.right > 10
    })
}

pub(crate) fn bar_uninstall() -> Result<(), String> {
    let start_was_blocked = i18n::parts::Part::Start.is_off();
    let journal = serenebar_journal().ok();
    if let Some(ref j) = journal {
        soft("feeds-policy", j.give_back());
    }
    unblock_start();
    let _ = reg_del_val(RUN_KEY, "serenebar");
    let _ = crate::task::delete("serenebar");
    let _ = reg_del_val(RUN_KEY, "serenekeys");
    let _ = crate::task::delete("serenekeys");
    let _ = run("taskkill", &["/f", "/im", "serenekeys.exe"]);
    let _ = run("taskkill", &["/f", "/im", "serenebar.exe"]);
    let _ = run("taskkill", &["/f", "/im", "serene-link.exe"]); // after the bar, which would start it again
    let _ = phone_rule(None);
    if start_was_blocked { fresh_shell_host(); } // after our taskbar is gone, see rollback_with
    serene_common::calm::wake_all(); // the bar was the one to wake the programs it had slowed
    let _ = run("taskkill", &["/f", "/im", "oxid-settings.exe"]);
    let _ = run("taskkill", &["/f", "/im", "rusty-lyrics.exe"]);
    let _ = run("taskkill", &["/f", "/im", "view-bar-spotify.exe"]);
    if let (Some(exe), Some(la), Some(ra)) = (vbs_exe(), user_local_appdata(), user_roaming_appdata()) {
        serene_common::launch::as_user(|| {
            lyrics::remove(&ra.join(r"Serene\mods"));
            let dir = exe.parent().unwrap();
            if super::owned::plain_dir(dir) == Ok(true) {
                let mut files = crate::update::target_files(&exe);
                if !files.is_empty() {
                    files.extend(["settings.ini", "settings.ini.novo", "errors.log"].map(|n| dir.join(n)).into_iter().filter(|p| p.is_file()));
                }
                let _ = super::owned::remove(dir, &files);
            }
            let _ = fs::remove_file(ra.join(r"Serene\mods\view-bar-spotify.txt"));
            let _ = fs::remove_file(la.join(r"Microsoft\WindowsApps\viewbar.cmd"));
        });
    }
    let _ = profile_uninstall();
    // Claude Code must not keep calling an exe that is about to go. The copy runs as the user (their settings.json).
    let exe = bar_dir().join("serenebar.exe");
    if exe.is_file() && serene_common::launch::executable_args(&exe, &["--claude-hooks", "off"]) {
        std::thread::sleep(std::time::Duration::from_millis(1500)); // shortcut: not awaited, see that it ran if hooks stay behind
    }
    let exe = bar_dir().join("serenebar.exe"); // a killed bar cannot restore the taskbar itself
    // with serene-desktop still there, serene-session keeps the session
    let explorer = !rx_dir().join("serene-desktop.exe").is_file();
    if explorer {
        if start_was_blocked {
            // one that started without Windows' Start has a broken one (see rollback_with)
            serene_common::proc::kill_shell_explorers();
            std::thread::sleep(std::time::Duration::from_millis(800));
        }
        serene_common::settings::ensure_explorer_shell();
        wait_for(12_000, || taskbar().is_some()); // an Explorer that is only starting has no taskbar to give back yet
        std::thread::sleep(std::time::Duration::from_millis(1500));
    }
    let r = if exe.is_file() { run(exe.to_str().unwrap(), &["--restore"]) } else { Ok(()) };
    if explorer && exe.is_file() {
        // Explorer may still be laying its taskbar out and hide it again: looked at, not assumed
        for _ in 0..4 {
            if wait_for(6_000, taskbar_stands) { break; }
            let _ = run(exe.to_str().unwrap(), &["--restore"]);
        }
        if !taskbar_stands() {
            log("serenebar: the Windows taskbar did not come back, Explorer is started again");
            serene_common::proc::kill_shell_explorers();
            std::thread::sleep(std::time::Duration::from_millis(800));
            serene_common::settings::ensure_explorer_shell();
            wait_for(12_000, || taskbar().is_some());
            let _ = run(exe.to_str().unwrap(), &["--restore"]);
            if !wait_for(12_000, taskbar_stands) {
                WARN.lock().unwrap().push("Windows taskbar: sign out and in again to see it".into());
            }
        }
    }
    let r = r.and_then(|()| tool_remove("serenebar")); // a failed restore keeps the exe, so the uninstall can be repeated
    if let Some(ref j) = journal {
        j.finish_if(r.is_ok() && !bar_dir().join("serenebar.exe").is_file());
    }
    cleaner_release(tm_dir().join("serene-tasks.exe").is_file());
    r
}
