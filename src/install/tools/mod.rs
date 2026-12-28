//! serene-settings and serene-files: programs, one exe each in its own Program Files folder.
use crate::*;
use super::owned;

mod apps;

pub(crate) use apps::*;
pub(crate) fn st_dir() -> PathBuf {
    program_files().join("serene-settings")
}

/// Copies `exe` out of the payload into `dir` (an update: the running copy is killed first) and adds the Start Menu shortcut `lnk`.
pub(crate) fn tool_install(exe: &str, dir: &Path, lnk: Option<&str>) -> Result<(), String> {
    with_payload(&[exe], |d| {
        let dst = dir.join(exe);
        i18n::proc::kill_exe(&dst);
        fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        put(&d.join(exe), &dst)?;
        if let Some(n) = lnk {
            soft(&tf!("ярлык «{n}» в меню Пуск не создан, поиск его не увидит", "Start menu shortcut '{n}' was not created, search will not find it", ar: "لم يُنشأ اختصار قائمة ابدأ '{n}'، فلن يجده البحث", ja: "スタート メニューのショートカット '{n}' を作成できませんでした。検索で見つかりません", pt: "O atalho '{n}' do menu Iniciar não foi criado; a pesquisa não o encontrará", zh: "开始菜单快捷方式「{n}」未创建，搜索将找不到它", es: "no se creó el acceso directo «{n}» del menú Inicio; la búsqueda no lo encontrará", de: "Die Startmenü-Verknüpfung „{n}“ wurde nicht erstellt, die Suche findet sie nicht", fr: "le raccourci « {n} » du menu Démarrer n’a pas été créé ; il ne sera pas trouvé par la recherche", tr: "Başlat menüsünde '{n}' kısayolu oluşturulamadı; aramada görünmeyecek", tw: "未建立「開始」功能表捷徑「{n}」，搜尋將找不到它", uk: "ярлик «{n}» у меню «Пуск» не створено, пошук його не побачить", pl: "nie utworzono skrótu „{n}” w menu Start, wyszukiwanie go nie znajdzie"), shortcut(&start_lnk(n), &dst, ""));
        }
        Ok(())
    })
}

/// The same list drives leftover detection and removal. A directory name alone proves nothing.
pub(crate) fn tool_files(name: &str) -> Result<Vec<PathBuf>, String> {
    let exes = i18n::install::component_exe_paths(name);
    let Some(dir) = exes.first().and_then(|p| p.parent()) else { return Ok(vec![]) };
    if !owned::plain_dir(dir)? { return Ok(vec![]); }
    let mut files: Vec<_> = exes.iter().flat_map(|exe| crate::update::target_files(exe)).collect();
    let extra = match name {
        "serenebar" => cfg_path(),
        _ => return Ok(files),
    };
    // Generic filenames alone are weak evidence, especially after a failed first install.
    if fs::symlink_metadata(&extra).is_ok_and(|m| m.is_file() && m.len() <= 64 * 1024)
        && let Ok(text) = fs::read_to_string(&extra) {
        let ours = match name {
            "serenebar" => matches!(text.trim(), "hide_onedrive=0" | "hide_onedrive=1"),
                    _ => false,
        };
        if ours { files.push(extra); }
    }
    Ok(files)
}

/// A Start Menu shortcut can outlive its exe. Check the target.
pub(crate) fn tool_link(name: &str) -> Option<PathBuf> {
    let label = match name {
        "serene-settings" => "Serene Settings",
        "serene-files" => "Serene Files",
        _ => return None,
    };
    let link = start_lnk(label);
    if !link.is_file() { return None; }
    let exe = i18n::install::component_exe_paths(name).into_iter().next()?;
    let quote = |p: &Path| p.display().to_string().replace('\'', "''");
    let matches = |target: &Path| {
        let check = format!("$s=(New-Object -ComObject WScript.Shell).CreateShortcut('{}'); if ($s.TargetPath -ne '{}') {{exit 1}}", quote(&link), quote(target));
        run("powershell", &["-NoProfile", "-NonInteractive", "-Command", &check]).is_ok()
    };
    matches(&exe).then_some(link)
}

pub(crate) fn tool_remove(name: &str) -> Result<(), String> {
    if let Some(link) = tool_link(name) {
        soft(name, owned::remove_file(&link));
    }
    let files = tool_files(name)?;
    let Some(dir) = files.first().and_then(|p| p.parent()) else { return Ok(()) };
    for exe in i18n::install::component_exe_paths(name) {
        i18n::proc::kill_exe(&exe);
    }
    owned::remove(dir, &files)
}
