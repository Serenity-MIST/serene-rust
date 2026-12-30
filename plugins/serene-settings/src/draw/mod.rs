//! Where the rows of a page are in the hidden window, what its prompt asks, and the pictures of the wallpapers.
//! (split out of main.rs; shares its items through `super::*`).

use super::*;

/// Left and right edge of the content column (device px): at most `COL_MAX` wide, centred in the space beside the sidebar.
pub(super) fn col(cw: i32, dpi: i32) -> (i32, i32) {
    let p = |v: i32| v * dpi / 96;
    let avail = (cw - p(SIDE)).max(0);
    let w = (avail - p(48)).min(p(COL_MAX)).max(avail.min(p(200)));
    let l = p(SIDE) + (avail - w) / 2;
    (l, l + w)
}

/// Fits the displays into `bx`, with room around them to drag a display to the other side.
pub(super) fn arr_map(mons: &[display::Mon], bx: RECT) -> Map {
    let l = mons.iter().map(|m| m.x).min().unwrap_or(0);
    let t = mons.iter().map(|m| m.y).min().unwrap_or(0);
    let r = mons.iter().map(|m| m.x + m.w).max().unwrap_or(1);
    let b = mons.iter().map(|m| m.y + m.h).max().unwrap_or(1);
    let (w, h) = (((r - l) as f32 * 1.8).max(1.0), ((b - t) as f32 * 1.8).max(1.0));
    let s = ((bx.right - bx.left) as f32 / w).min((bx.bottom - bx.top) as f32 / h).max(0.0001);
    Map { s, cx: (l + r) as f32 / 2.0, cy: (t + b) as f32 / 2.0, ox: (bx.left + bx.right) as f32 / 2.0, oy: (bx.top + bx.bottom) as f32 / 2.0 }
}

/// The picture's rectangle on screen (device px), from the page's first arrangement slot.
pub(super) fn arr_box(a: &App, cw: i32) -> Option<RECT> {
    let p = |v: i32| (v as f64 * (a.dpi as f64 / 96.0)) as i32;
    let rows = &a.pages.get(a.page)?.rows;
    let i = rows.iter().position(|r| matches!(r, Row::Arrange(0)))?;
    let (cl, cr) = col(cw, a.dpi);
    let top = p(ROWS_TOP + row_top(rows, i) - a.scroll);
    Some(RECT { left: cl + p(16), top: top + p(10), right: cr - p(16), bottom: top + p(ROW_H * 4) - p(10) })
}

/// Under a video whose bin was clicked once.
pub(crate) fn again() -> &'static str {
    t!("Нажмите ещё раз", "Click again", ja: "もう一度クリック", pt: "Clique de novo", zh: "再次点击", cs: "Klikněte znovu", es: "Haz clic de nuevo", de: "Erneut klicken", fr: "Cliquez à nouveau", tr: "Tekrar tıkla", tw: "再按一下", ko: "다시 클릭", uk: "Натисніть ще раз", pl: "Kliknij ponownie")
}

