//! Uebersetzung der Texte, die das Plugin selbst auf dem Display anzeigt.
//! Sprachen wie in OpenDeck (translations/): en, de, ko, pt_BR, sv, uk. Fallback: Englisch.
//! Der Property Inspector hat seine eigene Tabelle (pi/index.html).

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Lang {
    #[default]
    En,
    De,
    Ko,
    PtBr,
    Sv,
    Uk,
}

#[derive(Clone, Copy)]
pub enum Text {
    /// Beschriftung der Strom-Seite, bis der Name des Sensors bekannt ist
    Power,
    NoPages,
    NotReadable,
    Unavailable,
    NotConfigured,
    Unreachable,
    Unauthorized,
    NotFound,
}

impl Lang {
    /// Aus Sprachcodes wie "de", "de-DE", "pt_BR", "pt-br", "ko_KR".
    pub fn parse(code: &str) -> Lang {
        let c = code.trim().to_ascii_lowercase().replace('-', "_");
        match c.split('_').next().unwrap_or("") {
            "de" => Lang::De,
            "ko" => Lang::Ko,
            "pt" => Lang::PtBr,
            "sv" => Lang::Sv,
            "uk" => Lang::Uk,
            _ => Lang::En,
        }
    }

    /// Sprache aus dem `-info`-JSON, das OpenDeck beim Start uebergibt.
    pub fn from_info(info: &str) -> Lang {
        serde_json::from_str::<serde_json::Value>(info)
            .ok()
            .and_then(|v| v["application"]["language"].as_str().map(Lang::parse))
            .unwrap_or_default()
    }

    pub fn number(self, value: f64, decimals: usize) -> String {
        let s = format!("{value:.decimals$}");
        match self {
            Lang::En | Lang::Ko => s,
            _ => s.replace('.', ","),
        }
    }

    /// Datumsformat fuer chrono
    pub fn date_format(self) -> &'static str {
        match self {
            Lang::De | Lang::Uk => "%d.%m.%Y",
            Lang::PtBr => "%d/%m/%Y",
            Lang::En | Lang::Ko | Lang::Sv => "%Y-%m-%d",
        }
    }

    pub fn t(self, k: Text) -> &'static str {
        use Text::*;
        match (self, k) {
            (Lang::En, Power) => "Power",
            (Lang::En, NoPages) => "No page enabled",
            (Lang::En, NotReadable) => "Not readable",
            (Lang::En, Unavailable) => "Not available",
            (Lang::En, NotConfigured) => "Not set up",
            (Lang::En, Unreachable) => "Not reachable",
            (Lang::En, Unauthorized) => "Token rejected",
            (Lang::En, NotFound) => "Sensor missing",
            (Lang::De, Power) => "Strom",
            (Lang::De, NoPages) => "Keine Seite aktiv",
            (Lang::De, NotReadable) => "Nicht lesbar",
            (Lang::De, Unavailable) => "Nicht verfügbar",
            (Lang::De, NotConfigured) => "Nicht eingerichtet",
            (Lang::De, Unreachable) => "Nicht erreichbar",
            (Lang::De, Unauthorized) => "Token ungültig",
            (Lang::De, NotFound) => "Sensor fehlt",
            (Lang::Ko, Power) => "전력",
            (Lang::Ko, NoPages) => "활성 페이지 없음",
            (Lang::Ko, NotReadable) => "읽을 수 없음",
            (Lang::Ko, Unavailable) => "사용할 수 없음",
            (Lang::Ko, NotConfigured) => "설정되지 않음",
            (Lang::Ko, Unreachable) => "연결할 수 없음",
            (Lang::Ko, Unauthorized) => "토큰 거부됨",
            (Lang::Ko, NotFound) => "센서 없음",
            (Lang::PtBr, Power) => "Energia",
            (Lang::PtBr, NoPages) => "Nenhuma página",
            (Lang::PtBr, NotReadable) => "Não legível",
            (Lang::PtBr, Unavailable) => "Indisponível",
            (Lang::PtBr, NotConfigured) => "Não configurado",
            (Lang::PtBr, Unreachable) => "Inacessível",
            (Lang::PtBr, Unauthorized) => "Token recusado",
            (Lang::PtBr, NotFound) => "Sensor ausente",
            (Lang::Sv, Power) => "Effekt",
            (Lang::Sv, NoPages) => "Ingen sida aktiv",
            (Lang::Sv, NotReadable) => "Ej läsbar",
            (Lang::Sv, Unavailable) => "Ej tillgänglig",
            (Lang::Sv, NotConfigured) => "Ej konfigurerad",
            (Lang::Sv, Unreachable) => "Kan inte nås",
            (Lang::Sv, Unauthorized) => "Token nekad",
            (Lang::Sv, NotFound) => "Sensor saknas",
            (Lang::Uk, Power) => "Потужність",
            (Lang::Uk, NoPages) => "Немає сторінок",
            (Lang::Uk, NotReadable) => "Не читається",
            (Lang::Uk, Unavailable) => "Недоступно",
            (Lang::Uk, NotConfigured) => "Не налаштовано",
            (Lang::Uk, Unreachable) => "Немає зв’язку",
            (Lang::Uk, Unauthorized) => "Токен відхилено",
            (Lang::Uk, NotFound) => "Немає сенсора",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_language_codes() {
        assert_eq!(Lang::parse("de-DE"), Lang::De);
        assert_eq!(Lang::parse("pt_BR"), Lang::PtBr);
        assert_eq!(Lang::parse("fr"), Lang::En);
        assert_eq!(
            Lang::from_info(r#"{"application":{"language":"sv"}}"#),
            Lang::Sv
        );
        assert_eq!(Lang::from_info("kaputt"), Lang::En);
    }

    #[test]
    fn formats_numbers() {
        assert_eq!(Lang::De.number(9.84, 1), "9,8");
        assert_eq!(Lang::En.number(9.84, 1), "9.8");
    }
}
