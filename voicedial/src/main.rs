//! VoiceDial: OpenDeck-Plugin fuer den Sprachchat in Discord. Eine Taste fuer das eigene
//! Mikrofon, Tasten fuer die Personen im Kanal und ein Drehregler fuer deren Lautstaerke.
#![cfg_attr(windows, windows_subsystem = "windows")]

mod discord;
mod i18n;
mod pipe;
mod render;
mod settings;
mod web;

use discord::{Change, Cmd, Credentials, Event, Person, Status, Voice};
use i18n::Lang;
use serde_json::{json, Value};
use settings::{Action, Global};
use std::collections::HashMap;
use std::net::TcpStream;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::time::{Duration, Instant};
use tungstenite::{stream::MaybeTlsStream, Message, WebSocket};

const ACTIONS: [&str; 3] = [
    "io.github.captaincooklp.voicedial.microphone",
    "io.github.captaincooklp.voicedial.person",
    "io.github.captaincooklp.voicedial.dial",
];

/// Fehlende Profilbilder erneut versuchen
const RETRY_AVATAR: Duration = Duration::from_secs(60);
/// So viele Profilbilder bleiben hoechstens im Speicher.
const MAX_AVATARS: usize = 100;

struct Button {
    action: Action,
    last: Value,
    /// Mikrofon ist nur eingeschaltet, solange die Taste gedrueckt ist
    talking: bool,
}

enum Avatar {
    Loading,
    Ready(String),
    Failed(Instant),
}

/// Offene Einstellungen einer Taste
struct Inspector {
    action: String,
    index: usize,
    last: Value,
}

struct App {
    ws: WebSocket<MaybeTlsStream<TcpStream>>,
    uuid: String,
    lang: Lang,
    buttons: HashMap<String, Button>, // context -> Taste oder Drehregler
    inspectors: HashMap<String, Inspector>,
    /// `None`, bis OpenDeck die gespeicherten Einstellungen geschickt hat
    global: Option<Global>,
    voice: Voice,
    /// Fuer den Drehregler ausgewaehlte Person und die letzte Bedienung
    selected: Option<(String, Instant)>,
    avatars: HashMap<String, Avatar>,
    avatar_tx: Sender<(String, Option<String>)>,
    discord: Sender<Cmd>,
}

impl App {
    fn send(&mut self, v: Value) {
        let _ = self.ws.send(Message::text(v.to_string()));
    }

    fn alert(&mut self, ctx: &str) {
        self.send(json!({"event": "showAlert", "context": ctx}));
    }

    fn person_at(&self, index: usize) -> Option<&Person> {
        self.global.as_ref()?.person_at(&self.voice.people, index)
    }

    fn selected(&self) -> Option<&Person> {
        let (id, _) = self.selected.as_ref()?;
        self.voice.people.iter().find(|p| p.id == *id)
    }

    /// Laedt ein Profilbild, falls es noch fehlt.
    fn ensure_avatar(&mut self, path: &str) {
        let missing = match self.avatars.get(path) {
            None => true,
            Some(Avatar::Failed(at)) => at.elapsed() >= RETRY_AVATAR,
            _ => false,
        };
        if !missing {
            return;
        }
        if self.avatars.len() >= MAX_AVATARS {
            let people = &self.voice.people;
            self.avatars
                .retain(|k, _| people.iter().any(|p| p.avatar.as_ref() == Some(k)));
        }
        self.avatars.insert(path.into(), Avatar::Loading);
        let (tx, path) = (self.avatar_tx.clone(), path.to_string());
        std::thread::spawn(move || {
            // Bilder aus dem Internet: Ein Absturz im Decoder darf nur "kein Bild" heissen.
            let image = std::panic::catch_unwind(|| web::avatar(&path)).unwrap_or(None);
            let _ = tx.send((path, image));
        });
    }