/// What the bottom bar asks for.
pub(crate) fn prompt_label(pr: &Prompt) -> String {
    match pr {
        Prompt::HotName => t!("Имя сети точки доступа (до 32 байт)", "Hotspot network name (up to 32 bytes)", ja: "ホットスポットのネットワーク名 (32 バイトまで)", pt: "Nome da rede do hotspot (até 32 bytes)", zh: "热点网络名称（最多 32 字节）", es: "Nombre de red del punto de acceso (hasta 32 bytes)", de: "Netzwerkname des Hotspots (bis zu 32 Byte)", fr: "Nom du réseau du point d’accès (32 octets maximum)", tr: "Erişim noktası ağ adı (en fazla 32 bayt)", tw: "熱點網路名稱（最多 32 位元組）", uk: "Назва мережі точки доступу (до 32 байтів)", ar: "اسم شبكة نقطة الاتصال (حتى 32 بايت)", pl: "Nazwa sieci hotspotu (do 32 bajtów)").into(),
        Prompt::HotPass => t!("Новый пароль точки доступа (8–63 символа, латиница)", "New hotspot password (8–63 ASCII characters)", ja: "ホットスポットの新しいパスワード (ASCII 8 ～ 63 文字)", pt: "Nova senha do hotspot (8–63 caracteres ASCII)", zh: "新的热点密码（8–63 个 ASCII 字符）", es: "Nueva contraseña del punto de acceso (8–63 caracteres ASCII)", de: "Neues Hotspot-Kennwort (8–63 ASCII-Zeichen)", fr: "Nouveau mot de passe du point d’accès (8 à 63 caractères ASCII)", tr: "Yeni erişim noktası parolası (8-63 ASCII karakter)", tw: "新熱點密碼（8–63 個 ASCII 字元）", uk: "Новий пароль точки доступу (8–63 символи, латиниця)", ar: "كلمة مرور نقطة اتصال جديدة (8–63 حرف ASCII)", pl: "Nowe hasło hotspotu (8–63 znaki ASCII)").into(),
        Prompt::NightSchedule => t!("Ночной свет: время ЧЧ:ММ-ЧЧ:ММ (пусто: выкл.)", "Night light times: HH:MM-HH:MM (empty: off)", ja: "夜間モード: 時刻 HH:MM-HH:MM (空欄でオフ)", pt: "Luz noturna: horários HH:MM-HH:MM (vazio: desligado)", zh: "夜间模式：时间 HH:MM-HH:MM（留空：关闭）", cs: "Noční světlo: časy HH:MM-HH:MM (prázdné: vypnuto)", es: "Luz nocturna: horas HH:MM-HH:MM (vacío: desactivado)", de: "Nachtlicht: Zeiten HH:MM-HH:MM (leer: aus)", fr: "Éclairage nocturne : heures HH:MM-HH:MM (vide : désactivé)", tr: "Gece ışığı: saatler SS:DD-SS:DD (boş: kapalı)", tw: "夜間光線：時間 HH:MM-HH:MM（留空：關閉）", ko: "야간 모드: 시각 HH:MM-HH:MM (비움: 끔)", uk: "Нічне світло: час ГГ:ХХ-ГГ:ХХ (порожньо: вимк.)", ar: "أوقات الإضاءة الليلية: HH:MM-HH:MM (فارغ: إيقاف)", pl: "Godziny trybu nocnego: GG:MM-GG:MM (puste: wyłączone)").into(),
        Prompt::Ssid => t!("Имя скрытой сети", "Hidden network name", ja: "非表示のネットワーク名", pt: "Nome da rede oculta", zh: "隐藏网络名称", es: "Nombre de la red oculta", de: "Name des ausgeblendeten Netzwerks", fr: "Nom du réseau masqué", tr: "Gizli ağ adı", tw: "隱藏網路名稱", uk: "Назва прихованої мережі", ar: "اسم شبكة مخفي", pl: "Nazwa ukrytej sieci").into(),
        Prompt::Proxy(false) => t!("Прокси: адрес:порт (пусто: убрать)", "Proxy: host:port (empty: remove)", ja: "プロキシ: ホスト:ポート (空欄で削除)", pt: "Proxy: host:porta (vazio: remover)", zh: "代理：主机:端口（留空：移除）", es: "Proxy: host:puerto (vacío: quitar)", de: "Proxy: Host:Port (leer: entfernen)", fr: "Proxy : hôte :port (vide : supprimer)", tr: "Proxy: sunucu:port (boş bırak: kaldır)", tw: "Proxy：主機:連接埠（留空：移除）", uk: "Проксі: адреса:порт (порожньо: прибрати)", ar: "الوكيل: host:port (فارغ: إزالة)", pl: "Proxy: host:port (puste: usuń)").into(),
        Prompt::Proxy(true) => t!("Адрес скрипта PAC (пусто: убрать)", "PAC script address (empty: remove)", ja: "PAC スクリプトのアドレス (空欄で削除)", pt: "Endereço do script PAC (vazio: remover)", zh: "PAC 脚本地址（留空：移除）", es: "Dirección del script PAC (vacío: quitar)", de: "Adresse des PAC-Skripts (leer: entfernen)", fr: "Adresse du script PAC (vide : supprimer)", tr: "PAC betiği adresi (boş bırak: kaldır)", tw: "PAC 指令碼位址（留空：移除）", uk: "Адреса скрипту PAC (порожньо: прибрати)", ar: "عنوان برنامج PAC النصي (فارغ: إزالة)", pl: "Adres skryptu PAC (puste: usuń)").into(),
        Prompt::Dns(_) => t!("DNS: основной, запасной (пусто: DHCP)", "DNS: primary, secondary (empty: DHCP)", ar: "DNS: الأساسي، الثانوي (فارغ: DHCP)", ja: "DNS: 優先、代替 (空欄: DHCP)", pt: "DNS: primário, secundário (vazio: DHCP)", zh: "DNS：首选、备用（留空：DHCP）", cs: "DNS: primární, sekundární (prázdné: DHCP)", es: "DNS: primario, secundario (vacío: DHCP)", de: "DNS: primär, sekundär (leer: DHCP)", fr: "DNS\u{00a0}: primaire, secondaire (vide\u{00a0}: DHCP)", tr: "DNS: birincil, ikincil (boş: DHCP)", tw: "DNS：主要、次要（留空：DHCP）", ko: "DNS: 기본, 보조 (비움: DHCP)", uk: "DNS: основний, запасний (порожньо: DHCP)", pl: "DNS: podstawowy, zapasowy (puste: DHCP)").into(),
        Prompt::Ipv4(_) => t!("IPv4/префикс, шлюз (связь прервётся на 1-2 с)", "IPv4/prefix, gateway (drops connection for 1-2 s)", ar: "IPv4/البادئة، البوابة (ينقطع الاتصال 1-2 ث)", ja: "IPv4/プレフィックス、ゲートウェイ (1-2秒切断されます)", pt: "IPv4/prefixo, gateway (a conexão cai por 1-2 s)", zh: "IPv4/前缀，网关（应用时会短暂断网 1-2 秒）", cs: "IPv4/prefix, brána (připojení se na 1-2 s přeruší)", es: "IPv4/prefijo, puerta de enlace (se corta 1-2 s)", de: "IPv4/Präfix, Gateway (Verbindung bricht 1-2 s ab)", fr: "IPv4/préfixe, passerelle (coupure de 1-2 s)", tr: "IPv4/önek, ağ geçidi (bağlantı 1-2 sn kesilir)", tw: "IPv4/首碼，閘道（套用時會短暫斷線 1-2 秒）", ko: "IPv4/접두사, 게이트웨이 (1-2초간 연결이 끊깁니다)", uk: "IPv4/префікс, шлюз (зв'язок перерветься на 1-2 с)", pl: "IPv4/prefiks, brama (połączenie przerwie się na 1-2 s)").into(),
        Prompt::EapUser(n) => tf!("Имя пользователя для «{}» (домен\\имя)", "User name for \"{}\" (domain\\name)", ja: "「{}」のユーザー名 (ドメイン\\名前)", pt: "Nome de usuário para \"{}\" (domínio\\nome)", zh: "“{}”的用户名（域\\用户名）", es: "Nombre de usuario para «{}» (dominio\\nombre)", de: "Benutzername für „{}“ (Domäne\\Name)", fr: "Nom d’utilisateur pour « {} » (domain\\name)", tr: "\"{}\" için kullanıcı adı (etki alanı\\ad)", tw: "「{}」的使用者名稱（網域\\名稱）", uk: "Ім'я користувача для «{}» (домен\\ім'я)", ar: "اسم المستخدم لـ\"{}\" (domain\\name)", pl: "Nazwa użytkownika dla „{}” (domena\\nazwa)", n.ssid),
        Prompt::EapPass(n, _) => tf!("Пароль «{}»", "Password for \"{}\"", ja: "「{}」のパスワード", pt: "Senha de \"{}\"", zh: "“{}”的密码", es: "Contraseña para «{}»", de: "Kennwort für „{}“", fr: "Mot de passe pour « {} »", tr: "\"{}\" için parola", tw: "「{}」的密碼", uk: "Пароль «{}»", ar: "كلمة المرور لـ\"{}\"", pl: "Hasło do „{}”", n.ssid),
        Prompt::Key(n, true) => tf!("Пароль «{}» (пусто: открытая)", "Password for \"{}\" (empty: open)", ja: "「{}」のパスワード (空欄: オープン)", pt: "Senha de \"{}\" (vazio: aberta)", zh: "“{}”的密码（留空：开放网络）", es: "Contraseña para «{}» (vacía: red abierta)", de: "Kennwort für „{}“ (leer: offen)", fr: "Mot de passe pour « {} » (vide : réseau ouvert)", tr: "\"{}\" için parola (boş bırakın: açık ağ)", tw: "「{}」的密碼（留空：開放式網路）", uk: "Пароль «{}» (порожньо: відкрита)", ar: "كلمة المرور لـ\"{}\" (فارغ: مفتوحة)", pl: "Hasło do „{}” (puste: sieć otwarta)", n.ssid),
        Prompt::Key(n, false) => tf!("Пароль «{}»", "Password for \"{}\"", ja: "「{}」のパスワード", pt: "Senha de \"{}\"", zh: "“{}”的密码", es: "Contraseña para «{}»", de: "Kennwort für „{}“", fr: "Mot de passe pour « {} »", tr: "\"{}\" için parola", tw: "「{}」的密碼", uk: "Пароль «{}»", ar: "كلمة المرور لـ\"{}\"", pl: "Hasło do „{}”", n.ssid),
    }
}

