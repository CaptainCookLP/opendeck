//! Einstellungen: pro Drehregler (`Settings`) und gemeinsam fuer das Plugin (Home Assistant, siehe `ha::Config`).

use serde_json::Value;
use std::time::Duration;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Cpu,
    Ram,
    Gpu,
    Clock,
    Power,
}

impl Page {
    /// Reihenfolge beim Drehen, mit dem Namen des Schalters in den Einstellungen.
    const ALL: [(Page, &'static str); 5] = [
        (Page::Cpu, "cpu"),
        (Page::Ram, "ram"),
        (Page::Gpu, "gpu"),
        (Page::Clock, "clock"),
        (Page::Power, "power"),
    ];
}

#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    pub pages: Vec<Page>,
    /// Seiten wechseln von selbst (per Druck an/aus).
    pub auto: bool,
    pub interval: Duration,
    /// Bis einschliesslich `mid` Prozent gilt die erste Farbe, bis `high` die zweite, darueber die dritte.
    pub mid: u8,
    pub high: u8,
    pub color_low: String,
    pub color_mid: String,
    pub color_high: String,
    /// Leistungssensor in Home Assistant, z. B. `sensor.steckdose_power`.
    pub entity: Option<String>,
}

fn color(v: &Value, default: &str) -> String {
    v.as_str()
        .filter(|s| {
            s.len() == 7 && s.starts_with('#') && s[1..].bytes().all(|b| b.is_ascii_hexdigit())
        })
        .unwrap_or(default)
        .to_string()
}

/// Die ID landet in der URL, deshalb nur die in Home Assistant erlaubten Zeichen.
fn entity(v: &Value) -> Option<String> {
    let s = v.as_str()?.trim();
    let valid = s.contains('.')
        && s.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_' || b == b'.');
    valid.then(|| s.to_string())
}

impl Settings {
    pub fn from(v: &Value) -> Self {
        let percent = |key: &str, default: u64| v[key].as_u64().unwrap_or(default);
        let mid = percent("mid", 60).clamp(1, 98) as u8;
        let high = percent("high", 85).clamp(u64::from(mid) + 1, 99) as u8;
        let entity = entity(&v["entity"]);
        Settings {
            // Ohne eingerichteten Sensor gibt es die Strom-Seite nicht.
            pages: Page::ALL
                .into_iter()
                .filter(|(_, key)| v["pages"][key].as_bool().unwrap_or(true))
                .map(|(page, _)| page)
                .filter(|p| *p != Page::Power || entity.is_some())
                .collect(),
            auto: v["auto"].as_bool().unwrap_or(false),
            interval: Duration::from_secs(v["interval"].as_u64().unwrap_or(5).clamp(1, 3600)),
            mid,
            high,
            color_low: color(&v["colorLow"], "#32d583"),
            color_mid: color(&v["colorMid"], "#fdb022"),
            color_high: color(&v["colorHigh"], "#f97066"),
            entity,
        }
    }

    pub fn color_for(&self, percent: u8) -> &str {
        if percent <= self.mid {
            &self.color_low
        } else if percent <= self.high {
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
    fn power_page_needs_an_entity() {
        let s = Settings::from(&json!({}));
        assert_eq!(s.pages, [Page::Cpu, Page::Ram, Page::Gpu, Page::Clock]);
        let s = Settings::from(&json!({"entity": "sensor.pc_power", "pages": {"gpu": false}}));
        assert_eq!(s.pages, [Page::Cpu, Page::Ram, Page::Clock, Page::Power]);
        let s = Settings::from(&json!({"entity": "sensor.x/../../config"}));
        assert_eq!(s.entity, None);
    }

    #[test]
    fn ranges_and_invalid_values() {
        let s = Settings::from(&json!({}));
        assert_eq!(s.color_for(60), s.color_low);
        assert_eq!(s.color_for(61), s.color_mid);
        assert_eq!(s.color_for(85), s.color_mid);
        assert_eq!(s.color_for(86), s.color_high);
        let s =
            Settings::from(&json!({"mid": 90, "high": 20, "interval": 0, "colorLow": "\"/><b>"}));
        assert_eq!((s.mid, s.high), (90, 91));
        assert_eq!(s.interval, Duration::from_secs(1));
        assert_eq!(s.color_low, "#32d583");
    }
}
