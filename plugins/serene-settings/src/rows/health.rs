//! The page "Health": every part of Serene Shell with its memory and its last trouble; a click starts one anew.
use super::*;
use serene_common::health::{self, PARTS};

pub(super) fn title() -> &'static str {
    t!("Состояние", "Health", ar: "الحالة", ja: "状態", pt: "Estado", zh: "运行状况", es: "Estado", de: "Zustand", fr: "État", tr: "Durum", tw: "健康情況", ko: "상태", uk: "Стан", pl: "Stan")
}

fn state(memory: Option<u64>) -> String {
    match memory {
        Some(b) => tf!("Работает · {} МБ", "Running · {} MB", ar: "يعمل · {} م.ب", ja: "実行中 · {} MB", pt: "Em execução · {} MB", zh: "运行中 · {} MB", es: "En marcha · {} MB", de: "Läuft · {} MB", fr: "En marche · {} Mo", tr: "Çalışıyor · {} MB", tw: "執行中 · {} MB", ko: "실행 중 · {}MB", uk: "Працює · {} МБ", pl: "Działa · {} MB", b.div_ceil(1 << 20)),
        None => t!("Не работает", "Not running", ar: "لا يعمل", ja: "停止中", pt: "Parado", zh: "未运行", es: "Parado", de: "Läuft nicht", fr: "Arrêté", tr: "Çalışmıyor", tw: "未執行", ko: "실행 안 됨", uk: "Не працює", pl: "Nie działa").into(),
    }
}

fn trouble(days: Option<u64>) -> String {
    match days {
        None => t!("Сбоев не было", "No crash", ar: "لا أعطال", ja: "クラッシュなし", pt: "Nenhuma falha", zh: "没有崩溃", es: "Sin fallos", de: "Kein Absturz", fr: "Aucun plantage", tr: "Çökme yok", tw: "沒有當機", ko: "충돌 없음", uk: "Збоїв не було", pl: "Brak awarii").into(),
        Some(0) => t!("Последний сбой: сегодня", "Last crash: today", ar: "آخر عطل: اليوم", ja: "最後のクラッシュ: 今日", pt: "Última falha: hoje", zh: "上次崩溃：今天", es: "Último fallo: hoy", de: "Letzter Absturz: heute", fr: "Dernier plantage\u{00a0}: aujourd’hui", tr: "Son çökme: bugün", tw: "上次當機：今天", ko: "마지막 충돌: 오늘", uk: "Останній збій: сьогодні", pl: "Ostatnia awaria: dzisiaj").into(),
        Some(n) => tf!("Последний сбой, дней назад: {}", "Last crash, days ago: {}", ar: "آخر عطل، منذ أيام: {}", ja: "最後のクラッシュ: {} 日前", pt: "Última falha, dias atrás: {}", zh: "上次崩溃：{} 天前", es: "Último fallo, hace días: {}", de: "Letzter Absturz vor Tagen: {}", fr: "Dernier plantage, il y a (jours)\u{00a0}: {}", tr: "Son çökme, gün önce: {}", tw: "上次當機：{} 天前", ko: "마지막 충돌: {}일 전", uk: "Останній збій, днів тому: {}", pl: "Ostatnia awaria, dni temu: {}", n),
    }
}

