//! End-to-End-Test: startet das echte Plugin gegen einen Fake-OpenDeck-WebSocket-Server.
//! Benutzerordner und Claude-Ordner liegen dabei in einem temporaeren Verzeichnis.

use base64::Engine;
use serde_json::{json, Value};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant, SystemTime};
use tungstenite::{accept, Message, WebSocket};

const ACTION: &str = "com.captaincooklp.tokenmeter.usage";

struct Deck {
    ws: WebSocket<TcpStream>,
    plugin: Child,
    home: PathBuf,
}

impl Drop for Deck {
    fn drop(&mut self) {
        let _ = self.plugin.kill();
        let _ = self.plugin.wait();
        let _ = std::fs::remove_dir_all(&self.home);
    }
}

fn temp_home(name: &str) -> PathBuf {
    let home = std::env::temp_dir().join(format!("tokenmeter-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&home);
    std::fs::create_dir_all(&home).unwrap();
    home
}

impl Deck {
    fn start(home: PathBuf) -> Deck {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = l.local_addr().unwrap().port().to_string();
        let plugin = Command::new(env!("CARGO_BIN_EXE_tokenmeter"))
            .args(["-port", &port, "-pluginUUID", "UUID1"])
            .args(["-registerEvent", "registerPlugin"])
            .args(["-info", r#"{"application":{"language":"de"}}"#])
            .env("HOME", &home)
            .env("USERPROFILE", &home)
            .env_remove("CLAUDE_CONFIG_DIR")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        let (s, _) = l.accept().unwrap();
        s.set_read_timeout(Some(Duration::from_secs(20))).unwrap();
        let mut deck = Deck {
            ws: accept(s).unwrap(),
            plugin,
            home,
        };
        let reg = deck.recv();
        assert_eq!(reg["event"], "registerPlugin");
        assert_eq!(reg["uuid"], "UUID1");
        deck
    }

    fn recv(&mut self) -> Value {
        loop {
            if let Message::Text(t) = self.ws.read().unwrap() {
                return serde_json::from_str(t.as_str()).unwrap();
            }
        }
    }

    fn send(&mut self, event: &str, payload: Value) {
        let m =
            json!({"event":event,"action":ACTION,"context":"CTX","device":"D","payload":payload});
        self.ws.send(Message::text(m.to_string())).unwrap();
    }

    /// Naechste Nachricht mit diesem Ereignis.
    fn event(&mut self, name: &str) -> Value {
        loop {
            let m = self.recv();
            if m["event"] == name {
                assert_eq!(m["context"], "CTX");
                return m["payload"].clone();
            }
        }
    }

    /// Naechstes Button-Bild als SVG-Text.
    fn image(&mut self) -> String {
        let p = self.event("setImage");
        let uri = p["image"].as_str().unwrap();
        let b64 = uri.strip_prefix("data:image/svg+xml;base64,").unwrap();
        let raw = base64::engine::general_purpose::STANDARD
            .decode(b64)
            .unwrap();
        String::from_utf8(raw).unwrap()
    }

    fn command(&mut self, cmd: &str) -> Value {
        self.send("sendToPlugin", json!({"cmd":cmd}));
        self.event("sendToPropertyInspector")
    }
}

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap()
        .as_millis() as i64
}

fn write_session(home: &Path, name: &str, percent: Option<f64>) {
    let dir = home.join(".tokenmeter/sessions");
    std::fs::create_dir_all(&dir).unwrap();
    let ms = now_ms();
    let limits = percent.map(|p| json!({"at":ms,"five_hour":{"percent":p,"resetsAt":null}}));
    let data = json!({"version":1,"updatedAt":ms,"lastCost":0,"limits":limits,"context":null,
                      "slots":{((ms / 900_000).to_string()):[1500, 0.5]}});
    std::fs::write(dir.join(name), data.to_string()).unwrap();
}

#[test]
fn shows_usage_and_follows_changes() {
    let home = temp_home("usage");
    let mut deck = Deck::start(home.clone());
    deck.send("willAppear", json!({"settings":{}}));
    assert!(deck.image().contains("Keine Daten"));
    // Nur Kosten bekannt (API-Key)
    write_session(&home, "a.json", None);
    assert!(deck.image().contains("0,50 $"));
    write_session(&home, "b.json", Some(71.0));
    let svg = deck.image();
    assert!(svg.contains(">71%<") && svg.contains("#fdb022"), "{svg}");
    // Unlesbare Datei aendert nichts, der letzte Wert bleibt
    std::fs::write(home.join(".tokenmeter/sessions/b.json"), "{\"versi").unwrap();
    deck.send("didReceiveSettings", json!({"settings":{"view":"tokens"}}));
    assert!(deck.image().contains(">3k<"));
}

#[test]
fn connects_and_disconnects_claude_code() {
    let home = temp_home("connect");
    let mut deck = Deck::start(home.clone());
    let status = deck.command("connect");
    assert_eq!(
        (&status["error"], &status["installed"]),
        (&json!("no_claude"), &json!(false))
    );

    let skills = home.join(".claude/skills");
    std::fs::create_dir_all(skills.join("anderer")).unwrap();
    let status = deck.command("connect");
    assert_eq!(
        (&status["error"], &status["installed"]),
        (&json!(null), &json!(true))
    );
    assert_eq!(status["age"], json!(null));
    let module = std::fs::read_to_string(skills.join("tokenmeter/hooks/register.js")).unwrap();
    assert!(module.contains("session.measure"));

    let status = deck.command("disconnect");
    assert_eq!(status["installed"], json!(false));
    assert!(!skills.join("tokenmeter").exists());
    assert!(skills.join("anderer").exists());
}

#[test]
fn updates_an_installed_mod_on_start() {
    let home = temp_home("update");
    let hooks = home.join(".claude/skills/tokenmeter/hooks");
    let manifest = home.join(".claude/skills/tokenmeter/.claude-plugin");
    std::fs::create_dir_all(&hooks).unwrap();
    std::fs::create_dir_all(&manifest).unwrap();
    for f in [
        hooks.join("register.js"),
        hooks.join("hooks.json"),
        manifest.join("plugin.json"),
    ] {
        std::fs::write(f, "alt").unwrap();
    }
    let mut deck = Deck::start(home);
    deck.command("status");
    let module = std::fs::read_to_string(hooks.join("register.js")).unwrap();
    assert!(module.contains("session.measure"));
}

#[test]
fn key_press_opens_custom_program() {
    let home = temp_home("open");
    let file = home.join("mit leer.txt");
    let (path, args) = if cfg!(windows) {
        (
            std::env::var("ComSpec").unwrap(),
            format!("/c echo x> \"{}\"", file.display()),
        )
    } else {
        ("touch".to_string(), format!("\"{}\"", file.display()))
    };
    let mut deck = Deck::start(home);
    deck.send(
        "willAppear",
        json!({"settings":{"target":"custom","path":path,"args":args}}),
    );
    deck.image();
    deck.send("keyDown", json!({}));
    let start = Instant::now();
    while !file.exists() {
        assert!(start.elapsed() < Duration::from_secs(15), "nicht gestartet");
        std::thread::sleep(Duration::from_millis(50));
    }

    // Ein leeres Programm meldet einen Fehler
    deck.send(
        "didReceiveSettings",
        json!({"settings":{"target":"custom"}}),
    );
    deck.send("keyDown", json!({}));
    deck.event("showAlert");
    assert_eq!(deck.command("test")["error"], "open");
}
