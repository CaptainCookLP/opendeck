//! Home Assistant ueber die REST-API: https://contributors.home-assistant.io/core/internals/rest-api/
//! Alle Abfragen laufen in einem eigenen Thread, damit das Drehen nie auf das Netzwerk wartet.

use serde_json::Value;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::time::Duration;
use ureq::config::RedirectAuthHeaders;
use ureq::tls::{RootCerts, TlsConfig};
use ureq::Agent;

/// Zugang, gilt fuer alle Drehregler (globale Einstellungen des Plugins).
#[derive(Clone, Debug, PartialEq)]
pub struct Config {
    url: String,
    token: String,
}

impl Config {
    pub fn from(v: &Value) -> Self {
        let text = |key: &str| v[key].as_str().unwrap_or("").trim().to_string();
        let mut url = text("haUrl").trim_end_matches('/').to_string();
        if !url.is_empty() && !url.contains("://") {
            url = format!("http://{url}");
        }
        Config {
            url,
            token: text("haToken"),
        }
    }

    pub fn is_complete(&self) -> bool {
        !self.url.is_empty() && !self.token.is_empty()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// URL oder Token fehlt
    NotConfigured,
    Unreachable,
    Unauthorized,
    /// Sensor gibt es nicht
    NotFound,
}

impl Error {
    /// Der Property Inspector uebersetzt anhand dieser Codes.
    pub fn code(self) -> &'static str {
        match self {
            Error::NotConfigured => "not_configured",
            Error::Unreachable => "unreachable",
            Error::Unauthorized => "unauthorized",
            Error::NotFound => "not_found",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Reading {
    pub name: String,
    /// `None`, wenn der Sensor gerade keinen Wert hat ("unavailable", "unknown").
    pub value: Option<f64>,
    pub unit: String,
}

pub struct Sensor {
    pub id: String,
    pub reading: Reading,
}

pub enum Job {
    Read(Config, Vec<String>),
    /// Sensorliste fuer den Property Inspector; `context` kommt mit der Antwort zurueck.
    List(Config, String),
}

pub enum Answer {
    Read(Config, Vec<(String, Result<Reading, Error>)>),
    List(String, Result<Vec<Sensor>, Error>),
}

pub struct Client {
    jobs: Sender<Job>,
    answers: Receiver<Answer>,
}

impl Client {
    pub fn start() -> Self {
        let (jobs, job_rx) = channel();
        let (answer_tx, answers) = channel();
        std::thread::spawn(move || {
            let agent = agent();
            for job in job_rx {
                let answer = match job {
                    Job::Read(cfg, ids) => {
                        let list = ids
                            .into_iter()
                            .map(|id| {
                                let r = read(&agent, &cfg, &id);
                                (id, r)
                            })
                            .collect();
                        Answer::Read(cfg, list)
                    }
                    Job::List(cfg, context) => Answer::List(context, list(&agent, &cfg)),
                };
                if answer_tx.send(answer).is_err() {
                    break;
                }
            }
        });
        Client { jobs, answers }
    }

    pub fn request(&self, job: Job) {
        let _ = self.jobs.send(job);
    }

    pub fn poll(&self) -> Option<Answer> {
        self.answers.try_recv().ok()
    }
}

fn agent() -> Agent {
    Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(8)))
        // Home Assistant steht im eigenen Netz, ein Proxy aus der Umgebung wuerde nur stoeren.
        .proxy(None)
        // sonst geht das Token bei einer Umleitung von http auf https verloren
        .redirect_auth_headers(RedirectAuthHeaders::SameHost)
        // Zertifikatsspeicher des Systems, damit auch eine eigene CA funktioniert
        .tls_config(
            TlsConfig::builder()
                .root_certs(RootCerts::PlatformVerifier)
                .build(),
        )
        .build()
        .new_agent()
}

fn get(agent: &Agent, cfg: &Config, path: &str) -> Result<Value, Error> {
    if !cfg.is_complete() {
        return Err(Error::NotConfigured);
    }
    let mut response = agent
        .get(format!("{}/api/{path}", cfg.url))
        .header("Authorization", format!("Bearer {}", cfg.token))
        .call()
        .map_err(|e| match e {
            ureq::Error::StatusCode(401 | 403) => Error::Unauthorized,
            ureq::Error::StatusCode(404) => Error::NotFound,
            _ => Error::Unreachable,
        })?;
    let body = response
        .body_mut()
        .with_config()
        .limit(64 * 1024 * 1024)
        .read_to_string()
        .map_err(|_| Error::Unreachable)?;
    serde_json::from_str(&body).map_err(|_| Error::Unreachable)
}

fn reading(v: &Value) -> Reading {
    let attribute = |key: &str| v["attributes"][key].as_str().unwrap_or("").to_string();
    let name = attribute("friendly_name");
    Reading {
        name: if name.is_empty() {
            v["entity_id"].as_str().unwrap_or("").to_string()
        } else {
            name
        },
        value: v["state"]
            .as_str()
            .and_then(|s| s.parse().ok())
            .filter(|n: &f64| n.is_finite()),
        unit: attribute("unit_of_measurement"),
    }
}

fn read(agent: &Agent, cfg: &Config, id: &str) -> Result<Reading, Error> {
    get(agent, cfg, &format!("states/{id}")).map(|v| reading(&v))
}

/// Alle Leistungssensoren (Watt), nach Namen sortiert.
fn list(agent: &Agent, cfg: &Config) -> Result<Vec<Sensor>, Error> {
    // Ein 404 heisst hier: Unter der Adresse laeuft kein Home Assistant.
    let states = get(agent, cfg, "states").map_err(|e| match e {
        Error::NotFound => Error::Unreachable,
        e => e,
    })?;
    let mut sensors: Vec<Sensor> = states
        .as_array()
        .ok_or(Error::Unreachable)?
        .iter()
        .filter_map(|v| {
            let id = v["entity_id"].as_str()?;
            let r = reading(v);
            let power =
                v["attributes"]["device_class"] == "power" || matches!(r.unit.as_str(), "W" | "kW");
            (id.starts_with("sensor.") && power).then(|| Sensor {
                id: id.to_string(),
                reading: r,
            })
        })
        .collect();
    sensors.sort_by_key(|s| s.reading.name.to_lowercase());
    Ok(sensors)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn url_is_normalized() {
        let url = |s: &str| Config::from(&json!({"haUrl": s, "haToken": "t"})).url;
        assert_eq!(url(" 192.168.1.5:8123/ "), "http://192.168.1.5:8123");
        assert_eq!(url("https://ha.example.org"), "https://ha.example.org");
        assert!(!Config::from(&json!({"haUrl": "x"})).is_complete());
        assert!(!Config::from(&json!({"haToken": "x"})).is_complete());
    }

    #[test]
    fn unavailable_sensor_has_no_value() {
        for state in ["unavailable", "unknown", "nan"] {
            let r = reading(&json!({"entity_id": "sensor.a", "state": state, "attributes": {}}));
            assert_eq!((r.name.as_str(), r.value), ("sensor.a", None));
        }
    }
}