    /// Zeichnet eine Taste neu und sendet nur, was sich geaendert hat.
    fn show(&mut self, ctx: &str) {
        let Some(action) = self.buttons.get(ctx).map(|b| b.action.clone()) else {
            return;
        };
        let person = match &action {
            Action::Microphone { .. } => None,
            Action::Person(p) => self.person_at(p.index.unwrap_or(1)),
            Action::Dial(_) => self.selected(),
        }
        .cloned();
        let path = person.as_ref().and_then(|p| p.avatar.clone());
        if let Some(path) = &path {
            self.ensure_avatar(path);
        }
        let avatar = match path.and_then(|p| self.avatars.get(&p)) {
            Some(Avatar::Ready(uri)) => Some(uri.as_str()),
            _ => None,
        };
        let (voice, lang) = (&self.voice, self.lang);
        let new = match &action {
            Action::Microphone { .. } => {
                json!(render::data_uri(&render::microphone(voice, lang)))
            }
            Action::Person(place) => {
                let selected = person
                    .as_ref()
                    .is_some_and(|p| self.selected.as_ref().is_some_and(|(id, _)| *id == p.id));
                let svg = render::person(place, voice, person.as_ref(), avatar, selected, lang);
                json!(render::data_uri(&svg))
            }
            Action::Dial(_) => render::dial(voice, person.as_ref(), avatar, lang),
        };
        let Some(b) = self.buttons.get_mut(ctx) else {
            return;
        };
        if b.last == new {
            return;
        }
        let old = std::mem::replace(&mut b.last, new.clone());
        if matches!(action, Action::Dial(_)) {
            // Unveraendertes weglassen, vor allem das Profilbild
            let mut payload = new;
            if let Some(p) = payload.as_object_mut() {
                p.retain(|k, v| old[k.as_str()] != *v);
            }
            self.send(json!({"event": "setFeedback", "context": ctx, "payload": payload}));
        } else {
            self.send(json!({"event": "setImage", "context": ctx,
                             "payload": {"image": new, "target": 0}}));
        }
    }

    fn show_all(&mut self) {
        for ctx in self.buttons.keys().cloned().collect::<Vec<_>>() {
            self.show(&ctx);
        }
    }

    /// Stand fuer die Einstellungen. Das Secret selbst verlaesst das Plugin nicht mehr.
    fn state(&self, index: usize) -> Value {
        let (status, detail) = match &self.voice.status {
            Status::Setup => ("setup", ""),
            Status::Connecting => ("connecting", ""),
            Status::Offline => ("offline", ""),
            Status::Consent => ("consent", ""),
            Status::Login => ("login", ""),
            Status::Ready(name) => ("ready", name.as_str()),
            Status::Failed(code, detail) => (*code, detail.as_str()),
        };
        let credentials = self.global.as_ref().and_then(|g| g.credentials.as_ref());
        json!({
            "status": status, "detail": detail,
            "clientId": credentials.map_or("", |c| c.id.as_str()),
            "hasSecret": credentials.is_some(),
            "order": self.global.as_ref().map_or("joined", |g| g.order()),
            "inChannel": self.voice.in_channel,
            "person": self.person_at(index).map(|p| p.name.as_str()),
        })
    }

    fn update_inspectors(&mut self) {
        for ctx in self.inspectors.keys().cloned().collect::<Vec<_>>() {
            let state = self.state(self.inspectors[&ctx].index);
            let Some(i) = self.inspectors.get_mut(&ctx) else {
                continue;
            };
            if i.last != state {
                i.last = state.clone();
                let action = i.action.clone();
                self.send(json!({"event": "sendToPropertyInspector", "action": action,
                                 "context": ctx, "payload": state}));
            }
        }
    }

    fn save(&mut self) {
        if let Some(g) = &self.global {
            let msg = json!({"event": "setGlobalSettings", "context": self.uuid,
                             "payload": g.to_json()});
            self.send(msg);
        }
    }

