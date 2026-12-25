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
    NoMedia,
    Paused,
    Previous,
    Next,
    Stop,
    PlayPause,
    Volume,
    Muted,
    NoOutput,
    Microphone,
    On,
    NoMicrophone,
    Open,
    NoTarget,
    Running,
    Closed,
    Folder,
    File,
    Website,
    Command,
    NotFound,
    Screenshot,
    FullScreen,
    Window,
    Region,
    Saved,
    Copied,
    Error,
    NoAccess,
    Failed,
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
            Text::NoMedia => [
                "No media",
                "Keine Medien",
                "미디어 없음",
                "Sem mídia",
                "Inga medier",
                "Немає медіа",
            ],
            Text::Paused => [
                "Paused",
                "Pausiert",
                "일시정지",
                "Pausado",
                "Pausad",
                "Пауза",
            ],
            Text::Previous => [
                "Previous",
                "Zurück",
                "이전",
                "Anterior",
                "Föregående",
                "Назад",
            ],
            Text::Next => ["Next", "Vor", "다음", "Próxima", "Nästa", "Далі"],
            Text::Stop => ["Stop", "Stopp", "정지", "Parar", "Stopp", "Стоп"],
            Text::PlayPause => [
                "Play/Pause",
                "Play/Pause",
                "재생/정지",
                "Play/Pause",
                "Play/Paus",
                "Пуск/Пауза",
            ],
            Text::Volume => [
                "Volume",
                "Lautstärke",
                "볼륨",
                "Volume",
                "Volym",
                "Гучність",
            ],
            Text::Muted => ["Muted", "Stumm", "음소거", "Mudo", "Ljud av", "Вимк."],
            Text::NoOutput => [
                "No output",
                "Keine Ausgabe",
                "출력 없음",
                "Sem saída",
                "Ingen utgång",
                "Немає виходу",
            ],
            Text::Microphone => [
                "Microphone",
                "Mikrofon",
                "마이크",
                "Microfone",
                "Mikrofon",
                "Мікрофон",
            ],
            Text::On => ["On", "An", "켜짐", "Ligado", "På", "Увімк."],
            Text::NoMicrophone => [
                "No mic",
                "Kein Mikro",
                "마이크 없음",
                "Sem microfone",
                "Ingen mikrofon",
                "Немає мікрофона",
            ],
            Text::Open => ["Open", "Öffnen", "열기", "Abrir", "Öppna", "Відкрити"],
            Text::NoTarget => [
                "No target",
                "Kein Ziel",
                "대상 없음",
                "Sem destino",
                "Inget mål",
                "Немає цілі",
            ],
            Text::Running => ["Running", "Läuft", "실행 중", "Aberto", "Körs", "Працює"],
            Text::Closed => [
                "Closed",
                "Geschlossen",
                "종료됨",
                "Fechado",
                "Stängd",
                "Закрито",
            ],
            Text::Folder => ["Folder", "Ordner", "폴더", "Pasta", "Mapp", "Папка"],
            Text::File => ["File", "Datei", "파일", "Arquivo", "Fil", "Файл"],
            Text::Website => [
                "Website",
                "Webseite",
                "웹사이트",
                "Site",
                "Webbplats",
                "Вебсайт",
            ],
            Text::Command => [
                "Command",
                "Befehl",
                "명령",
                "Comando",
                "Kommando",
                "Команда",
            ],
            Text::NotFound => [
                "Not found",
                "Nicht gefunden",
                "찾을 수 없음",
                "Não encontrado",
                "Hittades inte",
                "Не знайдено",
            ],
            Text::Screenshot => [
                "Screenshot",
                "Screenshot",
                "스크린샷",
                "Captura",
                "Skärmbild",
                "Знімок",
            ],
            Text::FullScreen => [
                "Full screen",
                "Vollbild",
                "전체 화면",
                "Tela inteira",
                "Helskärm",
                "Увесь екран",
            ],
            Text::Window => ["Window", "Fenster", "창", "Janela", "Fönster", "Вікно"],
            Text::Region => ["Region", "Bereich", "영역", "Região", "Område", "Ділянка"],
            Text::Saved => [
                "Saved",
                "Gespeichert",
                "저장됨",
                "Salvo",
                "Sparad",
                "Збережено",
            ],
            Text::Copied => [
                "Copied",
                "Kopiert",
                "복사됨",
                "Copiado",
                "Kopierad",
                "Скопійовано",
            ],
            Text::Error => ["Error", "Fehler", "오류", "Erro", "Fel", "Помилка"],
            Text::NoAccess => [
                "No access",
                "Kein Zugriff",
                "접근 불가",
                "Sem acesso",
                "Ingen åtkomst",
                "Немає доступу",
            ],
            Text::Failed => [
                "Failed",
                "Fehlgeschlagen",
                "실패",
                "Falhou",
                "Misslyckades",
                "Не вдалося",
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
        assert_eq!(Lang::Sv.t(Text::Next), "Nästa");
        assert_eq!(Lang::Uk.t(Text::File), "Файл");
    }
}
