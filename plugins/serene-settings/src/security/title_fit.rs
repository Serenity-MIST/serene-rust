//! Fitting a card title into its two-line slot: step the title size down a ladder while the wrapped title needs more
//! than `MAX_LINES` lines, then cut trailing words behind an ellipsis so a third line never reaches the subtitle below.


#[cfg(test)]
mod tests {
    use super::*;

    // The card titles straight from `cards()`, so the tests wrap the texts the Security page draws under `lang!()`.
    fn threat_title() -> &'static str {
        t!("Защита от вирусов и угроз", "Virus & threat protection", ar: "الحماية من الفيروسات والمخاطر", ja: "ウイルスと脅威の防止", pt: "Proteção contra vírus e ameaças", zh: "病毒和威胁防护", cs: "Ochrana před viry a hrozbami", es: "Protección contra virus y amenazas", de: "Viren- & Bedrohungsschutz", fr: "Protection contre les virus et menaces", tr: "Virüs ve tehdit koruması", tw: "病毒與威脅防護", ko: "바이러스 및 위협 방지", uk: "Захист від вірусів і загроз", pl: "Ochrona przed wirusami i zagrożeniami")
    }

    fn app_title() -> &'static str {
        t!("Управление приложениями и браузером", "App & browser control", ar: "التحكم في التطبيقات والمستعرض", ja: "アプリとブラウザー コントロール", pt: "Controle de aplicativos e navegador", zh: "应用和浏览器控制", cs: "Řízení aplikací a prohlížeče", es: "Control de aplicaciones y navegador", de: "App- & Browsersteuerung", fr: "Contrôle des applications et du navigateur", tr: "Uygulama ve tarayıcı denetimi", tw: "應用程式與瀏覽器控制", ko: "앱 및 브라우저 컨트롤", uk: "Керування програмами та браузером", pl: "Kontrola aplikacji i przeglądarki")
    }

    fn perf_title() -> &'static str {
        t!("Производительность и работоспособность", "Device performance & health", ar: "أداء الجهاز وصحته", ja: "デバイスのパフォーマンスと正常性", pt: "Desempenho e integridade", zh: "设备性能和运行状况", cs: "Výkon a stav zařízení", es: "Rendimiento y estado del dispositivo", de: "Geräteleistung & -integrität", fr: "Performances et intégrité", tr: "Cihaz performansı ve sağlığı", tw: "裝置效能與健康情況", ko: "장치 성능 및 상태", uk: "Продуктивність і працездатність", pl: "Wydajność i kondycja urządzenia")
    }

    #[test]
    fn a_title_that_fits_the_slot_at_full_size_is_left_alone() {
        let title = threat_title();
        let (step, shown) = fit_title(title, |_, _| 2);
        assert_eq!(step, 0);
        assert_eq!(shown, title);
        assert!(matches!(shown, Cow::Borrowed(_)));
    }

    #[test]
    fn a_three_line_title_steps_down_until_two_lines_fit() {
        let title = app_title();
        let (step, shown) = fit_title(title, |_, step| [3, 2, 2, 2, 2, 2][step]);
        assert_eq!(step, 1);
        assert_eq!(shown, title);
        assert!(matches!(shown, Cow::Borrowed(_)));
    }

    #[test]
    fn a_title_too_long_for_every_size_cuts_at_a_word_boundary_with_an_ellipsis() {
        let title = app_title();
        let cut = "Управление приложениями и…";
        let (step, shown) = fit_title(title, |text, _| if text == title || text != cut { 3 } else { 2 });
        assert_eq!(step, TITLE_SIZES.len() - 1);
        assert_eq!(shown, cut);
        assert!(cut.ends_with(ELLIPSIS));
    }

    #[test]
    fn the_longest_run_of_words_that_fits_wins() {
        let title = perf_title();
        let long = "Производительность и…";
        let short = "Производительность…";
        let (step, shown) = fit_title(title, |text, _| if text == long || text == short { 2 } else { 3 });
        assert_eq!(step, TITLE_SIZES.len() - 1);
        assert_eq!(shown, long);
    }

    #[test]
    fn a_first_word_wider_than_a_line_is_trimmed_by_character() {
        let title = "Управление приложениями";
        // only five characters plus the ellipsis fit
        let (step, shown) = fit_title(title, |text, _| if text.chars().count() <= 6 { 2 } else { 3 });
        assert_eq!(step, TITLE_SIZES.len() - 1);
        assert_eq!(shown, "Управ…");
    }

    #[test]
    fn a_title_without_spaces_is_trimmed_by_character() {
        let (step, shown) = fit_title("Производительность", |text, _| if text.chars().count() <= 8 { 2 } else { 3 });
        assert_eq!(step, TITLE_SIZES.len() - 1);
        assert_eq!(shown, "Произво…");
    }
}
