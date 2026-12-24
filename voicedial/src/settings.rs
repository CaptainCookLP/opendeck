//! Einstellungen der drei Aktionen (aus dem Property Inspector) und die gemeinsamen aller Tasten.

use crate::discord::{Credentials, Person};
use crate::web::Tokens;
use serde_json::{json, Value};
use std::time::Duration;

#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    Microphone {
        /// Nur an, solange die Taste gedrueckt ist
        talk: bool,
    },
    Person(Place),
    Dial(Dial),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Place {
    /// Platz ab 1; `None` = noch keiner eingestellt
    pub index: Option<usize>,
    pub show_name: bool,
    pub show_volume: bool,
    pub show_speaking: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Dial {
    pub step: i64,
    /// Druecken setzt auf 100 % zurueck statt stumm zu schalten
    pub press_reset: bool,
    /// Auswahl nach dieser Zeit ohne Bedienung aufheben
    pub clear: Option<Duration>,
}

pub const MAX_INDEX: usize = 99;

/// Zahl aus Zahl oder Text, je nachdem, was der Property Inspector gespeichert hat.
fn number(v: &Value) -> Option<i64> {
    v.as_i64().or_else(|| v.as_str()?.trim().parse().ok())
}

impl Action {
    pub fn from(name: &str, v: &Value) -> Option<Action> {
        let shown = |k: &str| v[k].as_bool().unwrap_or(true);
        Some(match name {
            "microphone" => Action::Microphone {
                talk: v["press"] == "talk",
            },
            "person" => Action::Person(Place {
                index: number(&v["index"]).map(|i| i.clamp(1, MAX_INDEX as i64) as usize),
                show_name: shown("showName"),
                show_volume: shown("showVolume"),
                show_speaking: shown("showSpeaking"),
            }),
            "dial" => Action::Dial(Dial {
                step: number(&v["step"]).unwrap_or(5).clamp(1, 50),
                press_reset: v["press"] == "reset",
                clear: number(&v["clear"])
                    .filter(|s| *s > 0)
                    .map(|s| Duration::from_secs(s.min(3600) as u64)),
            }),
            _ => return None,
        })
    }
}

/// Gilt fuer alle Tasten. OpenDeck speichert das als globale Einstellungen des Plugins.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Global {
    pub credentials: Option<Credentials>,
    pub tokens: Option<Tokens>,
    /// Plaetze nach Namen statt nach Beitritt vergeben
    pub by_name: bool,
}

/// Client-IDs sind Zahlen mit 17 bis 20 Stellen.
pub fn valid_id(id: &str) -> bool {
    (17..=20).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_digit())
}

impl Global {
    pub fn from(v: &Value) -> Global {
        let text = |k: &str| v[k].as_str().unwrap_or("").to_string();
        let credentials = Credentials {
            id: text("clientId"),
            secret: text("clientSecret"),
        };
        let tokens = Tokens {
            access: text("accessToken"),
            refresh: text("refreshToken"),
        };
        Global {
            credentials: Some(credentials).filter(|c| valid_id(&c.id) && !c.secret.is_empty()),
            tokens: Some(tokens).filter(|t| !t.access.is_empty()),
            by_name: v["order"] == "name",
        }
    }

    pub fn order(&self) -> &'static str {
        if self.by_name {
            "name"
        } else {
            "joined"
        }
    }

    pub fn to_json(&self) -> Value {
        let mut v = json!({"order": self.order()});
        if let Some(c) = &self.credentials {
            v["clientId"] = json!(c.id);
            v["clientSecret"] = json!(c.secret);
        }
        if let Some(t) = &self.tokens {
            v["accessToken"] = json!(t.access);
            v["refreshToken"] = json!(t.refresh);
        }
        v
    }

    /// Wer sitzt auf diesem Platz?
    pub fn person_at<'a>(&self, people: &'a [Person], index: usize) -> Option<&'a Person> {
        let mut order: Vec<&Person> = people.iter().collect();
        if self.by_name {
            order.sort_by_cached_key(|p| (p.name.to_lowercase(), p.id.clone()));
        }
        order.get(index.checked_sub(1)?).copied()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_and_limits() {
        let Some(Action::Person(p)) = Action::from("person", &json!({})) else {
            panic!()
        };
        assert!(p.index.is_none() && p.show_name && p.show_volume && p.show_speaking);
        for (value, index) in [(json!("3"), 3), (json!(0), 1), (json!(1000), 99)] {
            let Some(Action::Person(p)) = Action::from("person", &json!({"index": value})) else {
                panic!()
            };
            assert_eq!(p.index, Some(index));
        }
        let Some(Action::Dial(d)) = Action::from("dial", &json!({"clear": "10"})) else {
            panic!()
        };
        assert_eq!((d.step, d.press_reset), (5, false));
        assert_eq!(d.clear, Some(Duration::from_secs(10)));
        assert_eq!(Action::from("anderes", &json!({})), None);
    }

    #[test]
    fn global_round_trip() {
        let v = json!({"order": "name", "clientId": "123456789012345678", "clientSecret": "s",
                       "accessToken": "a", "refreshToken": "r"});
        assert_eq!(Global::from(&v).to_json(), v);
        assert_eq!(Global::from(&json!({})), Global::default());
        let half = Global::from(&json!({"clientId": "123456789012345678"}));
        assert_eq!(half.credentials, None);
    }

    #[test]
    fn places() {
        let person = |id: &str, name: &str| Person {
            id: id.into(),
            name: name.into(),
            avatar: None,
            volume: 100,
            muted: false,
            silent: false,
            speaking: false,
        };
        let people = [person("1", "mia"), person("2", "Jonas")];
        let name = |g: &Global, i| g.person_at(&people, i).map(|p| p.name.clone());
        let mut g = Global::default();
        assert_eq!(name(&g, 1).unwrap(), "mia");
        g.by_name = true;
        assert_eq!(name(&g, 1).unwrap(), "Jonas");
        assert_eq!(name(&g, 3), None);
        assert_eq!(name(&g, 0), None);
    }
}
