//! The page "PC care": what makes the PC slow or fills its disk, in plain words. Each is put right by itself,
//! and what was changed is listed with a way back.
//! `serene_common::care` measures and weighs.
use super::*;
use serene_common::{care::{self, Facts, Finding, fixed::{self, Fix}}, power};
use std::{sync::Mutex, time::Instant};

#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Do {
    /// Puts right the one finding, or takes back the one change, with this `id`.
    Fix(u64), Undo(u64),
    Again, TaskManager, Startup, Restart, Downloads, OldWindows, BySize,
}

#[derive(Default)]
struct Seen {
    facts: Option<Facts>,
    /// The folders were not counted yet.
    counting: bool,
    looking: bool,
    fixing: bool,
    at: Option<Instant>,
}

static SEEN: Mutex<Seen> = Mutex::new(Seen { facts: None, counting: false, looking: false, fixing: false, at: None });

fn seen<R>(f: impl FnOnce(&mut Seen) -> R) -> R { f(&mut SEEN.lock().unwrap_or_else(|e| e.into_inner())) }

pub(super) fn title() -> &'static str {
    t!("Здоровье компьютера", "PC care", de: "PC-Pflege", es: "Cuidado del PC", fr: "Entretien du PC", pt: "Cuidado do PC", uk: "Догляд за ПК", pl: "Opieka nad PC", tr: "Bilgisayar bakımı", zh: "电脑护理", tw: "電腦保養", ja: "PC のお手入れ", ko: "PC 관리", ar: "العناية بالحاسوب")
}

/// Looks anew, unless that was done a moment ago. The page shows what is known meanwhile.
pub(crate) fn look(anyway: bool) {
    ext::measure_bin(ping);
    let go = seen(|s| {
        let go = !s.looking && !s.fixing && (anyway || s.at.is_none_or(|t| t.elapsed().as_secs() > 60));
        if go { s.looking = true; }
        go
    });
    if go { std::thread::spawn(measure); }
}

fn measure() {
    let f = care::look(|f| {
        // the folders of the last time stand until they are counted again
        seen(|s| {
            let (temp, downloads) = s.facts.as_ref().map_or((0, 0), |o| (o.temp, o.downloads));
            (s.counting, s.facts) = (true, Some(Facts { temp, downloads, ..f.clone() }));
        });
        ping();
    });
    seen(|s| (s.facts, s.counting, s.looking, s.at) = (Some(f), false, false, Some(Instant::now())));
    ping();
}

/// The same thing again in a list that was measured anew meanwhile.
fn id(of: &impl std::fmt::Debug) -> u64 {
    use std::hash::{DefaultHasher, Hash, Hasher};
    let mut h = DefaultHasher::new();
    format!("{of:?}").hash(&mut h);
    h.finish()
}

/// Not by its percent, which is another each time.
fn id_of(f: &Finding) -> u64 { if let Finding::Busy { name, .. } = f { id(name) } else { id(f) } }

fn item(label: &str, value: String, d: Do) -> Row { Row::Item(label.into(), value, Cmd::Care(d)) }

pub(super) fn rows() -> Vec<Row> {
    seen(|s| rows_for(s.facts.as_ref(), s.looking && s.facts.is_none(), s.counting, s.fixing))
}

