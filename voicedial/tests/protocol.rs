//! End-to-End-Test: startet das echte Plugin zwischen einem Fake-OpenDeck (WebSocket), einem
//! Fake-Discord (Pipe oder Unix-Socket wie beim echten) und einem kleinen Webserver.

use base64::Engine;
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Cursor, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tungstenite::{accept, Message, WebSocket};

const ID: &str = "123456789012345678";
const WRONG_ID: &str = "999999999999999999";
const OWN: &str = "100000000000000001";
const LIMIT: Duration = Duration::from_secs(20);

/// Serverseite der lokalen Verbindung
#[cfg(not(windows))]
mod local {
    use std::io::{self, Read};
    use std::os::unix::net::{UnixListener, UnixStream};
    use std::time::Duration;

    pub type Stream = UnixStream;
    pub struct Server(UnixListener);

    pub fn prefix(n: usize) -> String {
        let name = format!("voicedial-{}-{n}-", std::process::id());
        std::env::temp_dir().join(name).display().to_string()
    }

    impl Server {
        pub fn new(name: &str) -> Server {
            let _ = std::fs::remove_file(name);
            Server(UnixListener::bind(name).unwrap())
        }

        pub fn accept(&self) -> Stream {
            let s = self.0.accept().unwrap().0;
            s.set_read_timeout(Some(Duration::from_millis(2))).unwrap();
            s
        }
    }

    pub fn read(s: &mut Stream, buffer: &mut [u8]) -> io::Result<usize> {
        s.read(buffer)
    }
}

#[cfg(windows)]
mod local {
    use std::fs::File;
    use std::io::{self, Read};
    use std::os::windows::io::{AsRawHandle, FromRawHandle};
    use windows::core::HSTRING;
    use windows::Win32::Foundation::HANDLE;
    use windows::Win32::Storage::FileSystem::PIPE_ACCESS_DUPLEX;
    use windows::Win32::System::Pipes::{
        ConnectNamedPipe, CreateNamedPipeW, PeekNamedPipe, PIPE_TYPE_BYTE,
    };

    pub type Stream = File;
    pub struct Server(HSTRING);

    pub fn prefix(n: usize) -> String {
        format!(r"\\.\pipe\voicedial-{}-{n}-", std::process::id())
    }

    impl Server {
        pub fn new(name: &str) -> Server {
            Server(name.into())
        }

        pub fn accept(&self) -> Stream {
            unsafe {
                let pipe = CreateNamedPipeW(
                    &self.0,
                    PIPE_ACCESS_DUPLEX,
                    PIPE_TYPE_BYTE,
                    8,
                    65536,
                    65536,
                    0,
                    None,
                );
                assert!(!pipe.is_invalid());
                // Schlaegt fehl, wenn das Plugin schon verbunden ist; dann passt es auch.
                let _ = ConnectNamedPipe(pipe, None);
                File::from_raw_handle(pipe.0)
            }
        }
    }

    pub fn read(s: &mut Stream, buffer: &mut [u8]) -> io::Result<usize> {
        let mut available = 0;
        let pipe = HANDLE(s.as_raw_handle());
        unsafe { PeekNamedPipe(pipe, None, 0, None, Some(&mut available), None)? };
        if available == 0 {
            std::thread::sleep(std::time::Duration::from_millis(2));
            return Err(io::ErrorKind::WouldBlock.into());
        }
        let n = buffer.len().min(available as usize);
        s.read(&mut buffer[..n])
    }
}

/// Was das Fake-Discord weiss; die Tests duerfen es jederzeit aendern.
#[derive(Default)]
struct State {
    muted: bool,
    deaf: bool,
    channel: Option<&'static str>,
    people: Vec<Value>,
    /// Gueltiges Zugangstoken
    token: &'static str,
    deny: bool,
    /// Alle Anfragen des Plugins
    log: Vec<Value>,
}

