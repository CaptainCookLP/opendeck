//! SwissDeck: OpenDeck-Plugin mit Standardfunktionen fuer Windows: Media Player, Lautstaerke,
//! Oeffnen und Schliessen, Mikrofon und Screenshot.
#![cfg_attr(windows, windows_subsystem = "windows")]

mod cover;
mod i18n;
mod platform;
mod render;
mod settings;
mod worker;

use i18n::Lang;
use platform::{audio, screenshot, Flow, OpenInfo, Session, Shot, ShotError, ShotOk};
use serde_json::{json, Value};
use settings::{Action, MicMode, Volume, VolumeKey};
use std::collections::{HashMap, HashSet};
use std::net::TcpStream;
use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::time::{Duration, Instant};
use tungstenite::{stream::MaybeTlsStream, Message, WebSocket};
use worker::{Event, MediaCmd, OpenCmd};

const ACTIONS: [&str; 5] = [
    "io.github.captaincooklp.swissdeck.media",
    "io.github.captaincooklp.swissdeck.volume",
    "io.github.captaincooklp.swissdeck.open",
    "io.github.captaincooklp.swissdeck.microphone",
    "io.github.captaincooklp.swissdeck.screenshot",
];

/// Lautstaerke und Mikrofon koennen sich auch ausserhalb des Plugins aendern.
const REFRESH: Duration = Duration::from_millis(500);
const HOLD_DELAY: Duration = Duration::from_millis(400);
const HOLD_REPEAT: Duration = Duration::from_millis(100);
/// So lange zeigt die Taste das Ergebnis eines Screenshots.
const RESULT_TIME: Duration = Duration::from_secs(2);

struct Button {
    action: Action,
    dial: bool,
    last: Value,
    /// Naechste Wiederholung, solange die Taste gedrueckt ist
    repeat: Option<Instant>,
    /// Mikrofon ist nur eingeschaltet, solange die Taste gedrueckt ist
    talking: bool,
    result: Option<(Result<ShotOk, ShotError>, Instant)>,
}

struct App {
    ws: WebSocket<MaybeTlsStream<TcpStream>>,
    lang: Lang,
    buttons: HashMap<String, Button>, // context -> Taste oder Drehregler
    media: Vec<Session>,
    open: HashMap<settings::Target, OpenInfo>,
    events: Sender<Event>,
    media_tx: Sender<MediaCmd>,
    open_tx: Sender<OpenCmd>,
}

fn session<'a>(all: &'a [Session], app: &str) -> Option<&'a Session> {
    if app.is_empty() {
        all.first()
    } else {
        all.iter().find(|s| s.app == app)
    }
}

/// Aendert die Lautstaerke um `delta` Prozentpunkte; lauter hebt Stumm auf.
fn change_volume(v: &Volume, delta: i64) -> bool {
    let Some(now) = audio::get(Flow::Output, &v.device) else {
        return false;
    };
    let percent = (i64::from(now.percent) + delta).clamp(0, 100) as u32;
    let unmute = (now.muted && delta > 0).then_some(false);
    audio::set(Flow::Output, &v.device, Some(percent), unmute);
    true
}

fn toggle_mute(flow: Flow, device: &str) -> bool {
    let Some(now) = audio::get(flow, device) else {
        return false;
    };
    audio::set(flow, device, None, Some(!now.muted));
    true
}

impl App {
    fn send(&mut self, v: Value) {
        let _ = self.ws.send(Message::text(v.to_string()));
    }

    fn alert(&mut self, ctx: &str) {
        self.send(json!({"event": "showAlert", "context": ctx}));
    }

    /// Zeichnet eine Taste neu und sendet das Bild nur, wenn es sich geaendert hat.
    fn show(&mut self, ctx: &str) {
        let Some(b) = self.buttons.get_mut(ctx) else {
            return;
        };
        let lang = self.lang;
        let svg = match &b.action {
            Action::Media(m) => render::media(m, session(&self.media, &m.app), lang),
            Action::Volume(v) => {
                let state = audio::get(Flow::Output, &v.device);
                if b.dial {
                    let payload = render::volume_dial(state, lang);
                    if b.last != payload {
                        b.last = payload.clone();
                        self.send(
                            json!({"event": "setFeedback", "context": ctx, "payload": payload}),
                        );
                    }
                    return;
                }
                render::volume_key(v.key, state, lang)
            }
            Action::Open(o) => render::open(o, self.open.get(&o.target), lang),
            Action::Microphone(m) => {
                render::microphone(m, audio::get(Flow::Input, &m.device), lang)
            }
            Action::Screenshot(s) => match b.result {
                Some((r, _)) => render::screenshot_result(r, lang),
                None => render::screenshot(s.area, lang),
            },
        };
        let image = json!(render::data_uri(&svg));
        if b.last != image {
            b.last = image.clone();
            self.send(json!({"event": "setImage", "context": ctx,
                             "payload": {"image": image, "target": 0}}));
        }
    }