fn rows_for(facts: Option<&Facts>, first: bool, counting: bool, fixing: bool) -> Vec<Row> {
    let found = facts.map(care::findings).unwrap_or_default();
    let mut v = vec![];
    let looks = || t!("Смотрю, это займёт несколько секунд…", "Looking, it takes a few seconds…", de: "Wird geprüft, das dauert ein paar Sekunden …", es: "Mirando, tarda unos segundos…", fr: "Analyse en cours, quelques secondes…", pt: "Verificando, leva alguns segundos…", uk: "Перевіряю, це займе кілька секунд…", pl: "Sprawdzam, to potrwa kilka sekund…").to_string();
    let (says, tone) = if facts.is_none() { (if first { looks() } else { String::new() }, Tone::Off) }
        else if found.is_empty() { (t!("Всё хорошо", "All good", de: "Alles gut", es: "Todo bien", fr: "Tout va bien", pt: "Tudo certo", uk: "Усе добре", pl: "Wszystko dobrze").into(), Tone::Good) }
        else { (tf!("Есть что улучшить: {}", "Things to look at: {}", de: "Zu prüfen: {}", es: "Cosas que revisar: {}", fr: "À regarder : {}", pt: "Itens para ver: {}", uk: "Варто глянути: {}", pl: "Do sprawdzenia: {}", found.len()), Tone::Todo) };
    v.push(Row::State(t!("Этот компьютер", "This PC", de: "Dieser PC", es: "Este PC", fr: "Ce PC", pt: "Este PC", uk: "Цей комп’ютер", pl: "Ten komputer").into(), says, tone));
    if fixing {
        v.push(Row::Info(t!("Исправляю…", "Putting it right…", de: "Wird behoben …", es: "Arreglando…", fr: "Correction…", pt: "Corrigindo…", uk: "Виправляю…", pl: "Naprawiam…").into(), String::new()));
    }
    v.push(item(t!("Проверить ещё раз", "Look again", de: "Noch einmal prüfen", es: "Mirar otra vez", fr: "Vérifier à nouveau", pt: "Verificar de novo", uk: "Перевірити ще раз", pl: "Sprawdź ponownie"), String::new(), Do::Again));

    v.push(Row::Header(t!("Скорость", "Speed", de: "Tempo", es: "Velocidad", fr: "Vitesse", pt: "Velocidade", uk: "Швидкість", pl: "Szybkość").into()));
    let speed: Vec<Row> = found.iter().filter(|f| !f.about_disk()).map(row).collect();
    if speed.is_empty() && facts.is_some() {
        v.push(Row::State(t!("Ничто не замедляет компьютер", "Nothing slows this PC down", de: "Nichts bremst diesen PC", es: "Nada frena este PC", fr: "Rien ne ralentit ce PC", pt: "Nada deixa este PC lento", uk: "Ніщо не сповільнює комп’ютер", pl: "Nic nie spowalnia komputera").into(), String::new(), Tone::Good));
    }
    v.extend(speed);

    v.push(Row::Header(t!("Место на диске", "Disk space", de: "Speicherplatz", es: "Espacio en disco", fr: "Espace disque", pt: "Espaço em disco", uk: "Місце на диску", pl: "Miejsce na dysku").into()));
    if let Some(f) = facts.filter(|f| f.total > 0) {
        let used = f.total.saturating_sub(f.free);
        v.push(Row::Progress(tf!("Windows и программы: свободно {}", "The disk of Windows: {} free", de: "Laufwerk von Windows: {} frei", es: "Disco de Windows: {} libres", fr: "Disque de Windows : {} libres", pt: "Disco do Windows: {} livres", uk: "Диск Windows: вільно {}", pl: "Dysk Windows: wolne {}", power_size(f.free)), (used * 100 / f.total) as u8));
    }
    v.extend(found.iter().filter(|f| f.about_disk()).map(row));
    if counting { v.push(Row::Info(t!("Считаю файлы…", "Counting files…", de: "Dateien werden gezählt …", es: "Contando archivos…", fr: "Comptage des fichiers…", pt: "Contando arquivos…", uk: "Рахую файли…", pl: "Liczę pliki…").into(), String::new())); }
    v.push(hinted(Row::Item(t!("Очистить корзину", "Empty the Recycle Bin", de: "Papierkorb leeren", es: "Vaciar la papelera", fr: "Vider la corbeille", pt: "Esvaziar a lixeira", uk: "Очистити кошик", pl: "Opróżnij kosz").into(), ext::bin_text(), Cmd::EmptyBin),
        t!("Спросит сначала: оттуда файлы не вернуть", "Asks first: files do not come back from there", de: "Fragt zuerst: Von dort kommt nichts zurück", es: "Pregunta antes: de ahí no vuelven", fr: "Demande d’abord : rien n’en revient", pt: "Pergunta antes: de lá não voltam", uk: "Спершу запитає: звідти не повернути", pl: "Najpierw zapyta: stamtąd nic nie wraca")));
    v.push(hinted(item(t!("Большие программы", "Large programs", de: "Große Programme", es: "Programas grandes", fr: "Gros programmes", pt: "Programas grandes", uk: "Великі програми", pl: "Duże programy"), String::new(), Do::BySize),
        t!("Все программы по размеру: ненужную можно удалить", "Every program by its size, to remove what you do not need", de: "Alle Programme nach Größe, um Unnötiges zu entfernen", es: "Todos por tamaño, para quitar lo que no necesitas", fr: "Tous par taille, pour retirer l’inutile", pt: "Todos por tamanho, para remover o que não precisa", uk: "Усі за розміром: зайве можна видалити", pl: "Wszystkie według rozmiaru, by usunąć zbędne")));
    let done = facts.map(|f| &f.fixed[..]).unwrap_or_default();
    if !done.is_empty() { v.push(Row::Header(t!("Что изменено здесь", "Changed here", de: "Hier geändert", es: "Cambiado aquí", fr: "Modifié ici", pt: "Alterado aqui", uk: "Змінено тут", pl: "Zmienione tutaj").into())); }
    v.extend(done.iter().map(|f| {
        if !f.can_undo() { return hinted(Row::Info(name(f), String::new()), t!("Вернуть нельзя", "Cannot be undone", de: "Lässt sich nicht rückgängig machen", es: "No se puede deshacer", fr: "Ne peut pas être annulé", pt: "Não pode ser desfeito", uk: "Не можна скасувати", pl: "Nie można cofnąć")); }
        let undo = t!("Вернуть", "Undo", de: "Rückgängig", es: "Deshacer", fr: "Annuler", pt: "Desfazer", uk: "Скасувати", pl: "Cofnij");
        item(&name(f), undo.into(), Do::Undo(id(f)))
    }));
    v
}