enum Push {
    Event(&'static str, Value),
    Quit,
}

struct Discord {
    state: Arc<Mutex<State>>,
    push: Sender<Push>,
    prefix: String,
}

fn someone(id: &str, name: &str) -> Value {
    json!({"nick": name, "volume": 100, "mute": false, "pan": {"left": 1.0, "right": 1.0},
           "voice_state": {"mute": false, "deaf": false, "self_mute": false, "self_deaf": false, "suppress": false},
           "user": {"id": id, "username": name, "avatar": "abc"}})
}

fn write_frame(s: &mut local::Stream, kind: u32, v: &Value) {
    let body = v.to_string();
    let mut frame = kind.to_le_bytes().to_vec();
    frame.extend((body.len() as u32).to_le_bytes());
    frame.extend(body.as_bytes());
    // In zwei Teilen, das Plugin muss sie wieder zusammensetzen
    let (a, b) = frame.split_at(frame.len() / 2);
    let _ = s.write_all(a);
    let _ = s.flush();
    let _ = s.write_all(b);
}

fn answer(state: &Mutex<State>, v: &Value) -> Vec<Value> {
    let mut st = state.lock().unwrap();
    st.log.push(v.clone());
    let args = &v["args"];
    let reply =
        |data: Value| json!({"cmd": v["cmd"], "evt": null, "nonce": v["nonce"], "data": data});
    let error = |code: i64, message: &str| {
        json!({"cmd": v["cmd"], "evt": "ERROR", "nonce": v["nonce"],
               "data": {"code": code, "message": message}})
    };
    vec![match v["cmd"].as_str().unwrap() {
        "AUTHORIZE" if st.deny => error(5000, "OAuth2 Error: access_denied: denied"),
        "AUTHORIZE" => reply(json!({"code": "code1"})),
        "AUTHENTICATE" if args["access_token"] != st.token => error(4009, "Invalid token"),
        "AUTHENTICATE" => {
            reply(json!({"user": {"id": OWN, "username": "ich", "global_name": "Ich"}}))
        }
        "GET_VOICE_SETTINGS" => reply(json!({"mute": st.muted, "deaf": st.deaf})),
        "SET_VOICE_SETTINGS" => {
            st.muted = args["mute"].as_bool().unwrap_or(st.muted);
            st.deaf = args["deaf"].as_bool().unwrap_or(st.deaf);
            let data = json!({"mute": st.muted, "deaf": st.deaf});
            let event = json!({"cmd": "DISPATCH", "evt": "VOICE_SETTINGS_UPDATE", "data": data});
            return vec![reply(data), event];
        }
        "GET_SELECTED_VOICE_CHANNEL" => reply(match st.channel {
            Some(id) => json!({"id": id, "name": "Kanal", "voice_states": st.people}),
            None => Value::Null,
        }),
        "SET_USER_VOICE_SETTINGS" => {
            let p = st
                .people
                .iter_mut()
                .find(|p| p["user"]["id"] == args["user_id"])
                .unwrap();
            for k in ["volume", "mute"] {
                if !args[k].is_null() {
                    p[k] = args[k].clone();
                }
            }
            let data =
                json!({"user_id": args["user_id"], "volume": p["volume"], "mute": p["mute"]});
            drop(st);
            // Beim schnellen Drehen kommen waehrenddessen weitere Schritte
            std::thread::sleep(Duration::from_millis(100));
            reply(data)
        }
        _ => reply(json!({"evt": v["evt"]})),
    }]
}

fn serve(mut s: local::Stream, state: &Mutex<State>, push: &Receiver<Push>) {
    let mut buffer = Vec::new();
    let mut chunk = [0; 4096];
    loop {
        for p in push.try_iter() {
            match p {
                Push::Event(evt, data) => write_frame(
                    &mut s,
                    1,
                    &json!({"cmd": "DISPATCH", "evt": evt, "data": data}),
                ),
                Push::Quit => return,
            }
        }
        match local::read(&mut s, &mut chunk) {
            Ok(0) => return,
            Ok(n) => buffer.extend(&chunk[..n]),
            Err(e)
                if matches!(
                    e.kind(),
                    std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                ) => {}
            Err(_) => return,
        }
        while buffer.len() >= 8 {
            let n = |i: usize| u32::from_le_bytes(buffer[i..i + 4].try_into().unwrap());
            let (kind, end) = (n(0), 8 + n(4) as usize);
            if buffer.len() < end {
                break;
            }
            let v: Value = serde_json::from_slice(&buffer[8..end]).unwrap();
            buffer.drain(..end);
            if kind == 0 {
                if v["client_id"] == WRONG_ID {
                    let why = json!({"code": 4000, "message": "Invalid Client ID"});
                    write_frame(&mut s, 2, &why);
                    std::thread::sleep(Duration::from_millis(200));
                    return;
                }
                let ready = json!({"cmd": "DISPATCH", "evt": "READY", "data": {"v": 1}});
                write_frame(&mut s, 1, &ready);
                continue;
            }
            for a in answer(state, &v) {
                write_frame(&mut s, 1, &a);
            }
        }
    }
}

impl Discord {
    fn start() -> Discord {
        static COUNT: AtomicUsize = AtomicUsize::new(0);
        let prefix = local::prefix(COUNT.fetch_add(1, Ordering::SeqCst));
        let state = Arc::new(Mutex::new(State {
            token: "access1",
            ..Default::default()
        }));
        let (push, rx) = channel();
        // Nummer 1 statt 0: Das Plugin muss alle durchprobieren
        let server = local::Server::new(&format!("{prefix}1"));
        let shared = state.clone();
        std::thread::spawn(move || loop {
            serve(server.accept(), &shared, &rx);
        });
        Discord {
            state,
            push,
            prefix,
        }
    }

