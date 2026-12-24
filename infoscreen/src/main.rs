//! GlanceDial: OpenDeck-Plugin. Ein Drehregler blaettert durch Seiten mit CPU, RAM, GPU, Uhrzeit
//! und dem Stromverbrauch einer Steckdose aus Home Assistant.
#![cfg_attr(windows, windows_subsystem = "windows")]

mod ha;
mod i18n;
mod render;
mod settings;
mod system;

use i18n::Lang;
use serde_json::{json, Value};
use settings::{Page, Settings};
use std::collections::{BTreeSet, HashMap};
use std::net::TcpStream;
use std::time::{Duration, Instant};
use system::Monitor;
use tungstenite::{stream::MaybeTlsStream, Message, WebSocket};

const ACTION_UUID: &str = "io.github.captaincooklp.glancedial.info";
const POWER_INTERVAL: Duration = Duration::from_secs(5);

struct Dial {
    settings: Settings,
    /// Einstellungen wie von OpenDeck erhalten, um beim Speichern nichts zu verlieren.
    raw: Value,
    index: usize,
    switched: Instant,
    last_shown: Value,
}

impl Dial {
    fn turn(&mut self, ticks: i64) {
        self.switched = Instant::now();
        let count = self.settings.pages.len() as i64;
        if count > 0 {
            self.index = (self.index as i64 + ticks).rem_euclid(count) as usize;
        }
    }

    fn page(&self) -> Option<Page> {
        self.settings.pages.get(self.index).copied()
    }
}

/// Stand der Home-Assistant-Abfrage
struct Power {
    client: ha::Client,
    /// `None`, bis OpenDeck die globalen Einstellungen geschickt hat
    config: Option<ha::Config>,
    readings: HashMap<String, Result<ha::Reading, ha::Error>>,
    /// Zeitpunkt und Sensoren der letzten Abfrage
    requested: Option<(Instant, BTreeSet<String>)>,
    pending: bool,
}

struct App {
    ws: WebSocket<MaybeTlsStream<TcpStream>>,
    lang: Lang,
    dials: HashMap<String, Dial>, // context -> Drehregler
    monitor: Monitor,
    power: Power,
}

impl App {
    fn send(&mut self, v: Value) {
        let _ = self.ws.send(Message::text(v.to_string()));
    }

    fn show(&mut self, ctx: &str) {
        let Some(d) = self.dials.get_mut(ctx) else {
            return;
        };
        let data = render::Data {
            sample: self.monitor.sample(),
            now: chrono::Local::now(),
            power: d
                .settings
                .entity
                .as_ref()
                .and_then(|e| self.power.readings.get(e)),
        };
        let payload = render::feedback(&d.settings, d.index, &data, self.lang);
        if d.last_shown == payload {
            return;
        }
        d.last_shown = payload.clone();
        self.send(json!({"event":"setFeedback","context":ctx,"payload":payload}));
    }

    fn set_auto(&mut self, ctx: &str, auto: bool) {
        let Some(d) = self.dials.get_mut(ctx) else {
            return;
        };
        d.switched = Instant::now();
        if d.settings.auto == auto {
            return;
        }
        d.settings.auto = auto;
        if !d.raw.is_object() {
            d.raw = json!({});
        }
        d.raw["auto"] = json!(auto);
        let raw = d.raw.clone();
        self.send(json!({"event":"setSettings","context":ctx,"payload":raw}));
    }

    fn update_power(&mut self) {
        while let Some(answer) = self.power.client.poll() {
            match answer {
                ha::Answer::Read(config, list) => {
                    self.power.pending = false;
                    // Antworten auf inzwischen geaenderte Zugangsdaten verwerfen
                    if Some(&config) == self.power.config.as_ref() {
                        self.power.readings = list.into_iter().collect();
                    }
                }
                ha::Answer::List(ctx, result) => {
                    let payload = match result {
                        Ok(sensors) => json!({"status":"ok","sensors":sensors
                            .iter()
                            .map(|s| json!({"id":s.id,"name":s.reading.name,
                                            "value":s.reading.value,"unit":s.reading.unit}))
                            .collect::<Vec<_>>()}),
                        Err(e) => json!({"status":e.code(),"sensors":[]}),
                    };
                    self.send(
                        json!({"event":"sendToPropertyInspector","action":ACTION_UUID,
                               "context":ctx,"payload":payload}),
                    );
                }
            }
        }
        let Some(config) = self.power.config.clone() else {
            return;
        };
        let wanted: BTreeSet<String> = self
            .dials
            .values()
            .filter(|d| d.settings.pages.contains(&Page::Power))
            .filter_map(|d| d.settings.entity.clone())
            .collect();
        let due = match &self.power.requested {
            Some((at, ids)) => at.elapsed() >= POWER_INTERVAL || !wanted.is_subset(ids),
            None => true,
        };
        if !wanted.is_empty() && due && !self.power.pending {
            self.power.pending = true;
            self.power.requested = Some((Instant::now(), wanted.clone()));
            self.power
                .client
                .request(ha::Job::Read(config, wanted.into_iter().collect()));
        }
    }

