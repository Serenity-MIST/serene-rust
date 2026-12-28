use crate::*;

const AUMID: &str = "Serene.Updater";
const AUMID_KEY: &str = r"HKCU\Software\Classes\AppUserModelId\Serene.Updater";
const PROTO_KEY: &str = r"HKCU\Software\Classes\serene-update";

fn xml_esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;").replace('\'', "&apos;")
}

/// Strictly parses `serene-update://apply/v0.8.8` and returns `Some("v0.8.8")` only for valid version strings.
pub(crate) fn parse_apply_uri(uri: &str) -> Option<String> {
    i18n::install::parse_apply_uri(uri)
}

/// Strictly parses `serene-update://dev/check` or `serene-update://dev/refresh`.
pub(crate) fn parse_dev_uri(uri: &str) -> Option<i18n::install::DevNoticeAction> {
    i18n::install::parse_dev_uri(uri)
}

/// Routes a validated `UpdateNotice` to `serene-settings` (protocol URI) or standalone `Serene Updater.exe`.
/// Developer notices never pass through Stable `--apply` or `serene-update://apply/`.
pub(crate) fn launch_notice(notice: &i18n::install::UpdateNotice) {
    if i18n::install::settings_installed() {
        let uri = i18n::install::format_notice_uri(notice);
        let _ = serene_common::launch::executable_args(&i18n::install::settings_exe(), &[&uri]);
    } else {
        let exe = {
            let u = i18n::install::updater_exe();
            if u.is_file() { u } else { i18n::install::self_exe() }
        };
        let args = i18n::install::format_updater_args(notice);
        let _ = Command::new(exe).args(&args).creation_flags(0x0800_0000).spawn();
    }
}

pub(crate) fn launch_dev_uri(action: i18n::install::DevNoticeAction) {
    let notice = match action {
        i18n::install::DevNoticeAction::Check => i18n::install::UpdateNotice::DevAvailable("0000000".into()),
        i18n::install::DevNoticeAction::Refresh => i18n::install::UpdateNotice::DevRefreshPending(None),
    };
    launch_notice(&notice);
}

fn toast_exe_path() -> PathBuf {
    let u = i18n::install::updater_exe();
    if u.is_file() {
        return u;
    }
    let s = i18n::install::self_exe();
    if s.is_file() {
        return s;
    }
    env::current_exe().unwrap_or(s)
}

fn toast_command() -> String {
    if i18n::install::settings_installed() {
        // Point directly at unelevated serene-settings.exe so clicking the toast does not pop UAC twice.
        format!("\"{}\" \"%1\"", i18n::install::settings_exe().display())
    } else {
        format!("\"{}\" --apply-uri \"%1\"", toast_exe_path().display())
    }
}

fn register_toast() {
    let cmd = toast_command();
    let _ = run("reg", &["add", AUMID_KEY, "/v", "DisplayName", "/t", "REG_SZ", "/d", "Serene Updater", "/f"]);
    let _ = run("reg", &["add", AUMID_KEY, "/v", "ShowInSettings", "/t", "REG_DWORD", "/d", "1", "/f"]);
    let _ = run("reg", &["add", PROTO_KEY, "/ve", "/t", "REG_SZ", "/d", "URL:Serene Update", "/f"]);
    let _ = run("reg", &["add", PROTO_KEY, "/v", "URL Protocol", "/t", "REG_SZ", "/d", "", "/f"]);
    let _ = run("reg", &["add", &format!(r"{PROTO_KEY}\shell\open\command"), "/ve", "/t", "REG_SZ", "/d", &cmd, "/f"]);
}

/// Keeps an existing `serene-update://` protocol registration pointing at `serene-settings.exe` when Settings is
/// installed, or at `Serene Updater.exe` when Settings is removed.
pub(crate) fn refresh_toast_if_registered() {
    if out("reg", &["query", PROTO_KEY]).is_ok() {
        register_toast();
    }
}

pub(crate) fn unregister_toast() {
    let _ = run("reg", &["delete", AUMID_KEY, "/f"]);
    let _ = run("reg", &["delete", PROTO_KEY, "/f"]);
    if let Ok(session) = init() {
        let _ = run("reg", &["delete", &i18n::reg::for_user(AUMID_KEY, &session.sid), "/f"]);
        let _ = run("reg", &["delete", &i18n::reg::for_user(PROTO_KEY, &session.sid), "/f"]);
    }
}

/// The popup has two reasons: a version to get, or one that is installed while programs still run their old copy.
fn installed(ver: &str) -> bool {
    use i18n::install::parse_ver;
    parse_ver(&update::tracked_version()).zip(parse_ver(ver)).is_some_and(|(cur, v)| cur >= v)
}