fn power_size(b: u64) -> String { crate::power::size(b) }

/// What was done, as a line of the list.
fn name(f: &Fix) -> String {
    match f {
        Fix::Calmed { name, .. } => tf!("{} уступает другим программам", "{} steps back for other programs", de: "{} lässt anderen Programmen den Vortritt", es: "{} cede el paso a otros programas", fr: "{} passe après les autres programmes", pt: "{} cede a vez a outros programas", uk: "{} поступається іншим програмам", pl: "{} ustępuje innym programom", name),
        Fix::FullSpeed => t!("Режим питания: сбалансированный", "Power mode: Balanced", de: "Energiemodus: Ausbalanciert", es: "Modo de energía: Equilibrado", fr: "Mode d’alimentation : Équilibré", pt: "Modo de energia: Equilibrado", uk: "Режим живлення: збалансований", pl: "Tryb zasilania: Zrównoważony").into(),
        Fix::Cleaned(said) => said.clone(),
    }
}

fn row(f: &Finding) -> Row {
    match f {
        Finding::Busy { name, percent, calm } => hinted(item(&tf!("{} занимает процессор", "{} keeps the processor busy", de: "{} beschäftigt den Prozessor", es: "{} ocupa el procesador", fr: "{} occupe le processeur", pt: "{} ocupa o processador", uk: "{} займає процесор", pl: "{} zajmuje procesor", name), format!("{percent}%"), if *calm { Do::Fix(id_of(f)) } else { Do::TaskManager }),
            if *calm { t!("Работает в фоне. Нажмите, и она уступит другим; ниже это можно вернуть", "In the background. Click, and it steps back for the others; you can undo it below", de: "Im Hintergrund. Klicken, und es lässt anderen den Vortritt; unten rückgängig zu machen", es: "En segundo plano. Pulsa y cederá el paso; abajo se puede deshacer", fr: "En arrière-plan. Cliquez : il passe après les autres ; annulable plus bas", pt: "Em segundo plano. Clique e ele cede a vez; abaixo dá para desfazer", uk: "У фоні. Натисніть, і вона поступиться іншим; нижче це можна скасувати", pl: "W tle. Kliknij, a ustąpi innym; niżej można to cofnąć") }
            else { t!("Возможно, ей сейчас есть чем заняться; закрыть можно в диспетчере задач", "It may have work to do right now; the Task Manager can close it", de: "Vielleicht hat es gerade zu tun; der Task-Manager kann es schließen", es: "Quizá esté trabajando; el Administrador de tareas puede cerrarlo", fr: "Il travaille peut-être ; le Gestionnaire des tâches peut le fermer", pt: "Pode estar trabalhando; o Gerenciador de Tarefas pode fechá-lo", uk: "Можливо, вона зараз працює; закрити можна в диспетчері завдань", pl: "Może właśnie pracuje; zamkniesz go w Menedżerze zadań") }),
        Finding::Memory { percent, most } => hinted(item(t!("Память почти занята", "The memory is nearly full", de: "Der Arbeitsspeicher ist fast voll", es: "La memoria está casi llena", fr: "La mémoire est presque pleine", pt: "A memória está quase cheia", uk: "Пам’ять майже зайнята", pl: "Pamięć jest prawie pełna"), format!("{percent}%"), Do::TaskManager),
            &tf!("Больше всего: {}", "Most of it: {}", de: "Am meisten: {}", es: "Lo que más: {}", fr: "Surtout : {}", pt: "Maior parte: {}", uk: "Найбільше: {}", pl: "Najwięcej: {}", most.iter().map(|(n, b)| format!("{n} {}", power_size(*b))).collect::<Vec<_>>().join(", "))),
        Finding::Startup(n) => hinted(item(t!("Много программ запускается вместе с Windows", "Many programs start with Windows", de: "Viele Programme starten mit Windows", es: "Muchos programas arrancan con Windows", fr: "Beaucoup de programmes démarrent avec Windows", pt: "Muitos programas iniciam com o Windows", uk: "Багато програм стартує з Windows", pl: "Wiele programów startuje z Windows"), n.to_string(), Do::Startup),
            t!("Выключите те, что не нужны сразу", "Switch off those you do not need at once", de: "Schalten Sie aus, was Sie nicht sofort brauchen", es: "Desactiva los que no necesites al momento", fr: "Désactivez ceux dont vous n’avez pas besoin tout de suite", pt: "Desative os que não precisa logo", uk: "Вимкніть ті, що не потрібні одразу", pl: "Wyłącz te, których nie potrzebujesz od razu")),
        Finding::Days(n) => hinted(item(t!("Давно не перезагружался, дней", "Not restarted for days", de: "Tage ohne Neustart", es: "Días sin reiniciar", fr: "Jours sans redémarrage", pt: "Dias sem reiniciar", uk: "Давно не перезавантажувався, днів", pl: "Dni bez ponownego uruchomienia"), n.to_string(), Do::Restart),
            t!("«Завершение работы» не считается: Windows хранит своё состояние. Нажмите, чтобы перезагрузить (сначала спросит)", "“Shut down” does not count: Windows keeps its state. Click to restart (asks first)", de: "„Herunterfahren“ zählt nicht: Windows merkt sich seinen Zustand. Klicken für Neustart (fragt zuerst)", es: "«Apagar» no cuenta: Windows guarda su estado. Pulsa para reiniciar (pregunta antes)", fr: "« Arrêter » ne compte pas : Windows garde son état. Cliquez pour redémarrer (demande d’abord)", pt: "“Desligar” não conta: o Windows guarda o estado. Clique para reiniciar (pergunta antes)", uk: "«Завершення роботи» не рахується: Windows зберігає стан. Натисніть, щоб перезавантажити (спершу запитає)", pl: "„Zamknij” się nie liczy: Windows zachowuje stan. Kliknij, aby uruchomić ponownie (najpierw zapyta)")),
        Finding::Saving => hinted(Row::Item(t!("Компьютер экономит энергию, хотя подключён к сети", "The PC saves power although it is plugged in", de: "Der PC spart Strom, obwohl er am Netz ist", es: "El PC ahorra energía aunque está enchufado", fr: "Le PC économise l’énergie bien qu’il soit branché", pt: "O PC economiza energia mesmo na tomada", uk: "ПК економить енергію, хоча підключений до мережі", pl: "Komputer oszczędza energię, choć jest podłączony").into(), String::new(), Cmd::Care(Do::Fix(id_of(f)))),
            t!("Нажмите, чтобы выбрать сбалансированный режим; ниже это можно вернуть", "Click for the power mode Balanced; you can undo it below", de: "Klicken für den Energiemodus Ausbalanciert; unten rückgängig zu machen", es: "Pulsa para el modo Equilibrado; abajo se puede deshacer", fr: "Cliquez pour le mode Équilibré ; annulable plus bas", pt: "Clique para o modo Equilibrado; abaixo dá para desfazer", uk: "Натисніть, щоб обрати збалансований режим; нижче це можна скасувати", pl: "Kliknij, by wybrać tryb Zrównoważony; niżej można to cofnąć")),
        Finding::HardDisk => hinted(Row::State(t!("Windows стоит на жёстком диске", "Windows is on a hard disk", de: "Windows liegt auf einer Festplatte", es: "Windows está en un disco duro", fr: "Windows est sur un disque dur", pt: "O Windows está em um HD", uk: "Windows на жорсткому диску", pl: "Windows jest na dysku twardym").into(), "HDD".into(), Tone::Off),
            t!("SSD ускорит этот компьютер больше, чем любая программа", "An SSD would do more for this PC than any program", de: "Eine SSD brächte diesem PC mehr als jedes Programm", es: "Un SSD haría más por este PC que cualquier programa", fr: "Un SSD ferait plus pour ce PC que n’importe quel programme", pt: "Um SSD faria mais por este PC que qualquer programa", uk: "SSD дасть більше, ніж будь-яка програма", pl: "SSD dałby więcej niż jakikolwiek program")),
        Finding::Full { free, .. } => Row::State(t!("На диске Windows мало места", "The disk of Windows is nearly full", de: "Das Laufwerk von Windows ist fast voll", es: "El disco de Windows está casi lleno", fr: "Le disque de Windows est presque plein", pt: "O disco do Windows está quase cheio", uk: "На диску Windows мало місця", pl: "Dysk Windows jest prawie pełny").into(), power_size(*free), Tone::Todo),
        Finding::Temp(b) => hinted(Row::Item(t!("Старые временные файлы", "Old temporary files", de: "Alte temporäre Dateien", es: "Archivos temporales antiguos", fr: "Anciens fichiers temporaires", pt: "Arquivos temporários antigos", uk: "Старі тимчасові файли", pl: "Stare pliki tymczasowe").into(), power_size(*b), Cmd::CleanTemp),
            t!("Спросит сначала: вернуть их нельзя", "Asks first: they cannot be brought back", de: "Fragt zuerst: Sie kommen nicht zurück", es: "Pregunta antes: no se pueden recuperar", fr: "Demande d’abord : ils ne reviennent pas", pt: "Pergunta antes: não voltam", uk: "Спершу запитає: повернути їх не можна", pl: "Najpierw zapyta: nie da się ich przywrócić")),
        Finding::Downloads(b) => hinted(item(t!("Забытые загрузки", "Forgotten downloads", de: "Vergessene Downloads", es: "Descargas olvidadas", fr: "Téléchargements oubliés", pt: "Downloads esquecidos", uk: "Забуті завантаження", pl: "Zapomniane pobrane pliki"), power_size(*b), Do::Downloads),
            t!("Лежат больше трёх месяцев. Откроется папка, решать вам", "There for over three months. Opens the folder, you decide", de: "Seit über drei Monaten da. Öffnet den Ordner, Sie entscheiden", es: "Llevan más de tres meses. Abre la carpeta, tú decides", fr: "Là depuis plus de trois mois. Ouvre le dossier, à vous de voir", pt: "Há mais de três meses. Abre a pasta, você decide", uk: "Лежать понад три місяці. Відкриє папку, вирішуєте ви", pl: "Leżą ponad trzy miesiące. Otworzy folder, ty decydujesz")),
        Finding::OldWindows => hinted(item(t!("Прежняя версия Windows", "The Windows from before", de: "Das Windows von vorher", es: "El Windows de antes", fr: "L’ancien Windows", pt: "O Windows de antes", uk: "Попередня версія Windows", pl: "Poprzedni Windows"), String::new(), Do::OldWindows),
            t!("Папка Windows.old. Откроется очистка диска самой Windows", "The folder Windows.old. Opens Windows’ own disk cleanup", de: "Der Ordner Windows.old. Öffnet die Datenträgerbereinigung", es: "La carpeta Windows.old. Abre el liberador de espacio de Windows", fr: "Le dossier Windows.old. Ouvre le nettoyage de disque de Windows", pt: "A pasta Windows.old. Abre a limpeza de disco do Windows", uk: "Папка Windows.old. Відкриє очищення диска Windows", pl: "Folder Windows.old. Otworzy oczyszczanie dysku Windows")),
    }
}

