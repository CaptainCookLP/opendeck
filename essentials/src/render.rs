//! Tastenbilder als SVG (144 x 144, OpenDeck rendert sie selbst) und die Anzeige auf dem
//! Drehregler als `setFeedback` fuer layouts/volume.json.

use crate::i18n::{Lang, Text};
use crate::platform::{OpenInfo, Session, ShotError, ShotOk, VolumeState};
use crate::settings::{Area, Kind, Media, MediaKey, Microphone, Open, VolumeKey};
use base64::Engine;
use serde_json::{json, Value};

const BACKGROUND: &str = "#14161b";
const FOREGROUND: &str = "#f2f4f7";
const LABEL: &str = "#c3cad6";
const MUTED: &str = "#98a2b3";
const DISABLED: &str = "#667085";
const ACCENT: &str = "#84adff";
const TRACK: &str = "#344054";
const OK: &str = "#32d583";
const WARN: &str = "#fdb022";
const BAD: &str = "#f97066";
/// Linker und rechter Rand; Inhalt ist 120 breit.
const MARGIN: f32 = 12.0;
const WIDTH: f32 = 120.0;

/// Liniensymbol im Raster 24 x 24: Leerraum links und Pfade.
struct Icon(f32, &'static str);

const MEDIA: Icon = Icon(
    1.5,
    r#"<circle cx="12" cy="12" r="9.5"/><path d="M10 8.2v7.6l6-3.8z"/>"#,
);
const NEXT: Icon = Icon(3.5, r#"<path d="M4.5 4.5v15L16 12zM19.5 4.5v15"/>"#);
const PREVIOUS: Icon = Icon(3.5, r#"<path d="M19.5 4.5v15L8 12zM4.5 4.5v15"/>"#);
const STOP: Icon = Icon(
    3.5,
    r#"<rect x="4.5" y="4.5" width="15" height="15" rx="2.5"/>"#,
);
const SPEAKER: Icon = Icon(
    1.5,
    r#"<path d="M3.5 9.5H7l5-4v13l-5-4H3.5z"/><path d="M15.5 9.5a3.6 3.6 0 0 1 0 5M18.3 6.8a7.4 7.4 0 0 1 0 10.4"/>"#,
);
const SPEAKER_OFF: Icon = Icon(
    1.5,
    r#"<path d="M3.5 9.5H7l5-4v13l-5-4H3.5zM16 9.5l5 5M21 9.5l-5 5"/>"#,
);
const SPEAKER_UP: Icon = Icon(
    1.5,
    r#"<path d="M2.5 9.5H6l5-4v13l-5-4H2.5zM15 12h7M18.5 8.5v7"/>"#,
);
const SPEAKER_DOWN: Icon = Icon(1.5, r#"<path d="M2.5 9.5H6l5-4v13l-5-4H2.5zM15 12h7"/>"#);
const OPEN: Icon = Icon(
    2.0,
    r#"<path d="M10 4H5.5A2.5 2.5 0 0 0 3 6.5v12A2.5 2.5 0 0 0 5.5 21h12a2.5 2.5 0 0 0 2.5-2.5V14M14 3h7v7M21 3l-9.500 9.500"/>"#,
);
const APP: Icon = Icon(
    1.5,
    r#"<rect x="2.5" y="4" width="19" height="16" rx="2.5"/><path d="M2.5 9h19M6 6.500h.01M9 6.500h.01"/>"#,
);
const FOLDER: Icon = Icon(
    1.5,
    r#"<path d="M2.5 18V6a2 2 0 0 1 2-2H9l2.500 3h8a2 2 0 0 1 2 2v9a2 2 0 0 1-2 2h-15a2 2 0 0 1-2-2z"/>"#,
);
const FILE: Icon = Icon(
    3.5,
    r#"<path d="M14 2.500H6.500a2 2 0 0 0-2 2v15a2 2 0 0 0 2 2h11a2 2 0 0 0 2-2V8zM14 2.500V8h5.500M8.500 13h7M8.500 17h5"/>"#,
);
const GLOBE: Icon = Icon(
    1.5,
    r#"<circle cx="12" cy="12" r="9.5"/><path d="M2.500 12h19M12 2.500c3.200 3 4 6 4 9.500s-.8 6.500-4 9.500c-3.200-3-4-6-4-9.500s.8-6.500 4-9.500z"/>"#,
);
const TERMINAL: Icon = Icon(
    1.5,
    r#"<rect x="2.5" y="4" width="19" height="16" rx="2.5"/><path d="M6.500 9l3 3-3 3M12.500 15h5"/>"#,
);
const MIC: Icon = Icon(
    4.0,
    r#"<rect x="8.5" y="2" width="7" height="12" rx="3.5"/><path d="M5 11a7 7 0 0 0 14 0M12 18v4M8.500 22h7"/>"#,
);
const MIC_OFF: Icon = Icon(
    2.0,
    r#"<rect x="8.5" y="2" width="7" height="12" rx="3.5"/><path d="M5 11a7 7 0 0 0 14 0M12 18v4M8.500 22h7M3 3l18 18"/>"#,
);
const FULL: Icon = Icon(
    1.0,
    r#"<rect x="2" y="3.5" width="20" height="13" rx="2.5"/><path d="M8 20.500h8M12 16.500v4"/>"#,
);
const WINDOW: Icon = Icon(
    1.5,
    r#"<rect x="2.5" y="4" width="19" height="16" rx="2.5"/><path d="M2.500 9h19"/>"#,
);
const REGION: Icon = Icon(
    2.0,
    r#"<path d="M3 8V5a2 2 0 0 1 2-2h3M16 3h3a2 2 0 0 1 2 2v3M21 16v3a2 2 0 0 1-2 2h-3M8 21H5a2 2 0 0 1-2-2v-3M12 8.500v7M8.500 12h7"/>"#,
);
const CHECK: Icon = Icon(
    1.5,
    r#"<circle cx="12" cy="12" r="9.5"/><path d="M7.500 12.500l3 3 6-6.500"/>"#,
);
const ALERT: Icon = Icon(
    1.0,
    r#"<path d="M12 3L1.800 20.500h20.400zM12 9.500v5M12 17.500h.01"/>"#,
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

fn icon(i: &Icon, y: f32, size: f32, color: &str) -> String {
    let scale = size / 24.0;
    let x = MARGIN - i.0 * scale;
    format!(
        r#"<g transform="translate({x:.2} {y}) scale({scale:.4})" fill="none" stroke="{color}" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">{}</g>"#,
        i.1
    )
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

/// Grosses Symbol, darunter Name und optional eine zweite Zeile mit Statuspunkt.
fn face(symbol: &str, label: (&str, &str), sub: Option<(&str, Option<&str>)>) -> String {
    let y = if sub.is_some() { 103.0 } else { 114.0 };
    let line = Line {
        x: MARGIN,
        y,
        size: 21.0,
        min: 16.0,
        weight: 700,
    };
    let mut b = symbol.to_string();
    if !label.0.is_empty() {
        b += &text(line, label.1, label.0);
    }
    if let Some((s, dot)) = sub {
        let mut x = MARGIN;
        if let Some(color) = dot {
            b += &format!(r#"<circle cx="17" cy="121" r="5" fill="{color}"/>"#);
            x = 28.0;
        }
        let line = Line {
            x,
            y: 126.0,
            size: 15.0,
            min: 13.0,
            weight: 500,
        };
        b += &text(line, LABEL, s);
    }
    document(&b)
}

fn big(i: &Icon, color: &str) -> String {
    icon(i, 16.0, 52.0, color)
}

/// Grosser Wert mit kleinem Symbol, optional mit Balken.
fn value(
    i: &Icon,
    icon_color: &str,
    v: (&str, &str),
    bar: Option<(u32, &str)>,
    name: &str,
) -> String {
    let line = Line {
        x: MARGIN,
        y: 86.0,
        size: 38.0,
        min: 20.0,
        weight: 700,
    };
    let mut b = icon(i, 12.0, 34.0, icon_color) + &text(line, v.1, v.0);
    if let Some((percent, color)) = bar {
        b += &format!(
            r#"<rect x="{MARGIN}" y="97" width="{WIDTH}" height="9" rx="4.5" fill="{TRACK}"/>"#
        );
        if percent > 0 {
            // Mindestbreite, damit die runden Enden auch bei wenig Prozent sauber aussehen
            let w = (percent.min(100) as f32 * WIDTH / 100.0).max(9.0);
            b += &format!(
                r#"<rect x="{MARGIN}" y="97" width="{w:.1}" height="9" rx="4.5" fill="{color}"/>"#
            );
        }
    }
    let line = Line {
        x: MARGIN,
        y: if bar.is_some() { 126.0 } else { 110.0 },
        size: 15.0,
        min: 13.0,
        weight: 500,
    };
    document(&(b + &text(line, LABEL, name)))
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
    document(&(icon(i, 12.0, 34.0, MUTED) + &text(line, LABEL, s)))
}

pub fn media(m: &Media, session: Option<&Session>, lang: Lang) -> String {
    let control = |i: &Icon, k: Text, enabled: bool| {
        let (color, label) = if enabled {
            (ACCENT, FOREGROUND)
        } else {
            (DISABLED, MUTED)
        };
        face(&big(i, color), (lang.t(k), label), None)
    };
    match m.key {
        MediaKey::Previous => {
            return control(
                &PREVIOUS,
                Text::Previous,
                session.is_some_and(|s| s.can_previous),
            )
        }
        MediaKey::Next => return control(&NEXT, Text::Next, session.is_some_and(|s| s.can_next)),
        MediaKey::Stop => return control(&STOP, Text::Stop, session.is_some_and(|s| s.can_stop)),
        MediaKey::PlayPause => {}
    }
    let Some(s) = session else {
        return message(&MEDIA, lang.t(Text::NoMedia));
    };
    let title = Some(s.title.as_str()).filter(|t| m.show_title && !t.is_empty());
    let artist = Some(s.artist.as_str()).filter(|t| m.show_artist && !t.is_empty());
    match &s.cover {
        Some(cover) if m.show_cover => with_cover(cover, title, artist, s.playing),
        _ => {
            let fallback = lang.t(Text::PlayPause);
            let color = if s.playing { ACCENT } else { MUTED };
            let sub = if s.playing {
                artist
            } else {
                Some(lang.t(Text::Paused))
            };
            face(
                &big(&MEDIA, color),
                (title.unwrap_or(fallback), FOREGROUND),
                sub.map(|a| (a, None)),
            )
        }
    }
}

fn with_cover(cover: &str, title: Option<&str>, artist: Option<&str>, playing: bool) -> String {
    let mut b = format!(r#"<image href="{cover}" width="144" height="144"/>"#);
    let lines = [title, artist].into_iter().flatten().count();
    let strip = [0.0, 30.0, 52.0][lines];
    if !playing {
        b += &format!(r#"<rect width="144" height="144" fill="{BACKGROUND}" opacity="0.6"/>"#);
        let cy = (144.0 - strip) / 2.0;
        b += &format!(
            r##"<path d="M57 {:.0}v48l38-24z" fill="#fff" stroke="#fff" stroke-width="5" stroke-linejoin="round"/>"##,
            cy - 24.0
        );
    }
    if lines > 0 {
        let top = 144.0 - strip;
        b += &format!(
            r#"<rect y="{top}" width="144" height="{strip}" fill="{BACKGROUND}" opacity="0.9"/>"#
        );
        let mut y = top + 21.0;
        for (s, size, weight, color) in [(title, 17.0, 700, FOREGROUND), (artist, 14.0, 500, LABEL)]
        {
            if let Some(s) = s {
                let line = Line {
                    x: 10.0,
                    y,
                    size,
                    min: size - 2.0,
                    weight,
                };
                b += &text(line, color, s);
                y += 20.0;
            }
        }
    }
    document(&b)
}

pub fn volume_key(key: VolumeKey, v: Option<VolumeState>, lang: Lang) -> String {
    let i = match key {
        VolumeKey::Up => &SPEAKER_UP,
        VolumeKey::Down => &SPEAKER_DOWN,
        VolumeKey::Mute => &SPEAKER,
    };
    let Some(v) = v else {
        return message(&SPEAKER_OFF, lang.t(Text::NoOutput));
    };
    let name = lang.t(Text::Volume);
    if v.muted {
        // Die eingestellte Lautstaerke bleibt als grauer Balken sichtbar.
        let i = if key == VolumeKey::Mute {
            &SPEAKER_OFF
        } else {
            i
        };
        let text = (lang.t(Text::Muted), MUTED);
        return value(i, MUTED, text, Some((v.percent, DISABLED)), name);
    }
    let percent = format!("{}%", v.percent);
    value(
        i,
        ACCENT,
        (&percent, FOREGROUND),
        Some((v.percent, ACCENT)),
        name,
    )
}

fn icon_uri(i: &Icon, color: &str) -> String {
    data_uri(&format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="{color}" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">{}</svg>"#,
        i.1
    ))
}

/// Anzeige auf dem Drehregler.
pub fn volume_dial(v: Option<VolumeState>, lang: Lang) -> Value {
    let hidden = || json!({"enabled": false});
    let background = data_uri(&format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="200" height="100" viewBox="0 0 200 100"><rect width="200" height="100" fill="{BACKGROUND}"/></svg>"#
    ));
    // Immer alle Felder senden: Das Layout merkt sich sonst den vorigen Stand.
    let mut f = json!({
        "background": background, "label": lang.t(Text::Volume),
        "state": hidden(), "value": hidden(), "message": hidden(), "bar": hidden(),
    });
    let Some(v) = v else {
        f["icon"] = json!(icon_uri(&SPEAKER_OFF, MUTED));
        f["message"] = json!({"enabled": true, "value": lang.t(Text::NoOutput)});
        return f;
    };
    let (i, icon_color, text, color, fill) = if v.muted {
        let text = lang.t(Text::Muted).to_string();
        (&SPEAKER_OFF, MUTED, text, MUTED, DISABLED)
    } else {
        let text = format!("{}%", v.percent);
        (&SPEAKER, ACCENT, text, FOREGROUND, ACCENT)
    };
    f["icon"] = json!(icon_uri(i, icon_color));
    f["value"] = json!({"enabled": true, "value": text, "color": color});
    f["bar"] = json!({"enabled": true, "value": v.percent, "bar_fill_c": fill});
    f
}

pub fn microphone(m: &Microphone, state: Option<VolumeState>, lang: Lang) -> String {
    let name = lang.t(Text::Microphone);
    match state {
        None => message(&MIC, lang.t(Text::NoMicrophone)),
        Some(v) if v.muted => {
            let c = m.color_muted.as_str();
            value(&MIC_OFF, c, (lang.t(Text::Muted), c), None, name)
        }
        Some(_) => {
            let c = m.color_on.as_str();
            value(&MIC, c, (lang.t(Text::On), c), None, name)
        }
    }
}

/// `info` = `None`, solange das Ziel noch nicht geprueft ist.
pub fn open(o: &Open, info: Option<&OpenInfo>, lang: Lang) -> String {
    if o.target.path.is_empty() {
        let sub = Some((lang.t(Text::NoTarget), None));
        return face(&big(&OPEN, ACCENT), (lang.t(Text::Open), FOREGROUND), sub);
    }
    let name = o.display_name();
    let label = (name.as_str(), FOREGROUND);
    if info.is_some_and(|i| !i.exists) {
        let sub = Some((lang.t(Text::NotFound), None));
        return face(&big(&ALERT, WARN), label, sub);
    }
    let (i, kind) = match o.target.kind {
        Kind::Program => (&APP, None),
        Kind::File => (&FILE, Some(Text::File)),
        Kind::Folder => (&FOLDER, Some(Text::Folder)),
        Kind::Url => (&GLOBE, Some(Text::Website)),
        Kind::Command if info.is_some_and(|i| i.running) => (&TERMINAL, None),
        Kind::Command => (&TERMINAL, Some(Text::Command)),
    };
    let logo = info.and_then(|i| i.logo.as_ref());
    let program = info.and_then(|i| i.icon.as_ref()).filter(|_| o.show_icon);
    let sub = match kind {
        _ if !o.show_status => None,
        Some(k) => Some((lang.t(k), None)),
        None => info.map(|i| {
            if i.running {
                (lang.t(Text::Running), Some(OK))
            } else {
                (lang.t(Text::Closed), Some(DISABLED))
            }
        }),
    };
    // Ohne Namen bekommt das Symbol dessen Platz, ohne Status die ganze Taste.
    let (y, size) = match (o.show_name, sub) {
        (true, _) => (14.0, 54.0),
        (false, Some(_)) => (MARGIN, 88.0),
        (false, None) => (MARGIN, WIDTH),
    };
    let centered = !o.show_name && sub.is_none();
    let symbol = match (logo, program) {
        // Breite Logos duerfen die ganze Zeile nutzen.
        (Some(uri), _) => {
            let align = if centered { "xMidYMid" } else { "xMinYMid" };
            format!(
                r#"<image href="{uri}" x="{MARGIN}" y="{y}" width="{WIDTH}" height="{size}" preserveAspectRatio="{align} meet"/>"#
            )
        }
        (_, Some(png)) => {
            format!(r#"<image href="{png}" x="{MARGIN}" y="{y}" width="{size}" height="{size}"/>"#)
        }
        _ if o.show_name => big(i, ACCENT),
        // Der Leerraum links im Symbol zaehlt nur mit, wenn es mittig steht.
        _ if centered => icon(&Icon(0.0, i.1), y, size, ACCENT),
        _ => icon(i, y, size, ACCENT),
    };
    let label = if o.show_name { label } else { ("", FOREGROUND) };
    face(&symbol, label, sub)
}

pub fn screenshot(area: Area, lang: Lang) -> String {
    let (i, sub) = match area {
        Area::Full => (&FULL, Text::FullScreen),
        Area::Window => (&WINDOW, Text::Window),
        Area::Region => (&REGION, Text::Region),
    };
    let label = (lang.t(Text::Screenshot), FOREGROUND);
    face(&big(i, ACCENT), label, Some((lang.t(sub), None)))
}

pub fn screenshot_result(r: Result<ShotOk, ShotError>, lang: Lang) -> String {
    match r {
        Ok(done) => {
            let text = match done {
                ShotOk::Saved => Text::Saved,
                ShotOk::Copied => Text::Copied,
            };
            face(&big(&CHECK, OK), (lang.t(text), FOREGROUND), None)
        }
        Err(e) => {
            let text = match e {
                ShotError::NoAccess => Text::NoAccess,
                ShotError::Failed => Text::Failed,
            };
            let label = (lang.t(Text::Error), FOREGROUND);
            face(&big(&ALERT, BAD), label, Some((lang.t(text), None)))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::Action;

    fn session() -> Session {
        Session {
            app: "Player".into(),
            title: "Nachtfahrt <1>".into(),
            artist: "Polarkreis".into(),
            cover: Some("data:image/jpeg;base64,AAAA".into()),
            playing: true,
            can_next: true,
            can_previous: false,
            can_stop: false,
        }
    }

    fn media_settings(v: Value) -> Media {
        match Action::from("media", &v) {
            Some(Action::Media(m)) => m,
            _ => panic!(),
        }
    }

    #[test]
    fn cover_title_and_pause() {
        let m = media_settings(json!({}));
        let mut s = session();
        let svg = media(&m, Some(&s), Lang::De);
        assert!(svg.contains("data:image/jpeg") && svg.contains("Polarkreis"));
        assert!(svg.contains("Nachtfahrt &lt;1&gt;"));
        assert!(!svg.contains("<path"), "laeuft: kein Play-Symbol");
        s.playing = false;
        assert!(media(&m, Some(&s), Lang::De).contains("<path"));
        // ohne Cover: Symbol mit Titel und Status
        s.cover = None;
        let svg = media(&m, Some(&s), Lang::De);
        assert!(!svg.contains("<image") && svg.contains("Pausiert"));
        let hidden = media_settings(json!({"showTitle": false, "showArtist": false}));
        assert!(!media(&hidden, Some(&session()), Lang::De).contains("<text"));
        assert!(media(&m, None, Lang::De).contains("Keine Medien"));
    }

    #[test]
    fn unavailable_controls_are_grey() {
        let s = session();
        let next = media_settings(json!({"key": "next"}));
        assert!(media(&next, Some(&s), Lang::De).contains(ACCENT));
        assert!(!media(&next, None, Lang::De).contains(ACCENT));
        let stop = media_settings(json!({"key": "stop"}));
        assert!(!media(&stop, Some(&s), Lang::De).contains(ACCENT));
    }

    #[test]
    fn volume_and_mute() {
        let mut v = VolumeState {
            percent: 65,
            muted: false,
        };
        let f = volume_dial(Some(v), Lang::De);
        assert_eq!(f["value"]["value"], "65%");
        assert_eq!(f["bar"]["value"], 65);
        assert!(volume_key(VolumeKey::Up, Some(v), Lang::De).contains("65%"));
        v.muted = true;
        let f = volume_dial(Some(v), Lang::De);
        assert_eq!(f["value"]["value"], "Stumm");
        assert_eq!(f["bar"]["value"], 65);
        assert_eq!(f["bar"]["bar_fill_c"], DISABLED);
        let f = volume_dial(None, Lang::De);
        assert_eq!(f["message"]["value"], "Keine Ausgabe");
        assert_eq!(f["bar"]["enabled"], false);
    }

    #[test]
    fn name_can_be_hidden() {
        let draw = |v: Value| {
            let Some(Action::Open(o)) = Action::from("open", &v) else {
                panic!()
            };
            let info = OpenInfo {
                exists: true,
                logo: Some("data:image/png;base64,AAAA".into()),
                ..Default::default()
            };
            open(&o, Some(&info), Lang::De)
        };
        let mut v = json!({"target": "command", "path": "x", "name": "Uhr"});
        assert!(draw(v.clone()).contains(">Uhr<"));
        v["showName"] = json!(false);
        let svg = draw(v.clone());
        assert!(!svg.contains(">Uhr<") && svg.contains(">Befehl<"));
        v["showStatus"] = json!(false);
        let svg = draw(v);
        assert!(!svg.contains("<text") && svg.contains(r#"height="120""#));
    }

    #[test]
    fn long_text_shrinks_then_gets_cut() {
        assert_eq!(fit("Vor", 120.0, 21.0, 16.0), ("Vor".into(), 21.0));
        let (s, size) = fit("Stumm", 120.0, 38.0, 20.0);
        assert!(s == "Stumm" && size < 38.0);
        let (s, size) = fit("Ein wirklich sehr langer Titel", 120.0, 17.0, 15.0);
        assert!(s.ends_with('…') && size == 15.0);
        assert!(width(&s) * size <= 120.0);
    }
}
