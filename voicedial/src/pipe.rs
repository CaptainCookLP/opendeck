//! Lokale Verbindung zu Discord: benannte Pipe unter Windows, Unix-Socket unter Linux.
//! Jede Nachricht beginnt mit Art und Laenge (je u32, Little Endian), danach folgt JSON.

use serde_json::Value;
use std::io::{self, Write};

pub const HANDSHAKE: u32 = 0;
pub const FRAME: u32 = 1;
pub const CLOSE: u32 = 2;
pub const PING: u32 = 3;
pub const PONG: u32 = 4;

/// Laufen mehrere Discord-Programme gleichzeitig, zaehlt die Nummer hoch.
pub const INSTANCES: u32 = 10;
const MAX_LENGTH: usize = 16 * 1024 * 1024;

#[cfg(windows)]
mod platform {
    use std::fs::{File, OpenOptions};
    use std::io::{self, Read};
    use std::os::windows::io::AsRawHandle;
    use windows::Win32::Foundation::HANDLE;
    use windows::Win32::System::Pipes::PeekNamedPipe;

    pub type Stream = File;

    pub fn open(n: u32) -> Option<Stream> {
        let name = std::env::var("VOICEDIAL_IPC");
        let name = name.as_deref().unwrap_or(r"\\.\pipe\discord-ipc-");
        OpenOptions::new()
            .read(true)
            .write(true)
            .open(format!("{name}{n}"))
            .ok()
    }

    /// Wartendes `read` wuerde unter Windows auch `write` blockieren, daher vorher nachsehen.
    pub fn read(s: &mut Stream, buffer: &mut [u8]) -> io::Result<usize> {
        let mut available = 0;
        unsafe {
            PeekNamedPipe(
                HANDLE(s.as_raw_handle()),
                None,
                0,
                None,
                Some(&mut available),
                None,
            )?;
        }
        if available == 0 {
            return Err(io::ErrorKind::WouldBlock.into());
        }
        let wanted = buffer.len().min(available as usize);
        s.read(&mut buffer[..wanted])
    }
}

#[cfg(not(windows))]
mod platform {
    use std::io::{self, Read};
    use std::os::unix::net::UnixStream;
    use std::path::PathBuf;
    use std::time::Duration;

    pub type Stream = UnixStream;

    fn paths(n: u32) -> Vec<PathBuf> {
        if let Ok(name) = std::env::var("VOICEDIAL_IPC") {
            return vec![format!("{name}{n}").into()];
        }
        let mut dirs: Vec<PathBuf> = ["XDG_RUNTIME_DIR", "TMPDIR", "TMP", "TEMP"]
            .iter()
            .filter_map(|v| std::env::var_os(v).filter(|v| !v.is_empty()))
            .map(Into::into)
            .collect();
        dirs.push("/tmp".into());
        // Als Flatpak oder Snap liegt der Socket in einem eigenen Ordner
        let inner = ["", "app/com.discordapp.Discord", "snap.discord"];
        dirs.iter()
            .flat_map(|d| inner.map(|i| d.join(i).join(format!("discord-ipc-{n}"))))
            .collect()
    }

    pub fn open(n: u32) -> Option<Stream> {
        let s = paths(n).iter().find_map(|p| UnixStream::connect(p).ok())?;
        s.set_read_timeout(Some(Duration::from_millis(1))).ok()?;
        s.set_write_timeout(Some(Duration::from_secs(2))).ok()?;
        Some(s)
    }

    pub fn read(s: &mut Stream, buffer: &mut [u8]) -> io::Result<usize> {
        s.read(buffer)
    }
}

pub struct Pipe {
    stream: platform::Stream,
    buffer: Vec<u8>,
}

/// Nimmt eine vollstaendige Nachricht vom Anfang des Puffers.
fn take(buffer: &mut Vec<u8>) -> io::Result<Option<(u32, Value)>> {
    let number = |at: usize| {
        let bytes = buffer.get(at..at + 4)?;
        Some(u32::from_le_bytes(bytes.try_into().ok()?))
    };
    let (Some(kind), Some(length)) = (number(0), number(4)) else {
        return Ok(None);
    };
    let length = length as usize;
    if length > MAX_LENGTH {
        return Err(io::ErrorKind::InvalidData.into());
    }
    let Some(body) = buffer.get(8..8 + length) else {
        return Ok(None);
    };
    let value = serde_json::from_slice(body).unwrap_or(Value::Null);
    buffer.drain(..8 + length);
    Ok(Some((kind, value)))
}

impl Pipe {
    pub fn open(n: u32) -> Option<Pipe> {
        Some(Pipe {
            stream: platform::open(n)?,
            buffer: Vec::new(),
        })
    }

    pub fn send(&mut self, kind: u32, v: &Value) -> io::Result<()> {
        let body = v.to_string();
        let mut frame = Vec::with_capacity(8 + body.len());
        frame.extend(kind.to_le_bytes());
        frame.extend((body.len() as u32).to_le_bytes());
        frame.extend(body.as_bytes());
        self.stream.write_all(&frame)
    }

    /// Naechste Nachricht, ohne zu warten. `Err`, sobald die Verbindung weg ist.
    pub fn receive(&mut self) -> io::Result<Option<(u32, Value)>> {
        loop {
            if let Some(message) = take(&mut self.buffer)? {
                return Ok(Some(message));
            }
            let mut chunk = [0; 16 * 1024];
            match platform::read(&mut self.stream, &mut chunk) {
                Ok(0) => return Err(io::ErrorKind::UnexpectedEof.into()),
                Ok(n) => self.buffer.extend(&chunk[..n]),
                Err(e)
                    if matches!(
                        e.kind(),
                        io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut
                    ) =>
                {
                    return Ok(None)
                }
                Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
                Err(e) => return Err(e),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn splits_messages() {
        let mut b = Vec::new();
        for (kind, body) in [(1u32, r#"{"a":1}"#), (3, "kaputt")] {
            b.extend(kind.to_le_bytes());
            b.extend((body.len() as u32).to_le_bytes());
            b.extend(body.as_bytes());
        }
        let rest = b.split_off(b.len() - 2);
        assert_eq!(take(&mut b).unwrap(), Some((1, json!({"a": 1}))));
        assert_eq!(take(&mut b).unwrap(), None);
        b.extend(rest);
        assert_eq!(take(&mut b).unwrap(), Some((3, Value::Null)));
        assert!(b.is_empty());
        assert!(take(&mut vec![0xff; 8]).is_err());
    }
}