    /// Fragen und Befehle des Property Inspectors.
    fn question(&mut self, ctx: String, action: &str, payload: &Value) {
        let Some(global) = &mut self.global else {
            return;
        };
        match payload["cmd"].as_str() {
            Some("login") => {
                let text = |k: &str| payload[k].as_str().unwrap_or("").trim().to_string();
                let (id, mut secret) = (text("clientId"), text("clientSecret"));
                if let Some(c) = global.credentials.as_ref().filter(|c| c.id == id) {
                    if secret.is_empty() {
                        secret = c.secret.clone();
                    }
                }
                if settings::valid_id(&id) && !secret.is_empty() {
                    let c = Credentials { id, secret };
                    if global.credentials.as_ref() != Some(&c) {
                        global.credentials = Some(c.clone());
                        global.tokens = None;
                        self.save();
                    }
                    let _ = self.discord.send(Cmd::Login(c));
                }
            }
            Some("order") => {
                global.by_name = payload["order"] == "name";
                self.save();
                self.show_all();
            }
            _ => {}
        }
        let index = payload["index"].as_u64().unwrap_or(1) as usize;
        let inspector = Inspector {
            action: action.into(),
            index,
            last: Value::Null,
        };
        self.inspectors.insert(ctx, inspector);
        self.update_inspectors();
    }

    /// Mikrofon wieder stumm, wenn "Sprechen, solange gedrueckt" endet.
    fn stop_talking(&mut self, ctx: &str) {
        if let Some(b) = self.buttons.get_mut(ctx) {
            if std::mem::take(&mut b.talking) {
                let _ = self
                    .discord
                    .send(Cmd::Microphone(ctx.to_string(), Some(true)));
            }
        }
    }

    /// Aendert die ausgewaehlte Person.
    fn change(&mut self, ctx: &str, change: Change) {
        match self.selected().map(|p| p.id.clone()) {
            Some(id) => {
                self.selected = Some((id.clone(), Instant::now()));
                let _ = self.discord.send(Cmd::Person(ctx.to_string(), id, change));
            }
            None => self.alert(ctx),
        }
    }

    fn press(&mut self, ctx: &str) {
        let Some(action) = self.buttons.get(ctx).map(|b| b.action.clone()) else {
            return;
        };
        match action {
            Action::Microphone { talk } => {
                let ready = self.voice.muted.is_some();
                if let Some(b) = self.buttons.get_mut(ctx) {
                    b.talking = talk && ready;
                }
                let cmd = Cmd::Microphone(ctx.to_string(), talk.then_some(false));
                let _ = self.discord.send(cmd);
            }
            Action::Person(p) => match self.person_at(p.index.unwrap_or(1)).map(|p| p.id.clone()) {
                Some(id) => {
                    self.selected = Some((id, Instant::now()));
                    self.show_all();
                }
                None => self.alert(ctx),
            },
            Action::Dial(d) if d.press_reset => self.change(ctx, Change::ResetVolume),
            Action::Dial(_) => self.change(ctx, Change::ToggleMute),
        }
    }

    fn rotate(&mut self, ctx: &str, ticks: i64) {
        if let Some(Action::Dial(d)) = self.buttons.get(ctx).map(|b| &b.action) {
            let delta = ticks.clamp(-100, 100) * d.step;
            self.change(ctx, Change::Volume(delta));
        }
    }

    /// Neue Personen-Tasten bekommen den ersten Platz, den noch keine sichtbare Taste hat.
    fn free_index(&self, ctx: &str) -> usize {
        let used = |i: usize| {
            self.buttons.iter().any(|(c, b)| {
                c != ctx && matches!(&b.action, Action::Person(p) if p.index == Some(i))
            })
        };
        (1..=settings::MAX_INDEX).find(|i| !used(*i)).unwrap_or(1)
    }