mod cache;
mod values;

pub(super) use cache::scaled_wallpaper;
pub(super) use values::stale;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_content_column_stays_beside_the_sidebar_at_every_scale() {
        for dpi in [96, 120, 144, 192] {
            for w in [680, 940, 1010, 2200] {
                let (l, r) = col(w * dpi / 96, dpi);
                assert!(l >= SIDE * dpi / 96 && r <= w * dpi / 96 && r > l && r - l <= COL_MAX * dpi / 96);
            }
        }
    }

    #[test]
    fn theme_switches_between_aurora_and_solid_background() {
        use serene_common::style::{ALL, PALS, Style};
        let pal = |s: Style| &PALS[ALL.iter().position(|&v| v == s).unwrap()];
        let norm = pal(Style::Normal);
        let card_dark = mix(norm.bg, norm.text, 0.06);

        let aurora = theme_for(norm, Style::Normal, None, true, card_dark);
        assert!(aurora.glass);
        assert_eq!(aurora.bg, rgb(34, 40, 58));

        let solid = theme_for(norm, Style::Normal, None, false, card_dark);
        assert!(!solid.glass);
        assert_eq!(solid.bg, rgb(22, 22, 24));
        assert_eq!(solid.card, card_dark);

        let custom = rgb(16, 32, 48);
        let solid_custom = theme_for(norm, Style::Normal, Some(custom), false, mix(custom, norm.text, 0.06));
        assert!(!solid_custom.glass);
        assert_eq!(solid_custom.bg, custom);

        let light = theme_for(pal(Style::Win11Light), Style::Win11Light, None, false, rgb(255, 255, 255));
        assert!(!light.glass && light.light);
        assert_eq!(light.bg, rgb(243, 243, 243));
        assert_eq!(light.card, rgb(255, 255, 255));
    }
}
