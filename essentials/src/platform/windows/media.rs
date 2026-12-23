//! Mediensteuerung von Windows: dieselbe Quelle wie die Medienanzeige neben dem Lautstaerkeregler.

use super::com;
use crate::cover;
use crate::platform::Session;
use crate::settings::MediaKey;
use std::collections::HashMap;
use windows::core::Result;
use windows::Media::Control::{
    GlobalSystemMediaTransportControlsSession as WinSession,
    GlobalSystemMediaTransportControlsSessionManager as Manager,
    GlobalSystemMediaTransportControlsSessionMediaProperties as Properties,
    GlobalSystemMediaTransportControlsSessionPlaybackStatus as Status,
};
use windows::Storage::Streams::DataReader;
use windows::Win32::System::Com::COINIT_MULTITHREADED;

/// Groessere Bilder sind kein Cover mehr.
const MAX_COVER: u64 = 20 * 1024 * 1024;

struct Cover {
    track: (String, String, String),
    /// Abfragen seit dem Titelwechsel
    age: u32,
    image: Option<String>,
}

pub struct Client {
    manager: Option<Manager>,
    covers: HashMap<String, Cover>, // App -> Cover
}

impl Client {
    pub fn new() -> Self {
        com(COINIT_MULTITHREADED);
        Client {
            manager: None,
            covers: HashMap::new(),
        }
    }

    fn manager(&mut self) -> Result<Manager> {
        if self.manager.is_none() {
            self.manager = Some(Manager::RequestAsync()?.join()?);
        }
        Ok(self.manager.clone().unwrap())
    }

    /// Die aktive App steht zuerst.
    fn windows_sessions(&mut self) -> Result<Vec<(String, WinSession)>> {
        let manager = self.manager()?;
        let active = manager
            .GetCurrentSession()
            .and_then(|s| s.SourceAppUserModelId())
            .map(|id| id.to_string())
            .unwrap_or_default();
        let mut all = Vec::new();
        for s in manager.GetSessions()? {
            all.push((s.SourceAppUserModelId()?.to_string(), s));
        }
        all.sort_by_key(|(id, _)| *id != active);
        Ok(all)
    }

    pub fn sessions(&mut self) -> Vec<Session> {
        let Ok(all) = self.windows_sessions() else {
            self.manager = None; // beim naechsten Mal neu verbinden
            return Vec::new();
        };
        self.covers
            .retain(|app, _| all.iter().any(|(a, _)| a == app));
        all.into_iter()
            .filter_map(|(app, s)| self.session(app, &s).ok())
            .collect()
    }

    fn session(&mut self, app: String, s: &WinSession) -> Result<Session> {
        let info = s.GetPlaybackInfo()?;
        let can = info.Controls()?;
        // Direkt nach dem Start einer App fehlen die Angaben zum Titel manchmal noch.
        let p = s.TryGetMediaPropertiesAsync().and_then(|op| op.join()).ok();
        let text = |f: fn(&Properties) -> Result<windows::core::HSTRING>| {
            p.as_ref()
                .and_then(|p| f(p).ok())
                .map(|h| h.to_string())
                .unwrap_or_default()
        };
        let (title, artist) = (text(Properties::Title), text(Properties::Artist));
        let track = (title.clone(), artist.clone(), text(Properties::AlbumTitle));
        Ok(Session {
            cover: self.cover(&app, track, p.as_ref()),
            app,
            title,
            artist,
            playing: info.PlaybackStatus()? == Status::Playing,
            can_next: can.IsNextEnabled()?,
            can_previous: can.IsPreviousEnabled()?,
            can_stop: can.IsStopEnabled()?,
        })
    }

    /// Manche Apps liefern das neue Cover erst kurz nach dem Titel. Deshalb wird es nach einem
    /// Wechsel dreimal gelesen und danach behalten.
    fn cover(
        &mut self,
        app: &str,
        track: (String, String, String),
        p: Option<&Properties>,
    ) -> Option<String> {
        let c = self.covers.entry(app.to_string()).or_insert(Cover {
            track: Default::default(),
            age: 0,
            image: None,
        });
        if c.track != track {
            c.track = track;
            c.age = 0;
        }
        if [0, 2, 6].contains(&c.age) {
            c.image = p
                .and_then(|p| thumbnail(p).ok())
                .and_then(|b| cover::jpeg(&b));
        }
        c.age = c.age.saturating_add(1);
        c.image.clone()
    }

    /// `false`, wenn die App den Befehl ablehnt oder nicht mehr laeuft.
    pub fn command(&mut self, app: &str, key: MediaKey) -> bool {
        let Ok(all) = self.windows_sessions() else {
            return false;
        };
        let Some((_, s)) = all.into_iter().find(|(a, _)| a == app) else {
            return false;
        };
        let op = match key {
            MediaKey::PlayPause => s.TryTogglePlayPauseAsync(),
            MediaKey::Previous => s.TrySkipPreviousAsync(),
            MediaKey::Next => s.TrySkipNextAsync(),
            MediaKey::Stop => s.TryStopAsync(),
        };
        op.and_then(|op| op.join()).unwrap_or(false)
    }
}

fn thumbnail(p: &Properties) -> Result<Vec<u8>> {
    let stream = p.Thumbnail()?.OpenReadAsync()?.join()?;
    let size = stream.Size()?.min(MAX_COVER) as u32;
    let reader = DataReader::CreateDataReader(&stream)?;
    let read = reader.LoadAsync(size)?.join()?;
    let mut bytes = vec![0; read as usize];
    reader.ReadBytes(&mut bytes)?;
    Ok(bytes)
}
