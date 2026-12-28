//! Trial: the bar runs for a while from a temporary folder and is then closed and the taskbar put back. Nothing is
//! installed: no tasks, no Run keys, no services, no files left in Program Files.
use std::{sync::{Arc, atomic::{AtomicBool, Ordering::Relaxed}}, time::{Duration, Instant}};
use crate::*;


fn title() -> &'static str {
    t!("Serene: пробный режим", "Serene trial", ar: "تجربة Serene", ja: "Serene: 試用", pt: "Serene: teste", zh: "Serene 试用", es: "Prueba de Serene", de: "Serene-Test", fr: "Essai Serene", tr: "Serene deneme sürümü", tw: "Serene 試用", uk: "Serene: пробний режим", pl: "Wersja próbna Serene")
}

pub(crate) fn trial(minutes: u64) -> Result<String, String> {
    if bar_dir().join("serenebar.exe").is_file() || !serene_common::proc::pids("serenebar.exe").is_empty() {
        return Err(t!("serenebar уже установлен: пробный режим не нужен", "serenebar is already installed: no trial needed", ar: "serenebar مثبّت بالفعل: لا حاجة إلى التجربة", ja: "serenebar は既にインストール済みです: 試用は不要です", pt: "o serenebar já está instalado: não precisa de teste", zh: "serenebar 已安装：无需试用", es: "serenebar ya está instalado: no hace falta la prueba", de: "serenebar ist bereits installiert: Kein Test nötig", fr: "serenebar est déjà installé : aucun essai n’est nécessaire", tr: "serenebar zaten yüklü: denemeye gerek yok", tw: "serenebar 已安裝：無須試用", uk: "serenebar уже встановлено: пробний режим не потрібен", pl: "serenebar jest już zainstalowany: wersja próbna nie jest potrzebna").into());
    }
    // the folder of with_payload: under Program Files, so a user process cannot swap the exe while it runs
    with_payload(&["serenebar.exe"], |d| {
        let bar = d.join("serenebar.exe");
        if !serene_common::launch::program(&bar.to_string_lossy()) {
            return Err(t!("не удалось запустить serenebar", "could not start serenebar", ar: "تعذر بدء serenebar", ja: "serenebar を起動できませんでした", pt: "não foi possível iniciar o serenebar", zh: "无法启动 serenebar", es: "no se pudo iniciar serenebar", de: "serenebar konnte nicht gestartet werden", fr: "impossible de démarrer serenebar", tr: "serenebar başlatılamadı", tw: "無法啟動 serenebar", uk: "не вдалося запустити serenebar", pl: "nie udało się uruchomić serenebar").into());
        }
        log(&format!("trial: {minutes} min"));
        let text = tf!(
            "Serene запущен на пробу на {minutes} мин: панель, «Пуск», быстрые настройки.\n\nНажмите ОК, чтобы закончить раньше. Потом панель закроется, а панель задач Windows вернётся.",
            "Serene is running as a trial for {minutes} min: the bar, Start, quick settings.\n\nPress OK to end it sooner. Then the bar closes and the Windows taskbar comes back.", ar: "يعمل Serene تجريبيًا لمدة {minutes} دقيقة: الشريط، وابدأ، والإعدادات السريعة.\n\nاضغط موافق لإنهائه مبكرًا. عندها يُغلق الشريط ويعود شريط مهام Windows.",
            ja: "Serene を {minutes} 分間試用中です: バー、スタート、クイック設定。\n\n早く終えるには OK を押してください。その後バーが閉じ、Windows のタスクバーが戻ります。",
            pt: "A Serene está em teste por {minutes} min: a barra, o Iniciar, as configurações rápidas.\n\nPressione OK para terminar antes. Depois a barra fecha e a barra de tarefas do Windows volta.",
            zh: "Serene 正在试用 {minutes} 分钟：任务栏、开始菜单、快速设置。\n\n按“确定”可提前结束。之后 Serene 任务栏会关闭，Windows 任务栏会恢复。", es: "Serene se está ejecutando como prueba durante {minutes} min: la barra, Inicio y la configuración rápida.\n\nPulsa Aceptar para terminarla antes. Entonces la barra se cierra y vuelve la barra de tareas de Windows.", de: "Serene läuft {minutes} Min. im Testmodus: Leiste, Start, Schnelleinstellungen.\n\nKlicken Sie auf OK, um früher zu beenden. Danach schließt sich die Leiste, und die Windows-Taskleiste kehrt zurück.", fr: "Serene fonctionne en mode d’essai pendant {minutes} min : barre, menu Démarrer et paramètres rapides.\n\nAppuyez sur OK pour mettre fin à l’essai plus tôt. La barre se fermera et la barre des tâches Windows réapparaîtra.", tr: "Serene {minutes} dakika deneme modunda çalışıyor: çubuk, Başlat ve hızlı ayarlar.\n\nDaha erken bitirmek için Tamam'a basın. Çubuk kapanınca Windows görev çubuğu geri gelecek.", tw: "Serene 正在試用 {minutes} 分鐘：工作列、「開始」功能表與快速設定。\n\n按「確定」可提前結束。結束後 Serene 工作列將會關閉，並還原原本的 Windows 工作列。", uk: "Serene запущено у пробному режимі на {minutes} хв: панель, «Пуск», швидкі налаштування.\n\nНатисніть ОК, щоб завершити раніше. Потім панель закриється, а панель завдань Windows повернеться.", pl: "Serene działa próbnie przez {minutes} min: pasek, Start, szybkie ustawienia.\n\nNaciśnij OK, aby zakończyć wcześniej. Pasek się wtedy zamknie i wróci pasek zadań Windows."
        );
        wait_for_end(&text, minutes);
        // installed while the trial ran: that bar is the user's now, leave it and the taskbar alone
        if bar_dir().join("serenebar.exe").is_file() {
            log("trial: ended, serenebar was installed meanwhile");
            return Ok(String::new());
        }
        let _ = run("taskkill", &["/f", "/im", "serenebar.exe"]);
        run(&bar.to_string_lossy(), &["--restore"])?; // the killed bar cannot put the taskbar back itself
        log("trial: ended");
        Ok(t!("Пробный режим закончен, всё как было", "Trial ended, everything is as it was", ar: "انتهت التجربة، وعاد كل شيء كما كان", ja: "試用を終了しました。すべて元どおりです", pt: "Teste encerrado, tudo está como antes", zh: "试用已结束，一切恢复原样", es: "Prueba terminada, todo está como antes", de: "Testmodus beendet, alles ist wieder wie vorher", fr: "L’essai est terminé, tout est revenu à l’état initial", tr: "Deneme bitti; her şey eski hâlinde", tw: "試用已結束，一切已還原", uk: "Пробний режим завершено, усе як було", pl: "Próba zakończona, wszystko jest jak wcześniej").into())
    })
}