    fn appear(&mut self, ctx: String, mut action: Action, mut stored: Value) {
        self.stop_talking(&ctx);
        if let Action::Person(p) = &mut action {
            if p.index.is_none() {
                let index = self.free_index(&ctx);
                p.index = Some(index);
                if !stored.is_object() {
                    stored = json!({});
                }
                stored["index"] = json!(index);
                self.send(json!({"event": "setSettings", "context": ctx, "payload": stored}));
            }
        }
        let button = Button {
            action,
            last: Value::Null,
            talking: false,
        };
        self.buttons.insert(ctx.clone(), button);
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
            // Nur beim Start: Danach aendert allein das Plugin diese Einstellungen.
            "didReceiveGlobalSettings" if self.global.is_none() => {
                let g = Global::from(&payload["settings"]);
                let load = Cmd::Load(g.credentials.clone(), g.tokens.clone());
                let _ = self.discord.send(load);
                self.global = Some(g);
            }
            "willAppear" | "didReceiveSettings" if ACTIONS.contains(&uuid) => {
                let name = uuid.rsplit('.').next().unwrap_or("");
                if let Some(action) = Action::from(name, &payload["settings"]) {
                    self.appear(ctx, action, payload["settings"].clone());
                }
            }
            "willDisappear" => {
                self.stop_talking(&ctx);
                self.buttons.remove(&ctx);
                self.inspectors.remove(&ctx);
            }
            "propertyInspectorDidDisappear" => {
                self.inspectors.remove(&ctx);
            }
            "keyDown" | "dialDown" => self.press(&ctx),
            "keyUp" => self.stop_talking(&ctx),
            "dialRotate" => self.rotate(&ctx, payload["ticks"].as_i64().unwrap_or(0)),
            "sendToPlugin" if ACTIONS.contains(&uuid) => self.question(ctx, uuid, payload),
            _ => {}
        }
    }

    fn event(&mut self, e: Event) {
        match e {
            Event::Voice(voice) => {
                self.voice = voice;
                self.show_all();
                self.update_inspectors();
            }
            Event::Tokens(tokens) => {
                if let Some(g) = &mut self.global {
                    g.tokens = tokens;
                }
                self.save();
            }
            Event::Alert(ctx) => self.alert(&ctx),
        }
    }

    /// Hebt die Auswahl auf, wenn der Drehregler lange nicht benutzt wurde.
    fn expire(&mut self) {
        let clear = self
            .buttons
            .values()
            .filter_map(|b| match &b.action {
                Action::Dial(d) => d.clear,
                _ => None,
            })
            .min();
        let old = self.selected.as_ref().map(|(_, at)| at.elapsed());
        if clear.zip(old).is_some_and(|(clear, old)| old >= clear) {
            self.selected = None;
            self.show_all();
        }
    }

    fn run(&mut self, events: Receiver<Event>, avatars: Receiver<(String, Option<String>)>) {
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
            while let Ok((path, image)) = avatars.try_recv() {
                let avatar = image.map_or(Avatar::Failed(Instant::now()), Avatar::Ready);
                self.avatars.insert(path, avatar);
                self.show_all();
            }
            self.expire();
        }
        // OpenDeck wurde beendet, waehrend gesprochen wurde: Mikrofon nicht offen lassen.
        for ctx in self.buttons.keys().cloned().collect::<Vec<_>>() {
            self.stop_talking(&ctx);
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
            "Aufruf durch OpenDeck: voicedial -port N -pluginUUID U -registerEvent E -info J"
        );
        std::process::exit(1);
    };

    let (mut ws, _) = tungstenite::connect(format!("ws://127.0.0.1:{port}"))
        .expect("WebSocket-Verbindung fehlgeschlagen");
    if let MaybeTlsStream::Plain(s) = ws.get_mut() {
        let _ = s.set_read_timeout(Some(Duration::from_millis(20)));
    }
    let (events, event_rx) = channel();
    let (avatar_tx, avatar_rx) = channel();
    let (discord, thread) = discord::start(events);
    let mut app = App {
        ws,
        lang: Lang::from_info(&arg(&args, "-info").unwrap_or_default()),
        buttons: HashMap::new(),
        inspectors: HashMap::new(),
        global: None,
        voice: Voice::new(Status::Connecting),
        selected: None,
        avatars: HashMap::new(),
        avatar_tx,
        discord,
        uuid: uuid.clone(),
    };
    app.send(json!({"event": reg, "uuid": uuid}));
    app.send(json!({"event": "getGlobalSettings", "context": uuid}));
    app.run(event_rx, avatar_rx);
    drop(app);
    // Der Thread arbeitet noch ab, was vor dem Ende geschickt wurde.
    let _ = thread.join();
}