    fn tick(&mut self) {
        let wants = |pages: &[Page]| {
            self.dials
                .values()
                .any(|d| pages.iter().any(|p| d.settings.pages.contains(p)))
        };
        self.monitor
            .want(wants(&[Page::Cpu, Page::Ram]), wants(&[Page::Gpu]));
        self.update_power();
        for d in self.dials.values_mut() {
            if d.settings.auto && d.switched.elapsed() >= d.settings.interval {
                d.turn(1);
            }
        }
        let ctxs: Vec<String> = self.dials.keys().cloned().collect();
        for c in ctxs {
            self.show(&c);
        }
    }

    fn handle(&mut self, msg: &str) {
        let Ok(v) = serde_json::from_str::<Value>(msg) else {
            return;
        };
        let ctx = v["context"].as_str().unwrap_or("").to_string();
        match v["event"].as_str().unwrap_or("") {
            "willAppear" | "didReceiveSettings" if v["action"] == ACTION_UUID => {
                let raw = v["payload"]["settings"].clone();
                let settings = Settings::from(&raw);
                // Beim Aendern der Einstellungen moeglichst auf derselben Seite bleiben
                let page = self.dials.get(&ctx).and_then(Dial::page);
                let index = settings.pages.iter().position(|p| Some(*p) == page);
                self.dials.insert(
                    ctx,
                    Dial {
                        settings,
                        raw,
                        index: index.unwrap_or(0),
                        switched: Instant::now(),
                        last_shown: Value::Null,
                    },
                );
            }
            "willDisappear" => {
                self.dials.remove(&ctx);
            }
            "didReceiveGlobalSettings" => {
                let config = Some(ha::Config::from(&v["payload"]["settings"]));
                if config != self.power.config {
                    self.power.config = config;
                    self.power.readings.clear();
                    self.power.requested = None;
                }
            }
            "dialRotate" => {
                self.set_auto(&ctx, false);
                if let Some(d) = self.dials.get_mut(&ctx) {
                    d.turn(v["payload"]["ticks"].as_i64().unwrap_or(0));
                }
            }
            "dialDown" => {
                if let Some(auto) = self.dials.get(&ctx).map(|d| d.settings.auto) {
                    self.set_auto(&ctx, !auto);
                }
            }
            // Zugangsdaten kommen mit, damit "Pruefen" auch vor dem Speichern stimmt.
            "sendToPlugin" if v["payload"]["cmd"] == "sensors" => {
                let config = ha::Config::from(&v["payload"]);
                self.power.client.request(ha::Job::List(config, ctx));
            }
            _ => {}
        }
    }
}

fn arg(args: &[String], name: &str) -> Option<String> {
    args.iter()
        .position(|a| a == name)
        .and_then(|i| args.get(i + 1))
        .cloned()
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let (Some(port), Some(uuid), Some(reg)) = (
        arg(&args, "-port"),
        arg(&args, "-pluginUUID"),
        arg(&args, "-registerEvent"),
    ) else {
        eprintln!(
            "Aufruf durch OpenDeck: infoscreen -port N -pluginUUID U -registerEvent E -info J"
        );
        std::process::exit(1);
    };

    let (mut ws, _) = tungstenite::connect(format!("ws://127.0.0.1:{port}"))
        .expect("WebSocket-Verbindung fehlgeschlagen");
    if let MaybeTlsStream::Plain(s) = ws.get_mut() {
        let _ = s.set_read_timeout(Some(Duration::from_millis(250)));
    }

    let mut app = App {
        ws,
        lang: Lang::from_info(&arg(&args, "-info").unwrap_or_default()),
        dials: HashMap::new(),
        monitor: Monitor::start(),
        power: Power {
            client: ha::Client::start(),
            config: None,
            readings: HashMap::new(),
            requested: None,
            pending: false,
        },
    };
    app.send(json!({"event":reg,"uuid":uuid}));
    app.send(json!({"event":"getGlobalSettings","context":uuid}));
    loop {
        match app.ws.read() {
            Ok(Message::Text(t)) => app.handle(t.as_str()),
            Ok(Message::Close(_)) => break,
            Ok(_) => {}
            Err(tungstenite::Error::Io(e))
                if matches!(
                    e.kind(),
                    std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                ) => {}
            Err(_) => break,
        }
        app.tick();
    }
}