pub(super) fn notify_title(notice: &i18n::install::UpdateNotice) -> String {
    match notice {
        i18n::install::UpdateNotice::DevAvailable(sha) => tf!("Доступна dev-сборка Commit {sha}", "Developer build Commit {sha} is available", ar: "يتوفر إصدار المطورين Commit {sha}", ja: "開発者ビルド Commit {sha} が利用可能です", pt: "Build de desenvolvedor Commit {sha} disponível", zh: "开发者构建 Commit {sha} 可用", cs: "K dispozici je vývojářské sestavení Commit {sha}", es: "Compilación de desarrollador Commit {sha} disponible", de: "Entwickler-Build Commit {sha} verfügbar", fr: "Version de développement Commit {sha} disponible", tr: "Geliştirici derlemesi Commit {sha} kullanılabilir", tw: "有可用的開發者建置 Commit {sha}", ko: "개발자 빌드 Commit {sha} 사용 가능", uk: "Доступна dev-збірка Commit {sha}", pl: "Dostępna kompilacja deweloperska Commit {sha}"),
        i18n::install::UpdateNotice::DevRefreshPending(Some(sha)) => tf!("Обновление плагинов для Commit {sha} не завершено", "Plugin refresh incomplete for Commit {sha}", ar: "تحديث الإضافات غير مكتمل للإيداع Commit {sha}", ja: "Commit {sha} のプラグイン更新が未完了です", pt: "Atualização de plugins incompleta para Commit {sha}", zh: "Commit {sha} 的插件刷新未完成", cs: "Obnovení zásuvných modulů pro Commit {sha} je neúplné", es: "Actualización de complementos incompleta para Commit {sha}", de: "Plugin-Aktualisierung für Commit {sha} unvollständig", fr: "Actualisation des plugins incomplète pour Commit {sha}", tr: "Commit {sha} için eklenti yenileme eksik", tw: "Commit {sha} 的外掛程式重新整理尚未完成", ko: "Commit {sha}의 플러그인 새로 고침이 완료되지 않음", uk: "Оновлення плагінів для Commit {sha} не завершено", pl: "Odświeżanie wtyczek dla Commit {sha} niekompletne"),
        i18n::install::UpdateNotice::DevRefreshPending(None) => t!("Обновление плагинов Serene не завершено", "Serene plugin refresh is incomplete", ar: "تحديث إضافات Serene غير مكتمل", ja: "Serene プラグインの更新が未完了です", pt: "A atualização de plugins do Serene está incompleta", zh: "Serene 插件刷新未完成", cs: "Obnovení zásuvných modulů Serene je neúplné", es: "La actualización de complementos de Serene está incompleta", de: "Serene-Plugin-Aktualisierung ist unvollständig", fr: "L’actualisation des plugins Serene est incomplète", tr: "Serene eklenti yenileme tamamlanmadı", tw: "Serene 外掛程式重新整理尚未完成", ko: "Serene 플러그인 새로 고침이 완료되지 않음", uk: "Оновлення плагінів Serene не завершено", pl: "Odświeżanie wtyczek Serene niekompletne").into(),
        i18n::install::UpdateNotice::Stable(ver) if installed(ver) => tf!("Serene обновлён до {ver}", "Serene was updated to {ver}", ar: "حُدّث Serene إلى {ver}", ja: "Serene を {ver} に更新しました", pt: "Serene foi atualizado para {ver}", zh: "Serene 已更新到 {ver}", es: "Serene se actualizó a {ver}", de: "Serene wurde auf {ver} aktualisiert", fr: "Serene a été mis à jour vers {ver}", tr: "Serene {ver} sürümüne güncellendi", tw: "Serene 已更新至 {ver}", ko: "Serene가 {ver}(으)로 업데이트되었습니다", uk: "Serene оновлено до {ver}", pl: "Zaktualizowano Serene do {ver}"),
        i18n::install::UpdateNotice::Stable(ver) => tf!(
            "Доступно обновление Serene {ver}",
            "Serene {ver} is available", ar: "Serene {ver} متوفر",
            ja: "Serene {ver} が利用可能です",
            pt: "Serene {ver} está disponível",
            zh: "Serene {ver} 可用",
            es: "Serene {ver} está disponible",
            de: "Serene {ver} ist verfügbar",
            fr: "Serene {ver} est disponible",
            tr: "Serene {ver} kullanılabilir",
            tw: "Serene {ver} 已推出",
            ko: "Serene {ver} 업데이트 사용 가능", uk: "Доступне оновлення Serene {ver}", pl: "Dostępny jest Serene {ver}"
        ),
    }
}

