//! The page "Recent fixes": what PC care changed, day by day, and a way back for each that still holds. `serene_common::care::fixed` keeps it.
use super::*;
use super::care::{Do, id, item};
use serene_common::{care::fixed::{Entry, Fix, State, history}, when};

pub(super) fn title() -> &'static str {
    t!("Недавние исправления", "Recent fixes", de: "Letzte Korrekturen", es: "Arreglos recientes", fr: "Corrections récentes", pt: "Correções recentes", uk: "Останні виправлення", pl: "Ostatnie poprawki")
}

pub(super) fn rows() -> Vec<Row> { rows_for(&history(), when::day, when::time) }

fn rows_for(all: &[Entry], day: impl Fn(i64) -> String, time: impl Fn(i64) -> String) -> Vec<Row> {
    if all.is_empty() {
        return vec![Row::State(t!("Здесь появится каждое исправление, со временем и кнопкой «Вернуть»", "Each fix shows here, with its time and a way to undo it", de: "Jede Korrektur steht hier, mit Uhrzeit und Rückweg", es: "Aquí aparece cada arreglo, con su hora y cómo deshacerlo", fr: "Chaque correction s’affiche ici, avec l’heure et de quoi l’annuler", pt: "Cada correção aparece aqui, com a hora e como desfazer", uk: "Тут з’явиться кожне виправлення, з часом і кнопкою «Скасувати»", pl: "Tu pojawi się każda poprawka, z godziną i możliwością cofnięcia").into(), String::new(), Tone::Off)];
    }
    let (mut v, mut last) = (vec![], String::new());
    for e in all {
        let d = day(e.at);
        if d != last { v.push(Row::Header(d.clone())); last = d; }
        let at = time(e.at);
        v.push(match e.state {
            State::Holds => hinted(item(&name(&e.fix), format!("{at} · {}", t!("Вернуть", "Undo", de: "Rückgängig", es: "Deshacer", fr: "Annuler", pt: "Desfazer", uk: "Скасувати", pl: "Cofnij")), Do::Undo(id(e))), what(&e.fix)),
            State::Gone => hinted(Row::Info(name(&e.fix), at), gone(&e.fix)),
            State::Undone(t) => hinted(Row::Info(name(&e.fix), at), &tf!("Возвращено: {} {}", "Undone: {} {}", de: "Rückgängig gemacht: {} {}", es: "Deshecho: {} {}", fr: "Annulé : {} {}", pt: "Desfeito: {} {}", uk: "Скасовано: {} {}", pl: "Cofnięto: {} {}", day(t), time(t))),
        });
    }
    v
}

pub(super) fn name(f: &Fix) -> String {
    match f {
        Fix::Calmed { name, .. } => tf!("{} уступает другим программам", "{} steps back for other programs", de: "{} lässt anderen Programmen den Vortritt", es: "{} cede el paso a otros programas", fr: "{} passe après les autres programmes", pt: "{} cede a vez a outros programas", uk: "{} поступається іншим програмам", pl: "{} ustępuje innym programom", name),
        Fix::FullSpeed => t!("Режим питания: сбалансированный", "Power mode: Balanced", de: "Energiemodus: Ausbalanciert", es: "Modo de energía: Equilibrado", fr: "Mode d’alimentation : Équilibré", pt: "Modo de energia: Equilibrado", uk: "Режим живлення: збалансований", pl: "Tryb zasilania: Zrównoważony").into(),
        Fix::Cleaned(said) => said.clone(),
    }
}

/// What exactly is different, for somebody who looks for the reason of something.
fn what(f: &Fix) -> &'static str {
    match f {
        Fix::Calmed { .. } => t!("Приоритет ниже обычного и режим эффективности, пока программа не запустится заново", "Lower priority and efficiency mode, until the program is started again", de: "Niedrigere Priorität und Effizienzmodus, bis das Programm neu startet", es: "Prioridad más baja y modo de eficiencia, hasta reiniciar el programa", fr: "Priorité réduite et mode d’efficacité, jusqu’au redémarrage du programme", pt: "Prioridade menor e modo de eficiência, até reiniciar o programa", uk: "Нижчий пріоритет і режим ефективності, доки програму не запустять знову", pl: "Niższy priorytet i tryb wydajności, do ponownego startu programu"),
        _ => t!("Раньше: максимальная экономия энергии", "Before: best power efficiency", de: "Vorher: Beste Energieeffizienz", es: "Antes: máxima eficiencia energética", fr: "Avant : meilleure efficacité énergétique", pt: "Antes: melhor eficiência energética", uk: "Раніше: найкраща енергоефективність", pl: "Przedtem: najlepsza wydajność energetyczna"),
    }
}

fn gone(f: &Fix) -> &'static str {
    match f {
        Fix::Calmed { .. } => t!("Больше не действует: программа закрыта или запущена заново", "Over: the program was closed or started again", de: "Vorbei: Das Programm wurde beendet oder neu gestartet", es: "Terminó: el programa se cerró o se reinició", fr: "Terminé : le programme a été fermé ou relancé", pt: "Acabou: o programa foi fechado ou reiniciado", uk: "Більше не діє: програму закрито або запущено знову", pl: "Już nie działa: program zamknięto lub uruchomiono ponownie"),
        Fix::FullSpeed => t!("Больше не действует: режим питания с тех пор изменён", "Over: the power mode was changed since", de: "Vorbei: Der Energiemodus wurde seitdem geändert", es: "Terminó: el modo de energía cambió después", fr: "Terminé : le mode d’alimentation a changé depuis", pt: "Acabou: o modo de energia mudou depois", uk: "Більше не діє: режим живлення відтоді змінено", pl: "Już nie działa: tryb zasilania zmieniono później"),
        Fix::Cleaned(_) => t!("Вернуть нельзя", "Cannot be undone", de: "Lässt sich nicht rückgängig machen", es: "No se puede deshacer", fr: "Ne peut pas être annulé", pt: "Não pode ser desfeito", uk: "Не можна скасувати", pl: "Nie można cofnąć"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_day_has_its_fixes_and_only_what_holds_has_a_way_back() {
        let e = |at, fix, state| Entry { at, fix, state };
        let all = [e(25, Fix::FullSpeed, State::Holds), e(21, Fix::Cleaned("Удалено файлов: 3".into()), State::Gone), e(13, Fix::FullSpeed, State::Undone(14))];
        let rows = rows_for(&all, |t| format!("day {}", t / 10), |t| t.to_string());
        let heads: Vec<&str> = rows.iter().filter_map(|r| if let Row::Header(h) = r { Some(h.as_str()) } else { None }).collect();
        assert_eq!(heads, ["day 2", "day 1"]);
        let undo: Vec<&Cmd> = rows.iter().filter_map(|r| if let Row::Hint(i, _) = r && let Row::Item(_, _, c) = &**i { Some(c) } else { None }).collect();
        assert!(matches!(undo[..], [Cmd::Care(Do::Undo(i))] if *i == id(&all[0])));
        assert_eq!(rows_for(&[], |_| String::new(), |_| String::new()).len(), 1);
    }
}
