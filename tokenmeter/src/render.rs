//! Button-Bild als SVG (144 x 144), OpenDeck rendert es selbst.

use crate::i18n::Texts;
use crate::settings::{Settings, View};
use crate::usage::{Limit, Usage};
use base64::Engine;
use chrono::{DateTime, Datelike, Local};

const FOREGROUND: &str = "#f2f4f7";
const LABEL: &str = "#c3cad6";
const MUTED: &str = "#98a2b3";
const MUTED_BAR: &str = "#667085";
const TRACK: &str = "#344054";
const ACCENT: &str = "#84adff";
/// Linker und rechter Rand; Inhalt ist 120 breit.
const MARGIN: u32 = 12;
const WIDTH: u32 = 120;
/// Aelter als 30 Minuten: grau mit Alter
const STALE_MINUTES: i64 = 30;

const ICON: &str = r#"<path d="M4.600 19a10 10 0 1 1 14.800 0"/><path d="M12 13.500l4-5"/><circle cx="12" cy="13.500" r="1.600"/>"#;

fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

fn text(x: u32, y: u32, size: u32, weight: u32, color: &str, s: &str) -> String {
    let anchor = if x > 72 { r#" text-anchor="end""# } else { "" };
    format!(
        r#"<text x="{x}" y="{y}" font-family="sans-serif" font-size="{size}" font-weight="{weight}" fill="{color}"{anchor}>{}</text>"#,
        escape(s)
    )
}

fn icon(color: &str) -> String {
    format!(
        r#"<g transform="translate({MARGIN} 11) scale(1.4167)" fill="none" stroke="{color}" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">{ICON}</g>"#
    )
}

fn bar(y: u32, percent: u8, color: &str) -> String {
    let mut b = format!(
        r#"<rect x="{MARGIN}" y="{y}" width="{WIDTH}" height="9" rx="4.5" fill="{TRACK}"/>"#
    );
    if percent > 0 {
        // Mindestbreite, damit die runden Enden auch bei wenig Prozent sauber aussehen
        let w = (f32::from(percent) * WIDTH as f32 / 100.0).max(9.0);
        b += &format!(
            r#"<rect x="{MARGIN}" y="{y}" width="{w:.1}" height="9" rx="4.5" fill="{color}"/>"#
        );
    }
    b
}

fn document(body: &str) -> String {
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="144" height="144" viewBox="0 0 144 144"><rect width="144" height="144" fill="#14161b"/>{body}</svg>"##
    )
}

/// Ein grosser Wert mit Titel, optionalem Balken und einer Zeile darunter.
struct Card<'a> {
    title: &'a str,
    value: String,
    color: &'a str,
    bar: Option<u8>,
    sub: String,
    muted: bool,
}

impl Card<'_> {
    fn svg(&self) -> String {
        let (icon_color, color, bar_color) = if self.muted {
            (MUTED, MUTED, MUTED_BAR)
        } else {
            (ACCENT, self.color, self.color)
        };
        let size = match self.value.chars().count() {
            0..=5 => 38,
            6 => 32,
            _ => 27,
        };
        let mut b = icon(icon_color)
            + &text(54, 35, 16, 600, LABEL, self.title)
            + &text(MARGIN, 86, size, 700, color, &self.value);
        if let Some(p) = self.bar {
            b += &bar(97, p, bar_color);
        }
        let y = if self.bar.is_some() { 126 } else { 112 };
        b += &text(MARGIN, y, 15, 500, LABEL, &self.sub);
        document(&b)
    }
}

fn whole(percent: f64) -> u8 {
    percent.round().clamp(0.0, 100.0) as u8
}

fn expired(l: &Limit, now: DateTime<Local>) -> bool {
    l.resets_at.is_some_and(|t| t <= now)
}

fn reset_time(at: DateTime<Local>, now: DateTime<Local>, t: &Texts) -> String {
    let time = at.format("%H:%M");
    let when = if at.date_naive() == now.date_naive() {
        time.to_string()
    } else {
        let day = t.weekdays[at.weekday().num_days_from_monday() as usize];
        format!("{day} {time}")
    };
    t.reset.replace("{}", &when)
}

