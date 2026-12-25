//! Anbindung an das Betriebssystem. Das Plugin gibt es nur fuer Windows; auf anderen Systemen
//! steht ein Ersatz im Speicher bereit, damit sich der Rest dort bauen und testen laesst.

use crate::settings::Area;
use std::path::PathBuf;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VolumeState {
    pub percent: u32,
    pub muted: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Flow {
    Output,
    Input,
}

/// Eintrag einer Auswahlliste im Property Inspector (Audiogeraet, App, Bildschirm).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Choice {
    pub id: String,
    pub name: String,
}

/// Was der Auswahldialog anbietet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pick {
    Program,
    File,
    Folder,
    Image,
}

/// Eine App, die in Windows als Mediensitzung angemeldet ist.
#[derive(Clone, Debug, PartialEq)]
pub struct Session {
    pub app: String,
    pub title: String,
    pub artist: String,
    /// Cover als Data-URI
    pub cover: Option<String>,
    pub playing: bool,
    pub can_next: bool,
    pub can_previous: bool,
    pub can_stop: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OpenInfo {
    pub exists: bool,
    pub running: bool,
    /// Programmsymbol als Data-URI
    pub icon: Option<String>,
    /// Eigenes Logo als Data-URI
    pub logo: Option<String>,
}

#[derive(Clone, Debug)]
pub struct Shot {
    pub area: Area,
    pub monitor: String,
    /// Zielordner; `None` = nur Zwischenablage
    pub folder: Option<PathBuf>,
    pub copy: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShotOk {
    Saved,
    Copied,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShotError {
    NoAccess,
    Failed,
}

impl From<std::io::Error> for ShotError {
    fn from(e: std::io::Error) -> Self {
        if e.kind() == std::io::ErrorKind::PermissionDenied {
            ShotError::NoAccess
        } else {
            ShotError::Failed
        }
    }
}

#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub use self::windows::{audio, command, dialog, init, media, open, screenshot};

#[cfg(not(windows))]
mod fake;
#[cfg(not(windows))]
pub use fake::{audio, command, dialog, init, media, open, screenshot};
