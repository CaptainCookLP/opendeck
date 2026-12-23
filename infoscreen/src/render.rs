//! Inhalt einer Seite als `setFeedback` fuer layouts/info.json.

use crate::ha::{Error, Reading};
use crate::i18n::{Lang, Text};
use crate::settings::{Page, Settings};
use crate::system::Sample;
use base64::Engine;
use chrono::{DateTime, Local};
use serde_json::{json, Value};

const FOREGROUND: &str = "#f2f4f7";
const MUTED: &str = "#667085";
const ACCENT: &str = "#84adff";
const GIB: f64 = (1u64 << 30) as f64;

pub struct Data<'a> {
    pub sample: Sample,
    pub now: DateTime<Local>,
    /// `None` = noch keine Antwort
    pub power: Option<&'a Result<Reading, Error>>,
}

enum Body {
    /// Prozentwert mit Balken und Farbstufe; `None` = wird noch gemessen
    Load {
        percent: Option<f32>,
        detail: String,
    },
    /// Grosser Wert ueber die ganze Breite
    Wide(String),
    Message(Text),
}

fn data_uri(svg: &str) -> String {
    let b64 = base64::engine::general_purpose::STANDARD.encode(svg);
    format!("data:image/svg+xml;base64,{b64}")
}

/// Gemeinsamer Hintergrund aller Plugins; ohne ihn waere das Display schwarz.
fn background() -> String {
    data_uri(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="200" height="100" viewBox="0 0 200 100"><rect width="200" height="100" fill="#14161b"/></svg>"##,
    )
}

/// `inset`: Leerraum links im 24er-Raster, damit schmale Icons buendig am Rand stehen.
fn stroke_icon(paths: &str, inset: f32) -> String {
    data_uri(&format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="{inset} 0 24 24" fill="none" stroke="{ACCENT}" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">{paths}</svg>"#
    ))
}

fn icon(page: Page) -> &'static str {
    match page {
        Page::Cpu => {
            r#"<rect x="5" y="5" width="14" height="14" rx="2"/><rect x="9.500" y="9.500" width="5" height="5"/><path d="M9 2v3M15 2v3M9 19v3M15 19v3M2 9h3M2 15h3M19 9h3M19 15h3"/>"#
        }
        Page::Ram => {
            r#"<path d="M2 7h20v10H2zM6 17v3M10 17v3M14 17v3M18 17v3M7 10.500v3M12 10.500v3M17 10.500v3"/>"#
        }
        Page::Gpu => {
            r#"<path d="M2 4v17M2 7h20v10H2M6 17v3h6v-3"/><circle cx="14.500" cy="12" r="2.500"/>"#
        }
        Page::Clock => r#"<circle cx="12" cy="12" r="9.500"/><path d="M12 6.500V12l3.500 2"/>"#,
        Page::Power => r#"<path d="M8 2v5M16 2v5M5 7h14v4a7 7 0 0 1-14 0zM12 18v4"/>"#,
    }
}

/// Punkte am unteren Rand: welche Seite von wie vielen.
fn dots(index: usize, count: usize) -> String {
    let start = 90.0 - (count as f32 - 1.0) * 6.0;
    let circles: String = (0..count)
        .map(|i| {
            let x = start + i as f32 * 12.0;
            let (r, color) = if i == index {
                (3.5, FOREGROUND)
            } else {
                (2.5, MUTED)
            };
            format!(r#"<circle cx="{x}" cy="4" r="{r}" fill="{color}"/>"#)
        })
        .collect();
    data_uri(&format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="180" height="8" viewBox="0 0 180 8">{circles}</svg>"#
    ))
}

fn power_value(r: &Reading, value: f64, lang: Lang) -> String {
    let decimals = match value.abs() {
        _ if r.unit == "kW" => 2,
        v if v >= 100.0 => 0,
        _ => 1,
    };
    format!("{} {}", lang.number(value, decimals), r.unit)
}

fn content(page: Page, data: &Data, lang: Lang) -> (String, Body) {
    match page {
        Page::Cpu => (
            "CPU".into(),
            Body::Load {
                percent: data.sample.cpu,
                detail: String::new(),
            },
        ),
        Page::Ram => {
            let (percent, detail) = match data.sample.ram {
                Some((used, total)) => {
                    let (used, total) = (used as f64 / GIB, total as f64 / GIB);
                    let detail = format!("{} / {total:.0} GB", lang.number(used, 1));
                    (Some((used / total * 100.0) as f32), detail)
                }
                None => (None, String::new()),
            };
            ("RAM".into(), Body::Load { percent, detail })
        }
        Page::Gpu => (
            "GPU".into(),
            match data.sample.gpu {
                Some(None) => Body::Message(Text::NotReadable),
                gpu => Body::Load {
                    percent: gpu.flatten(),
                    detail: String::new(),
                },
            },
        ),
        Page::Clock => (
            data.now.format(lang.date_format()).to_string(),
            Body::Wide(data.now.format("%H:%M").to_string()),
        ),
        Page::Power => match data.power {
            None => (lang.t(Text::Power).into(), Body::Wide("…".into())),
            Some(Ok(r)) => (
                r.name.clone(),
                match r.value {
                    Some(v) => Body::Wide(power_value(r, v, lang)),
                    None => Body::Message(Text::Unavailable),
                },
            ),
            Some(Err(e)) => (
                "Home Assistant".into(),
                Body::Message(match e {
                    Error::NotConfigured => Text::NotConfigured,
                    Error::Unreachable => Text::Unreachable,
                    Error::Unauthorized => Text::Unauthorized,
                    Error::NotFound => Text::NotFound,
                }),
            ),
        },
    }
}