fn age(minutes: i64, t: &Texts) -> String {
    let (pattern, n) = match minutes {
        ..60 => (t.minutes_ago, minutes),
        60..1440 => (t.hours_ago, minutes / 60),
        _ => (t.days_ago, minutes / 1440),
    };
    pattern.replace("{}", &n.to_string())
}

/// 950, 84k, 1,2 M, 12 M
fn tokens(n: u64, t: &Texts) -> String {
    match n {
        0..1_000 => n.to_string(),
        1_000..999_500 => format!("{}k", (n + 500) / 1000),
        999_500..9_950_000 => {
            let tenths = (n + 50_000) / 100_000;
            if tenths.is_multiple_of(10) {
                format!("{} M", tenths / 10)
            } else {
                format!("{}{}{} M", tenths / 10, t.decimal, tenths % 10)
            }
        }
        _ => format!("{} M", (n + 500_000) / 1_000_000),
    }
}

fn dollars(usd: f64, t: &Texts) -> String {
    if usd >= 99.995 {
        format!("{usd:.0} $")
    } else {
        format!("{usd:.2} $").replace('.', &t.decimal.to_string())
    }
}

fn limit_card(
    title: &str,
    l: &Limit,
    minutes: i64,
    now: DateTime<Local>,
    s: &Settings,
    t: &Texts,
) -> String {
    let p = whole(l.percent);
    let expired = expired(l, now);
    let stale = minutes >= STALE_MINUTES;
    Card {
        title,
        value: if expired {
            "–".into()
        } else {
            format!("{p}%")
        },
        color: s.color_for(p),
        bar: Some(if expired { 0 } else { p }),
        sub: match l.resets_at {
            _ if expired => t.expired.into(),
            _ if stale => age(minutes, t),
            Some(at) if s.show_reset => reset_time(at, now, t),
            _ => String::new(),
        },
        muted: expired || stale,
    }
    .svg()
}

fn both(u: &Usage, stale: bool, now: DateTime<Local>, s: &Settings, t: &Texts) -> String {
    let mut b = String::new();
    for (y, name, l) in [(12, t.five_hour, &u.five_hour), (78, t.week, &u.week)] {
        let p = l
            .as_ref()
            .filter(|l| !expired(l, now))
            .map(|l| whole(l.percent));
        let color = match p {
            Some(p) if !stale => s.color_for(p),
            _ => MUTED,
        };
        let value = p.map_or("–".into(), |p| format!("{p}%"));
        b += &text(MARGIN, y + 27, 15, 600, LABEL, name);
        b += &text(MARGIN + WIDTH, y + 29, 26, 700, color, &value);
        b += &bar(
            y + 40,
            p.unwrap_or(0),
            if stale { MUTED_BAR } else { color },
        );
    }
    document(&b)
}

fn no_data(t: &Texts) -> String {
    document(&(icon(MUTED) + &text(MARGIN, 86, 18, 600, LABEL, t.no_data)))
}

pub fn button(u: &Usage, now: DateTime<Local>, s: &Settings, t: &Texts) -> String {
    if u.updated_at == 0 {
        return no_data(t);
    }
    let minutes = (now.timestamp_millis() - u.limits_at).max(0) / 60_000;
    let has_limits = u.five_hour.is_some() || u.week.is_some();
    let single = |title, l: &Option<Limit>| match l {
        Some(l) => limit_card(title, l, minutes, now, s, t),
        None => no_data(t),
    };
    match s.view {
        // Ohne Abo (API-Key) gibt es keine Limits, dann die Kosten zeigen
        View::FiveHour | View::Week | View::Both if !has_limits => cost(u, t),
        View::FiveHour => single(t.five_hour, &u.five_hour),
        View::Week => single(t.week, &u.week),
        View::Both => both(u, minutes >= STALE_MINUTES, now, s, t),
        View::Cost => cost(u, t),
        View::Tokens => Card {
            title: t.today,
            value: tokens(u.tokens_today, t),
            color: FOREGROUND,
            bar: None,
            sub: t.tokens.into(),
            muted: false,
        }
        .svg(),
        View::Context => match u.context {
            Some((used, window)) if window > 0 => {
                let p = whole(used as f64 * 100.0 / window as f64);
                Card {
                    title: t.context,
                    value: tokens(used, t),
                    color: s.color_for(p),
                    bar: Some(p),
                    sub: t.of.replace("{}", &tokens(window, t)),
                    muted: false,
                }
                .svg()
            }
            _ => no_data(t),
        },
    }
}

