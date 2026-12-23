//! TokenMeter: OpenDeck-Plugin. Zeigt den Verbrauch von Claude Code auf einem Button.
#![cfg_attr(windows, windows_subsystem = "windows")]

mod connect;
mod i18n;
mod open;
mod render;
mod settings;
mod usage;

use chrono::Local;
use i18n::Lang;
use serde_json::{json, Value};
use settings::Settings;
use std::collections::HashMap;
use std::net::TcpStream;
use std::time::{Duration, Instant};
use tungstenite::{stream::MaybeTlsStream, Message, WebSocket};
use usage::{Reader, Usage};

const ACTION_UUID: &str = "com.captaincooklp.tokenmeter.usage";
const READ_INTERVAL: Duration = Duration::from_secs(2);

struct Button {
    settings: Settings,
    last_image: String,
}

struct App {
    ws: WebSocket<MaybeTlsStream<TcpStream>>,
    lang: Lang,
    buttons: HashMap<String, Button>, // context -> Button
    reader: Reader,
    usage: Usage,
    last_read: Option<Instant>,
}

impl App {
    fn send(&mut self, v: Value) {
        let _ = self.ws.send(Message::text(v.to_string()));
    }

    fn read_usage(&mut self) {
        self.last_read = Some(Instant::now());
        self.usage = self.reader.read(Local::now());
    }

    fn show(&mut self, ctx: &str) {
        let Some(b) = self.buttons.get_mut(ctx) else {
            return;
        };
        let svg = render::button(&self.usage, Local::now(), &b.settings, self.lang.texts());
        if b.last_image == svg {
            return;
        }
        let image = render::data_uri(&svg);
        b.last_image = svg;
        self.send(json!({"event":"setImage","context":ctx,"payload":{"image":image,"target":0}}));
    }

    fn tick(&mut self) {
        if self.buttons.is_empty() || self.last_read.is_some_and(|t| t.elapsed() < READ_INTERVAL) {
            return;
        }
        self.read_usage();
        let ctxs: Vec<String> = self.buttons.keys().cloned().collect();
        for c in ctxs {
            self.show(&c);
        }
    }

    /// Verbindung zu Claude Code fuer den Property Inspector.
    fn send_status(&mut self, action: &Value, ctx: &str, error: Option<&str>) {
        let age = (Local::now().timestamp_millis() - self.usage.updated_at).max(0) / 1000;
        let has_data = self.usage.updated_at > 0;
        let payload = json!({
            "installed": connect::is_installed(),
            "age": has_data.then_some(age),
            "limits": self.usage.limits_at > 0,
            "error": error,
        });
        self.send(json!({"event":"sendToPropertyInspector","action":action,"context":ctx,"payload":payload}));
    }

    fn open(&mut self, ctx: &str) -> bool {
        self.buttons
            .get(ctx)
            .is_none_or(|b| open::open(&b.settings.target))
    }

    fn handle(&mut self, msg: &str) {
        let Ok(v) = serde_json::from_str::<Value>(msg) else {
            return;
        };
        let ctx = v["context"].as_str().unwrap_or("").to_string();
        match v["event"].as_str().unwrap_or("") {
            "willAppear" | "didReceiveSettings" if v["action"] == ACTION_UUID => {
                self.buttons.insert(
                    ctx.clone(),
                    Button {
                        settings: Settings::from(&v["payload"]["settings"]),
                        last_image: String::new(),
                    },
                );
                self.read_usage();
                self.show(&ctx);
            }
            "willDisappear" => {
                self.buttons.remove(&ctx);
            }
            "keyDown" => {
                if !self.open(&ctx) {
                    self.send(json!({"event":"showAlert","context":ctx}));
                }
            }
            "sendToPlugin" => {
                let result = match v["payload"]["cmd"].as_str() {
                    Some("connect") => connect::install(),
                    Some("disconnect") => connect::remove(),
                    Some("test") => {
                        let error = (!self.open(&ctx)).then_some("open");
                        self.send_status(&v["action"], &ctx, error);
                        return;
                    }
                    _ => Ok(()),
                };
                let error = result.err().map(|e| match e {
                    connect::Error::NoClaude => "no_claude",
                    connect::Error::Io => "write",
                });
                self.send_status(&v["action"], &ctx, error);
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
            "Aufruf durch OpenDeck: tokenmeter -port N -pluginUUID U -registerEvent E -info J"
        );
        std::process::exit(1);
    };

    let (mut ws, _) = tungstenite::connect(format!("ws://127.0.0.1:{port}"))
        .expect("WebSocket-Verbindung fehlgeschlagen");
    if let MaybeTlsStream::Plain(s) = ws.get_mut() {
        let _ = s.set_read_timeout(Some(Duration::from_millis(250)));
    }
    let _ = ws.send(Message::text(json!({"event":reg,"uuid":uuid}).to_string()));
    connect::update();

    let mut app = App {
        ws,
        lang: Lang::from_info(&arg(&args, "-info").unwrap_or_default()),
        buttons: HashMap::new(),
        reader: Reader::new(),
        usage: Usage::default(),
        last_read: None,
    };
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
