//! The page "Phone": connect it, what it may do, and let it go. Serene Link does the work (`plugins/serene-link`).
use super::*;
use serene_common::phone::{self, Phone, WANTS};

#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Do { Pair, Unpair, Files, Ring, Screen }

pub(super) fn title() -> &'static str {
    t!("Телефон", "Phone", ar: "الهاتف", ja: "スマートフォン", pt: "Celular", zh: "手机", cs: "Telefon", es: "Teléfono", de: "Handy", fr: "Téléphone", tr: "Telefon", tw: "手機", ko: "휴대폰", uk: "Телефон", pl: "Telefon")
}

fn state(p: &Phone) -> String {
    if !p.online { return t!("Не в этой сети", "Not in this network", de: "Nicht in diesem Netz", es: "No está en esta red", fr: "Pas sur ce réseau", pt: "Fora desta rede", uk: "Не в цій мережі", pl: "Poza tą siecią").into(); }
    let on = t!("Подключён", "Connected", de: "Verbunden", es: "Conectado", fr: "Connecté", pt: "Conectado", uk: "Підключено", pl: "Połączony");
    p.battery.map_or(on.into(), |b| format!("{on} · {b}%"))
}

pub(super) fn rows() -> Vec<Row> { rows_for(phone::get()) }

fn rows_for(p: Option<Phone>) -> Vec<Row> {
    let act = |name: &str, d: Do| Row::Item(name.into(), String::new(), Cmd::Phone(d));
    let Some(p) = p else {
        return vec![
            Row::Header(t!("Телефон на Android как часть компьютера, только дома, без аккаунта и интернета", "Your Android phone as a part of the PC, only at home, without an account or the internet", de: "Ihr Android-Handy als Teil des PCs, nur zu Hause, ohne Konto und Internet", es: "Tu teléfono Android como parte del PC, solo en casa, sin cuenta ni internet", fr: "Votre téléphone Android comme une partie du PC, seulement chez vous, sans compte ni internet").into()),
            hinted(act(t!("Подключить телефон", "Connect a phone", de: "Handy verbinden", es: "Conectar un teléfono", fr: "Connecter un téléphone", pt: "Conectar um celular", uk: "Підключити телефон", pl: "Połącz telefon"), Do::Pair),
                t!("Покажет два кода: один ставит приложение Serene, другой соединяет", "Shows two codes: one gets the Serene app, the other connects it", de: "Zeigt zwei Codes: einer holt die Serene-App, der andere verbindet sie", es: "Muestra dos códigos: uno instala la app Serene, el otro la conecta", fr: "Affiche deux codes : l’un installe l’app Serene, l’autre la connecte")),
        ];
    };
    let mut v = vec![Row::Info(p.name.clone(), state(&p))];
    if p.online {
        v.extend([
            act(t!("Открыть файлы телефона", "Open the phone's files", de: "Dateien des Handys öffnen", es: "Abrir los archivos del teléfono", fr: "Ouvrir les fichiers du téléphone"), Do::Files),
            hinted(act(t!("Найти телефон", "Find my phone", de: "Handy finden", es: "Buscar mi teléfono", fr: "Trouver mon téléphone"), Do::Ring), t!("Он звонит, даже если звук выключен", "It rings even when it is on silent", de: "Es klingelt, auch wenn es stumm ist", es: "Suena aunque esté en silencio", fr: "Il sonne même en silencieux")),
            hinted(act(t!("Экран телефона здесь", "The phone's screen here", de: "Der Bildschirm des Handys hier", es: "La pantalla del teléfono aquí", fr: "L’écran du téléphone ici"), Do::Screen), t!("Через «Отладку по Wi-Fi» в настройках разработчика телефона", "Through “Wireless debugging” in the phone's developer options", de: "Über „Debugging über WLAN“ in den Entwickleroptionen des Handys", es: "Con la «Depuración inalámbrica» de las opciones de desarrollador", fr: "Avec le « Débogage sans fil » des options pour développeurs")),
        ]);
    }
    v.push(Row::Header(t!("Что идёт в обе стороны", "What goes both ways", de: "Was in beide Richtungen geht", es: "Lo que va en ambos sentidos", fr: "Ce qui va dans les deux sens").into()));
    for i in 0..WANTS.len() { v.push(Row::Switch(name(i).into(), ON[i], Op::Phone(i))); }
    v.push(hinted(Row::Switch(t!("Скопированное на телефоне сразу здесь", "Text copied on the phone is here by itself", de: "Auf dem Handy Kopiertes ist von selbst hier", es: "Lo copiado en el teléfono aparece aquí solo", fr: "Le texte copié sur le téléphone arrive ici tout seul").into(), || Some(phone::helper()), Op::PhoneHelper),
        t!("Настраивается один раз через «Отладку по Wi-Fi» на телефоне; без этого нужно одно касание в приложении", "Set up once through “Wireless debugging” on the phone; without it, it takes one tap in the app", de: "Einmal über „Debugging über WLAN“ am Handy eingerichtet; ohne das braucht es einen Tipp in der App", es: "Se configura una vez con la «Depuración inalámbrica» del teléfono; sin ella hace falta un toque en la app", fr: "Se règle une fois avec le « Débogage sans fil » du téléphone ; sinon il faut un appui dans l’app")));
    v.push(Row::Header(t!("Связь", "Connection", de: "Verbindung", es: "Conexión", fr: "Connexion").into()));
    v.push(act(t!("Подключить другой телефон", "Connect another phone", de: "Ein anderes Handy verbinden", es: "Conectar otro teléfono", fr: "Connecter un autre téléphone"), Do::Pair));
    v.push(act(t!("Отключить этот телефон", "Disconnect this phone", de: "Dieses Handy trennen", es: "Desconectar este teléfono", fr: "Déconnecter ce téléphone"), Do::Unpair));
    v
}

