//! Einstellungen der fuenf Aktionen (aus dem Property Inspector).

use serde_json::Value;

#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    Media(Media),
    Volume(Volume),
    Open(Open),
    Microphone(Microphone),
    Screenshot(Screenshot),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MediaKey {
    PlayPause,
    Previous,
    Next,
    Stop,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Media {
    pub key: MediaKey,
    /// Kennung der App in Windows; leer = die App, die Windows gerade als aktiv meldet.
    pub app: String,
    pub show_cover: bool,
    pub show_title: bool,
    pub show_artist: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VolumeKey {
    Up,
    Down,
    Mute,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Volume {
    /// Geraete-ID; leer = Standardausgabe
    pub device: String,
    pub key: VolumeKey,
    pub step: u32,
    pub press_mute: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Program,
    File,
    Folder,
    Url,
    /// Befehlszeile mit Argumenten
    Command,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Target {
    pub kind: Kind,
    pub path: String,
    /// Name des laufenden Prozesses, falls er vom gestarteten Programm abweicht; leer = automatisch
    pub process: String,
    /// Bilddatei fuer die Taste; leer = automatisch
    pub logo: String,
    /// Konsolenfenster eines Befehls anzeigen
    pub window: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpenMode {
    /// Oeffnen, wenn schon offen schliessen
    Toggle,
    /// Oeffnen, wenn schon offen nach vorn holen
    Focus,
    Open,
    Close,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Open {
    pub target: Target,
    pub mode: OpenMode,
    pub name: String,
    pub show_name: bool,
    pub show_icon: bool,
    pub show_status: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MicMode {
    Toggle,
    Mute,
    Unmute,
    /// Sprechen, solange gedrueckt
    Talk,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Microphone {
    pub device: String,
    pub mode: MicMode,
    pub color_on: String,
    pub color_muted: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Area {
    Full,
    Window,
    Region,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Screenshot {
    pub area: Area,
    /// Name des Bildschirms, "all" fuer alle, leer = Hauptbildschirm
    pub monitor: String,
    pub save: bool,
    /// leer = Ordner "Screenshots" unter "Bilder"
    pub folder: String,
    pub copy: bool,
}

fn text(v: &Value) -> String {
    v.as_str().unwrap_or("").trim().to_string()
}

/// Nur #rrggbb zulassen, der Wert landet direkt im SVG.
fn color(v: &Value, default: &str) -> String {
    v.as_str()
        .filter(|s| {
            s.len() == 7 && s.starts_with('#') && s[1..].bytes().all(|b| b.is_ascii_hexdigit())
        })
        .unwrap_or(default)
        .to_string()
}

impl Target {
    pub fn from(v: &Value) -> Self {
        let kind = match v["target"].as_str() {
            Some("file") => Kind::File,
            Some("folder") => Kind::Folder,
            Some("url") => Kind::Url,
            Some("command") => Kind::Command,
            _ => Kind::Program,
        };
        // "Als Pfad kopieren" im Explorer setzt Anfuehrungszeichen
        let unquoted = |v: &Value| text(v).trim_matches('"').to_string();
        let path = if kind == Kind::Command {
            text(&v["path"])
        } else {
            unquoted(&v["path"])
        };
        let process = if kind == Kind::Program {
            text(&v["process"])
        } else {
            String::new()
        };
        Target {
            kind,
            path,
            process,
            logo: unquoted(&v["logo"]),
            window: kind == Kind::Command && v["showWindow"].as_bool() == Some(true),
        }
    }

    /// Adresse fuer den Browser; ohne Schema wird https ergaenzt.
    pub fn url(&self) -> String {
        if self.path.contains("://") {
            self.path.clone()
        } else {
            format!("https://{}", self.path)
        }
    }

    /// Name, wenn in den Einstellungen keiner steht.
    pub fn default_name(&self) -> String {
        if self.kind == Kind::Url {
            let url = self.url();
            let host = url.split("://").nth(1).unwrap_or("");
            let host = host.split(['/', '?', '#']).next().unwrap_or("");
            return host.strip_prefix("www.").unwrap_or(host).to_string();
        }
        let path = if self.kind == Kind::Command {
            // Nur das Programm, ohne Argumente
            match self.path.strip_prefix('"') {
                Some(quoted) => quoted.split('"').next(),
                None => self.path.split_whitespace().next(),
            }
            .unwrap_or("")
        } else {
            &self.path
        };
        let trimmed = path.trim_end_matches(['\\', '/']);
        let last = trimmed.rsplit(['\\', '/']).next().unwrap_or("");
        match (self.kind, last.rsplit_once('.')) {
            (Kind::Program | Kind::File | Kind::Command, Some((stem, _))) if !stem.is_empty() => {
                stem.to_string()
            }
            _ => last.to_string(),
        }
    }
}

impl Open {
    pub fn display_name(&self) -> String {
        if self.name.is_empty() {
            self.target.default_name()
        } else {
            self.name.clone()
        }
    }
}

impl Action {
    /// `name` ist der letzte Teil der Aktions-UUID.
    pub fn from(name: &str, v: &Value) -> Option<Self> {
        let on = |key: &str| v[key].as_bool().unwrap_or(true);
        Some(match name {
            "media" => Action::Media(Media {
                key: match v["key"].as_str() {
                    Some("previous") => MediaKey::Previous,
                    Some("next") => MediaKey::Next,
                    Some("stop") => MediaKey::Stop,
                    _ => MediaKey::PlayPause,
                },
                app: text(&v["app"]),
                show_cover: on("showCover"),
                show_title: on("showTitle"),
                show_artist: on("showArtist"),
            }),
            "volume" => Action::Volume(Volume {
                device: text(&v["device"]),
                key: match v["key"].as_str() {
                    Some("down") => VolumeKey::Down,
                    Some("mute") => VolumeKey::Mute,
                    _ => VolumeKey::Up,
                },
                step: v["step"].as_u64().unwrap_or(2).clamp(1, 25) as u32,
                press_mute: v["press"].as_str() != Some("none"),
            }),
            "open" => {
                let target = Target::from(v);
                // Einzelne Dateien und Browser-Tabs lassen sich nicht zuverlaessig schliessen,
                // Befehle laufen bei jedem Druck erneut.
                let mode = match (target.kind, v["press"].as_str()) {
                    (Kind::File | Kind::Url | Kind::Command, _) => OpenMode::Open,
                    (_, Some("focus")) => OpenMode::Focus,
                    (_, Some("open")) => OpenMode::Open,
                    (_, Some("close")) => OpenMode::Close,
                    _ => OpenMode::Toggle,
                };
                Action::Open(Open {
                    target,
                    mode,
                    name: text(&v["name"]),
                    show_name: on("showName"),
                    show_icon: on("showIcon"),
                    show_status: on("showStatus"),
                })
            }
            "microphone" => Action::Microphone(Microphone {
                device: text(&v["device"]),
                mode: match v["press"].as_str() {
                    Some("mute") => MicMode::Mute,
                    Some("unmute") => MicMode::Unmute,
                    Some("talk") => MicMode::Talk,
                    _ => MicMode::Toggle,
                },
                color_on: color(&v["colorOn"], "#32d583"),
                color_muted: color(&v["colorMuted"], "#f97066"),
            }),
            "screenshot" => Action::Screenshot(Screenshot {
                area: match v["area"].as_str() {
                    Some("window") => Area::Window,
                    Some("region") => Area::Region,
                    _ => Area::Full,
                },
                monitor: text(&v["monitor"]),
                save: on("save"),
                folder: text(&v["folder"]).trim_matches('"').to_string(),
                copy: on("copy"),
            }),
            _ => return None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn target(kind: &str, path: &str) -> Target {
        Target::from(&json!({"target": kind, "path": path}))
    }

    #[test]
    fn names_from_targets() {
        for (kind, path, name) in [
            ("program", r"C:\Tools\obs64.exe", "obs64"),
            ("program", r#""C:\Mein Ordner\App.lnk""#, "App"),
            ("file", r"C:\Notizen.v2.txt", "Notizen.v2"),
            ("folder", r"D:\Projekte\v1.0\", "v1.0"),
            ("url", "https://www.github.com/x?y", "github.com"),
            ("url", "localhost:8123/a", "localhost:8123"),
            ("command", r"powershell.exe -File C:\a\b.ps1", "powershell"),
            ("command", r#""C:\Mein Ordner\tool.exe" -x "a b""#, "tool"),
        ] {
            assert_eq!(target(kind, path).default_name(), name, "{path}");
        }
        assert_eq!(target("url", "github.com").url(), "https://github.com");
        assert_eq!(target("url", "steam://run/1").url(), "steam://run/1");
    }

    #[test]
    fn command_keeps_quotes() {
        let line = r#""C:\Mein Ordner\tool.exe" "a b""#;
        let v = json!({"target": "command", "path": line, "showWindow": true});
        let t = Target::from(&v);
        assert_eq!((t.path.as_str(), t.window), (line, true));
        assert!(!target("command", line).window);
        let v = json!({"target": "program", "logo": r#""C:\Logo.png""#, "showWindow": true});
        let t = Target::from(&v);
        assert_eq!((t.logo.as_str(), t.window), (r"C:\Logo.png", false));
    }

    #[test]
    fn files_and_websites_are_only_opened() {
        for (kind, mode) in [
            ("program", OpenMode::Close),
            ("folder", OpenMode::Close),
            ("file", OpenMode::Open),
            ("url", OpenMode::Open),
            ("command", OpenMode::Open),
        ] {
            let v = json!({"target": kind, "path": "x", "press": "close"});
            let Some(Action::Open(o)) = Action::from("open", &v) else {
                panic!()
            };
            assert_eq!(o.mode, mode, "{kind}");
        }
    }

    #[test]
    fn invalid_values_fall_back() {
        let v = json!({"step": 900, "colorOn": "red\"/>", "key": 5});
        let Some(Action::Volume(vol)) = Action::from("volume", &v) else {
            panic!()
        };
        assert_eq!((vol.step, vol.key), (25, VolumeKey::Up));
        let Some(Action::Microphone(mic)) = Action::from("microphone", &v) else {
            panic!()
        };
        assert_eq!(mic.color_on, "#32d583");
        assert_eq!(Action::from("unbekannt", &v), None);
    }
}
