//! Lautstaerke und Stummschaltung ganzer Audiogeraete (Core Audio).

use super::{com, take_string};
use crate::platform::{Choice, Flow, VolumeState};
use windows::core::{Result, HSTRING};
use windows::Win32::Devices::FunctionDiscovery::PKEY_Device_FriendlyName;
use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
use windows::Win32::Media::Audio::*;
use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_ALL, COINIT_MULTITHREADED, STGM_READ};

fn enumerator() -> Result<IMMDeviceEnumerator> {
    com(COINIT_MULTITHREADED);
    unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL) }
}

fn data_flow(flow: Flow) -> EDataFlow {
    match flow {
        Flow::Output => eRender,
        Flow::Input => eCapture,
    }
}

fn endpoints(flow: Flow, device: &str) -> Result<Vec<IAudioEndpointVolume>> {
    let en = enumerator()?;
    unsafe {
        let devices = if !device.is_empty() {
            vec![en.GetDevice(&HSTRING::from(device))?]
        } else {
            let main = en.GetDefaultAudioEndpoint(data_flow(flow), eConsole)?;
            let mut list = vec![main];
            // Discord und Teams nutzen oft das Standardgeraet fuer Kommunikation. Ist das ein
            // anderes Mikrofon, muss es mit stumm werden.
            if flow == Flow::Input {
                if let Ok(d) = en.GetDefaultAudioEndpoint(eCapture, eCommunications) {
                    if take_string(d.GetId()?) != take_string(list[0].GetId()?) {
                        list.push(d);
                    }
                }
            }
            list
        };
        devices
            .iter()
            .map(|d| d.Activate(CLSCTX_ALL, None))
            .collect()
    }
}

fn read(flow: Flow, device: &str) -> Result<VolumeState> {
    let all = endpoints(flow, device)?;
    unsafe {
        let level = all[0].GetMasterVolumeLevelScalar()?;
        let mut muted = true;
        for e in &all {
            muted &= e.GetMute()?.as_bool();
        }
        Ok(VolumeState {
            percent: (level * 100.0).round() as u32,
            muted,
        })
    }
}

/// `None` = Geraet fehlt oder ist abgesteckt.
pub fn get(flow: Flow, device: &str) -> Option<VolumeState> {
    read(flow, device).ok()
}

pub fn set(flow: Flow, device: &str, percent: Option<u32>, muted: Option<bool>) {
    for e in endpoints(flow, device).unwrap_or_default() {
        unsafe {
            if let Some(p) = percent {
                let _ = e.SetMasterVolumeLevelScalar(p.min(100) as f32 / 100.0, std::ptr::null());
            }
            if let Some(m) = muted {
                let _ = e.SetMute(m, std::ptr::null());
            }
        }
    }
}

fn list(flow: Flow) -> Result<Vec<Choice>> {
    unsafe {
        let all = enumerator()?.EnumAudioEndpoints(data_flow(flow), DEVICE_STATE_ACTIVE)?;
        let mut out = Vec::new();
        for i in 0..all.GetCount()? {
            let d = all.Item(i)?;
            let id = take_string(d.GetId()?);
            let name = d
                .OpenPropertyStore(STGM_READ)
                .and_then(|s| s.GetValue(&PKEY_Device_FriendlyName))
                .map(|v| v.to_string())
                .unwrap_or_default();
            let name = if name.is_empty() { id.clone() } else { name };
            out.push(Choice { id, name });
        }
        Ok(out)
    }
}

pub fn devices(flow: Flow) -> Vec<Choice> {
    list(flow).unwrap_or_default()
}
