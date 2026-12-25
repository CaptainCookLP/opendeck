//! End-to-End-Test: startet das echte Plugin gegen einen Fake-OpenDeck-WebSocket-Server und
//! prueft die Antworten. Unter Linux steht dahinter der Ersatz aus platform/fake.rs, unter
//! Windows das echte System.

use base64::Engine;
use serde_json::{json, Value};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};
use tungstenite::{accept, Message, WebSocket};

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

impl Plugin {
    fn start() -> Self {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = l.local_addr().unwrap().port().to_string();
        let child = Command::new(env!("CARGO_BIN_EXE_essentials"))
            .args(["-port", &port, "-pluginUUID", "UUID1"])
            .args(["-registerEvent", "registerPlugin", "-info"])
            .arg(r#"{"application":{"language":"de"}}"#)
            .stdout(Stdio::null())
            .spawn()
            .unwrap();
        let (s, _) = l.accept().unwrap();
        s.set_read_timeout(Some(Duration::from_secs(20))).unwrap();
        let mut p = Plugin {
            ws: accept(s).unwrap(),
            child,
        };
        let reg = p.recv();
        assert_eq!(reg, json!({"event": "registerPlugin", "uuid": "UUID1"}));
        p
    }

    fn recv(&mut self) -> Value {
        self.next("Nachricht")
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

    fn send(&mut self, event: &str, action: &str, payload: Value) {
        let msg = json!({"event": event, "context": action, "device": "D", "payload": payload,
                         "action": format!("io.github.captaincooklp.swissdeck.{action}")});
        self.ws.send(Message::text(msg.to_string())).unwrap();
    }

    fn appear(&mut self, action: &str, controller: &str, settings: Value) {
        self.send(
            "willAppear",
            action,
            json!({"settings": settings, "controller": controller}),
        );
    }

    fn press(&mut self, action: &str) {
        self.send("keyDown", action, json!({}));
        self.send("keyUp", action, json!({}));
    }

    /// Wartet auf ein Tastenbild, das `text` enthaelt.
    fn image(&mut self, text: &str) -> String {
        let start = Instant::now();
        loop {
            let m = self.next(text);
            if m["event"] == "setImage" {
                let uri = m["payload"]["image"].as_str().unwrap();
                let b64 = uri.strip_prefix("data:image/svg+xml;base64,").unwrap();
                let svg = base64::engine::general_purpose::STANDARD
                    .decode(b64)
                    .unwrap();
                let svg = String::from_utf8(svg).unwrap();
                if svg.contains(text) {
                    return svg;
                }
            }
            assert!(m["event"] != "showAlert", "Warnung statt {text}");
            assert!(start.elapsed() < Duration::from_secs(20), "fehlt: {text}");
        }
    }

    fn event(&mut self, name: &str) -> Value {
        let start = Instant::now();
        loop {
            let m = self.next(name);
            if m["event"] == name {
                return m;
            }
            assert!(start.elapsed() < Duration::from_secs(20), "fehlt: {name}");
        }
    }
}

fn temp(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("essentials_{name}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    d
}

#[test]
fn open_reports_missing_target() {
    let mut p = Plugin::start();
    p.appear("open", "Keypad", json!({}));
    p.image("Kein Ziel");
    let missing = temp("gibt_es_nicht").join("x.exe");
    p.appear("open", "Keypad", json!({"path": missing}));
    p.image("Nicht gefunden");
    p.press("open");
    assert_eq!(p.event("showAlert")["context"], "open");
    p.send(
        "sendToPlugin",
        "open",
        json!({"cmd": "info", "path": missing}),
    );
    let r = p.event("sendToPropertyInspector");
    assert_eq!(r["payload"]["exists"], false);
}

#[test]
fn screenshot_shows_error_for_unusable_folder() {
    let file = temp("datei");
    std::fs::write(&file, "").unwrap();
    let mut p = Plugin::start();
    let settings = json!({"folder": file.join("unter"), "copy": false});
    p.appear("screenshot", "Keypad", settings);
    p.image("Vollbild");
    p.press("screenshot");
    p.image("Fehler");
    p.image("Vollbild"); // nach kurzer Zeit wieder normal
    std::fs::remove_file(&file).unwrap();
}

#[cfg(not(windows))]
mod fake {
    use super::*;

    #[test]
    fn media_keys() {
        let mut p = Plugin::start();
        p.appear("media", "Keypad", json!({}));
        assert!(p.image("Titel 1").contains("data:image/jpeg"));
        p.press("media");
        p.image("opacity=\"0.6\""); // pausiert
        p.appear("media", "Keypad", json!({"key": "next"}));
        p.image("Vor");
        p.press("media");
        p.appear("media", "Keypad", json!({}));
        p.image("Titel 2");
        p.appear("media", "Keypad", json!({"key": "stop"}));
        p.image("Stopp");
        p.press("media");
        p.event("showAlert"); // Fake kann nicht stoppen
        p.appear("media", "Keypad", json!({"app": "Andere.exe"}));
        p.image("Keine Medien");
        p.press("media");
        p.event("showAlert");
        p.send("sendToPlugin", "media", json!({"cmd": "info"}));
        let r = p.event("sendToPropertyInspector");
        assert_eq!(r["payload"]["choices"][0]["name"], "Fake");
    }

    #[test]
    fn volume_dial_and_keys() {
        let mut p = Plugin::start();
        p.appear("volume", "Encoder", json!({"step": 5}));
        assert_eq!(p.event("setFeedback")["payload"]["value"]["value"], "50%");
        p.send("dialRotate", "volume", json!({"ticks": -2}));
        assert_eq!(p.event("setFeedback")["payload"]["value"]["value"], "40%");
        p.send("dialDown", "volume", json!({}));
        p.send("dialUp", "volume", json!({}));
        assert_eq!(p.event("setFeedback")["payload"]["value"]["value"], "Stumm");
        // Lauter drehen hebt Stumm auf
        p.send("dialRotate", "volume", json!({"ticks": 1}));
        assert_eq!(p.event("setFeedback")["payload"]["value"]["value"], "45%");
        // Taste gedrueckt halten
        p.appear("volume", "Keypad", json!({"key": "down", "step": 10}));
        p.image("45%");
        p.send("keyDown", "volume", json!({}));
        for text in ["35%", "25%", "15%", "5%", "0%"] {
            p.image(text);
        }
        p.send("keyUp", "volume", json!({}));
        p.appear("volume", "Keypad", json!({"device": "missing"}));
        p.image("Keine Ausgabe");
    }

    #[test]
    fn microphone_toggle_and_talk() {
        let mut p = Plugin::start();
        p.appear("microphone", "Keypad", json!({"colorMuted": "#123456"}));
        p.image(">An<");
        p.press("microphone");
        assert!(p.image(">Stumm<").contains("#123456"));
        p.appear("microphone", "Keypad", json!({"press": "talk"}));
        p.image(">Stumm<");
        p.send("keyDown", "microphone", json!({}));
        p.image(">An<");
        p.send("keyUp", "microphone", json!({}));
        p.image(">Stumm<");
        // Seite gewechselt, waehrend gesprochen wird: danach muss das Mikrofon stumm sein
        p.send("keyDown", "microphone", json!({}));
        p.image(">An<");
        p.send("willDisappear", "microphone", json!({}));
        p.appear("microphone", "Keypad", json!({}));
        p.image(">Stumm<");
    }

    #[test]
    fn open_toggles_folder_and_program() {
        let d = temp("ordner");
        std::fs::create_dir_all(&d).unwrap();
        let exe = d.join("App.exe");
        std::fs::write(&exe, "").unwrap();
        let mut p = Plugin::start();
        p.appear("open", "Keypad", json!({"path": exe}));
        assert!(p.image("Geschlossen").contains("App"));
        p.press("open");
        p.image("Läuft");
        p.press("open");
        p.image("Geschlossen");
        std::fs::remove_dir_all(&d).unwrap();
    }
}

#[test]
fn command_runs_with_arguments_and_logo() {
    let d = temp("befehl");
    std::fs::create_dir_all(&d).unwrap();
    let logo = d.join("logo.png");
    image::RgbaImage::from_pixel(4, 4, image::Rgba([200, 0, 0, 255]))
        .save(&logo)
        .unwrap();
    let out = d.join("mit leerzeichen.txt");
    // Schreibt eine Datei und laeuft dann noch kurz weiter
    let line = if cfg!(windows) {
        let script = d.join("mein skript.ps1");
        let code = "param($Out) Set-Content -LiteralPath $Out ok; Start-Sleep 3";
        std::fs::write(&script, code).unwrap();
        format!(
            r#"powershell.exe -NoProfile -ExecutionPolicy Bypass -WindowStyle Hidden -File "{}" "{}""#,
            script.display(),
            out.display()
        )
    } else {
        format!(r#"echo ok > "{}"; sleep 2"#, out.display())
    };
    let mut p = Plugin::start();
    let settings = json!({"target": "command", "path": line, "name": "Uhr", "logo": logo});
    p.appear("open", "Keypad", settings.clone());
    let svg = p.image("data:image/png");
    assert!(svg.contains(">Uhr<") && svg.contains(">Befehl<"));
    p.press("open");
    p.image("Läuft");
    p.image("Befehl");
    assert_eq!(std::fs::read_to_string(&out).unwrap().trim(), "ok");
    let mut question = settings;
    question["cmd"] = json!("info");
    p.send("sendToPlugin", "open", question);
    let r = p.event("sendToPropertyInspector");
    assert_eq!(r["payload"], json!({"exists": true, "logo": true}));
    // Fehler des Befehls zeigt die Taste an
    p.appear(
        "open",
        "Keypad",
        json!({"target": "command", "path": "exit 3"}),
    );
    p.press("open");
    p.event("showAlert");
    std::fs::remove_dir_all(&d).unwrap();
}

/// Laeuft in der CI gegen ein echtes Windows mit Desktop, aber ohne Audiogeraete.
#[cfg(windows)]
mod real {
    use super::*;

    #[test]
    fn screenshot_is_saved() {
        let d = temp("screenshot");
        let mut p = Plugin::start();
        p.appear("screenshot", "Keypad", json!({"folder": d, "copy": false}));
        p.image("Vollbild");
        p.press("screenshot");
        p.image("Gespeichert");
        let files: Vec<_> = std::fs::read_dir(&d).unwrap().flatten().collect();
        assert_eq!(files.len(), 1);
        let img = image::open(files[0].path()).unwrap();
        assert!(img.width() >= 640 && img.height() >= 480);
        std::fs::remove_dir_all(&d).unwrap();
    }

    /// Alle Angaben von Windows zum Testprogramm, auch der Fenstertitel.
    fn tasklist() -> String {
        let out = Command::new("tasklist")
            .args([
                "/v",
                "/fo",
                "list",
                "/fi",
                "imagename eq EssentialsTest.exe",
            ])
            .output()
            .unwrap();
        String::from_utf8_lossy(&out.stdout).into_owned()
    }

    /// Zeigt das Testprogramm ein sichtbares Fenster mit Titel? Der Titel in `tasklist` erscheint
    /// schon vorher, und solange kein Fenster zu sehen ist, ignoriert das Plugin den Tastendruck.
    fn window_visible() -> bool {
        use windows::core::{h, PCWSTR};
        use windows::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_CLOAKED};
        use windows::Win32::UI::WindowsAndMessaging::{FindWindowW, IsWindowVisible};
        unsafe {
            let Ok(hwnd) = FindWindowW(PCWSTR::null(), h!("Character Map")) else {
                return false;
            };
            let mut cloaked = 0u32;
            let _ = DwmGetWindowAttribute(hwnd, DWMWA_CLOAKED, &mut cloaked as *mut _ as _, 4);
            IsWindowVisible(hwnd).as_bool() && cloaked == 0
        }
    }

    #[test]
    fn program_opens_and_closes() {
        // Eigene Kopie, damit keine anderen Fenster des Programms betroffen sind
        let d = temp("programm");
        std::fs::create_dir_all(&d).unwrap();
        let exe = d.join("EssentialsTest.exe");
        let system = std::env::var("SystemRoot").unwrap();
        std::fs::copy(format!(r"{system}\System32\charmap.exe"), &exe).unwrap();
        // Ohne die Sprachdatei daneben beendet sich das Programm sofort wieder.
        let mut texts = 0;
        for lang in std::fs::read_dir(format!(r"{system}\System32"))
            .unwrap()
            .flatten()
        {
            let mui = lang.path().join("charmap.exe.mui");
            if mui.is_file() {
                let to = d.join(lang.file_name());
                std::fs::create_dir_all(&to).unwrap();
                std::fs::copy(mui, to.join("EssentialsTest.exe.mui")).unwrap();
                texts += 1;
            }
        }
        println!("Sprachdateien: {texts}");
        // Startet das Programm ohne das Plugin? Sonst liegt ein Fehler nicht am Plugin.
        let mut direct = Command::new(&exe).spawn().unwrap();
        std::thread::sleep(Duration::from_secs(2));
        let ended = direct.try_wait().unwrap();
        let _ = direct.kill();
        let _ = direct.wait();
        assert!(
            ended.is_none(),
            "Testprogramm beendet sich selbst: {ended:?}"
        );
        // Mehrmals, weil Programme und Fenster unterschiedlich schnell erscheinen
        for round in 1..=3 {
            let mut p = Plugin::start();
            p.appear("open", "Keypad", json!({"path": exe}));
            assert!(p.image("Geschlossen").contains("data:image/png"));
            p.press("open");
            p.image("Läuft");
            let start = Instant::now();
            while !window_visible() {
                assert!(
                    start.elapsed() < Duration::from_secs(20),
                    "Runde {round}: kein Fenster\n{}",
                    tasklist()
                );
                std::thread::sleep(Duration::from_millis(200));
            }
            println!("Runde {round}: Fenster nach {:?}", start.elapsed());
            p.press("open");
            let start = Instant::now();
            while tasklist().contains("EssentialsTest") {
                assert!(
                    start.elapsed() < Duration::from_secs(10),
                    "Runde {round}: nicht geschlossen, sichtbar: {}\n{}",
                    window_visible(),
                    tasklist()
                );
                std::thread::sleep(Duration::from_millis(200));
            }
            p.image("Geschlossen");
        }
        let _ = std::fs::remove_dir_all(&d);
    }

    /// Meldet eine eigene Mediensitzung an und steuert sie ueber das Plugin.
    #[test]
    fn media_session_is_shown_and_controlled() {
        use std::sync::mpsc::channel;
        use windows::core::h;
        use windows::Foundation::TypedEventHandler;
        use windows::Media::Playback::MediaPlayer;
        use windows::Media::{
            MediaPlaybackStatus, MediaPlaybackType, SystemMediaTransportControlsButton as Button,
            SystemMediaTransportControlsButtonPressedEventArgs as Args,
        };
        use windows::Storage::Streams::{
            DataWriter, InMemoryRandomAccessStream, RandomAccessStreamReference,
        };

        let player = MediaPlayer::new().unwrap();
        player
            .CommandManager()
            .unwrap()
            .SetIsEnabled(false)
            .unwrap();
        let controls = player.SystemMediaTransportControls().unwrap();
        controls.SetIsEnabled(true).unwrap();
        controls.SetIsPlayEnabled(true).unwrap();
        controls.SetIsPauseEnabled(true).unwrap();
        controls.SetIsNextEnabled(true).unwrap();
        controls
            .SetPlaybackStatus(MediaPlaybackStatus::Playing)
            .unwrap();
        let mut png = std::io::Cursor::new(Vec::new());
        image::RgbImage::from_pixel(300, 300, image::Rgb([10, 200, 10]))
            .write_to(&mut png, image::ImageFormat::Png)
            .unwrap();
        let stream = InMemoryRandomAccessStream::new().unwrap();
        let writer = DataWriter::CreateDataWriter(&stream).unwrap();
        writer.WriteBytes(png.get_ref()).unwrap();
        writer.StoreAsync().unwrap().join().unwrap();
        let display = controls.DisplayUpdater().unwrap();
        display.SetType(MediaPlaybackType::Music).unwrap();
        let music = display.MusicProperties().unwrap();
        music.SetTitle(h!("Nachtfahrt")).unwrap();
        music.SetArtist(h!("Polarkreis")).unwrap();
        let cover = RandomAccessStreamReference::CreateFromStream(&stream).unwrap();
        display.SetThumbnail(&cover).unwrap();
        display.Update().unwrap();
        let (tx, pressed) = channel();
        controls
            .ButtonPressed(&TypedEventHandler::new(
                move |_, args: windows::core::Ref<Args>| {
                    let _ = tx.send(args.ok()?.Button()?);
                    Ok(())
                },
            ))
            .unwrap();

        let mut p = Plugin::start();
        p.appear("media", "Keypad", json!({}));
        let svg = p.image("data:image/jpeg");
        assert!(svg.contains("Nachtfahrt") && svg.contains("Polarkreis"));
        p.appear("media", "Keypad", json!({"key": "next"}));
        p.image("Vor");
        p.press("media");
        let button = pressed.recv_timeout(Duration::from_secs(10)).unwrap();
        assert_eq!(button, Button::Next);
        controls
            .SetPlaybackStatus(MediaPlaybackStatus::Paused)
            .unwrap();
        p.appear("media", "Keypad", json!({}));
        p.image("opacity=\"0.6\"");
    }

    #[test]
    fn system_without_matching_devices() {
        let mut p = Plugin::start();
        let missing = json!({"device": "gibt es nicht", "app": "gibt es nicht"});
        p.appear("microphone", "Keypad", missing.clone());
        p.image("Kein Mikro");
        p.appear("volume", "Keypad", missing.clone());
        p.image("Keine Ausgabe");
        p.appear("media", "Keypad", missing);
        p.image("Keine Medien");
        for action in ["media", "volume", "microphone", "screenshot"] {
            p.send("sendToPlugin", action, json!({"cmd": "info"}));
            let r = p.event("sendToPropertyInspector");
            assert!(r["payload"]["choices"].is_array(), "{r}");
        }
    }
}