const ON: [fn() -> Option<bool>; WANTS.len()] = [|| Some(phone::wants(WANTS[0])), || Some(phone::wants(WANTS[1])), || Some(phone::wants(WANTS[2])), || Some(phone::wants(WANTS[3]))];

fn name(i: usize) -> &'static str {
    match i {
        0 => t!("Скопированный текст", "Copied text", de: "Kopierter Text", es: "Texto copiado", fr: "Texte copié"),
        1 => t!("Уведомления телефона на компьютере", "The phone's notifications on the PC", de: "Benachrichtigungen des Handys am PC", es: "Notificaciones del teléfono en el PC", fr: "Notifications du téléphone sur le PC"),
        2 => t!("Музыка тише во время звонка", "Music quieter during a call", de: "Musik leiser bei einem Anruf", es: "Música más baja durante una llamada", fr: "Musique moins forte pendant un appel"),
        _ => t!("Тишина на одном, тишина на обоих", "Quiet on one is quiet on both", de: "Ruhe auf einem heißt Ruhe auf beiden", es: "Silencio en uno, silencio en ambos", fr: "Silence sur l’un, silence sur les deux"),
    }
}

pub(crate) fn turn(i: usize) { phone::set_wants(WANTS[i], !phone::wants(WANTS[i])); }

pub(crate) fn turn_helper() {
    if !phone::ask(&[if phone::helper() { "--helper-off" } else { "--helper" }]) { missing(); }
}

fn missing() { note(t!("Эта часть Serene не установлена", "This part of Serene is not installed", de: "Dieser Teil von Serene ist nicht installiert", es: "Esta parte de Serene no está instalada", fr: "Cette partie de Serene n’est pas installée").into()); }

pub(crate) fn run(what: Do) {
    let done = match what {
        Do::Files => phone::open_files(),
        Do::Pair => phone::ask(&["--pair"]),
        Do::Unpair => phone::ask(&["--unpair"]),
        Do::Ring => phone::ask(&["--ring"]),
        Do::Screen => phone::ask(&["--screen"]),
    };
    if !done { missing(); }
}

#[cfg(test)]
#[test]
fn a_phone_that_is_away_can_only_be_let_go() {
    let has = |rows: &[Row], d: Do| rows.iter().any(|r| matches!(if let Row::Hint(i, _) = r { i } else { r }, Row::Item(_, _, Cmd::Phone(x)) if *x == d));
    let none = rows_for(None);
    assert!(has(&none, Do::Pair) && !has(&none, Do::Unpair));
    let mut p = Phone { name: "Pixel".into(), online: false, battery: Some(80), charging: false };
    let away = rows_for(Some(p.clone()));
    assert!(has(&away, Do::Unpair) && !has(&away, Do::Ring) && !state(&p).contains("80"));
    p.online = true;
    assert!(has(&rows_for(Some(p.clone())), Do::Ring) && state(&p).ends_with("80%"));
}
