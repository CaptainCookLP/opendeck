//! Uebersetzung der Texte, die das Plugin selbst auf Tasten und Display anzeigt.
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Text {
    Muted,
    Microphone,
    On,
    Free,
    Choose,
    NoChannel,
    Setup,
    Login,
    Connecting,
    Offline,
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

    pub fn t(self, k: Text) -> &'static str {
        // Reihenfolge wie in `Lang`: en, de, ko, pt_BR, sv, uk
        let all = match k {
            Text::Muted => ["Muted", "Stumm", "음소거", "Mudo", "Ljud av", "Вимк."],
            Text::Microphone => [
                "Microphone",
                "Mikrofon",
                "마이크",
                "Microfone",
                "Mikrofon",
                "Мікрофон",
            ],
            Text::On => ["On", "An", "켜짐", "Ligado", "På", "Увімк."],
            Text::Free => ["Free", "Frei", "비어 있음", "Livre", "Ledig", "Вільно"],
            Text::Choose => [
                "Choose a person",
                "Person wählen",
                "사람 선택",
                "Escolha alguém",
                "Välj en person",
                "Виберіть особу",
            ],
            Text::NoChannel => [
                "No voice chat",
                "Kein Sprachchat",
                "음성 채널 없음",
                "Sem chat de voz",
                "Ingen röstchatt",
                "Немає голос. чату",
            ],
            Text::Setup => [
                "Set up",
                "Einrichten",
                "설정 필요",
                "Configurar",
                "Konfigurera",
                "Налаштувати",
            ],
            Text::Login => [
                "Sign in",
                "Anmelden",
                "로그인 필요",
                "Entrar",
                "Logga in",
                "Увійти",
            ],
            Text::Connecting => [
                "Connecting…",
                "Verbinde…",
                "연결 중…",
                "Conectando…",
                "Ansluter…",
                "З’єднання…",
            ],
            Text::Offline => [
                "Disconnected",
                "Getrennt",
                "연결 끊김",
                "Desconectado",
                "Frånkopplad",
                "Від’єднано",
            ],
        };
        all[self as usize]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_codes() {
        for (code, lang) in [
            ("de", Lang::De),
            ("de-DE", Lang::De),
            ("pt_BR", Lang::PtBr),
            ("ko_KR", Lang::Ko),
            ("sv", Lang::Sv),
            ("uk", Lang::Uk),
            ("fr", Lang::En),
            ("", Lang::En),
        ] {
            assert_eq!(Lang::parse(code), lang, "{code}");
        }
    }

    #[test]
    fn reads_info_json() {
        let info = r#"{"application":{"language":"sv"}}"#;
        assert_eq!(Lang::from_info(info), Lang::Sv);
        assert_eq!(Lang::from_info("kaputt"), Lang::En);
        assert_eq!(Lang::Sv.t(Text::Free), "Ledig");
        assert_eq!(Lang::Uk.t(Text::Free), "Вільно");
    }
}
