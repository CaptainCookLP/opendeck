//! Tastenbilder als SVG (144 x 144, OpenDeck rendert sie selbst) und die Anzeige auf dem
//! Drehregler als `setFeedback` fuer layouts/dial.json.

use crate::discord::{Person, Status, Voice};
use crate::i18n::{Lang, Text};
use crate::settings::Place;
use base64::Engine;
use serde_json::{json, Value};

const BACKGROUND: &str = "#14161b";
const FOREGROUND: &str = "#f2f4f7";
const LABEL: &str = "#c3cad6";
const MUTED: &str = "#98a2b3";
const DISABLED: &str = "#667085";
const ACCENT: &str = "#84adff";
const OK: &str = "#32d583";
const BAD: &str = "#f97066";
const BADGE: &str = "#262a33";
/// Linker und rechter Rand; Inhalt ist 120 breit.
const MARGIN: f32 = 12.0;

/// Liniensymbol im Raster 24 x 24: Leerraum links und Pfade.
struct Icon(f32, &'static str);

const MIC: Icon = Icon(
    4.0,
    r#"<rect x="8.5" y="2" width="7" height="12" rx="3.5"/><path d="M5 11a7 7 0 0 0 14 0M12 18v4M8.5 22h7"/>"#,
);
const MIC_OFF: Icon = Icon(
    2.0,
    r#"<rect x="8.5" y="2" width="7" height="12" rx="3.5"/><path d="M5 11a7 7 0 0 0 14 0M12 18v4M8.5 22h7M3 3l18 18"/>"#,
);
const SPEAKER: Icon = Icon(
    1.5,
    r#"<path d="M3.5 9.5H7l5-4v13l-5-4H3.5z"/><path d="M15.5 9.5a3.6 3.6 0 0 1 0 5M18.3 6.8a7.4 7.4 0 0 1 0 10.4"/>"#,
);
const SPEAKER_OFF: Icon = Icon(
    1.5,
    r#"<path d="M3.5 9.5H7l5-4v13l-5-4H3.5zM16 9.5l5 5M21 9.5l-5 5"/>"#,
);
const USER: Icon = Icon(
    2.5,
    r#"<circle cx="12" cy="7.5" r="4.5"/><path d="M3.5 21.5c0-4.5 3.5-7 8.5-7s8.5 2.5 8.5 7"/>"#,
);
const PLUG: Icon = Icon(
    4.0,
    r#"<path d="M8 2v5M16 2v5M5 7h14v4a7 7 0 0 1-14 0zM12 18v4"/>"#,
);

fn escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars().filter(|c| !c.is_control()) {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            c => out.push(c),
        }
    }
    out
}

/// Geschaetzte Breite bei Schriftgroesse 1. Die echte Schrift kennt nur OpenDeck, daher eher breit.
fn width(s: &str) -> f32 {
    s.chars()
        .map(|c| match c {
            'i' | 'j' | 'l' | 'I' | '.' | ',' | ':' | ';' | '\'' | '|' | '!' | ' ' => 0.32,
            'f' | 'r' | 't' | '(' | ')' | '-' | '/' => 0.42,
            'm' | 'w' | 'M' | 'W' | '%' | '@' | '…' => 0.95,
            // Hangul, Kana und CJK
            c if c as u32 >= 0x1100 => 1.0,
            c if c.is_uppercase() => 0.72,
            _ => 0.6,
        })
        .sum()
}

/// Verkleinert Text bis `min` und kuerzt ihn danach mit "…".
fn fit(s: &str, max_width: f32, size: f32, min: f32) -> (String, f32) {
    let s = s.trim();
    let needed = width(s);
    if needed * size <= max_width {
        return (s.to_string(), size);
    }
    let smaller = (max_width / needed).max(min);
    if needed * smaller <= max_width + 0.01 {
        return (s.to_string(), smaller);
    }
    let mut cut: Vec<char> = s.chars().collect();
    while !cut.is_empty() {
        cut.pop();
        let short: String = cut.iter().collect::<String>().trim_end().to_string() + "…";
        if width(&short) * min <= max_width {
            return (short, min);
        }
    }
    (String::new(), min)
}