pub(super) fn rows() -> Vec<Row> {
    let memory = health::memory();
    let mut v = vec![Row::Header(t!("Части Serene. Нажмите на одну, чтобы запустить её заново.", "The parts of Serene. Click one to start it anew.", ar: "أجزاء Serene. انقر جزءًا لإعادة تشغيله.", ja: "Serene の各部分。クリックすると再起動します。", pt: "As partes do Serene. Clique em uma para reiniciá-la.", zh: "Serene 的各个部分。点击其中一个可重新启动。", es: "Las partes de Serene. Haz clic en una para reiniciarla.", de: "Die Teile von Serene. Ein Klick startet einen neu.", fr: "Les parties de Serene. Cliquez sur l’une d’elles pour la relancer.", tr: "Serene'in parçaları. Yeniden başlatmak için tıklayın.", tw: "Serene 的各個部分。按一下即可重新啟動。", ko: "Serene의 각 부분입니다. 클릭하면 다시 시작합니다.", uk: "Частини Serene. Натисніть на одну, щоб запустити її знову.", pl: "Części Serene. Kliknij, aby uruchomić ponownie.").into())];
    for (i, &(part, _)) in PARTS.iter().enumerate().filter(|p| cfg!(test) || health::installed(p.1.0)) {
        let days = health::trouble(part).and_then(|t| t.elapsed().ok()).map(|d| d.as_secs() / 86_400);
        v.push(hinted(Row::Item(health::label(part), state(memory.get(&format!("{part}.exe")).copied()), Cmd::RestartPart(i)), &trouble(days)));
    }
    v.push(Row::Header(t!("Покой", "Rest", ar: "الراحة", ja: "休止", pt: "Descanso", zh: "休息", es: "Descanso", de: "Ruhe", fr: "Repos", tr: "Dinlenme", tw: "休息", ko: "휴식", uk: "Спокій", pl: "Spoczynek").into()));
    v.push(hinted(Row::Switch(t!("Дать Serene отдохнуть", "Rest Serene", ar: "إراحة Serene", ja: "Serene を休ませる", pt: "Deixar o Serene descansar", zh: "让 Serene 休息", es: "Dejar descansar a Serene", de: "Serene ruhen lassen", fr: "Laisser Serene se reposer", tr: "Serene dinlensin", tw: "讓 Serene 休息", ko: "Serene 쉬게 하기", uk: "Дати Serene відпочити", pl: "Uśpij Serene").into(), || Some(health::resting()), Op::Rest),
        t!("Всё затихает, как во время игры, пока вы не выключите это или не перезагрузите компьютер", "Everything goes quiet as during a game, until you switch it off or restart the PC", ar: "يهدأ كل شيء كما أثناء اللعب، حتى توقفه أو تعيد تشغيل الكمبيوتر", ja: "オフにするか PC を再起動するまで、ゲーム中と同じように静かになります", pt: "Tudo fica quieto como durante um jogo, até você desligar isto ou reiniciar o PC", zh: "一切像游戏时一样安静，直到您关闭它或重启电脑", es: "Todo queda en silencio como durante un juego, hasta que lo apagues o reinicies el PC", de: "Alles wird ruhig wie während eines Spiels, bis Sie es ausschalten oder den PC neu starten", fr: "Tout se calme comme pendant un jeu, jusqu’à ce que vous le désactiviez ou redémarriez le PC", tr: "Siz kapatana veya bilgisayarı yeniden başlatana kadar her şey oyundaki gibi sessizleşir", tw: "一切會像遊戲時一樣安靜，直到您關閉它或重新啟動電腦", ko: "끄거나 PC를 다시 시작할 때까지 게임 중처럼 모두 조용해집니다", uk: "Усе затихає, як під час гри, доки ви не вимкнете це або не перезавантажите комп’ютер", pl: "Wszystko cichnie jak podczas gry, dopóki tego nie wyłączysz lub nie uruchomisz ponownie komputera")));
    v.push(Row::Header(t!("Если что-то сломалось", "If something broke", ar: "إذا تعطل شيء", ja: "問題が起きたら", pt: "Se algo quebrou", zh: "如果出了问题", es: "Si algo falló", de: "Wenn etwas nicht geht", fr: "En cas de problème", tr: "Bir şey bozulduysa", tw: "如果出了問題", ko: "문제가 생겼다면", uk: "Якщо щось зламалося", pl: "Gdy coś się zepsuje").into()));
    v.push(home::logs_row());
    v
}

/// Through the task of the installed `Serene.exe`, so Windows does not ask.
pub(crate) fn restart(i: usize) {
    std::thread::spawn(move || {
        let Some(&(part, _)) = PARTS.get(i) else { return };
        let done = serene_apply::run_elevated_hidden(&serene_common::install::self_exe(), &format!("part restart {part}"));
        note(if matches!(done, Ok(0)) {
            tf!("{}: запущено заново", "{}: started anew", ar: "{}: أُعيد التشغيل", ja: "{}: 再起動しました", pt: "{}: reiniciado", zh: "{}：已重新启动", es: "{}: reiniciado", de: "{}: neu gestartet", fr: "{}\u{00a0}: relancé", tr: "{}: yeniden başlatıldı", tw: "{}：已重新啟動", ko: "{}: 다시 시작했습니다", uk: "{}: запущено знову", pl: "{}: uruchomiono ponownie", health::label(part))
        } else {
            tf!("{}: не удалось запустить заново", "{}: could not be started anew", ar: "{}: تعذّرت إعادة التشغيل", ja: "{}: 再起動できませんでした", pt: "{}: não foi possível reiniciar", zh: "{}：无法重新启动", es: "{}: no se pudo reiniciar", de: "{}: Neustart nicht möglich", fr: "{}\u{00a0}: impossible de relancer", tr: "{}: yeniden başlatılamadı", tw: "{}：無法重新啟動", ko: "{}: 다시 시작하지 못했습니다", uk: "{}: не вдалося запустити знову", pl: "{}: nie udało się uruchomić ponownie", health::label(part))
        });
    });
}

#[cfg(test)]
#[test]
fn every_part_is_there_with_its_memory_and_trouble() {
    assert_eq!(rows().iter().filter(|r| matches!(r, Row::Hint(i, _) if matches!(**i, Row::Item(_, _, Cmd::RestartPart(_))))).count(), PARTS.len());
    assert_eq!(state(Some(15 * 1024 * 1024)), "Работает · 15 МБ");
    assert!(trouble(Some(3)).contains('3') && trouble(None) != trouble(Some(0)));
}