    fn show_where(&mut self, wanted: impl Fn(&Action) -> bool) {
        let ctxs: Vec<String> = self
            .buttons
            .iter()
            .filter(|(_, b)| wanted(&b.action))
            .map(|(c, _)| c.clone())
            .collect();
        for c in ctxs {
            self.show(&c);
        }
    }

    fn show_audio(&mut self) {
        self.show_where(|a| matches!(a, Action::Volume(_) | Action::Microphone(_)));
    }

    /// Sagt den Threads, was gerade sichtbar ist.
    fn update_watches(&mut self) {
        let media = self
            .buttons
            .values()
            .any(|b| matches!(b.action, Action::Media(_)));
        let _ = self.media_tx.send(MediaCmd::Watch(media));
        let targets: HashSet<_> = self
            .buttons
            .values()
            .filter_map(|b| match &b.action {
                Action::Open(o) if !o.target.path.is_empty() => Some(o.target.clone()),
                _ => None,
            })
            .collect();
        let _ = self.open_tx.send(OpenCmd::Watch(targets));
    }

    /// Mikrofon wieder stumm, wenn "Sprechen, solange gedrueckt" endet.
    fn stop_talking(&mut self, ctx: &str) {
        let Some(b) = self.buttons.get_mut(ctx) else {
            return;
        };
        b.repeat = None;
        if !std::mem::take(&mut b.talking) {
            return;
        }
        if let Action::Microphone(m) = &b.action {
            audio::set(Flow::Input, &m.device, None, Some(true));
        }
        self.show_audio();
    }

    fn press(&mut self, ctx: &str) {
        let Some(b) = self.buttons.get_mut(ctx) else {
            return;
        };
        let done = match &b.action {
            Action::Media(m) => match session(&self.media, &m.app) {
                Some(s) => {
                    let (ctx, app) = (ctx.to_string(), s.app.clone());
                    let cmd = MediaCmd::Press {
                        ctx,
                        app,
                        key: m.key,
                    };
                    self.media_tx.send(cmd).is_ok()
                }
                None => false,
            },
            Action::Volume(v) if b.dial => !v.press_mute || toggle_mute(Flow::Output, &v.device),
            Action::Volume(v) => match v.key {
                VolumeKey::Mute => toggle_mute(Flow::Output, &v.device),
                key => {
                    b.repeat = Some(Instant::now() + HOLD_DELAY);
                    change_volume(v, step(key, v))
                }
            },
            Action::Open(o) => {
                !o.target.path.is_empty() && {
                    let cmd = OpenCmd::Press {
                        ctx: ctx.to_string(),
                        target: o.target.clone(),
                        mode: o.mode,
                    };
                    self.open_tx.send(cmd).is_ok()
                }
            }
            Action::Microphone(m) => {
                let mute = match m.mode {
                    MicMode::Toggle => None,
                    MicMode::Mute => Some(true),
                    MicMode::Unmute | MicMode::Talk => Some(false),
                };
                match (mute, audio::get(Flow::Input, &m.device)) {
                    (_, None) => false,
                    (None, _) => toggle_mute(Flow::Input, &m.device),
                    (Some(mute), _) => {
                        audio::set(Flow::Input, &m.device, None, Some(mute));
                        b.talking = m.mode == MicMode::Talk;
                        true
                    }
                }
            }
            Action::Screenshot(s) => {
                let folder = s.save.then(|| {
                    if s.folder.is_empty() {
                        screenshot::default_folder()
                    } else {
                        PathBuf::from(&s.folder)
                    }
                });
                let shot = Shot {
                    area: s.area,
                    monitor: s.monitor.clone(),
                    // Ohne Ziel waere das Bild verloren, dann wenigstens in die Zwischenablage.
                    copy: s.copy || folder.is_none(),
                    folder,
                };
                worker::screenshot(self.events.clone(), ctx.to_string(), shot);
                true
            }
        };
        if !done {
            self.alert(ctx);
        }
        self.show_audio();
    }

    fn rotate(&mut self, ctx: &str, ticks: i64) {
        if let Some(Action::Volume(v)) = self.buttons.get(ctx).map(|b| &b.action) {
            change_volume(v, ticks.clamp(-100, 100) * i64::from(v.step));
            self.show_audio();
        }
    }

    fn appear(&mut self, ctx: String, action: Action, controller: Option<&str>) {
        self.stop_talking(&ctx);
        let dial = match controller {
            Some(c) => c == "Encoder",
            None => self.buttons.get(&ctx).is_some_and(|b| b.dial),
        };
        let button = Button {
            action,
            dial,
            last: Value::Null,
            repeat: None,
            talking: false,
            result: None,
        };
        self.buttons.insert(ctx.clone(), button);
        self.update_watches();
        self.show(&ctx);
    }

