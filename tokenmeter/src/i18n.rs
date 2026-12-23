//! Uebersetzung der Texte, die das Plugin selbst auf dem Button anzeigt.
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

pub struct Texts {
    pub five_hour: &'static str,
    pub week: &'static str,
    pub today: &'static str,
    pub context: &'static str,
    pub tokens: &'static str,
    pub estimated: &'static str,
    pub no_data: &'static str,
    /// Das Zeitfenster ist abgelaufen, einen neuen Wert gibt es noch nicht.
    pub expired: &'static str,
    /// `{}` = Uhrzeit, ggf. mit Wochentag
    pub reset: &'static str,
    /// `{}` = Groesse des Kontextfensters
    pub of: &'static str,
    /// `{}` = Anzahl
    pub minutes_ago: &'static str,
    pub hours_ago: &'static str,
    pub days_ago: &'static str,
    /// Montag bis Sonntag
    pub weekdays: [&'static str; 7],
    pub decimal: char,
}

const EN: Texts = Texts {
    five_hour: "5 hrs",
    week: "Week",
    today: "Today",
    context: "Context",
    tokens: "tokens",
    estimated: "estimated",
    no_data: "No data",
    expired: "limit reset",
    reset: "reset {}",
    of: "of {}",
    minutes_ago: "{} min ago",
    hours_ago: "{} hrs ago",
    days_ago: "{} days ago",
    weekdays: ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"],
    decimal: '.',
};

const DE: Texts = Texts {
    five_hour: "5 Std.",
    week: "Woche",
    today: "Heute",
    context: "Kontext",
    tokens: "Tokens",
    estimated: "geschätzt",
    no_data: "Keine Daten",
    expired: "zurückgesetzt",
    reset: "neu {}",
    of: "von {}",
    minutes_ago: "vor {} Min.",
    hours_ago: "vor {} Std.",
    days_ago: "vor {} Tg.",
    weekdays: ["Mo", "Di", "Mi", "Do", "Fr", "Sa", "So"],
    decimal: ',',
};

const KO: Texts = Texts {
    five_hour: "5시간",
    week: "주간",
    today: "오늘",
    context: "컨텍스트",
    tokens: "토큰",
    estimated: "추정",
    no_data: "데이터 없음",
    expired: "초기화됨",
    reset: "초기화 {}",
    of: "/ {}",
    minutes_ago: "{}분 전",
    hours_ago: "{}시간 전",
    days_ago: "{}일 전",
    weekdays: ["월", "화", "수", "목", "금", "토", "일"],
    decimal: '.',
};

const PT_BR: Texts = Texts {
    five_hour: "5 h",
    week: "Semana",
    today: "Hoje",
    context: "Contexto",
    tokens: "tokens",
    estimated: "estimado",
    no_data: "Sem dados",
    expired: "reiniciado",
    reset: "novo {}",
    of: "de {}",
    minutes_ago: "há {} min",
    hours_ago: "há {} h",
    days_ago: "há {} dias",
    weekdays: ["seg", "ter", "qua", "qui", "sex", "sáb", "dom"],
    decimal: ',',
};

const SV: Texts = Texts {
    five_hour: "5 tim",
    week: "Vecka",
    today: "I dag",
    context: "Kontext",
    tokens: "tokens",
    estimated: "uppskattat",
    no_data: "Inga data",
    expired: "återställd",
    reset: "ny {}",
    of: "av {}",
    minutes_ago: "{} min sedan",
    hours_ago: "{} tim sedan",
    days_ago: "{} d sedan",
    weekdays: ["mån", "tis", "ons", "tor", "fre", "lör", "sön"],
    decimal: ',',
};

const UK: Texts = Texts {
    five_hour: "5 год",
    week: "Тиждень",
    today: "Сьогодні",
    context: "Контекст",
    tokens: "токенів",
    estimated: "приблизно",
    no_data: "Немає даних",
    expired: "скинуто",
    reset: "нове {}",
    of: "з {}",
    minutes_ago: "{} хв тому",
    hours_ago: "{} год тому",
    days_ago: "{} дн. тому",
    weekdays: ["Пн", "Вт", "Ср", "Чт", "Пт", "Сб", "Нд"],
    decimal: ',',
};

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

    pub fn texts(self) -> &'static Texts {
        match self {
            Lang::En => &EN,
            Lang::De => &DE,
            Lang::Ko => &KO,
            Lang::PtBr => &PT_BR,
            Lang::Sv => &SV,
            Lang::Uk => &UK,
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
}
