//! Eigene Threads fuer alles, was haengen kann (Medien-Apps, Explorer, Netzlaufwerke, Dialoge),
//! damit Tasten und Drehregler immer sofort reagieren.

use crate::cover;
use crate::platform::{self, audio, command::Process, dialog, media, open, screenshot, Flow};
use crate::platform::{OpenInfo, Pick, Session, Shot, ShotError, ShotOk};
use crate::settings::{Kind, MediaKey, OpenMode, Target};
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError, Sender};
use std::time::{Duration, Instant, SystemTime};

const MEDIA_INTERVAL: Duration = Duration::from_millis(500);
const OPEN_INTERVAL: Duration = Duration::from_secs(1);
/// Nach einem Befehl braucht die App einen Moment, bis Windows den neuen Stand meldet.
const SETTLE: Duration = Duration::from_millis(150);

/// So lange darf ein Programm brauchen, bis sein Fenster erscheint.
const STARTING: Duration = Duration::from_secs(5);

pub enum Event {
    Media(Vec<Session>),
    Open(HashMap<Target, OpenInfo>),
    Shot(String, Result<ShotOk, ShotError>),
    /// Antwort an den Property Inspector: Kontext, Aktion, Inhalt
    Reply(String, String, Value),
    /// Befehl fehlgeschlagen: Kontext der Taste
    Alert(String),
}

pub enum MediaCmd {
    /// Gibt es Medien-Tasten? Ohne sie wird Windows nicht abgefragt.
    Watch(bool),
    Press {
        ctx: String,
        app: String,
        key: MediaKey,
    },
}

pub enum OpenCmd {
    Watch(HashSet<Target>),
    Press {
        ctx: String,
        target: Target,
        mode: OpenMode,
    },
}

/// Wartet auf einen Befehl; `None` = Zeit fuer die naechste Abfrage.
fn next<T>(rx: &Receiver<T>, idle: bool, wait: Duration) -> Result<Option<T>, ()> {
    if idle {
        return rx.recv().map(Some).map_err(|_| ());
    }
    match rx.recv_timeout(wait) {
        Ok(cmd) => Ok(Some(cmd)),
        Err(RecvTimeoutError::Timeout) => Ok(None),
        Err(RecvTimeoutError::Disconnected) => Err(()),
    }
}

pub fn media(events: Sender<Event>) -> Sender<MediaCmd> {
    let (tx, rx) = channel();
    std::thread::spawn(move || {
        let mut client = media::Client::new();
        let (mut active, mut wait) = (false, MEDIA_INTERVAL);
        let mut last = None;
        while let Ok(cmd) = next(&rx, !active, wait) {
            wait = MEDIA_INTERVAL;
            match cmd {
                Some(MediaCmd::Watch(on)) => active = on,
                Some(MediaCmd::Press { ctx, app, key }) => {
                    if !client.command(&app, key) {
                        let _ = events.send(Event::Alert(ctx));
                    }
                    wait = SETTLE;
                    continue;
                }
                None => {}
            }
            if active {
                let sessions = client.sessions();
                if last.as_ref() != Some(&sessions) {
                    last = Some(sessions.clone());
                    let _ = events.send(Event::Media(sessions));
                }
            }
        }
    });
    tx
}

/// Geladene Logos: Pfad -> Aenderungszeit der Datei und Bild
#[derive(Default)]
struct Logos(HashMap<String, (SystemTime, Option<String>)>);

impl Logos {
    /// Laedt neu, sobald sich die Datei aendert.
    fn get(&mut self, path: &str) -> Option<String> {
        let modified = std::fs::metadata(path).ok()?.modified().ok()?;
        match self.0.get(path) {
            Some((at, logo)) if *at == modified => logo.clone(),
            _ => {
                let logo = cover::logo(Path::new(path));
                self.0.insert(path.to_string(), (modified, logo.clone()));
                logo
            }
        }
    }
}

pub fn open(events: Sender<Event>) -> Sender<OpenCmd> {
    let (tx, rx) = channel();
    std::thread::spawn(move || {
        let mut client = open::Client::new();
        let mut opened = HashMap::new(); // Ziel -> zuletzt geoeffnet
        let mut targets: HashSet<Target> = HashSet::new();
        let mut logos = Logos::default();
        let mut commands: Vec<(String, Target, Process)> = Vec::new(); // laufende Befehle
        let mut last = None;
        let mut wait = OPEN_INTERVAL;
        while let Ok(cmd) = next(&rx, targets.is_empty() && commands.is_empty(), wait) {
            wait = OPEN_INTERVAL;
            match cmd {
                Some(OpenCmd::Watch(new)) => targets = new,
                Some(OpenCmd::Press { ctx, target, mode }) => {
                    if target.kind == Kind::Command {
                        match Process::start(&target.path, target.window) {
                            Some(p) => commands.push((ctx, target, p)),
                            None => drop(events.send(Event::Alert(ctx))),
                        }
                    } else if !press(&mut client, &mut opened, &target, mode) {
                        let _ = events.send(Event::Alert(ctx));
                    }
                    wait = SETTLE;
                    continue;
                }
                None => {}
            }
            commands.retain_mut(|(ctx, _, process)| match process.finished() {
                None => true,
                Some(ok) => {
                    if !ok {
                        let _ = events.send(Event::Alert(ctx.clone()));
                    }
                    false
                }
            });
            let infos: HashMap<_, _> = targets
                .iter()
                .map(|t| {
                    let mut info = client.info(t);
                    info.running |= commands.iter().any(|(_, c, _)| c == t);
                    info.logo = logos.get(&t.logo);
                    (t.clone(), info)
                })
                .collect();
            if last.as_ref() != Some(&infos) {
                last = Some(infos.clone());
                let _ = events.send(Event::Open(infos));
            }
        }
    });
    tx
}

