//! Lautstaerke pro Prozess ueber die Windows-Audiositzungen (Core Audio).
//! Auf anderen Plattformen gibt es nur einen Platzhalter, damit der Rest testbar bleibt.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vol {
    pub level: f32, // 0.0 ..= 1.0
    pub muted: bool,
}

#[cfg(windows)]
mod imp {
    use super::Vol;
    use windows::core::Interface;
    use windows::Win32::Foundation::BOOL;
    use windows::Win32::Media::Audio::*;
    use windows::Win32::System::Com::*;

    fn for_each_session(
        pids: &[u32],
        mut f: impl FnMut(&ISimpleAudioVolume),
    ) -> windows::core::Result<usize> {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
            let en: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
            let dev = en.GetDefaultAudioEndpoint(eRender, eMultimedia)?;
            let mgr: IAudioSessionManager2 = dev.Activate(CLSCTX_ALL, None)?;
            let list = mgr.GetSessionEnumerator()?;
            let mut n = 0;
            for i in 0..list.GetCount()? {
                let ctl = list.GetSession(i)?;
                let c2: IAudioSessionControl2 = ctl.cast()?;
                let pid = c2.GetProcessId().unwrap_or(0);
                if pid != 0 && pids.contains(&pid) {
                    if let Ok(v) = ctl.cast::<ISimpleAudioVolume>() {
                        f(&v);
                        n += 1;
                    }
                }
            }
            Ok(n)
        }
    }

    pub fn get(pids: &[u32]) -> Option<Vol> {
        let mut best: Option<Vol> = None;
        let _ = for_each_session(pids, |v| unsafe {
            let level = v.GetMasterVolume().unwrap_or(1.0);
            let muted = v.GetMute().map(|b| b.as_bool()).unwrap_or(false);
            best = Some(match best {
                Some(b) => Vol {
                    level: b.level.max(level),
                    muted: b.muted && muted,
                },
                None => Vol { level, muted },
            });
        });
        best
    }

    /// Setzt Lautstaerke und/oder Stumm auf allen Sitzungen der PIDs. `true` wenn mind. eine Sitzung gefunden.
    pub fn set(pids: &[u32], level: Option<f32>, muted: Option<bool>) -> bool {
        for_each_session(pids, |v| unsafe {
            if let Some(l) = level {
                let _ = v.SetMasterVolume(l.clamp(0.0, 1.0), std::ptr::null());
            }
            if let Some(m) = muted {
                let _ = v.SetMute(BOOL::from(m), std::ptr::null());
            }
        })
        .map(|n| n > 0)
        .unwrap_or(false)
    }
}

#[cfg(not(windows))]
mod imp {
    use super::Vol;
    pub fn get(_pids: &[u32]) -> Option<Vol> {
        None
    }
    pub fn set(_pids: &[u32], _level: Option<f32>, _muted: Option<bool>) -> bool {
        false
    }
}

pub use imp::{get, set};