/// Seite `index` aus `s.pages`; ohne aktive Seite ein Hinweis.
pub fn feedback(s: &Settings, index: usize, data: &Data, lang: Lang) -> Value {
    let page = s.pages.get(index).copied();
    let (label, body) = match page {
        Some(p) => content(p, data, lang),
        None => ("InfoScreen".into(), Body::Message(Text::NoPages)),
    };
    let page = page.unwrap_or(Page::Cpu);
    let inset = if page == Page::Power { 3.5 } else { 0.0 };
    let hidden = || json!({"enabled": false});
    // Immer alle Felder senden: Das Layout merkt sich sonst den Stand der vorigen Seite.
    let mut f = json!({
        "background": background(),
        "icon": stroke_icon(icon(page), inset),
        "label": label,
        "auto": hidden(), "value": hidden(), "detail": hidden(), "wide": hidden(),
        "message": hidden(), "bar": hidden(), "dots": hidden(),
    });
    if s.pages.len() > 1 {
        f["dots"] = json!({"enabled": true, "value": dots(index, s.pages.len())});
        if s.auto {
            let arrows = r#"<path d="M4 11a8 8 0 0 1 14-5l2 2M20 3v5h-5M20 13a8 8 0 0 1-14 5l-2-2M4 21v-5h5"/>"#;
            f["auto"] = json!({"enabled": true, "value": stroke_icon(arrows, 0.0)});
        }
    }
    match body {
        Body::Load { percent, detail } => {
            let percent = percent.map(|p| p.round() as u8);
            let color = percent.map_or(FOREGROUND, |p| s.color_for(p));
            let text = percent.map_or("…".into(), |p| format!("{p}%"));
            f["value"] = json!({"enabled": true, "value": text, "color": color});
            f["detail"] = json!({"enabled": !detail.is_empty(), "value": detail});
            f["bar"] = json!({"enabled": true, "value": percent.unwrap_or(0), "bar_fill_c": color});
        }
        Body::Wide(text) => {
            f["wide"] = json!({"enabled": true, "value": text, "color": FOREGROUND});
        }
        Body::Message(text) => {
            f["message"] = json!({"enabled": true, "value": lang.t(text)});
        }
    }
    f
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    fn data(power: Option<&Result<Reading, Error>>) -> Data<'_> {
        Data {
            sample: Sample {
                cpu: Some(12.4),
                ram: Some((30 << 30, 32 << 30)),
                gpu: Some(None),
            },
            now: Local.with_ymd_and_hms(2026, 12, 23, 8, 5, 0).unwrap(),
            power,
        }
    }

    #[test]
    fn pages_show_values_and_colors() {
        let reading = Ok(Reading {
            name: "PC".into(),
            value: Some(87.26),
            unit: "W".into(),
        });
        let d = data(Some(&reading));
        let s = Settings::from(&json!({"entity": "sensor.pc"}));
        let page = |i| feedback(&s, i, &d, Lang::De);

        let cpu = page(0);
        assert_eq!(cpu["value"]["value"], "12%");
        assert_eq!(cpu["bar"]["bar_fill_c"], "#32d583");
        assert_eq!(cpu["wide"]["enabled"], false);
        let ram = page(1);
        assert_eq!(ram["value"]["value"], "94%");
        assert_eq!(ram["value"]["color"], "#f97066");
        assert_eq!(ram["detail"]["value"], "30,0 / 32 GB");
        assert_eq!(page(2)["message"]["value"], "Nicht lesbar");
        let clock = page(3);
        assert_eq!(clock["label"], "23.12.2026");
        assert_eq!(clock["wide"]["value"], "08:05");
        assert_eq!(clock["bar"]["enabled"], false);
        let power = page(4);
        assert_eq!(power["label"], "PC");
        assert_eq!(power["wide"]["value"], "87,3 W");
    }

    #[test]
    fn problems_are_named() {
        let s = Settings::from(&json!({"entity": "sensor.pc"}));
        for (error, text) in [
            (Error::Unauthorized, "Token rejected"),
            (Error::NotFound, "Sensor missing"),
        ] {
            let r = Err(error);
            let f = feedback(&s, 4, &data(Some(&r)), Lang::En);
            assert_eq!(f["message"]["value"], text);
        }
        let none = Settings::from(
            &json!({"pages": {"cpu": false, "ram": false, "gpu": false, "clock": false}}),
        );
        let f = feedback(&none, 0, &data(None), Lang::En);
        assert_eq!(f["message"]["value"], "No page enabled");
        assert_eq!(f["dots"]["enabled"], false);
    }
}
