//! Pure CLI argument parser for `--serenetools=...` / `--serenetools <list>` (tested via `[[test]] cli-serenetools`).
use serene_common::serenetools::WtSelection;

pub(crate) const VALID_WT_LIST: &str = "notepad, calc, regedit, events, devices, disks, player, notify, all";

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum WtArgError {
    MissingValue,
    InvalidTool(String),
}

/// Extract `--serenetools=<list>` or `--serenetools <list>` from `args`, returning the parsed selection (if any)
/// and the remaining arguments in order.
pub(crate) fn extract_serenetools_arg(args: &[String]) -> Result<(Option<WtSelection>, Vec<&str>), WtArgError> {
    let mut selected = None;
    let mut rest = Vec::with_capacity(args.len());
    let mut i = 0;
    while i < args.len() {
        let a = args[i].as_str();
        if let Some(val) = a.strip_prefix("--serenetools=") {
            selected = Some(parse_value(val)?);
        } else if a == "--serenetools" {
            let Some(next) = args.get(i + 1).map(String::as_str) else {
                return Err(WtArgError::MissingValue);
            };
            if next.starts_with('-') {
                return Err(WtArgError::MissingValue);
            }
            selected = Some(parse_value(next)?);
            i += 1;
        } else {
            rest.push(a);
        }
        i += 1;
    }
    Ok((selected, rest))
}

fn parse_value(raw: &str) -> Result<WtSelection, WtArgError> {
    WtSelection::parse_list(raw).map_err(|bad| {
        if bad.is_empty() {
            WtArgError::MissingValue
        } else {
            WtArgError::InvalidTool(bad)
        }
    })
}

pub(crate) fn format_serenetools_error(err: &WtArgError) -> String {
    match err {
        WtArgError::MissingValue => serene_common::tf!(
            "укажите приложения после --serenetools ({})",
            "specify apps after --serenetools ({})",
            ja: "--serenetools の後にアプリを指定してください ({})",
            pt: "especifique os apps após --serenetools ({})",
            zh: "请在 --serenetools 后指定应用（{}）",
            cs: "zadejte aplikace za --serenetools ({})",
            es: "indica las aplicaciones después de --serenetools ({})",
            de: "Apps nach --serenetools angeben ({})",
            fr: "indiquez des applications après --serenetools ({})",
            tr: "--serenetools sonrasında uygulamaları belirtin ({})",
            tw: "請在 --serenetools 後指定應用程式（{}）",
            ko: "--serenetools 뒤에 앱을 지정하세요 ({})",
            uk: "вкажіть програми після --serenetools ({})", pl: "podaj aplikacje po --serenetools ({})",
            VALID_WT_LIST
        ),
        WtArgError::InvalidTool(bad) => serene_common::tf!(
            "неизвестное приложение serenetools: {bad} (доступны: {VALID_WT_LIST})",
            "unknown serenetools app: {bad} (available: {VALID_WT_LIST})",
            ja: "不明な serenetools アプリ: {bad} (利用可能: {VALID_WT_LIST})",
            pt: "app serenetools desconhecido: {bad} (disponíveis: {VALID_WT_LIST})",
            zh: "未知的 serenetools 应用：{bad}（可用：{VALID_WT_LIST}）",
            cs: "neznámá aplikace serenetools: {bad} (dostupné: {VALID_WT_LIST})",
            es: "aplicación serenetools desconocida: {bad} (disponibles: {VALID_WT_LIST})",
            de: "unbekannte serenetools-App: {bad} (verfügbar: {VALID_WT_LIST})",
            fr: "application serenetools inconnue : {bad} (disponibles : {VALID_WT_LIST})",
            tr: "bilinmeyen serenetools uygulaması: {bad} (kullanılabilir: {VALID_WT_LIST})",
            tw: "未知的 serenetools 應用程式：{bad}（可用：{VALID_WT_LIST}）",
            ko: "알 수 없는 serenetools 앱: {bad} (사용 가능: {VALID_WT_LIST})",
            uk: "невідома програма serenetools: {bad} (доступні: {VALID_WT_LIST})", pl: "nieznana aplikacja serenetools: {bad} (dostępne: {VALID_WT_LIST})"
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serene_common::serenetools::WtTool;

    fn owned(words: &[&str]) -> Vec<String> {
        words.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn parses_equals_and_space_forms_and_preserves_other_args() {
        let a = owned(&["install", "serenetools", "--serenetools=notepad,calc", "--yes"]);
        let (sel, rest) = extract_serenetools_arg(&a).unwrap();
        assert_eq!(sel, Some(WtSelection::EMPTY.with(WtTool::Notepad, true).with(WtTool::Calc, true)));
        assert_eq!(rest, vec!["install", "serenetools", "--yes"]);

        let b = owned(&["install", "--serenetools", "events,notify", "serenetools", "--yes"]);
        let (sel, rest) = extract_serenetools_arg(&b).unwrap();
        assert_eq!(sel, Some(WtSelection::EMPTY.with(WtTool::Events, true).with(WtTool::Notify, true)));
        assert_eq!(rest, vec!["install", "serenetools", "--yes"]);

        let c = owned(&["install", "serenetools", "--yes"]);
        let (sel, rest) = extract_serenetools_arg(&c).unwrap();
        assert_eq!(sel, None);
        assert_eq!(rest, vec!["install", "serenetools", "--yes"]);

        let d = owned(&["install", "serenetools", "--serenetools=all", "--yes"]);
        assert_eq!(extract_serenetools_arg(&d).unwrap().0, Some(WtSelection::ALL));
    }

    #[test]
    fn rejects_missing_empty_and_unknown_tool_names() {
        assert_eq!(extract_serenetools_arg(&owned(&["install", "serenetools", "--serenetools"])), Err(WtArgError::MissingValue));
        assert_eq!(extract_serenetools_arg(&owned(&["install", "serenetools", "--serenetools", "--yes"])), Err(WtArgError::MissingValue));
        assert_eq!(extract_serenetools_arg(&owned(&["install", "serenetools", "--serenetools="])), Err(WtArgError::MissingValue));
        assert_eq!(extract_serenetools_arg(&owned(&["install", "serenetools", "--serenetools=notepad,"])), Err(WtArgError::MissingValue));
        assert_eq!(
            extract_serenetools_arg(&owned(&["install", "serenetools", "--serenetools=notepad,bogus"])),
            Err(WtArgError::InvalidTool("bogus".into()))
        );
        let msg = format_serenetools_error(&WtArgError::InvalidTool("bogus".into()));
        assert!(msg.contains("bogus") && msg.contains("notepad"));
    }
}