    fn handle(&mut self, msg: &str) {
        let Ok(v) = serde_json::from_str::<Value>(msg) else {
            return;
        };
        let ctx = v["context"].as_str().unwrap_or("").to_string();
        let uuid = v["action"].as_str().unwrap_or("");
        let payload = &v["payload"];
        match v["event"].as_str().unwrap_or("") {
            "willAppear" | "didReceiveSettings" if ACTIONS.contains(&uuid) => {
                let name = uuid.rsplit('.').next().unwrap_or("");
                if let Some(action) = Action::from(name, &payload["settings"]) {
                    self.appear(ctx, action, payload["controller"].as_str());
                }
            }
            "willDisappear" => {
                self.stop_talking(&ctx);
                self.buttons.remove(&ctx);
                self.update_watches();
            }
            "keyDown" | "dialDown" => self.press(&ctx),
            "keyUp" | "dialUp" => self.stop_talking(&ctx),
            "dialRotate" => self.rotate(&ctx, payload["ticks"].as_i64().unwrap_or(0)),
            "sendToPlugin" if ACTIONS.contains(&uuid) => worker::reply(
                self.events.clone(),
                ctx,
                uuid.to_string(),
                payload.clone(),
                self.media.clone(),
            ),
            _ => {}
        }
    }

    fn event(&mut self, e: Event) {
        match e {
            Event::Media(sessions) => {
                self.media = sessions;
                self.show_where(|a| matches!(a, Action::Media(_)));
            }
            Event::Open(infos) => {
                self.open = infos;
                self.show_where(|a| matches!(a, Action::Open(_)));
            }
            Event::Shot(ctx, r) => {
                if let Some(b) = self.buttons.get_mut(&ctx) {
                    b.result = Some((r, Instant::now() + RESULT_TIME));
                }
                self.show(&ctx);
            }
            Event::Reply(ctx, action, payload) => self.send(json!({
                "event": "sendToPropertyInspector", "action": action,
                "context": ctx, "payload": payload,
            })),
            Event::Alert(ctx) => self.alert(&ctx),
        }
    }

    /// Gedrueckt gehaltene Tasten und abgelaufene Ergebnisse.
    fn timers(&mut self) {
        let now = Instant::now();
        let mut repeated = false;
        let mut expired = Vec::new();
        for (ctx, b) in &mut self.buttons {
            if b.repeat.is_some_and(|t| t <= now) {
                b.repeat = Some(now + HOLD_REPEAT);
                if let Action::Volume(v) = &b.action {
                    change_volume(v, step(v.key, v));
                    repeated = true;
                }
            }
            if b.result.is_some_and(|(_, until)| until <= now) {
                b.result = None;
                expired.push(ctx.clone());
            }
        }
        if repeated {
            self.show_audio();
        }
        for ctx in expired {
            self.show(&ctx);
        }
    }

    fn run(&mut self, events: Receiver<Event>) {
        let mut refreshed = Instant::now();
        loop {
            match self.ws.read() {
                Ok(Message::Text(t)) => self.handle(t.as_str()),
                Ok(Message::Close(_)) => break,
                Ok(_) => {}
                Err(tungstenite::Error::Io(e))
                    if matches!(
                        e.kind(),
                        std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                    ) => {}
                Err(_) => break,
            }
            while let Ok(e) = events.try_recv() {
                self.event(e);
            }
            self.timers();
            if refreshed.elapsed() >= REFRESH {
                refreshed = Instant::now();
                self.show_audio();
            }
        }
        // OpenDeck wurde beendet, waehrend gesprochen wurde: Mikrofon nicht offen lassen.
        for ctx in self.buttons.keys().cloned().collect::<Vec<_>>() {
            self.stop_talking(&ctx);
        }
    }
}

fn step(key: VolumeKey, v: &Volume) -> i64 {
    match key {
        VolumeKey::Down => -i64::from(v.step),
        _ => i64::from(v.step),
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
            "Aufruf durch OpenDeck: essentials -port N -pluginUUID U -registerEvent E -info J"
        );
        std::process::exit(1);
    };
    platform::init();

    let (mut ws, _) = tungstenite::connect(format!("ws://127.0.0.1:{port}"))
        .expect("WebSocket-Verbindung fehlgeschlagen");
    if let MaybeTlsStream::Plain(s) = ws.get_mut() {
        let _ = s.set_read_timeout(Some(Duration::from_millis(50)));
    }
    let _ = ws.send(Message::text(
        json!({"event": reg, "uuid": uuid}).to_string(),
    ));

    let (events, rx) = channel();
    App {
        ws,
        lang: Lang::from_info(&arg(&args, "-info").unwrap_or_default()),
        buttons: HashMap::new(),
        media: Vec::new(),
        open: HashMap::new(),
        media_tx: worker::media(events.clone()),
        open_tx: worker::open(events.clone()),
        events,
    }
    .run(rx);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn session_by_app_or_first() {
        let s = |app: &str| Session {
            app: app.into(),
            title: String::new(),
            artist: String::new(),
            cover: None,
            playing: false,
            can_next: false,
            can_previous: false,
            can_stop: false,
        };
        let all = [s("A"), s("B")];
        assert_eq!(session(&all, "").unwrap().app, "A");
        assert_eq!(session(&all, "B").unwrap().app, "B");
        assert!(session(&all, "C").is_none());
    }
}
