//! Ersatz ohne Windows: haelt den Zustand im Speicher, nur fuer Entwicklung und Tests.

pub fn init() {}

pub mod audio {
    use crate::platform::{Choice, Flow, VolumeState};
    use std::sync::Mutex;

    static STATE: Mutex<[VolumeState; 2]> = Mutex::new(
        [VolumeState {
            percent: 50,
            muted: false,
        }; 2],
    );

    pub fn devices(_flow: Flow) -> Vec<Choice> {
        vec![Choice {
            id: "fake".into(),
            name: "Fake".into(),
        }]
    }

    pub fn get(flow: Flow, device: &str) -> Option<VolumeState> {
        (device != "missing").then(|| STATE.lock().unwrap()[flow as usize])
    }

    pub fn set(flow: Flow, _device: &str, percent: Option<u32>, muted: Option<bool>) {
        let s = &mut STATE.lock().unwrap()[flow as usize];
        s.percent = percent.unwrap_or(s.percent);
        s.muted = muted.unwrap_or(s.muted);
    }
}

pub mod media {
    use crate::platform::Session;
    use crate::settings::MediaKey;

    pub struct Client {
        track: u32,
        playing: bool,
    }

    impl Client {
        pub fn new() -> Self {
            Client {
                track: 1,
                playing: true,
            }
        }

        /// Die aktive App steht zuerst.
        pub fn sessions(&mut self) -> Vec<Session> {
            let img = image::RgbImage::from_pixel(8, 8, image::Rgb([31, 42, 90]));
            let mut png = std::io::Cursor::new(Vec::new());
            let _ = img.write_to(&mut png, image::ImageFormat::Png);
            vec![Session {
                app: "Fake.exe".into(),
                title: format!("Titel {}", self.track),
                artist: "Interpret".into(),
                cover: crate::cover::jpeg(png.get_ref()),
                playing: self.playing,
                can_next: true,
                can_previous: self.track > 1,
                can_stop: false,
            }]
        }

        pub fn command(&mut self, _app: &str, key: MediaKey) -> bool {
            match key {
                MediaKey::PlayPause => self.playing = !self.playing,
                MediaKey::Next => self.track += 1,
                MediaKey::Previous => self.track -= 1,
                MediaKey::Stop => return false,
            }
            true
        }
    }
}

pub mod open {
    use crate::platform::OpenInfo;
    use crate::settings::{Kind, Target};
    use std::collections::HashSet;

    #[derive(Default)]
    pub struct Client(HashSet<Target>);

    impl Client {
        pub fn new() -> Self {
            Self::default()
        }

        pub fn info(&mut self, t: &Target) -> OpenInfo {
            OpenInfo {
                exists: exists(t),
                running: self.0.contains(t),
                icon: None,
                logo: None,
            }
        }

        /// Hat das Ziel ein offenes Fenster?
        pub fn is_open(&mut self, t: &Target) -> bool {
            self.0.contains(t)
        }

        pub fn open(&mut self, t: &Target) -> bool {
            exists(t) && {
                self.0.insert(t.clone());
                true
            }
        }

        pub fn focus(&mut self, t: &Target) -> bool {
            self.is_open(t)
        }

        pub fn close(&mut self, t: &Target) -> bool {
            self.0.remove(t)
        }
    }

    pub fn exists(t: &Target) -> bool {
        matches!(t.kind, Kind::Url | Kind::Command) || std::path::Path::new(&t.path).exists()
    }
}

pub mod command {
    use std::process::{Child, Command, Stdio};

    pub struct Process(Child);

    impl Process {
        pub fn start(line: &str, _window: bool) -> Option<Self> {
            let mut sh = Command::new("sh");
            sh.args(["-c", line]).stdin(Stdio::null());
            sh.stdout(Stdio::null()).spawn().ok().map(Process)
        }

        /// `None` = laeuft noch, sonst ob der Befehl ohne Fehler beendet wurde
        pub fn finished(&mut self) -> Option<bool> {
            self.0.try_wait().ok()?.map(|s| s.success())
        }
    }
}

pub mod screenshot {
    use crate::platform::{Choice, Shot, ShotError, ShotOk};
    use std::path::PathBuf;

    pub fn monitors() -> Vec<Choice> {
        Vec::new()
    }

    pub fn default_folder() -> PathBuf {
        std::env::temp_dir()
    }

    pub fn take(shot: &Shot) -> Option<Result<ShotOk, ShotError>> {
        let _ = (shot.area, &shot.monitor, shot.copy);
        let Some(dir) = &shot.folder else {
            return Some(Ok(ShotOk::Copied));
        };
        let write =
            std::fs::create_dir_all(dir).and_then(|()| std::fs::write(dir.join("fake.png"), b""));
        Some(write.map(|()| ShotOk::Saved).map_err(ShotError::from))
    }
}

pub mod dialog {
    use crate::platform::Pick;

    pub fn pick(_what: Pick) -> Option<String> {
        None
    }
}