pub(super) fn notify_body(notice: &i18n::install::UpdateNotice) -> &'static str {
    match notice {
        i18n::install::UpdateNotice::DevAvailable(_) => t!("Откройте раздел «Обновления Serene», чтобы проверить и загрузить сборку.", "Open Serene Updates to review and download this developer build.", ar: "افتح تحديثات Serene لمراجعة إصدار المطورين هذا وتنزيله.", ja: "Serene の更新を開いてこの開発者ビルドを確認・ダウンロードしてください。", pt: "Abra Atualizações do Serene para revisar e baixar esta build.", zh: "打开 Serene 更新以查看并下载此开发者构建。", cs: "Otevřete Aktualizace Serene a zkontrolujte či stáhněte toto sestavení.", es: "Abre Actualizaciones de Serene para revisar y descargar esta compilación.", de: "Öffnen Sie Serene-Updates, um diesen Entwickler-Build zu prüfen und herunterzuladen.", fr: "Ouvrez Mises à jour Serene pour examiner et télécharger cette version.", tr: "Bu geliştirici derlemesini inceleyip indirmek için Serene Güncellemeleri’ni açın.", tw: "請開啟「Serene 更新」頁面檢視並下載此開發者建置。", ko: "Serene 업데이트를 열어 이 개발자 빌드를 확인하고 다운로드하세요.", uk: "Відкрийте «Оновлення Serene», щоб перевірити та завантажити збірку.", pl: "Otwórz Aktualizacje Serene, aby przejrzeć i pobrać tę kompilację."),
        i18n::install::UpdateNotice::DevRefreshPending(_) => t!("Откройте «Обновления Serene», чтобы повторить без повторной загрузки.", "Open Serene Updates to retry refreshing plugins without downloading again.", ar: "افتح تحديثات Serene لإعادة محاولة تحديث الإضافات دون تنزيل.", ja: "Serene の更新を開いて再ダウンロードせずにプラグイン更新を再試行してください。", pt: "Abra Atualizações do Serene para tentar atualizar os plugins sem baixar de novo.", zh: "打开 Serene 更新以重试刷新插件（无需重新下载）。", cs: "Otevřete Aktualizace Serene a zopakujte obnovení bez nového stahování.", es: "Abre Actualizaciones de Serene para reintentar sin volver a descargar.", de: "Öffnen Sie Serene-Updates, um ohne erneuten Download zu wiederholen.", fr: "Ouvrez Mises à jour Serene pour réessayer sans retélécharger.", tr: "Yeniden indirmeden eklenti yenilemeyi denemek için Serene Güncellemeleri’ni açın.", tw: "請開啟「Serene 更新」頁面以重試重新整理外掛程式（無需重新下載）。", ko: "다시 다운로드하지 않고 플러그인을 새로 고치려면 Serene 업데이트를 여세요.", uk: "Відкрийте «Оновлення Serene», щоб повторити без повторного завантаження.", pl: "Otwórz Aktualizacje Serene, aby ponowić bez ponownego pobierania."),
        i18n::install::UpdateNotice::Stable(ver) if installed(ver) => t!("Перезапустите открытые программы, чтобы они перешли на новую версию.", "Restart the running programs to use the new version.", ar: "أعد تشغيل البرامج قيد التشغيل لاستخدام الإصدار الجديد.", ja: "実行中のプログラムを再起動すると、新しいバージョンになります。", pt: "Reinicie os programas em execução para usar a nova versão.", zh: "重启正在运行的程序即可使用新版本。", es: "Reinicia los programas en ejecución para usar la nueva versión.", de: "Starten Sie die laufenden Programme neu, um die neue Version zu verwenden.", fr: "Redémarrez les programmes en cours pour utiliser la nouvelle version.", tr: "Yeni sürümü kullanmak için çalışan programları yeniden başlatın.", tw: "重新啟動執行中的程式即可使用新版本。", ko: "실행 중인 프로그램을 다시 시작하면 새 버전이 적용됩니다.", uk: "Перезапустіть відкриті програми, щоб вони перейшли на нову версію.", pl: "Uruchom ponownie działające programy, aby używać nowej wersji."),
        i18n::install::UpdateNotice::Stable(_) => t!(
            "Нажмите «Обновить», чтобы обновить установленные компоненты.",
            "Update your installed Serene components when you're ready.", ar: "حدّث مكونات Serene المثبّتة لديك عندما تكون مستعدًا.",
            ja: "準備ができたらインストール済みコンポーネントを更新できます。",
            pt: "Atualize seus componentes instalados do Serene quando quiser.",
            zh: "随时更新已安装的 Serene 组件。",
            es: "Actualiza los componentes instalados de Serene cuando quieras.",
            de: "Aktualisieren Sie Ihre installierten Serene-Komponenten, wenn Sie bereit sind.",
            fr: "Mettez à jour vos composants Serene installés quand vous êtes prêt.",
            tr: "Hazır olduğunuzda kurulu Serene bileşenlerini güncelleyin.",
            tw: "準備好後即可更新已安裝的 Serene 元件。",
            ko: "준비가 되면 설치된 Serene 구성 요소를 업데이트하세요.", uk: "Натисніть «Оновити», щоб оновити встановлені компоненти.", pl: "Zaktualizuj zainstalowane składniki Serene w dogodnym momencie."
        ),
    }
}

