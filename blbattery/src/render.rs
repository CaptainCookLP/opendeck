//! Button-Bild als SVG (144 x 144), OpenDeck rendert es selbst.

use crate::device::{Device, Kind};
use crate::settings::Settings;
use base64::Engine;

const FOREGROUND: &str = "#f2f4f7";
const MUTED: &str = "#98a2b3";
const NAME_CHARS: usize = 14;

/// Icon im Raster 48 x 48; Strichfarbe kommt von der umgebenden Gruppe.
fn icon(kind: Kind) -> &'static str {
    match kind {
        Kind::Mouse => r#"<rect x="12" y="4" width="24" height="40" rx="12"/><path d="M24 12v8"/>"#,
        Kind::Keyboard => {
            r#"<rect x="2" y="11" width="44" height="26" rx="5"/><path d="M10 19h.01M17 19h.01M24 19h.01M31 19h.01M38 19h.01M10 25h.01M17 25h.01M24 25h.01M31 25h.01M38 25h.01M16 31h16"/>"#
        }
        Kind::Headset => {
            r#"<path d="M7 30v-6a17 17 0 0 1 34 0v6"/><rect x="4" y="26" width="9" height="14" rx="4"/><rect x="35" y="26" width="9" height="14" rx="4"/><path d="M40 40c0 4-5 5-12 5"/>"#
        }
        Kind::Gamepad => {
            r#"<path d="M15 12h18c7 0 10 7 11 16 1 8-6 11-10 5l-3-4H17l-3 4c-4 6-11 3-10-5 1-9 4-16 11-16z"/><path d="M16 17v7M12.5 20.500h7M31 18h.01M35 23h.01"/>"#
        }
        Kind::Speaker => {
            r#"<rect x="11" y="3" width="26" height="42" rx="5"/><circle cx="24" cy="29" r="8"/><path d="M24 12h.01"/>"#
        }
        Kind::Phone => r#"<rect x="13" y="3" width="22" height="42" rx="5"/><path d="M22 38h4"/>"#,
        Kind::Watch => {
            r#"<circle cx="24" cy="24" r="13"/><path d="M24 17v7l4 3M17 12l2-9h10l2 9M17 36l2 9h10l2-9"/>"#
        }
        Kind::Pen => r#"<path d="M7 41l3-11L33 7a5 5 0 0 1 8 8L18 38zM29 11l8 8"/>"#,
        Kind::Other => r#"<path d="M13 15l22 18-11 10V5l11 10-22 18"/>"#,
    }
}

fn escape(s: &str) -> String {
    s.chars()
        .filter(|c| !c.is_control())
        .map(|c| match c {
            '&' => "&amp;".into(),
            '<' => "&lt;".into(),
            '>' => "&gt;".into(),
            '"' => "&quot;".into(),
            c => c.to_string(),
        })
        .collect()
}

fn shorten(s: &str) -> String {
    if s.chars().count() <= NAME_CHARS {
        return s.to_string();
    }
    let cut: String = s.chars().take(NAME_CHARS - 1).collect();
    format!("{}…", cut.trim_end())
}

fn text(y: u32, size: u32, weight: u32, color: &str, s: &str) -> String {
    format!(
        r#"<text x="72" y="{y}" text-anchor="middle" font-family="sans-serif" font-size="{size}" font-weight="{weight}" fill="{color}">{}</text>"#,
        escape(s)
    )
}

fn icon_group(kind: Kind, y: u32, scale: f32, color: &str) -> String {
    let x = 72.0 - 24.0 * scale;
    format!(
        r#"<g transform="translate({x} {y}) scale({scale})" fill="none" stroke="{color}" stroke-width="3.5" stroke-linecap="round" stroke-linejoin="round">{}</g>"#,
        icon(kind)
    )
}

fn document(body: &str) -> String {
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="144" height="144" viewBox="0 0 144 144"><rect width="144" height="144" fill="#14161b"/>{body}</svg>"##
    )
}

/// Geraet mit Akkustand. `position` = (Nummer, Anzahl), nur bei mehreren Geraeten angezeigt.
pub fn device(d: &Device, percent: u8, position: (usize, usize), s: &Settings) -> String {
    let color = s.color_for(percent);
    // Ohne Namen ruecken Icon und Wert in die frei werdende Flaeche.
    let shift = if s.show_name { 0 } else { 12 };
    let mut b = icon_group(d.kind, 8 + shift, 1.0, FOREGROUND);
    b += &text(94 + shift, 36, 700, color, &format!("{percent}%"));
    let y = 103 + shift;
    b += &format!(r##"<rect x="22" y="{y}" width="100" height="9" rx="4.5" fill="#344054"/>"##);
    if percent > 0 {
        // Mindestbreite, damit die runden Enden auch bei wenig Prozent sauber aussehen
        let w = percent.max(9);
        b += &format!(r#"<rect x="22" y="{y}" width="{w}" height="9" rx="4.5" fill="{color}"/>"#);
    }
    if s.show_name {
        b += &text(133, 16, 400, FOREGROUND, &shorten(&d.name));
    }
    let (n, total) = position;
    if total > 1 {
        b += &format!(
            r#"<text x="136" y="21" text-anchor="end" font-family="sans-serif" font-size="14" fill="{MUTED}">{n}/{total}</text>"#
        );
    }
    document(&b)
}

/// Hinweis ohne Geraet ("Kein Geraet", "Suche...").
pub fn message(s: &str) -> String {
    document(&(icon_group(Kind::Other, 28, 1.2, MUTED) + &text(118, 17, 400, MUTED, s)))
}

pub fn data_uri(svg: &str) -> String {
    let b64 = base64::engine::general_purpose::STANDARD.encode(svg);
    format!("data:image/svg+xml;base64,{b64}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn dev(name: &str, kind: Kind) -> Device {
        Device {
            id: "aabbccddeeff".into(),
            name: name.into(),
            kind,
            battery: Some(15),
        }
    }

    #[test]
    fn shows_value_color_icon_and_position() {
        let s = Settings::from(&json!({}));
        let svg = device(&dev("Maus", Kind::Mouse), 15, (2, 3), &s);
        for part in ["15%", "#f04438", icon(Kind::Mouse), "2/3", "Maus"] {
            assert!(svg.contains(part), "{part}");
        }
        let one = device(&dev("Maus", Kind::Mouse), 80, (1, 1), &s);
        assert!(one.contains("#32d583") && !one.contains("1/1"));
    }

    #[test]
    fn name_is_escaped_shortened_and_optional() {
        let s = Settings::from(&json!({}));
        let svg = device(&dev("<b>&\u{1}", Kind::Other), 50, (1, 1), &s);
        assert!(svg.contains("&lt;b&gt;&amp;</text>"));
        assert_eq!(shorten("Logitech MX Master 3S"), "Logitech MX M…");
        let hidden = Settings::from(&json!({"showName": false}));
        assert!(!device(&dev("Maus", Kind::Mouse), 50, (1, 1), &hidden).contains("Maus"));
    }
}