/// Returns when the person ends the trial or the time is up. A stray Enter, Esc or WM_CLOSE must not end it (#943):
/// OK only asks "end now?", whose default is No and which has no way to be closed.
fn wait_for_end(text: &str, minutes: u64) {
    let question = t!("Закончить пробный режим сейчас?", "End the trial now?", ar: "هل تريد إنهاء التجربة الآن؟", ja: "今すぐ試用を終了しますか?", pt: "Encerrar o teste agora?", zh: "现在结束试用吗？", es: "¿Terminar la prueba ahora?", de: "Testmodus jetzt beenden?", fr: "Mettre fin à l’essai maintenant ?", tr: "Deneme şimdi bitirilsin mi?", tw: "要現在結束試用嗎？", ko: "지금 체험을 종료할까요?", uk: "Завершити пробний режим зараз?", pl: "Zakończyć próbę teraz?");
    let until = Instant::now() + Duration::from_secs(minutes * 60);
    let done = Arc::new(AtomicBool::new(false));
    let over = done.clone();
    // when the time is up, whichever box is open is answered for the user
    std::thread::spawn(move || {
        while !over.load(Relaxed) {
            if Instant::now() >= until {
                unsafe {
                    let h = FindWindowW(null(), wide(title()).as_ptr());
                    if !h.is_null() {
                        PostMessageW(h, WM_CLOSE, 0, 0); // the OK box
                        PostMessageW(h, WM_COMMAND, IDYES as usize, 0); // the question
                    }
                }
            }
            std::thread::sleep(Duration::from_millis(500));
        }
    });
    let ask = |body: &str, buttons| {
        let shown = Instant::now();
        let answer = unsafe { MessageBoxW(null_mut(), wide(body).as_ptr(), wide(title()).as_ptr(), buttons | MB_TOPMOST | MB_SETFOREGROUND) };
        // for #943: what closed the box, and was the bar still there
        log(&format!("trial: box closed after {} s, answer {answer}, serenebar running: {}", shown.elapsed().as_secs(), !serene_common::proc::pids("serenebar.exe").is_empty()));
        answer
    };
    while Instant::now() < until {
        if ask(text, MB_OK | MB_ICONINFORMATION) == 0 {
            std::thread::sleep(until.saturating_duration_since(Instant::now())); // no box at all: the time still counts
        } else if Instant::now() < until && ask(question, MB_YESNO | MB_ICONQUESTION | MB_DEFBUTTON2) == IDYES {
            break;
        }
    }
    done.store(true, Relaxed);
}

/// "15" from `try 15`: 1..=120 minutes, 15 by default.
pub(crate) fn minutes(arg: Option<&str>) -> Option<u64> {
    match arg {
        None => Some(15),
        Some(a) => a.parse().ok().filter(|m| (1..=120).contains(m)),
    }
}

