//! Thread, der die Verbindung zu Discord haelt: anmelden, Sprachchat verfolgen, Mikrofon und
//! Lautstaerken setzen. Beschreibung der Schnittstelle:
//! https://docs.discord.com/developers/topics/rpc

use crate::pipe::{self, Pipe};
use crate::web::{self, LoginError, Tokens};
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};
use std::io;
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError, Sender};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

/// So oft wird nach neuen Nachrichten gesehen. Befehle gehen sofort raus.
const POLL: Duration = Duration::from_millis(15);
const HANDSHAKE_TIME: Duration = Duration::from_secs(2);
/// So lange darf Discord fuer Antworten bei der Anmeldung brauchen ...
const ANSWER_TIME: Duration = Duration::from_secs(10);
/// ... und so lange der Mensch fuer die Zustimmung.
const CONSENT_TIME: Duration = Duration::from_secs(300);
const RETRY: Duration = Duration::from_secs(5);
/// Nach Fehlern im Internet seltener versuchen, Discord sperrt sonst.
const RETRY_WEB: Duration = Duration::from_secs(30);

const SCOPES: [&str; 4] = ["rpc", "identify", "rpc.voice.read", "rpc.voice.write"];
const CHANNEL_EVENTS: [&str; 5] = [
    "VOICE_STATE_CREATE",
    "VOICE_STATE_UPDATE",
    "VOICE_STATE_DELETE",
    "SPEAKING_START",
    "SPEAKING_STOP",
];
const INVALID_TOKEN: i64 = 4009;

pub const MAX_VOLUME: i64 = 200;

