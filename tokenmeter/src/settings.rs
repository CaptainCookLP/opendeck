//! Einstellungen eines Buttons (aus dem Property Inspector).

use serde_json::Value;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum View {
    FiveHour,
    Week,
    Both,
    Tokens,
    Context,
    Cost,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Target {
    ClaudeApp,
    Terminal,
    VsCode,
    UsagePage,
    Custom { path: String, args: String },
    Nothing,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    pub view: View,
    pub show_reset: bool,
    /// Bis einschliesslich `low` Prozent gilt die erste Farbe, bis `mid` die zweite, darueber die dritte.
    pub low: u8,
    pub mid: u8,
    pub color_low: String,
    pub color_mid: String,
    pub color_high: String,
    pub target: Target,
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

impl Settings {
    pub fn from(v: &Value) -> Self {
        let percent = |key: &str, default: u64| v[key].as_u64().unwrap_or(default);
        let text = |key: &str| v[key].as_str().unwrap_or("").trim().to_string();
        let low = percent("low", 60).clamp(1, 98) as u8;
        let mid = percent("mid", 85).clamp(u64::from(low) + 1, 99) as u8;
        Settings {
            view: match v["view"].as_str() {
                Some("week") => View::Week,
                Some("both") => View::Both,
                Some("tokens") => View::Tokens,
                Some("context") => View::Context,
                Some("cost") => View::Cost,
                _ => View::FiveHour,
            },
            show_reset: v["showReset"].as_bool().unwrap_or(true),
            low,
            mid,
            color_low: color(&v["colorLow"], "#32d583"),
            color_mid: color(&v["colorMid"], "#fdb022"),
            color_high: color(&v["colorHigh"], "#f97066"),
            target: match v["target"].as_str() {
                Some("terminal") => Target::Terminal,
                Some("vscode") => Target::VsCode,
                Some("usage") => Target::UsagePage,
                Some("custom") => Target::Custom {
                    // "Als Pfad kopieren" im Explorer setzt Anfuehrungszeichen
                    path: text("path").trim_matches('"').to_string(),
                    args: text("args"),
                },
                Some("none") => Target::Nothing,
                _ => Target::ClaudeApp,
            },
        }
    }

    pub fn color_for(&self, percent: u8) -> &str {
        if percent <= self.low {
            &self.color_low
        } else if percent <= self.mid {
            &self.color_mid
        } else {
            &self.color_high
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn defaults_and_ranges() {
        let s = Settings::from(&json!({}));
        assert_eq!(
            (s.view, &s.target, s.show_reset),
            (View::FiveHour, &Target::ClaudeApp, true)
        );
        for (p, c) in [
            (0, &s.color_low),
            (60, &s.color_low),
            (61, &s.color_mid),
            (85, &s.color_mid),
            (86, &s.color_high),
        ] {
            assert_eq!(s.color_for(p), c, "{p}");
        }
    }

    #[test]
    fn invalid_values_are_corrected() {
        let s = Settings::from(&json!({"low": 90, "mid": 30, "colorLow": "\"/><script>",
            "view": "quatsch", "target": 5}));
        assert_eq!((s.low, s.mid), (90, 91));
        assert_eq!(s.color_low, "#32d583");
        assert_eq!((s.view, s.target), (View::FiveHour, Target::ClaudeApp));
    }

    #[test]
    fn custom_path_loses_quotes() {
        let s = Settings::from(
            &json!({"target": "custom", "path": " \"C:\\a b\\x.exe\" ", "args": " -n \"1\" "}),
        );
        assert_eq!(
            s.target,
            Target::Custom {
                path: "C:\\a b\\x.exe".into(),
                args: "-n \"1\"".into()
            }
        );
    }
}
