//! Liest die Dateien, die der Mod in Claude Code schreibt (claude-mod/hooks/register.js):
//! ~/.tokenmeter/sessions/<Sitzung>.json, eine Datei je Sitzung.

use chrono::{DateTime, Local, TimeZone};
use serde_json::Value;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

const SLOT_MS: i64 = 15 * 60 * 1000;
/// Danach ist auch das Wochenlimit abgelaufen, die Datei wird geloescht.
const KEEP: Duration = Duration::from_secs(8 * 24 * 3600);

#[derive(Clone, Debug, PartialEq)]
pub struct Limit {
    pub percent: f64,
    pub resets_at: Option<DateTime<Local>>,
}

/// Zusammengefasste Werte aller Sitzungen.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Usage {
    pub five_hour: Option<Limit>,
    pub week: Option<Limit>,
    pub limits_at: i64,
    /// Tokens im Kontext und Groesse des Kontextfensters der zuletzt benutzten Sitzung.
    pub context: Option<(u64, u64)>,
    pub tokens_today: u64,
    pub usd_today: f64,
    /// Zeitpunkt des neuesten Werts in Millisekunden; 0 = noch keine Daten.
    pub updated_at: i64,
}

pub fn home() -> Option<PathBuf> {
    // Gleiche Reihenfolge wie im Mod
    ["USERPROFILE", "HOME"]
        .iter()
        .find_map(|k| std::env::var_os(k).filter(|v| !v.is_empty()))
        .map(PathBuf::from)
}

fn limit(v: &Value) -> Option<Limit> {
    Some(Limit {
        percent: v["percent"].as_f64()?,
        resets_at: v["resetsAt"]
            .as_str()
            .and_then(|s| DateTime::parse_from_rfc3339(s).ok())
            .map(|t| t.with_timezone(&Local)),
    })
}

fn midnight(now: DateTime<Local>) -> i64 {
    now.date_naive()
        .and_hms_opt(0, 0, 0)
        .and_then(|t| Local.from_local_datetime(&t).earliest())
        .map_or(0, |t| t.timestamp_millis())
}

pub fn summarize<'a>(files: impl Iterator<Item = &'a Value>, now: DateTime<Local>) -> Usage {
    let start = midnight(now);
    let mut u = Usage::default();
    for f in files {
        let updated = f["updatedAt"].as_i64().unwrap_or(0);
        if updated > u.updated_at {
            u.updated_at = updated;
        }
        if updated == u.updated_at {
            let c = &f["context"];
            u.context = c["tokens"].as_u64().zip(c["window"].as_u64());
        }
        let limits = &f["limits"];
        let at = limits["at"].as_i64().unwrap_or(0);
        if at > u.limits_at {
            u.limits_at = at;
            u.five_hour = limit(&limits["five_hour"]);
            u.week = limit(&limits["seven_day"]);
        }
        for (slot, v) in f["slots"].as_object().into_iter().flatten() {
            if slot.parse::<i64>().is_ok_and(|s| s * SLOT_MS >= start) {
                u.tokens_today += v[0].as_u64().unwrap_or(0);
                u.usd_today += v[1].as_f64().unwrap_or(0.0);
            }
        }
    }
    u
}

pub struct Reader {
    dir: Option<PathBuf>,
    files: HashMap<PathBuf, (SystemTime, u64, Value)>,
}

impl Reader {
    pub fn new() -> Reader {
        Reader {
            dir: home().map(|h| h.join(".tokenmeter").join("sessions")),
            files: HashMap::new(),
        }
    }

    pub fn read(&mut self, now: DateTime<Local>) -> Usage {
        if let Some(dir) = self.dir.clone() {
            self.refresh(&dir);
        }
        summarize(self.files.values().map(|(_, _, v)| v), now)
    }

    /// Nur geaenderte Dateien neu lesen.
    fn refresh(&mut self, dir: &Path) {
        let mut found = Vec::new();
        for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
            let path = e.path();
            if path.extension().is_none_or(|x| x != "json") {
                continue;
            }
            let Ok((modified, size)) = e.metadata().and_then(|m| Ok((m.modified()?, m.len())))
            else {
                continue;
            };
            if modified.elapsed().is_ok_and(|age| age > KEEP) {
                let _ = std::fs::remove_file(&path);
                continue;
            }
            found.push(path.clone());
            if self
                .files
                .get(&path)
                .is_some_and(|(m, s, _)| (*m, *s) == (modified, size))
            {
                continue;
            }
            // Eine halb geschriebene Datei wird beim naechsten Mal erneut gelesen
            if let Some(v) = std::fs::read_to_string(&path)
                .ok()
                .and_then(|s| serde_json::from_str::<Value>(&s).ok())
                .filter(|v| v["version"] == 1)
            {
                self.files.insert(path, (modified, size, v));
            }
        }
        self.files.retain(|p, _| found.contains(p));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn combines_sessions() {
        let now = Local.with_ymd_and_hms(2026, 12, 23, 12, 0, 0).unwrap();
        let ms = now.timestamp_millis();
        let slot = ms / SLOT_MS;
        let a = json!({"version":1,"updatedAt":ms - 1000,"context":{"tokens":5,"window":10},
            "limits":{"at":ms - 1000,"five_hour":{"percent":42.4,"resetsAt":"2026-12-23T13:20:00Z"}},
            "slots":{(slot.to_string()):[100, 0.5], ((slot - 48).to_string()):[7, 0.25], ((slot - 49).to_string()):[1000, 9.0]}});
        let b = json!({"version":1,"updatedAt":ms,"context":{"tokens":84000,"window":200000},
            "limits":null,"slots":{(slot.to_string()):[1, 0.25]}});
        for order in [[&a, &b], [&b, &a]] {
            let u = summarize(order.into_iter(), now);
            assert_eq!(u.tokens_today, 108, "12 Stunden zurueck ist Mitternacht");
            assert!((u.usd_today - 1.0).abs() < 1e-9);
            assert_eq!(u.context, Some((84000, 200000)));
            assert_eq!(u.five_hour.as_ref().unwrap().percent, 42.4);
            assert!(u.five_hour.unwrap().resets_at.is_some());
            assert_eq!((u.week, u.limits_at, u.updated_at), (None, ms - 1000, ms));
        }
        assert_eq!(summarize([].into_iter(), now), Usage::default());
    }
}