struct Line {
    x: f32,
    y: f32,
    size: f32,
    min: f32,
    weight: u32,
}

fn text(l: Line, color: &str, s: &str) -> String {
    let (s, size) = fit(s, 144.0 - MARGIN - l.x, l.size, l.min);
    format!(
        r#"<text x="{}" y="{}" font-family="sans-serif" font-size="{size:.1}" font-weight="{}" fill="{color}">{}</text>"#,
        l.x,
        l.y,
        l.weight,
        escape(&s)
    )
}

fn icon(i: &Icon, (x, y): (f32, f32), size: f32, color: &str) -> String {
    let scale = size / 24.0;
    format!(
        r#"<g transform="translate({x:.2} {y}) scale({scale:.4})" fill="none" stroke="{color}" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">{}</g>"#,
        i.1
    )
}

/// Symbol oben links, buendig mit dem Text.
fn corner(i: &Icon, color: &str) -> String {
    icon(i, (MARGIN - i.0 * 34.0 / 24.0, 12.0), 34.0, color)
}

fn document(body: &str) -> String {
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="144" height="144" viewBox="0 0 144 144"><rect width="144" height="144" fill="{BACKGROUND}"/>{body}</svg>"##
    )
}

pub fn data_uri(svg: &str) -> String {
    let b64 = base64::engine::general_purpose::STANDARD.encode(svg);
    format!("data:image/svg+xml;base64,{b64}")
}

/// Hinweis statt eines Werts.
fn message(i: &Icon, s: &str) -> String {
    let line = Line {
        x: MARGIN,
        y: 86.0,
        size: 18.0,
        min: 13.0,
        weight: 600,
    };
    document(&(corner(i, MUTED) + &text(line, LABEL, s)))
}

/// Hinweis, solange das Plugin nicht mit Discord verbunden ist.
fn unavailable(status: &Status) -> Option<Text> {
    Some(match status {
        Status::Ready(_) => return None,
        Status::Setup => Text::Setup,
        Status::Offline => Text::Offline,
        Status::Connecting => Text::Connecting,
        Status::Consent | Status::Login | Status::Failed(..) => Text::Login,
    })
}

pub fn microphone(voice: &Voice, lang: Lang) -> String {
    if let Some(k) = unavailable(&voice.status) {
        return message(&PLUG, lang.t(k));
    }
    let (i, color, value) = match voice.muted {
        None => return message(&MIC, lang.t(Text::Connecting)),
        Some(true) => (&MIC_OFF, BAD, Text::Muted),
        Some(false) => (&MIC, OK, Text::On),
    };
    let big = Line {
        x: MARGIN,
        y: 86.0,
        size: 38.0,
        min: 20.0,
        weight: 700,
    };
    let small = Line {
        x: MARGIN,
        y: 110.0,
        size: 15.0,
        min: 13.0,
        weight: 500,
    };
    let b = corner(i, color) + &text(big, color, lang.t(value));
    document(&(b + &text(small, LABEL, lang.t(Text::Microphone))))
}