pub(super) fn label_not_now() -> &'static str {
    t!("Не сейчас", "Not now", ar: "ليس الآن", ja: "後で", pt: "Agora não", zh: "暂不更新", es: "Ahora no", de: "Nicht jetzt", fr: "Plus tard", tr: "Şimdi değil", tw: "稍後再說", ko: "나중에", uk: "Не зараз", pl: "Nie teraz")
}

pub(super) fn label_update_now(notice: &i18n::install::UpdateNotice) -> &'static str {
    match notice {
        i18n::install::UpdateNotice::DevAvailable(_) | i18n::install::UpdateNotice::DevRefreshPending(_) => t!("Открыть", "Open Updates", ar: "فتح التحديثات", ja: "更新を開く", pt: "Abrir atualizações", zh: "打开更新", cs: "Otevřít aktualizace", es: "Abrir actualizaciones", de: "Updates öffnen", fr: "Ouvrir les mises à jour", tr: "Güncellemeleri aç", tw: "開啟更新", ko: "업데이트 열기", uk: "Відкрити", pl: "Otwórz aktualizacje"),
        i18n::install::UpdateNotice::Stable(ver) if installed(ver) => t!("Перезапустить…", "Restart…", ar: "إعادة التشغيل…", ja: "再起動…", pt: "Reiniciar…", zh: "重启…", es: "Reiniciar…", de: "Neu starten…", fr: "Redémarrer…", tr: "Yeniden başlat…", tw: "重新啟動…", ko: "다시 시작…", uk: "Перезапустити…", pl: "Uruchom ponownie…"),
        i18n::install::UpdateNotice::Stable(_) => t!("Обновить", "Update now", ar: "التحديث الآن", ja: "今すぐ更新", pt: "Atualizar", zh: "立即更新", es: "Actualizar", de: "Jetzt aktualisieren", fr: "Mettre à jour", tr: "Şimdi güncelle", tw: "立即更新", ko: "지금 업데이트", uk: "Оновити", pl: "Zaktualizuj teraz"),
    }
}

/// Sends a real native Windows 10/11 Toast notification (Action Center) using WinRT COM.
pub(super) fn show_windows_toast(notice: &i18n::install::UpdateNotice) -> Result<(), String> {
    use windows::{
        Data::Xml::Dom::XmlDocument,
        UI::Notifications::{ToastNotification, ToastNotificationManager},
        Win32::System::WinRT::{RO_INIT_MULTITHREADED, RoInitialize},
        core::HSTRING,
    };
    register_toast();
    let title = xml_esc(&notify_title(notice));
    let body = xml_esc(notify_body(notice));
    let not_now = xml_esc(label_not_now());
    let update_now = xml_esc(label_update_now(notice));
    let uri = xml_esc(&i18n::install::format_notice_uri(notice));
    let xml_str = format!(
        r#"<toast activationType="protocol" launch="{uri}"><visual><binding template="ToastGeneric"><text>{title}</text><text>{body}</text></binding></visual><actions><action content="{not_now}" activationType="system" arguments="dismiss"/><action content="{update_now}" activationType="protocol" arguments="{uri}"/></actions></toast>"#
    );
    unsafe {
        let _ = RoInitialize(RO_INIT_MULTITHREADED);
    }
    let doc = XmlDocument::new().map_err(|e| e.to_string())?;
    doc.LoadXml(&HSTRING::from(xml_str)).map_err(|e| e.to_string())?;
    let toast = ToastNotification::CreateToastNotification(&doc).map_err(|e| e.to_string())?;
    let notifier = ToastNotificationManager::CreateToastNotifierWithId(&HSTRING::from(AUMID)).map_err(|e| e.to_string())?;
    notifier.Show(&toast).map_err(|e| e.to_string())?;
    Ok(())
}