fn press(
    client: &mut open::Client,
    opened: &mut HashMap<Target, Instant>,
    t: &Target,
    mode: OpenMode,
) -> bool {
    match mode {
        OpenMode::Close => return client.close(t),
        OpenMode::Toggle if client.is_open(t) => return client.close(t),
        OpenMode::Focus if client.is_open(t) => return client.focus(t),
        // Startet noch und zeigt kein Fenster: nicht ein zweites Mal starten.
        OpenMode::Toggle | OpenMode::Focus
            if opened.get(t).is_some_and(|at| at.elapsed() < STARTING)
                && client.info(t).running =>
        {
            return true
        }
        // Sonst oeffnen, auch wenn das Programm ohne Fenster im Infobereich laeuft.
        _ => {}
    }
    opened.insert(t.clone(), Instant::now());
    client.open(t)
}

pub fn screenshot(events: Sender<Event>, ctx: String, shot: Shot) {
    std::thread::spawn(move || {
        if let Some(result) = screenshot::take(&shot) {
            let _ = events.send(Event::Shot(ctx, result));
        }
    });
}

/// Fragen des Property Inspectors. `sessions` ist der zuletzt gemeldete Stand der Medien.
pub fn reply(
    events: Sender<Event>,
    ctx: String,
    action: String,
    question: Value,
    sessions: Vec<Session>,
) {
    std::thread::spawn(move || {
        let kind = Target::from(&question).kind;
        let payload = match question["cmd"].as_str() {
            Some("pick") => {
                let logo = question["field"] == "logo";
                let what = match kind {
                    _ if logo => Pick::Image,
                    _ if action.ends_with(".screenshot") => Pick::Folder,
                    Kind::Folder => Pick::Folder,
                    Kind::Program => Pick::Program,
                    _ => Pick::File,
                };
                match dialog::pick(what) {
                    Some(path) => json!({"picked": path, "field": question["field"]}),
                    None => return,
                }
            }
            Some("info") => match action.rsplit('.').next() {
                Some("media") => media_info(&sessions),
                Some("volume") => audio_info(Flow::Output, &question),
                Some("microphone") => audio_info(Flow::Input, &question),
                Some("open") => {
                    let t = Target::from(&question);
                    json!({
                        "exists": open::exists(&t),
                        "logo": cover::logo(Path::new(&t.logo)).is_some(),
                    })
                }
                Some("screenshot") => json!({
                    "choices": choices(screenshot::monitors()),
                    "folder": screenshot::default_folder().display().to_string(),
                }),
                _ => return,
            },
            _ => return,
        };
        let _ = events.send(Event::Reply(ctx, action, payload));
    });
}

fn choices(list: Vec<platform::Choice>) -> Value {
    list.into_iter()
        .map(|c| json!({"id": c.id, "name": c.name}))
        .collect()
}

fn audio_info(flow: Flow, question: &Value) -> Value {
    let device = question["device"].as_str().unwrap_or("");
    json!({
        "choices": choices(audio::devices(flow)),
        "state": audio::get(flow, device).map(|v| json!({"percent": v.percent, "muted": v.muted})),
    })
}

fn media_info(sessions: &[Session]) -> Value {
    let list: Vec<Value> = sessions
        .iter()
        .map(|s| {
            json!({"id": s.app, "name": app_name(&s.app), "title": s.title,
                   "artist": s.artist, "playing": s.playing})
        })
        .collect();
    json!({"choices": list})
}

/// Lesbarer Name aus der App-Kennung, z. B. "Spotify.exe" oder
/// "SpotifyAB.SpotifyMusic_zpdnekdrzrea0!Spotify".
fn app_name(id: &str) -> String {
    // Firefox meldet statt eines Namens einen Hash seines Installationspfads.
    if id == "308046B0AF4A39CB" {
        return "Firefox".into();
    }
    let (package, app) = id.split_once('!').unwrap_or(("", id));
    let name = if app.eq_ignore_ascii_case("app") && !package.is_empty() {
        let package = package.split('_').next().unwrap_or(package);
        package.rsplit('.').next().unwrap_or(package)
    } else {
        app.rsplit(['\\', '/']).next().unwrap_or(app)
    };
    match name
        .len()
        .checked_sub(4)
        .map(|i| (name.get(..i), name.get(i..)))
    {
        Some((Some(stem), Some(ext))) if ext.eq_ignore_ascii_case(".exe") => stem.to_string(),
        _ => name.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn readable_app_names() {
        for (id, name) in [
            ("Spotify.exe", "Spotify"),
            ("SpotifyAB.SpotifyMusic_zpdnekdrzrea0!Spotify", "Spotify"),
            ("Microsoft.ZuneMusic_8wekyb3d8bbwe!App", "ZuneMusic"),
            ("MSEdge", "MSEdge"),
            ("308046B0AF4A39CB", "Firefox"),
            ("é", "é"),
        ] {
            assert_eq!(app_name(id), name);
        }
    }
}