fn badge(i: &Icon, color: &str) -> String {
    format!(r#"<circle cx="112" cy="30" r="19" fill="{BADGE}"/>"#)
        + &icon(i, (101.0, 19.0), 22.0, color)
}

/// Taste eines Platzes; `person` = `None`, wenn dort niemand sitzt.
pub fn person(
    place: &Place,
    voice: &Voice,
    person: Option<&Person>,
    avatar: Option<&str>,
    selected: bool,
    lang: Lang,
) -> String {
    if let Some(k) = unavailable(&voice.status) {
        return message(&PLUG, lang.t(k));
    }
    let name = |y: f32| Line {
        x: MARGIN,
        y,
        size: 21.0,
        min: 16.0,
        weight: 700,
    };
    let Some(p) = person else {
        let b = String::from(
            r##"<circle cx="48" cy="48" r="32" fill="none" stroke="#475467" stroke-width="3" stroke-dasharray="6 7"/>"##,
        ) + &icon(&USER, (34.0, 33.0), 28.0, DISABLED);
        return document(&(b + &text(name(109.0), MUTED, lang.t(Text::Free))));
    };
    // Ohne Text darunter fuellt das Bild die Taste
    let lines = usize::from(place.show_name) + usize::from(place.show_volume);
    let (x, y, size) = [(22.0, 22.0, 100.0), (14.0, 14.0, 80.0), (14.0, 14.0, 68.0)][lines];
    let half = size / 2.0;
    let (cx, cy) = (x + half, y + half);
    let opacity = if p.muted { 0.38 } else { 1.0 };
    let mut b = match avatar {
        Some(uri) => format!(
            r#"<image href="{uri}" x="{x}" y="{y}" width="{size}" height="{size}" opacity="{opacity}"/>"#
        ),
        None => {
            let inner = size * 0.5;
            format!(r##"<circle cx="{cx}" cy="{cy}" r="{half}" fill="#344054"/>"##)
                + &icon(&USER, (cx - inner / 2.0, cy - inner / 2.0), inner, MUTED)
        }
    };
    if p.speaking && place.show_speaking {
        b += &format!(
            r#"<circle cx="{cx}" cy="{cy}" r="{}" fill="none" stroke="{OK}" stroke-width="4.5"/>"#,
            half + 4.5
        );
    }
    if place.show_name {
        let color = if p.muted { MUTED } else { FOREGROUND };
        b += &text(name(if lines == 2 { 109.0 } else { 122.0 }), color, &p.name);
    }
    if place.show_volume {
        let (value, color) = if p.muted {
            (lang.t(Text::Muted).to_string(), BAD)
        } else {
            (format!("{}%", p.volume), LABEL)
        };
        let line = Line {
            x: MARGIN,
            y: if lines == 2 { 130.0 } else { 122.0 },
            size: if lines == 2 { 16.0 } else { 21.0 },
            min: 13.0,
            weight: if lines == 2 { 500 } else { 700 },
        };
        b += &text(line, color, &value);
    }
    if p.muted {
        b += &badge(&SPEAKER_OFF, BAD);
    } else if p.silent {
        b += &badge(&MIC_OFF, LABEL);
    }
    if selected {
        b += &format!(
            r#"<rect x="3" y="3" width="138" height="138" rx="9" fill="none" stroke="{ACCENT}" stroke-width="6"/>"#
        );
    }
    document(&b)
}

fn image(width: u32, height: u32, body: &str) -> Value {
    json!(data_uri(&format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" viewBox="0 0 {width} {height}">{body}</svg>"#
    )))
}

fn small_icon(i: &Icon, color: &str) -> Value {
    image(24, 24, &icon(i, (0.0, 0.0), 24.0, color))
}

/// Anzeige auf dem Drehregler fuer die ausgewaehlte Person.
pub fn dial(voice: &Voice, person: Option<&Person>, avatar: Option<&str>, lang: Lang) -> Value {
    let hidden = || json!({"enabled": false});
    let shown = |v: Value| json!({"enabled": true, "value": v});
    // Immer alle Felder: Das Layout merkt sich sonst den vorigen Stand.
    let mut f = json!({
        "background": image(200, 100, &format!(r#"<rect width="200" height="100" fill="{BACKGROUND}"/>"#)),
        "label": "VoiceDial", "icon": small_icon(&USER, MUTED),
        "ring": hidden(), "state": hidden(), "value": hidden(),
        "message": hidden(), "bar": hidden(), "tick": hidden(),
    });
    let hint = match (unavailable(&voice.status), person) {
        (Some(k), _) => {
            f["icon"] = small_icon(&PLUG, MUTED);
            k
        }
        (None, None) if voice.in_channel => {
            f["icon"] = small_icon(&USER, ACCENT);
            Text::Choose
        }
        (None, None) => Text::NoChannel,
        (None, Some(p)) => {
            let (i, icon_color, value, color, fill) = if p.muted {
                let value = lang.t(Text::Muted).to_string();
                (&SPEAKER_OFF, BAD, value, BAD, DISABLED)
            } else {
                (
                    &SPEAKER,
                    ACCENT,
                    format!("{}%", p.volume),
                    FOREGROUND,
                    ACCENT,
                )
            };
            f["label"] = json!(p.name);
            if let Some(uri) = avatar {
                f["icon"] = json!(uri);
            }
            // Liegt ueber dem Bild: abdunkeln, wenn stumm, sonst Ring beim Sprechen
            if p.muted {
                let shade = format!(
                    r#"<circle cx="18" cy="18" r="14.5" fill="{BACKGROUND}" opacity="0.62"/>"#
                );
                f["ring"] = shown(image(36, 36, &shade));
            } else if p.speaking {
                let ring = format!(
                    r#"<circle cx="18" cy="18" r="15.8" fill="none" stroke="{OK}" stroke-width="2"/>"#
                );
                f["ring"] = shown(image(36, 36, &ring));
            }
            f["state"] = shown(small_icon(i, icon_color));
            f["value"] = json!({"enabled": true, "value": value, "color": color});
            // Der Balken kennt nur 0 bis 100, der Strich in der Mitte steht fuer 100 %
            f["bar"] = json!({"enabled": true, "value": p.volume / 2, "bar_fill_c": fill});
            let tick = format!(r#"<rect x="1" width="2" height="16" rx="1" fill="{FOREGROUND}"/>"#);
            f["tick"] = shown(image(4, 16, &tick));
            return f;
        }
    };
    f["message"] = shown(json!(lang.t(hint)));
    f
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::Action;

    fn voice() -> Voice {
        let mut v = Voice::new(Status::Ready("Ich".into()));
        v.in_channel = true;
        v.people.push(Person {
            id: "1".into(),
            name: "Mia <3".into(),
            avatar: None,
            volume: 120,
            muted: false,
            silent: false,
            speaking: true,
        });
        v
    }

    fn place(v: Value) -> Place {
        match Action::from("person", &v) {
            Some(Action::Person(p)) => p,
            _ => panic!(),
        }
    }

    #[test]
    fn person_states() {
        let mut v = voice();
        let all = place(json!({}));
        let draw = |v: &Voice, place: &Place, selected| {
            person(
                place,
                v,
                v.people.first(),
                Some("data:x"),
                selected,
                Lang::De,
            )
        };
        let svg = draw(&v, &all, false);
        assert!(svg.contains("Mia &lt;3") && svg.contains("120%") && svg.contains("data:x"));
        assert!(svg.contains(OK) && !svg.contains(ACCENT));
        assert!(draw(&v, &all, true).contains(ACCENT));
        let bare = place(json!({"showName": false, "showVolume": false, "showSpeaking": false}));
        let svg = draw(&v, &bare, false);
        assert!(!svg.contains("<text") && !svg.contains(OK));
        v.people[0].muted = true;
        assert!(draw(&v, &all, false).contains("Stumm"));
        v.people.clear();
        assert!(draw(&v, &all, false).contains("Frei"));
        v.status = Status::Offline;
        assert!(draw(&v, &all, false).contains("Getrennt"));
    }

    #[test]
    fn microphone_states() {
        let mut v = voice();
        v.muted = Some(false);
        assert!(microphone(&v, Lang::De).contains(">An<"));
        v.muted = Some(true);
        assert!(microphone(&v, Lang::De).contains(">Stumm<"));
        v.status = Status::Setup;
        assert!(microphone(&v, Lang::De).contains("Einrichten"));
    }

    #[test]
    fn dial_states() {
        let mut v = voice();
        let f = dial(&v, v.people.first(), None, Lang::De);
        assert_eq!(
            (&f["value"]["value"], &f["bar"]["value"]),
            (&json!("120%"), &json!(60))
        );
        assert_eq!(f["ring"]["enabled"], true);
        let f = dial(&v, None, None, Lang::De);
        assert_eq!(f["message"]["value"], "Person wählen");
        assert_eq!(f["bar"]["enabled"], false);
        v.in_channel = false;
        let f = dial(&v, None, None, Lang::De);
        assert_eq!(f["message"]["value"], "Kein Sprachchat");
    }

    #[test]
    fn long_names_get_cut() {
        let (s, size) = fit("Ein wirklich sehr langer Name", 120.0, 21.0, 16.0);
        assert!(s.ends_with('…') && size == 16.0);
        assert!(width(&s) * size <= 120.0);
    }
}