    fn set(&self, change: impl FnOnce(&mut State)) {
        change(&mut self.state.lock().unwrap());
    }

    fn event(&self, evt: &'static str, data: Value) {
        self.push.send(Push::Event(evt, data)).unwrap();
    }

    /// Alle bisherigen Anfragen dieser Art
    fn requests(&self, cmd: &str) -> Vec<Value> {
        let st = self.state.lock().unwrap();
        st.log.iter().filter(|v| v["cmd"] == cmd).cloned().collect()
    }

    fn wait(&self, what: &str, done: impl Fn(&State) -> bool) {
        let start = Instant::now();
        while !done(&self.state.lock().unwrap()) {
            assert!(start.elapsed() < LIMIT, "fehlt: {what}");
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    /// Mit Mia und Jonas im Kanal, man selbst steht auch in der Liste.
    fn with_people() -> Discord {
        let d = Discord::start();
        d.set(|s| {
            s.channel = Some("55");
            s.people = vec![
                someone(OWN, "Ich"),
                someone("2", "Mia"),
                someone("3", "Jonas"),
            ];
        });
        d
    }
}

/// Token-Schnittstelle und Profilbilder von Discord
fn web() -> String {
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}", l.local_addr().unwrap());
    let mut png = Cursor::new(Vec::new());
    image::RgbImage::from_pixel(64, 64, image::Rgb([200, 0, 0]))
        .write_to(&mut png, image::ImageFormat::Png)
        .unwrap();
    std::thread::spawn(move || {
        for s in l.incoming() {
            let mut s = s.unwrap();
            let mut reader = BufReader::new(s.try_clone().unwrap());
            let mut first = String::new();
            let _ = reader.read_line(&mut first);
            let mut length = 0;
            loop {
                let mut line = String::new();
                if reader.read_line(&mut line).unwrap_or(0) == 0 || line == "\r\n" {
                    break;
                }
                if let Some(n) = line.to_lowercase().strip_prefix("content-length:") {
                    length = n.trim().parse().unwrap();
                }
            }
            let mut form = vec![0; length];
            reader.read_exact(&mut form).unwrap();
            let form = String::from_utf8(form).unwrap();
            let has = |s: &str| form.split('&').any(|f| f == s);
            let (status, body) = if first.starts_with("GET /avatars/") {
                ("200 OK", png.get_ref().clone())
            } else if !first.starts_with("POST /api/oauth2/token ") {
                ("404 Not Found", Vec::new())
            } else {
                let (status, v) = if !has("client_secret=geheim") {
                    ("401 Unauthorized", json!({"error": "invalid_client"}))
                } else if has("grant_type=authorization_code")
                    && has("code=code1")
                    && has("redirect_uri=http%3A%2F%2Flocalhost")
                {
                    (
                        "200 OK",
                        json!({"access_token": "access1", "refresh_token": "refresh1"}),
                    )
                } else if has("grant_type=refresh_token") && has("refresh_token=refresh1") {
                    (
                        "200 OK",
                        json!({"access_token": "access2", "refresh_token": "refresh2"}),
                    )
                } else {
                    ("400 Bad Request", json!({"error": "invalid_grant"}))
                };
                (status, v.to_string().into_bytes())
            };
            let _ = write!(
                s,
                "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                body.len()
            );
            let _ = s.write_all(&body);
        }
    });
    address
}

struct Plugin {
    ws: WebSocket<TcpStream>,
    child: Child,
}

impl Drop for Plugin {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn saved(access: &str, refresh: &str) -> Value {
    json!({"clientId": ID, "clientSecret": "geheim", "accessToken": access, "refreshToken": refresh})
}

impl Plugin {
    fn start(discord: &Discord, global: Value) -> Self {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = l.local_addr().unwrap().port().to_string();
        let web = web();
        let child = Command::new(env!("CARGO_BIN_EXE_voicedial"))
            .args(["-port", &port, "-pluginUUID", "UUID1"])
            .args(["-registerEvent", "registerPlugin", "-info"])
            .arg(r#"{"application":{"language":"de"}}"#)
            .env("VOICEDIAL_IPC", &discord.prefix)
            .env("VOICEDIAL_API", &web)
            .env("VOICEDIAL_CDN", &web)
            .stdout(Stdio::null())
            .spawn()
            .unwrap();
        let (s, _) = l.accept().unwrap();
        s.set_read_timeout(Some(LIMIT)).unwrap();
        let mut p = Plugin {
            ws: accept(s).unwrap(),
            child,
        };
        let reg = p.next("Anmeldung");
        assert_eq!(reg, json!({"event": "registerPlugin", "uuid": "UUID1"}));
        let ask = p.next("Einstellungen");
        assert_eq!(
            ask,
            json!({"event": "getGlobalSettings", "context": "UUID1"})
        );
        let msg = json!({"event": "didReceiveGlobalSettings", "payload": {"settings": global}});
        p.ws.send(Message::text(msg.to_string())).unwrap();
        p
    }

    fn next(&mut self, wanted: &str) -> Value {
        loop {
            match self.ws.read() {
                Ok(Message::Text(t)) => return serde_json::from_str(t.as_str()).unwrap(),
                Ok(_) => {}
                Err(e) => panic!("warte auf {wanted}: {e}"),
            }
        }
    }

    /// Kontexte heissen wie die Aktion, dahinter optional eine Nummer: "person#2"
    fn send(&mut self, event: &str, ctx: &str, payload: Value) {
        let action = ctx.split('#').next().unwrap();
        let msg = json!({"event": event, "context": ctx, "device": "D", "payload": payload,
                         "action": format!("io.github.captaincooklp.voicedial.{action}")});
        self.ws.send(Message::text(msg.to_string())).unwrap();
    }

    fn appear(&mut self, ctx: &str, settings: Value) {
        let controller = if ctx == "dial" { "Encoder" } else { "Keypad" };
        self.send(
            "willAppear",
            ctx,
            json!({"settings": settings, "controller": controller}),
        );
    }

    fn find(&mut self, wanted: &str, test: impl Fn(&Value) -> bool) -> Value {
        let start = Instant::now();
        loop {
            let m = self.next(wanted);
            if test(&m) {
                return m;
            }
            assert!(start.elapsed() < LIMIT, "fehlt: {wanted}, zuletzt {m}");
        }
    }

    /// Wartet auf ein Bild dieser Taste, das alle Texte enthaelt.
    fn image(&mut self, ctx: &str, texts: &[&str]) -> String {
        let svg = |m: &Value| {
            let uri = m["payload"]["image"].as_str()?;
            let b64 = uri.strip_prefix("data:image/svg+xml;base64,")?;
            let bytes = base64::engine::general_purpose::STANDARD.decode(b64);
            String::from_utf8(bytes.ok()?).ok()
        };
        let m = self.find(&format!("{ctx}: {texts:?}"), |m| {
            m["event"] == "setImage"
                && m["context"] == ctx
                && svg(m).is_some_and(|s| texts.iter().all(|t| s.contains(t)))
        });
        svg(&m).unwrap()
    }

    /// Wartet, bis der Drehregler diesen Wert oder Hinweis zeigt.
    fn dial(&mut self, text: &str) {
        self.find(&format!("Drehregler: {text}"), |m| {
            let p = &m["payload"];
            m["event"] == "setFeedback"
                && (p["value"]["value"] == text || p["message"]["value"] == text)
        });
    }

    fn status(&mut self, status: &str) -> Value {
        let m = self.find(status, |m| {
            m["event"] == "sendToPropertyInspector" && m["payload"]["status"] == status
        });
        assert!(!m.to_string().contains("geheim"), "Secret verraten: {m}");
        m["payload"].clone()
    }

    fn login(&mut self, id: &str, secret: &str) {
        let payload = json!({"cmd": "login", "clientId": id, "clientSecret": secret});
        self.send("sendToPlugin", "microphone", payload);
    }
}

const GREEN: &str = "#32d583";
const BLUE: &str = "#84adff";

#[test]
fn first_login() {
    let d = Discord::start();
    let mut p = Plugin::start(&d, json!({}));
    p.appear("microphone", json!({}));
    p.image("microphone", &["Einrichten"]);
    p.send("sendToPlugin", "microphone", json!({"cmd": "info"}));
    assert_eq!(p.status("setup")["hasSecret"], false);
    p.login(ID, "geheim");
    assert_eq!(p.status("ready")["detail"], "Ich");
    p.appear("microphone", json!({}));
    p.image("microphone", &[">An<"]);
    let scopes = &d.requests("AUTHORIZE")[0]["args"]["scopes"];
    assert_eq!(
        scopes,
        &json!(["rpc", "identify", "rpc.voice.read", "rpc.voice.write"])
    );
}

#[test]
fn tokens_are_saved_and_renewed() {
    let d = Discord::start();
    let mut p = Plugin::start(&d, json!({"order": "name"}));
    p.login(ID, "geheim");
    let save =
        |m: &Value| m["event"] == "setGlobalSettings" && m["payload"]["accessToken"] != Value::Null;
    let m = p.find("Tokens", save);
    let mut expected = saved("access1", "refresh1");
    expected["order"] = json!("name");
    assert_eq!((&m["context"], &m["payload"]), (&json!("UUID1"), &expected));
    drop(p);

    // Nach Ablauf wird ohne Rueckfrage erneuert
    d.set(|s| s.token = "access2");
    let mut p = Plugin::start(&d, saved("access1", "refresh1"));
    let m = p.find("neue Tokens", save);
    assert_eq!(m["payload"]["refreshToken"], "refresh2");
    p.appear("microphone", json!({}));
    p.image("microphone", &[">An<"]);
    assert_eq!(d.requests("AUTHORIZE").len(), 1);
    drop(p);

    // Zustimmung zurueckgezogen: nicht von selbst fragen, nur anzeigen
    let mut p = Plugin::start(&d, saved("alt", "alt"));
    p.appear("microphone", json!({}));
    p.image("microphone", &["Anmelden"]);
    assert_eq!(d.requests("AUTHORIZE").len(), 1);
}

#[test]
fn failed_logins_are_explained() {
    let d = Discord::start();
    let mut p = Plugin::start(&d, json!({}));
    p.login(WRONG_ID, "geheim");
    p.status("bad_id");
    p.login(ID, "falsch");
    p.status("bad_secret");
    d.set(|s| s.deny = true);
    p.login(ID, "geheim");
    p.status("denied");
    d.set(|s| s.deny = false);
    // Leeres Feld = gespeichertes Secret behalten
    p.login(ID, "");
    p.status("ready");
}

#[test]
fn people_come_and_go() {
    let d = Discord::with_people();
    let mut p = Plugin::start(&d, saved("access1", "refresh1"));
    // Neue Tasten bekommen von selbst den naechsten Platz
    for (ctx, index) in [("person#a", 1), ("person#b", 2), ("person#c", 3)] {
        p.appear(ctx, json!({}));
        let m = p.find("Platz", |m| m["event"] == "setSettings");
        assert_eq!(m["context"], ctx);
        assert_eq!(m["payload"], json!({"index": index}));
    }
    p.appear("person#a", json!({"index": 1}));
    p.image("person#a", &["Mia", "100%", "data:image/png"]);
    p.appear("person#c", json!({"index": 3}));
    p.image("person#c", &["Frei"]);

    d.event("SPEAKING_START", json!({"user_id": "2"}));
    p.image("person#a", &["Mia", GREEN]);
    d.event("SPEAKING_STOP", json!({"user_id": "2"}));
    d.event("VOICE_STATE_CREATE", someone("4", "Lena"));
    p.image("person#c", &["Lena"]);
    // Mia geht, alle ruecken auf
    d.event("VOICE_STATE_DELETE", someone("2", "Mia"));
    p.image("person#c", &["Frei"]);
    p.appear("person#a", json!({"index": 1}));
    p.image("person#a", &["Jonas"]);

    // Anderer Kanal, danach keiner
    d.set(|s| {
        s.channel = Some("66");
        s.people = vec![someone("5", "Tarek")];
    });
    d.event("VOICE_CHANNEL_SELECT", json!({"channel_id": "66"}));
    p.image("person#a", &["Tarek"]);
    d.wait("Abo", |s| {
        let has = |cmd: &str, id: &str| {
            s.log
                .iter()
                .any(|v| v["cmd"] == cmd && v["args"]["channel_id"] == id)
        };
        has("UNSUBSCRIBE", "55") && has("SUBSCRIBE", "66")
    });
    d.set(|s| s.channel = None);
    d.event("VOICE_CHANNEL_SELECT", json!({"channel_id": null}));
    p.image("person#a", &["Frei"]);
    p.send("keyDown", "person#a", json!({}));
    p.find("Warnung", |m| m["event"] == "showAlert");
}

#[test]
fn order_by_name() {
    let d = Discord::with_people();
    let mut p = Plugin::start(&d, saved("access1", "refresh1"));
    p.appear("person", json!({"index": 1}));
    p.image("person", &["Mia"]);
    let question = json!({"cmd": "order", "order": "name", "index": 1});
    p.send("sendToPlugin", "person", question);
    let m = p.find("gespeichert", |m| m["event"] == "setGlobalSettings");
    assert_eq!(m["payload"]["order"], "name");
    p.image("person", &["Jonas"]);
    assert_eq!(p.status("ready")["person"], "Jonas");
}

#[test]
fn dial_controls_the_selected_person() {
    let d = Discord::with_people();
    let mut p = Plugin::start(&d, saved("access1", "refresh1"));
    p.appear("person", json!({"index": 1}));
    p.image("person", &["Mia"]);
    p.appear("dial", json!({"step": 5}));
    p.dial("Person wählen");
    p.send("dialRotate", "dial", json!({"ticks": 1}));
    p.find("Warnung", |m| m["event"] == "showAlert");

    p.send("keyDown", "person", json!({}));
    p.send("keyUp", "person", json!({}));
    p.dial("100%");
    // Zehn schnelle Schritte: Kein Schritt geht verloren, aber nicht jeder wird einzeln gesendet
    for _ in 0..10 {
        p.send("dialRotate", "dial", json!({"ticks": 1}));
    }
    p.dial("150%");
    d.wait("150 %", |s| s.people[1]["volume"] == 150);
    let sent = d.requests("SET_USER_VOICE_SETTINGS");
    assert!(sent.len() < 10, "{} Anfragen", sent.len());
    assert_eq!(sent[0]["args"]["mute"], Value::Null);
    p.appear("person", json!({"index": 1}));
    p.image("person", &["150%", BLUE]);

    p.send("dialDown", "dial", json!({}));
    p.dial("Stumm");
    d.wait("stumm", |s| s.people[1]["mute"] == true);
    // Lauter drehen hebt Stumm auf
    p.send("dialRotate", "dial", json!({"ticks": 20}));
    p.dial("200%");
    d.wait("laut", |s| {
        s.people[1]["mute"] == false && s.people[1]["volume"] == 200
    });

    // In Discord selbst geaendert
    std::thread::sleep(Duration::from_millis(500));
    let mut mia = someone("2", "Mia");
    mia["volume"] = json!(70);
    d.event("VOICE_STATE_UPDATE", mia);
    p.dial("70%");

    // Druecken setzt zurueck, danach endet die Auswahl von selbst
    p.appear("dial", json!({"press": "reset", "clear": 1}));
    p.dial("70%");
    p.send("dialDown", "dial", json!({}));
    p.dial("100%");
    p.dial("Person wählen");
}

#[test]
fn microphone_toggle_and_talk() {
    let d = Discord::start();
    let mut p = Plugin::start(&d, saved("access1", "refresh1"));
    p.appear("microphone", json!({}));
    p.image("microphone", &[">An<"]);
    p.send("keyDown", "microphone", json!({}));
    p.send("keyUp", "microphone", json!({}));
    p.image("microphone", &[">Stumm<"]);
    d.wait("stumm", |s| s.muted);
    // Ton in Discord aus: Einschalten muss auch den Ton wieder anstellen
    d.set(|s| s.deaf = true);
    d.event("VOICE_SETTINGS_UPDATE", json!({"mute": true, "deaf": true}));
    std::thread::sleep(Duration::from_millis(300));
    p.send("keyDown", "microphone", json!({}));
    p.image("microphone", &[">An<"]);
    d.wait("alles an", |s| !s.muted && !s.deaf);

    p.appear("microphone", json!({"press": "talk"}));
    p.send("keyDown", "microphone", json!({}));
    p.send("keyUp", "microphone", json!({}));
    d.wait("losgelassen", |s| s.muted);
    // Plugin endet, waehrend gesprochen wird
    p.send("keyDown", "microphone", json!({}));
    d.wait("spricht", |s| !s.muted);
    p.ws.close(None).unwrap();
    d.wait("nicht offen gelassen", |s| s.muted);
}

#[test]
fn reconnects_after_discord_restart() {
    let d = Discord::with_people();
    let mut p = Plugin::start(&d, saved("access1", "refresh1"));
    p.appear("person", json!({"index": 1}));
    p.appear("dial", json!({}));
    p.image("person", &["Mia"]);
    p.send("keyDown", "person", json!({}));
    p.dial("100%");
    d.push.send(Push::Quit).unwrap();
    p.image("person", &["Getrennt"]);
    p.send("keyDown", "person", json!({}));
    p.find("Warnung", |m| m["event"] == "showAlert");
    p.image("person", &["Mia"]);
}