/// One thing at a time, away from the window; then the page looks again.
fn work(what: impl FnOnce(&Facts) -> Option<String> + Send + 'static) {
    let Some(facts) = seen(|s| { let f = (!s.fixing).then(|| s.facts.clone())??; s.fixing = true; Some(f) }) else { return };
    std::thread::spawn(move || {
        let said = what(&facts);
        let fixed = fixed::list();
        seen(|s| { (s.fixing, s.looking) = (false, true); if let Some(f) = &mut s.facts { f.fixed = fixed; } });
        note(said.unwrap_or_else(|| t!("Изменить ничего не удалось", "Nothing could be changed", de: "Es ließ sich nichts ändern", es: "No se pudo cambiar nada", fr: "Rien n’a pu être changé", pt: "Nada pôde ser alterado", uk: "Нічого не вдалося змінити", pl: "Nie udało się nic zmienić").into()));
        measure();
    });
}

/// The old temporary files went; `said`: how many.
pub(crate) fn cleaned(said: &str) { fixed::cleaned(said); look(true); }

pub(crate) unsafe fn run(hwnd: HWND, what: Do) {
    let system = |exe: &str, args: &str| {
        let exe = std::path::PathBuf::from(serene_common::launch::system32_dir()).join(exe);
        if !serene_common::launch::executable_cmdline(&exe, args) { note(tf!("Не удалось открыть {}", "Could not open {}", de: "{} ließ sich nicht öffnen", es: "No se pudo abrir {}", fr: "Impossible d’ouvrir {}", exe.display())); }
    };
    match what {
        Do::Again => look(true),
        Do::Fix(which) => work(move |f| fixed::fix(care::findings(f).iter().find(|x| x.fixable() && id_of(x) == which)?).map(|f| name(&f))),
        Do::Undo(which) => work(move |f| {
            let it = f.fixed.iter().find(|x| id(x) == which)?;
            fixed::undo(it).then(|| tf!("Возвращено как было: {}", "Put back: {}", de: "Zurückgesetzt: {}", es: "Deshecho: {}", fr: "Annulé : {}", pt: "Desfeito: {}", uk: "Повернуто: {}", pl: "Cofnięto: {}", name(it)))
        }),
        // Serene's own, where it stands in for that of Windows
        Do::TaskManager => system("taskmgr.exe", ""),
        Do::Startup => system("taskmgr.exe", "/0 /startup"),
        Do::OldWindows => system("cleanmgr.exe", ""),
        Do::Downloads => _ = serene_common::launch::program(&serene_common::launch::downloads_dir()),
        Do::BySize => {
            if let Ok(mut order) = APP_ORDER.lock() { *order = AppOrder::Size; }
            unsafe { goto(hwnd, APPS_PAGE) };
        }
        Do::Restart => {
            let ask = t!("Перезагрузить компьютер сейчас? Сначала сохраните свою работу.", "Restart the PC now? Save your work first.", de: "PC jetzt neu starten? Speichern Sie zuerst Ihre Arbeit.", es: "¿Reiniciar el PC ahora? Guarda antes tu trabajo.", fr: "Redémarrer le PC maintenant ? Enregistrez d’abord votre travail.", pt: "Reiniciar o PC agora? Salve seu trabalho antes.", uk: "Перезавантажити ПК зараз? Спершу збережіть роботу.", pl: "Uruchomić komputer ponownie? Najpierw zapisz pracę.");
            if unsafe { MessageBoxW(hwnd, wide(ask).as_ptr(), wide(title()).as_ptr(), MB_YESNO | MB_ICONQUESTION | MB_DEFBUTTON2 | MB_SETFOREGROUND) } == IDYES {
                std::thread::spawn(|| if let Err(e) = power::Action::Restart.run() { note(e.to_string()) });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn has(rows: &[Row], d: Do) -> bool { rows.iter().any(|r| matches!(if let Row::Hint(i, _) = r { i } else { r }, Row::Item(_, _, Cmd::Care(x)) if *x == d)) }

    #[test]
    fn each_finding_is_put_right_by_itself() {
        let good = Facts { total: 500 << 30, free: 300 << 30, ..Default::default() };
        let busy = |cpu| care::Program { name: "updater".into(), cpu, ..Default::default() };
        let slow = Facts { saving: true, programs: vec![busy(40)], ..good.clone() };
        let ids: Vec<u64> = care::findings(&slow).iter().filter(|f| f.fixable()).map(id_of).collect();
        assert!(ids.len() == 2 && ids[0] != ids[1]);
        assert!(ids.iter().all(|&i| has(&rows_for(Some(&slow), false, false, false), Do::Fix(i))));
        assert_eq!(id_of(&care::findings(&Facts { programs: vec![busy(50)], ..good })[0]), ids[0], "measured again it is the same");
    }

    #[test]
    fn what_was_changed_has_a_way_back() {
        let fixed = vec![Fix::FullSpeed, Fix::Cleaned("Удалено файлов: 3".into())];
        let rows = rows_for(Some(&Facts { fixed: fixed.clone(), ..Default::default() }), false, false, false);
        assert!(has(&rows, Do::Undo(id(&fixed[0]))) && !has(&rows, Do::Undo(id(&fixed[1]))), "deleted files do not come back");
    }
}
