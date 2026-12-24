//! End-to-End-Test: startet das echte Plugin gegen einen Fake-OpenDeck-WebSocket-Server
//! und ein nachgebautes Home Assistant.

use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};
use tungstenite::{accept, Message, WebSocket};

const ACTION: &str = "io.github.captaincooklp.glancedial.info";

struct Kill(Child);
impl Drop for Kill {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

struct Deck {
    ws: WebSocket<TcpStream>,
    _plugin: Kill,
}

impl Deck {
    /// `global` = gespeicherte globale Einstellungen (Zugang zu Home Assistant)
    fn start(global: Value) -> Deck {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = l.local_addr().unwrap().port().to_string();
        let child = Command::new(env!("CARGO_BIN_EXE_infoscreen"))
            .args(["-port", &port, "-pluginUUID", "UUID1"])
            .args(["-registerEvent", "registerPlugin"])
            .args(["-info", r#"{"application":{"language":"de"}}"#])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        let plugin = Kill(child);
        let (s, _) = l.accept().unwrap();
        s.set_read_timeout(Some(Duration::from_secs(20))).unwrap();
        let mut deck = Deck {
            ws: accept(s).unwrap(),
            _plugin: plugin,
        };
        let reg = deck.recv();
        assert_eq!(reg["event"], "registerPlugin");
        assert_eq!(reg["uuid"], "UUID1");
        let get = deck.recv();
        assert_eq!(get["event"], "getGlobalSettings");
        assert_eq!(get["context"], "UUID1");
        deck.send("didReceiveGlobalSettings", json!({ "settings": global }));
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

    /// Liest, bis eine Nachricht passt. Messwerte aendern sich nebenbei, deshalb nicht einfach die naechste.
    fn wait(&mut self, what: &str, matches: impl Fn(&Value) -> bool) -> Value {
        let start = Instant::now();
        loop {
            let m = self.recv();
            if matches(&m) {
                return m;
            }
            assert!(start.elapsed() < Duration::from_secs(20), "{what}: {m}");
        }
    }

    /// Alles, was in der Zeit ankommt; bei unveraenderten Werten schickt das Plugin nichts.
    fn collect(&mut self, time: Duration) -> Vec<Value> {
        let start = Instant::now();
        let mut out = Vec::new();
        self.timeout(Duration::from_millis(100));
        while start.elapsed() < time {
            if let Ok(Message::Text(t)) = self.ws.read() {
                out.push(serde_json::from_str(t.as_str()).unwrap());
            }
        }
        self.timeout(Duration::from_secs(20));
        out
    }

    fn timeout(&mut self, t: Duration) {
        self.ws.get_mut().set_read_timeout(Some(t)).unwrap();
    }

    fn page(&mut self, label: &str) -> Value {
        let m = self.wait(label, |m| {
            m["event"] == "setFeedback" && m["payload"]["label"] == label
        });
        assert_eq!(m["context"], "CTX");
        m["payload"].clone()
    }

    fn saved_auto(&mut self) -> bool {
        let m = self.wait("setSettings", |m| m["event"] == "setSettings");
        assert_eq!(m["payload"]["interval"], 1, "andere Werte bleiben erhalten");
        m["payload"]["auto"].as_bool().unwrap()
    }
}

/// Beantwortet /api/states und /api/states/<id>, mit falschem Token kommt 401.
fn home_assistant() -> String {
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", l.local_addr().unwrap());
    std::thread::spawn(move || {
        for stream in l.incoming() {
            let mut stream = stream.unwrap();
            let mut lines = BufReader::new(stream.try_clone().unwrap())
                .lines()
                .map_while(Result::ok)
                .take_while(|l| !l.is_empty());
            let request = lines.next().unwrap_or_default();
            let authorized = lines
                .collect::<Vec<_>>()
                .iter()
                .any(|h| h.eq_ignore_ascii_case("authorization: Bearer geheim"));
            let plug = json!({"entity_id":"sensor.pc_power","state":"142.6","attributes":
                {"friendly_name":"PC-Steckdose","unit_of_measurement":"W","device_class":"power"}});
            let other = json!({"entity_id":"sensor.temp","state":"21","attributes":{"unit_of_measurement":"°C"}});
            let (status, body) = match request.split(' ').nth(1).unwrap_or("") {
                _ if !authorized => ("401 Unauthorized", json!({})),
                "/api/states" => ("200 OK", json!([other, plug])),
                "/api/states/sensor.pc_power" => ("200 OK", plug),
                _ => ("404 Not Found", json!({})),
            };
            let body = body.to_string();
            let _ = write!(
                stream,
                "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
        }
    });
    url
}

#[test]
fn rotates_by_hand_and_switches_automatically_after_press() {
    let mut deck = Deck::start(json!({}));
    let settings = json!({"interval":1,"pages":{"gpu":false,"clock":false}});
    deck.send("willAppear", json!({ "settings": settings }));
    let cpu = deck.wait("CPU-Wert", |m| {
        m["payload"]["label"] == "CPU"
            && m["payload"]["value"]["value"]
                .as_str()
                .is_some_and(|v| v.ends_with('%'))
    });
    assert_eq!(cpu["payload"]["auto"]["enabled"], false);

    deck.send("dialRotate", json!({"ticks":1}));
    let ram = deck.page("RAM");
    assert!(ram["detail"]["value"].as_str().unwrap().ends_with(" GB"));
    deck.send("dialRotate", json!({"ticks":-3}));
    deck.page("CPU");

    // Druck: wechselt von selbst, im Kreis
    deck.send("dialDown", json!({}));
    assert!(deck.saved_auto());
    assert_eq!(deck.page("RAM")["auto"]["enabled"], true);
    deck.page("CPU");

    // Drehen: zurueck auf Handbetrieb, die Seite bleibt stehen
    deck.send("dialRotate", json!({"ticks":2}));
    assert!(!deck.saved_auto());
    let label = deck.recv()["payload"]["label"].clone();
    for m in deck.collect(Duration::from_millis(2500)) {
        assert_eq!(m["payload"]["label"], label);
        assert_eq!(m["payload"]["auto"]["enabled"], false);
    }

    // Zweimal druecken: an und wieder aus
    deck.send("dialDown", json!({}));
    assert!(deck.saved_auto());
    deck.send("dialDown", json!({}));
    assert!(!deck.saved_auto());
}

#[test]
fn shows_power_from_home_assistant() {
    let mut deck = Deck::start(json!({"haUrl": home_assistant(), "haToken": "geheim"}));
    let only = |entity: &str| {
        json!({"settings":{"entity":entity,
            "pages":{"cpu":false,"ram":false,"gpu":false,"clock":false}}})
    };
    deck.send("willAppear", only("sensor.pc_power"));
    let page = deck.page("PC-Steckdose");
    assert_eq!(page["wide"]["value"], "143 W");
    assert_eq!(page["dots"]["enabled"], false);

    deck.send("didReceiveSettings", only("sensor.weg"));
    let page = deck.page("Home Assistant");
    assert_eq!(page["message"]["value"], "Sensor fehlt");
}

#[test]
fn lists_power_sensors_for_the_settings() {
    let url = home_assistant();
    let mut deck = Deck::start(json!({}));
    let mut ask = |url: &str, token: &str| {
        deck.send(
            "sendToPlugin",
            json!({"cmd":"sensors","haUrl":url,"haToken":token}),
        );
        let m = deck.wait("Sensorliste", |m| m["event"] == "sendToPropertyInspector");
        assert_eq!(m["context"], "CTX");
        m["payload"].clone()
    };
    let ok = ask(&url, "geheim");
    assert_eq!(ok["status"], "ok");
    assert_eq!(
        ok["sensors"],
        json!([{"id":"sensor.pc_power","name":"PC-Steckdose","value":142.6,"unit":"W"}])
    );
    assert_eq!(ask(&url, "falsch")["status"], "unauthorized");
    assert_eq!(ask("127.0.0.1:1", "geheim")["status"], "unreachable");
    assert_eq!(ask("", "")["status"], "not_configured");
}