fn cost(u: &Usage, t: &Texts) -> String {
    Card {
        title: t.today,
        value: dollars(u.usd_today, t),
        color: FOREGROUND,
        bar: None,
        sub: t.estimated.into(),
        muted: false,
    }
    .svg()
}

pub fn data_uri(svg: &str) -> String {
    let b64 = base64::engine::general_purpose::STANDARD.encode(svg);
    format!("data:image/svg+xml;base64,{b64}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::Lang;
    use chrono::{Duration, TimeZone};
    use serde_json::json;

    fn now() -> DateTime<Local> {
        Local.with_ymd_and_hms(2026, 12, 23, 12, 0, 0).unwrap()
    }

    fn usage(age_minutes: i64) -> Usage {
        let at = (now() - Duration::minutes(age_minutes)).timestamp_millis();
        let limit = |percent, hours| {
            Some(Limit {
                percent,
                resets_at: Some(now() + Duration::hours(hours)),
            })
        };
        Usage {
            five_hour: limit(42.4, 2),
            week: limit(93.0, 24 * 5),
            limits_at: at,
            context: Some((84_000, 200_000)),
            tokens_today: 1_234_567,
            usd_today: 3.4,
            updated_at: at,
        }
    }

    fn draw(u: &Usage, settings: serde_json::Value) -> String {
        button(u, now(), &Settings::from(&settings), Lang::De.texts())
    }

    fn check(svg: &str, parts: &[&str]) {
        for p in parts {
            assert!(svg.contains(p), "{p} fehlt in {svg}");
        }
    }

    #[test]
    fn shows_limits() {
        let u = usage(1);
        check(
            &draw(&u, json!({})),
            &["5 Std.", ">42%<", "#32d583", "neu 14:00"],
        );
        assert!(!draw(&u, json!({"showReset": false})).contains("neu"));
        check(
            &draw(&u, json!({"view": "week"})),
            &["Woche", ">93%<", "#f97066", "neu Mo 12:00"],
        );
        check(
            &draw(&u, json!({"view": "both"})),
            &["5 Std.", "Woche", ">42%<", ">93%<"],
        );
    }

    #[test]
    fn old_and_expired_values_are_muted() {
        let svg = draw(&usage(185), json!({}));
        check(&svg, &[">42%<", "vor 3 Std."]);
        assert!(!svg.contains("#32d583"));
        let mut u = usage(1);
        u.five_hour.as_mut().unwrap().resets_at = Some(now());
        let svg = draw(&u, json!({}));
        check(&svg, &["–", "zurückgesetzt"]);
        assert!(!svg.contains("42%"));
    }

    #[test]
    fn shows_tokens_context_and_cost() {
        let u = usage(1);
        check(
            &draw(&u, json!({"view": "tokens"})),
            &["Heute", "1,2 M", "Tokens"],
        );
        check(
            &draw(&u, json!({"view": "context"})),
            &["84k", "von 200k", "#32d583"],
        );
        check(&draw(&u, json!({"view": "cost"})), &["3,40 $", "geschätzt"]);
    }

    #[test]
    fn api_key_shows_cost_instead_of_limits() {
        let mut u = usage(1);
        (u.five_hour, u.week, u.limits_at) = (None, None, 0);
        for view in ["fiveHour", "week", "both"] {
            check(&draw(&u, json!({"view": view})), &["Heute", "3,40 $"]);
        }
        check(&draw(&Usage::default(), json!({})), &["Keine Daten"]);
    }

    #[test]
    fn formats_numbers() {
        let t = Lang::De.texts();
        for (n, s) in [
            (0, "0"),
            (999, "999"),
            (1_000, "1k"),
            (999_499, "999k"),
            (999_500, "1 M"),
            (1_250_000, "1,3 M"),
            (12_400_000, "12 M"),
        ] {
            assert_eq!(tokens(n, t), s);
        }
        assert_eq!(dollars(0.0, t), "0,00 $");
        assert_eq!(dollars(123.4, t), "123 $");
        assert_eq!(dollars(3.4, Lang::En.texts()), "3.40 $");
    }
}