#[derive(Clone, Debug, PartialEq)]
pub enum Status {
    /// Noch keine Zugangsdaten eingetragen
    Setup,
    Connecting,
    /// Discord laeuft nicht
    Offline,
    /// Wartet auf die Zustimmung im Discord-Fenster
    Consent,
    /// Zugangsdaten sind da, aber die Zustimmung fehlt oder ist abgelaufen
    Login,
    /// Angemeldet mit diesem Namen
    Ready(String),
    /// Anmeldung fehlgeschlagen: Code fuer die Einstellungen und Text von Discord
    Failed(&'static str, String),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Person {
    pub id: String,
    pub name: String,
    /// Pfad des Profilbilds, siehe `web::avatar`
    pub avatar: Option<String>,
    /// Lautstaerke in Prozent, 0 bis 200; gilt wie `muted` nur fuer den eigenen Rechner
    pub volume: i64,
    pub muted: bool,
    /// Hat das eigene Mikrofon aus
    pub silent: bool,
    pub speaking: bool,
}

/// Alles, was Tasten und Drehregler anzeigen.
#[derive(Clone, Debug, PartialEq)]
pub struct Voice {
    pub status: Status,
    /// Eigenes Mikrofon stumm?
    pub muted: Option<bool>,
    pub in_channel: bool,
    /// Die anderen im Sprachchat in der Reihenfolge ihres Beitritts
    pub people: Vec<Person>,
}

impl Voice {
    pub fn new(status: Status) -> Voice {
        Voice {
            status,
            muted: None,
            in_channel: false,
            people: Vec::new(),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Credentials {
    pub id: String,
    pub secret: String,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Change {
    /// Lautstaerke um so viele Prozentpunkte aendern; lauter hebt Stumm auf
    Volume(i64),
    ResetVolume,
    ToggleMute,
}

/// Befehle; der Text ist der Kontext der Taste, die bei einem Fehler warnt.
pub enum Cmd {
    /// Gespeicherte Zugangsdaten beim Start
    Load(Option<Credentials>, Option<Tokens>),
    /// In den Einstellungen auf "Verbinden" geklickt
    Login(Credentials),
    /// Mikrofon stumm (`true`), an (`false`) oder umschalten
    Microphone(String, Option<bool>),
    Person(String, String, Change),
}

pub enum Event {
    Voice(Voice),
    /// Neue oder ungueltig gewordene Tokens, zum Speichern
    Tokens(Option<Tokens>),
    Alert(String),
}

/// Offene Anfragen, deren Antwort wichtig ist
enum Request {
    Authorize,
    Authenticate {
        refreshed: bool,
    },
    Channel,
    Microphone(String),
    /// Kontext der Taste, Person
    Person(String, String),
}

/// Noch nicht gesendete Aenderung einer Person
struct Pending {
    ctx: String,
    volume: bool,
    mute: bool,
}

struct Session {
    pipe: Pipe,
    count: u64,
    requests: HashMap<String, Request>,
    /// Bis dahin muss die Anmeldung fertig sein
    deadline: Option<Instant>,
    own_id: String,
    channel: Option<String>,
    deafened: bool,
    pending: HashMap<String, Pending>,
}

/// Warum eine Verbindung endet
enum End {
    /// Discord wurde beendet oder antwortet nicht
    Lost,
    Wait(Status, Duration),
    /// Erst nach einem Klick auf "Verbinden" geht es weiter
    Stop(Status),
}

impl From<io::Error> for End {
    fn from(_: io::Error) -> End {
        End::Lost
    }
}

struct Worker {
    events: Sender<Event>,
    credentials: Option<Credentials>,
    tokens: Option<Tokens>,
    /// Beim naechsten Verbinden um Zustimmung bitten
    ask: bool,
    session: Option<Session>,
    /// Naechster Versuch; `None` = auf "Verbinden" warten
    retry: Option<Instant>,
    voice: Voice,
    sent: Option<Voice>,
}

pub fn start(events: Sender<Event>) -> (Sender<Cmd>, JoinHandle<()>) {
    let (tx, rx) = channel();
    let worker = Worker {
        events,
        credentials: None,
        tokens: None,
        ask: false,
        session: None,
        retry: None,
        voice: Voice::new(Status::Connecting),
        sent: None,
    };
    (tx, std::thread::spawn(move || worker.run(rx)))
}

fn text(v: &Value) -> &str {
    v.as_str().unwrap_or("")
}

fn flag(v: &Value) -> bool {
    v.as_bool().unwrap_or(false)
}

fn volume(v: &Value) -> Option<i64> {
    Some((v.as_f64()?.round() as i64).clamp(0, MAX_VOLUME))
}

fn display_name(user: &Value) -> &str {
    [&user["global_name"], &user["username"]]
        .into_iter()
        .map(text)
        .find(|s| !s.is_empty())
        .unwrap_or("?")
}

fn person(state: &Value) -> Option<Person> {
    let user = &state["user"];
    let id = user["id"].as_str()?.to_string();
    let name = Some(text(&state["nick"])).filter(|n| !n.is_empty());
    let voice = &state["voice_state"];
    let silent = ["self_mute", "mute", "self_deaf", "deaf", "suppress"];
    Some(Person {
        id,
        name: name.unwrap_or_else(|| display_name(user)).to_string(),
        avatar: web::avatar_path(user),
        volume: volume(&state["volume"]).unwrap_or(100),
        muted: flag(&state["mute"]),
        silent: silent.iter().any(|k| flag(&voice[*k])),
        speaking: false,
    })
}

impl Session {
    /// Sucht ein laufendes Discord, das die Client-ID annimmt.
    fn open(id: &str) -> Result<Session, End> {
        for n in 0..pipe::INSTANCES {
            let Some(mut pipe) = Pipe::open(n) else {
                continue;
            };
            let hello = json!({"v": 1, "client_id": id});
            if pipe.send(pipe::HANDSHAKE, &hello).is_err() {
                continue;
            }
            let start = Instant::now();
            while start.elapsed() < HANDSHAKE_TIME {
                match pipe.receive() {
                    Ok(Some((pipe::FRAME, v))) if v["evt"] == "READY" => {
                        return Ok(Session {
                            pipe,
                            count: 0,
                            requests: HashMap::new(),
                            deadline: None,
                            own_id: String::new(),
                            channel: None,
                            deafened: false,
                            pending: HashMap::new(),
                        })
                    }
                    Ok(Some((pipe::CLOSE, v))) if v["code"] == 4000 => {
                        return Err(End::Stop(Status::Failed("bad_id", String::new())))
                    }
                    Ok(Some((pipe::CLOSE, _))) | Err(_) => break,
                    Ok(Some(_)) => {}
                    Ok(None) => std::thread::sleep(POLL),
                }
            }
        }
        Err(End::Lost)
    }

    fn send(&mut self, mut message: Value, request: Option<Request>) -> io::Result<()> {
        self.count += 1;
        let nonce = self.count.to_string();
        message["nonce"] = json!(nonce);
        if let Some(r) = request {
            self.requests.insert(nonce, r);
        }
        self.pipe.send(pipe::FRAME, &message)
    }

    fn command(&mut self, cmd: &str, args: Value, request: Option<Request>) -> io::Result<()> {
        self.send(json!({"cmd": cmd, "args": args}), request)
    }

    fn authorize(&mut self, id: &str) -> io::Result<()> {
        self.deadline = Some(Instant::now() + CONSENT_TIME);
        let args = json!({"client_id": id, "scopes": SCOPES});
        self.command("AUTHORIZE", args, Some(Request::Authorize))
    }

    fn authenticate(&mut self, token: &str, refreshed: bool) -> io::Result<()> {
        self.deadline = Some(Instant::now() + ANSWER_TIME);
        let request = Request::Authenticate { refreshed };
        self.command(
            "AUTHENTICATE",
            json!({"access_token": token}),
            Some(request),
        )
    }

    fn ask_channel(&mut self) -> io::Result<()> {
        let request = Some(Request::Channel);
        self.command("GET_SELECTED_VOICE_CHANNEL", json!({}), request)
    }

    /// Meldungen des neuen Kanals abonnieren und die des alten abbestellen.
    fn follow(&mut self, channel: Option<String>) -> io::Result<()> {
        let old = std::mem::replace(&mut self.channel, channel.clone());
        for (cmd, id) in [("UNSUBSCRIBE", old), ("SUBSCRIBE", channel)] {
            let Some(id) = id else { continue };
            for evt in CHANNEL_EVENTS {
                let args = json!({"channel_id": id});
                self.send(json!({"cmd": cmd, "evt": evt, "args": args}), None)?;
            }
        }
        Ok(())
    }

    /// Hat das Plugin fuer diese Person etwas gesetzt, das Discord noch nicht bestaetigt hat?
    fn busy(&self, id: &str) -> bool {
        self.pending.contains_key(id) || self.in_flight(id)
    }

    fn in_flight(&self, id: &str) -> bool {
        self.requests
            .values()
            .any(|r| matches!(r, Request::Person(_, p) if p == id))
    }

    /// Je Person ist immer nur eine Aenderung unterwegs. Beim schnellen Drehen werden die
    /// Schritte dazwischen zusammengefasst.
    fn flush(&mut self, people: &[Person]) -> io::Result<()> {
        let ids: Vec<String> = self
            .pending
            .keys()
            .filter(|id| !self.in_flight(id))
            .cloned()
            .collect();
        for id in ids {
            let change = self.pending.remove(&id);
            let (Some(change), Some(p)) = (change, people.iter().find(|p| p.id == id)) else {
                continue;
            };
            let mut args = json!({"user_id": id});
            if change.volume {
                args["volume"] = json!(p.volume);
            }
            if change.mute {
                args["mute"] = json!(p.muted);
            }
            let request = Request::Person(change.ctx, id);
            self.command("SET_USER_VOICE_SETTINGS", args, Some(request))?;
        }
        Ok(())
    }
}

impl Voice {
    fn update(&mut self, mut new: Person, busy: bool) {
        match self.people.iter_mut().find(|p| p.id == new.id) {
            Some(old) => {
                new.speaking = old.speaking && !new.silent;
                if busy {
                    (new.volume, new.muted) = (old.volume, old.muted);
                }
                *old = new;
            }
            None => self.people.push(new),
        }
    }

    /// `None`, wenn die Person nicht (mehr) da ist, sonst was sich geaendert hat.
    fn change(&mut self, id: &str, change: Change) -> Option<(bool, bool)> {
        let p = self.people.iter_mut().find(|p| p.id == id)?;
        let before = (p.volume, p.muted);
        match change {
            Change::Volume(delta) => {
                p.volume = p.volume.saturating_add(delta).clamp(0, MAX_VOLUME);
                p.muted &= delta <= 0;
            }
            Change::ResetVolume => (p.volume, p.muted) = (100, false),
            Change::ToggleMute => p.muted = !p.muted,
        }
        Some((p.volume != before.0, p.muted != before.1))
    }
}

impl Worker {
    fn run(mut self, rx: Receiver<Cmd>) {
        loop {
            match rx.recv_timeout(POLL) {
                Ok(cmd) => {
                    let mut result = self.handle(cmd);
                    // Alles Wartende zuerst, damit schnelles Drehen zusammengefasst wird
                    while let (Ok(()), Ok(cmd)) = (&result, rx.try_recv()) {
                        result = self.handle(cmd);
                    }
                    self.check(result);
                }
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => return,
            }
            if self.session.is_some() {
                let result = self.receive();
                self.check(result);
            } else if self.retry.is_some_and(|at| at <= Instant::now()) {
                self.retry = None;
                let result = self.connect();
                self.check(result);
            }
            self.publish();
        }
    }

    fn publish(&mut self) {
        if self.sent.as_ref() != Some(&self.voice) {
            self.sent = Some(self.voice.clone());
            let _ = self.events.send(Event::Voice(self.voice.clone()));
        }
    }

    fn status(&mut self, status: Status) {
        self.voice.status = status;
        self.publish();
    }

    fn check(&mut self, result: Result<(), End>) {
        let Err(end) = result else { return };
        self.session = None;
        let (status, wait) = match end {
            End::Lost => (Status::Offline, Some(RETRY)),
            End::Wait(status, wait) => (status, Some(wait)),
            End::Stop(status) => {
                self.ask = false;
                (status, None)
            }
        };
        self.voice = Voice::new(status);
        self.retry = wait.map(|w| Instant::now() + w);
    }

    fn save(&mut self, tokens: Option<Tokens>) {
        self.tokens = tokens;
        let _ = self.events.send(Event::Tokens(self.tokens.clone()));
    }

    fn connect(&mut self) -> Result<(), End> {
        let Some(c) = &self.credentials else {
            return Err(End::Stop(Status::Setup));
        };
        if !self.ask && self.tokens.is_none() {
            return Err(End::Stop(Status::Login));
        }
        let mut session = Session::open(&c.id)?;
        let status = match &self.tokens {
            Some(t) if !self.ask => {
                session.authenticate(&t.access, false)?;
                Status::Connecting
            }
            _ => {
                session.authorize(&c.id)?;
                Status::Consent
            }
        };
        self.session = Some(session);
        self.status(status);
        Ok(())
    }

    fn handle(&mut self, cmd: Cmd) -> Result<(), End> {
        match cmd {
            Cmd::Load(credentials, tokens) => {
                (self.credentials, self.tokens) = (credentials, tokens);
                self.retry = Some(Instant::now());
            }
            Cmd::Login(c) => {
                let same = self.credentials.as_ref() == Some(&c);
                if same && matches!(self.voice.status, Status::Ready(_) | Status::Consent) {
                    return Ok(());
                }
                self.credentials = Some(c);
                self.session = None;
                self.ask = true;
                self.voice = Voice::new(Status::Connecting);
                self.retry = Some(Instant::now());
            }
            Cmd::Microphone(ctx, wanted) => {
                let (Some(session), Some(now)) = (&mut self.session, self.voice.muted) else {
                    let _ = self.events.send(Event::Alert(ctx));
                    return Ok(());
                };
                let muted = wanted.unwrap_or(!now);
                let mut args = json!({"mute": muted});
                if !muted && session.deafened {
                    // Mit ausgeschaltetem Ton bleibt in Discord auch das Mikrofon aus
                    args["deaf"] = json!(false);
                }
                self.voice.muted = Some(muted);
                let request = Some(Request::Microphone(ctx));
                session.command("SET_VOICE_SETTINGS", args, request)?;
            }
            Cmd::Person(ctx, id, change) => {
                let done = self.voice.change(&id, change);
                let (Some(session), Some((volume, mute))) = (&mut self.session, done) else {
                    let _ = self.events.send(Event::Alert(ctx));
                    return Ok(());
                };
                if volume || mute {
                    let p = session.pending.entry(id).or_insert(Pending {
                        ctx: String::new(),
                        volume: false,
                        mute: false,
                    });
                    p.ctx = ctx;
                    p.volume |= volume;
                    p.mute |= mute;
                }
            }
        }
        Ok(())
    }

    fn receive(&mut self) -> Result<(), End> {
        while let Some(session) = &mut self.session {
            match session.pipe.receive()? {
                Some((pipe::FRAME, v)) => self.message(&v)?,
                Some((pipe::PING, v)) => session.pipe.send(pipe::PONG, &v)?,
                Some((pipe::CLOSE, _)) => return Err(End::Lost),
                Some(_) => {}
                None => break,
            }
        }
        let Some(session) = &mut self.session else {
            return Ok(());
        };
        if session.deadline.is_some_and(|d| d <= Instant::now()) {
            // Niemand hat zugestimmt: nicht von selbst noch einmal fragen
            return Err(if self.ask {
                End::Stop(Status::Login)
            } else {
                End::Lost
            });
        }
        session.flush(&self.voice.people)?;
        Ok(())
    }

    fn message(&mut self, v: &Value) -> Result<(), End> {
        let Some(session) = &mut self.session else {
            return Ok(());
        };
        let data = &v["data"];
        let failed = v["evt"] == "ERROR";
        if v["cmd"] == "DISPATCH" {
            return self.dispatch(text(&v["evt"]), data);
        }
        match session.requests.remove(text(&v["nonce"])) {
            Some(Request::Authorize) if failed => {
                let why = text(&data["message"]);
                let code = if why.contains("access_denied") {
                    "denied"
                } else {
                    "rejected"
                };
                Err(End::Stop(Status::Failed(code, why.into())))
            }
            Some(Request::Authorize) => self.exchange(text(&data["code"])),
            Some(Request::Authenticate { refreshed }) if failed => {
                self.renew(refreshed, data["code"].as_i64() == Some(INVALID_TOKEN))
            }
            Some(Request::Authenticate { .. }) => {
                self.ask = false;
                session.deadline = None;
                session.own_id = text(&data["user"]["id"]).into();
                for evt in ["VOICE_SETTINGS_UPDATE", "VOICE_CHANNEL_SELECT"] {
                    session.send(json!({"cmd": "SUBSCRIBE", "evt": evt, "args": {}}), None)?;
                }
                session.command("GET_VOICE_SETTINGS", json!({}), None)?;
                session.ask_channel()?;
                self.voice.status = Status::Ready(display_name(&data["user"]).into());
                Ok(())
            }
            Some(Request::Channel) if failed => Ok(()),
            Some(Request::Channel) => self.channel(data),
            Some(Request::Microphone(ctx)) if failed => {
                let _ = self.events.send(Event::Alert(ctx));
                session.command("GET_VOICE_SETTINGS", json!({}), None)?;
                Ok(())
            }
            Some(Request::Person(ctx, _)) if failed => {
                let _ = self.events.send(Event::Alert(ctx));
                session.ask_channel()?;
                Ok(())
            }
            Some(Request::Person(_, id)) => {
                if !session.busy(&id) {
                    if let Some(p) = self.voice.people.iter_mut().find(|p| p.id == id) {
                        p.volume = volume(&data["volume"]).unwrap_or(p.volume);
                        p.muted = data["mute"].as_bool().unwrap_or(p.muted);
                    }
                }
                Ok(())
            }
            _ if v["cmd"] == "GET_VOICE_SETTINGS" && !failed => {
                self.settings(data);
                Ok(())
            }
            _ => Ok(()),
        }
    }

    fn dispatch(&mut self, event: &str, data: &Value) -> Result<(), End> {
        let Some(session) = &mut self.session else {
            return Ok(());
        };
        let speaking = |voice: &mut Voice, on: bool| {
            let id = text(&data["user_id"]);
            if let Some(p) = voice.people.iter_mut().find(|p| p.id == id) {
                p.speaking = on;
            }
        };
        match event {
            "VOICE_SETTINGS_UPDATE" => self.settings(data),
            "VOICE_CHANNEL_SELECT" if data["channel_id"].is_null() => {
                self.channel(&Value::Null)?;
            }
            "VOICE_CHANNEL_SELECT" => session.ask_channel()?,
            "VOICE_STATE_CREATE" | "VOICE_STATE_UPDATE" => {
                if let Some(p) = person(data).filter(|p| p.id != session.own_id) {
                    let busy = session.busy(&p.id);
                    // Ein spaetes UPDATE darf niemanden zurueckholen, der schon weg ist
                    if event.ends_with("CREATE") || self.voice.people.iter().any(|o| o.id == p.id) {
                        self.voice.update(p, busy);
                    }
                }
            }
            "VOICE_STATE_DELETE" => {
                let id = text(&data["user"]["id"]);
                if id == session.own_id {
                    // Ob man den Kanal nur gewechselt hat, weiss Discord
                    session.ask_channel()?;
                } else {
                    self.voice.people.retain(|p| p.id != id);
                    session.pending.remove(id);
                }
            }
            "SPEAKING_START" => speaking(&mut self.voice, true),
            "SPEAKING_STOP" => speaking(&mut self.voice, false),
            _ => {}
        }
        Ok(())
    }

    fn settings(&mut self, data: &Value) {
        if let Some(session) = &mut self.session {
            session.deafened = flag(&data["deaf"]);
            self.voice.muted = Some(flag(&data["mute"]) || session.deafened);
        }
    }

    fn channel(&mut self, data: &Value) -> Result<(), End> {
        let Some(session) = &mut self.session else {
            return Ok(());
        };
        let id = data["id"].as_str().map(String::from);
        let changed = id != session.channel;
        self.voice.in_channel = id.is_some();
        if changed {
            self.voice.people.clear();
            session.pending.clear();
            session.follow(id.clone())?;
            if id.is_some() {
                // Wer zwischen Antwort und Abo dazukam, fehlt sonst
                session.ask_channel()?;
            }
        }
        let states = data["voice_states"].as_array().into_iter().flatten();
        let list: Vec<Person> = states
            .filter_map(person)
            .filter(|p| p.id != session.own_id)
            .collect();
        let ids: HashSet<&str> = list.iter().map(|p| p.id.as_str()).collect();
        self.voice.people.retain(|p| ids.contains(p.id.as_str()));
        for p in list {
            let busy = session.busy(&p.id);
            self.voice.update(p, busy);
        }
        Ok(())
    }

    fn login_failed(&mut self, e: LoginError) -> End {
        End::Stop(match e {
            LoginError::Unreachable => Status::Failed("network", String::new()),
            LoginError::BadSecret => Status::Failed("bad_secret", String::new()),
            LoginError::BadRedirect => Status::Failed("bad_redirect", String::new()),
            LoginError::Rejected(why) => Status::Failed("rejected", why),
        })
    }

    fn exchange(&mut self, code: &str) -> Result<(), End> {
        self.status(Status::Connecting);
        let Some(c) = &self.credentials else {
            return Ok(());
        };
        match web::exchange(&c.id, &c.secret, code) {
            Ok(tokens) => {
                self.save(Some(tokens.clone()));
                self.ask = false;
                if let Some(session) = &mut self.session {
                    session.authenticate(&tokens.access, true)?;
                }
                Ok(())
            }
            Err(e) => Err(self.login_failed(e)),
        }
    }

    /// Tokens gelten nur einige Tage und werden dann ohne Rueckfrage erneuert.
    fn renew(&mut self, refreshed: bool, invalid: bool) -> Result<(), End> {
        let (Some(c), Some(t)) = (&self.credentials, &self.tokens) else {
            return Err(End::Stop(Status::Login));
        };
        if refreshed || t.refresh.is_empty() {
            if !invalid {
                return Err(End::Wait(Status::Offline, RETRY_WEB));
            }
            self.save(None);
            return Err(End::Stop(Status::Login));
        }
        match web::refresh(&c.id, &c.secret, &t.refresh) {
            Ok(tokens) => {
                self.save(Some(tokens.clone()));
                if let Some(session) = &mut self.session {
                    session.authenticate(&tokens.access, true)?;
                }
                Ok(())
            }
            Err(LoginError::Unreachable) => Err(End::Wait(Status::Offline, RETRY_WEB)),
            Err(LoginError::Rejected(_)) => {
                self.save(None);
                Err(End::Stop(Status::Login))
            }
            Err(e) => Err(self.login_failed(e)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state(id: &str, volume: Value) -> Value {
        json!({"user": {"id": id, "username": "name", "global_name": "Name"},
               "nick": null, "volume": volume, "mute": false, "voice_state": {"self_mute": true}})
    }

    #[test]
    fn reads_people() {
        let p = person(&state("1", json!(79.6))).unwrap();
        assert_eq!((p.name.as_str(), p.volume, p.silent), ("Name", 80, true));
        assert_eq!(person(&state("1", json!(900))).unwrap().volume, 200);
        assert_eq!(person(&json!({})), None);
    }

    #[test]
    fn changes_volume() {
        let mut v = Voice::new(Status::Offline);
        v.update(person(&state("1", json!(190))).unwrap(), false);
        assert_eq!(v.change("1", Change::Volume(20)), Some((true, false)));
        assert_eq!(v.people[0].volume, 200);
        assert_eq!(v.change("1", Change::Volume(20)), Some((false, false)));
        assert_eq!(v.change("1", Change::ToggleMute), Some((false, true)));
        // Leiser laesst stumm, lauter nicht
        assert_eq!(v.change("1", Change::Volume(-5)), Some((true, false)));
        assert_eq!(v.change("1", Change::Volume(5)), Some((true, true)));
        assert_eq!(v.change("1", Change::ResetVolume), Some((true, false)));
        assert_eq!(v.change("2", Change::ToggleMute), None);
    }

    #[test]
    fn own_changes_win_until_confirmed() {
        let mut v = Voice::new(Status::Offline);
        v.update(person(&state("1", json!(100))).unwrap(), false);
        v.change("1", Change::Volume(10));
        v.update(person(&state("1", json!(100))).unwrap(), true);
        assert_eq!(v.people[0].volume, 110);
        v.update(person(&state("1", json!(50))).unwrap(), false);
        assert_eq!(v.people[0].volume, 50);
    }
}
