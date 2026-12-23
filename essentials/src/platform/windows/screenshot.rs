//! Screenshots: Bildschirm und Fenster ueber GDI, Bereich ueber das Snipping Tool von Windows.

use super::{com, take_string};
use crate::platform::{Choice, Shot, ShotError, ShotOk};
use crate::settings::Area;
use image::RgbaImage;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use windows::core::{w, BOOL, PCWSTR};
use windows::Win32::Foundation::{LPARAM, RECT};
use windows::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_EXTENDED_FRAME_BOUNDS};
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::Com::COINIT_APARTMENTTHREADED;
use windows::Win32::System::DataExchange::GetClipboardSequenceNumber;
use windows::Win32::System::SystemInformation::GetLocalTime;
use windows::Win32::UI::Shell::{
    FOLDERID_Pictures, SHGetKnownFolderPath, ShellExecuteW, KF_FLAG_DEFAULT,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GetForegroundWindow, MONITORINFOF_PRIMARY, SW_SHOWNORMAL,
};

/// So lange darf die Auswahl im Snipping Tool dauern.
const REGION_TIME: Duration = Duration::from_secs(60);

struct Monitor {
    name: String,
    rect: RECT,
    primary: bool,
}

unsafe extern "system" fn collect(h: HMONITOR, _: HDC, _: *mut RECT, list: LPARAM) -> BOOL {
    let list = &mut *(list.0 as *mut Vec<Monitor>);
    let mut info = MONITORINFOEXW::default();
    info.monitorInfo.cbSize = size_of::<MONITORINFOEXW>() as u32;
    if GetMonitorInfoW(h, &mut info as *mut _ as _).as_bool() {
        let end = info.szDevice.iter().position(|c| *c == 0).unwrap_or(0);
        list.push(Monitor {
            name: String::from_utf16_lossy(&info.szDevice[..end]),
            rect: info.monitorInfo.rcMonitor,
            primary: info.monitorInfo.dwFlags & MONITORINFOF_PRIMARY != 0,
        });
    }
    true.into()
}

fn all_monitors() -> Vec<Monitor> {
    let mut list: Vec<Monitor> = Vec::new();
    unsafe {
        let _ = EnumDisplayMonitors(
            None,
            None,
            Some(collect),
            LPARAM(&mut list as *mut _ as isize),
        );
    }
    list.sort_by(|a, b| a.name.cmp(&b.name));
    list
}

/// Kennung wie `\\.\DISPLAY2`, als Name nur die Nummer daraus.
pub fn monitors() -> Vec<Choice> {
    all_monitors()
        .into_iter()
        .map(|m| Choice {
            name: format!(
                "{} ({} × {})",
                m.name.trim_start_matches(r"\\.\DISPLAY"),
                m.rect.right - m.rect.left,
                m.rect.bottom - m.rect.top
            ),
            id: m.name,
        })
        .collect()
}

pub fn default_folder() -> PathBuf {
    let pictures = unsafe { SHGetKnownFolderPath(&FOLDERID_Pictures, KF_FLAG_DEFAULT, None) }
        .map(take_string)
        .unwrap_or_default();
    let base = if pictures.is_empty() {
        std::env::temp_dir()
    } else {
        PathBuf::from(pictures)
    };
    base.join("Screenshots")
}

fn union(a: RECT, b: RECT) -> RECT {
    RECT {
        left: a.left.min(b.left),
        top: a.top.min(b.top),
        right: a.right.max(b.right),
        bottom: a.bottom.max(b.bottom),
    }
}

fn intersect(a: RECT, b: RECT) -> RECT {
    RECT {
        left: a.left.max(b.left),
        top: a.top.max(b.top),
        right: a.right.min(b.right),
        bottom: a.bottom.min(b.bottom),
    }
}

fn screen_rect(monitor: &str) -> Option<RECT> {
    let all = all_monitors();
    if monitor == "all" {
        return all.iter().map(|m| m.rect).reduce(union);
    }
    // Ist der gewaehlte Bildschirm abgesteckt, gilt der Hauptbildschirm.
    all.iter()
        .find(|m| m.name == monitor)
        .or_else(|| all.iter().find(|m| m.primary))
        .map(|m| m.rect)
}

fn window_rect() -> Option<RECT> {
    let mut r = RECT::default();
    unsafe {
        let hwnd = GetForegroundWindow();
        let size = size_of::<RECT>() as u32;
        // Ohne den unsichtbaren Rand, den GetWindowRect mitzaehlt
        DwmGetWindowAttribute(
            hwnd,
            DWMWA_EXTENDED_FRAME_BOUNDS,
            &mut r as *mut _ as _,
            size,
        )
        .ok()?;
    }
    Some(intersect(r, screen_rect("all")?))
}

/// BGRA-Pixel eines Bitmaps, oberste Zeile zuerst.
pub fn read_pixels(dc: HDC, bitmap: HBITMAP, w: i32, h: i32) -> Option<Vec<u8>> {
    let mut info = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: w,
            biHeight: -h,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        },
        ..Default::default()
    };
    let mut px = vec![0u8; w as usize * h as usize * 4];
    let lines = unsafe {
        GetDIBits(
            dc,
            bitmap,
            0,
            h as u32,
            Some(px.as_mut_ptr() as _),
            &mut info,
            DIB_RGB_COLORS,
        )
    };
    (lines == h).then_some(px)
}

fn capture(r: RECT) -> Option<RgbaImage> {
    let (w, h) = (r.right - r.left, r.bottom - r.top);
    if w <= 0 || h <= 0 {
        return None;
    }
    let px = unsafe {
        let screen = GetDC(None);
        let dc = CreateCompatibleDC(Some(screen));
        let bitmap = CreateCompatibleBitmap(screen, w, h);
        let old = SelectObject(dc, bitmap.into());
        let copied = BitBlt(dc, 0, 0, w, h, Some(screen), r.left, r.top, SRCCOPY);
        SelectObject(dc, old);
        let px = copied.ok().and_then(|()| read_pixels(dc, bitmap, w, h));
        let _ = DeleteObject(bitmap.into());
        let _ = DeleteDC(dc);
        ReleaseDC(None, screen);
        px
    };
    let mut px = px?;
    for p in px.as_chunks_mut::<4>().0 {
        p.swap(0, 2);
        p[3] = 255;
    }
    RgbaImage::from_raw(w as u32, h as u32, px)
}

fn save(img: &RgbaImage, dir: &Path) -> Result<(), ShotError> {
    std::fs::create_dir_all(dir)?;
    let t = unsafe { GetLocalTime() };
    let name = format!(
        "Screenshot {:04}-{:02}-{:02} {:02}{:02}{:02}-{:03}.png",
        t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute, t.wSecond, t.wMilliseconds
    );
    // Ohne Transparenz ist die Datei kleiner
    let rgb = image::DynamicImage::ImageRgba8(img.clone()).to_rgb8();
    rgb.save(dir.join(name)).map_err(|e| match e {
        image::ImageError::IoError(e) => e.into(),
        _ => ShotError::Failed,
    })
}

fn copy(img: RgbaImage) -> Result<(), ShotError> {
    let (width, height) = (img.width() as usize, img.height() as usize);
    let data = arboard::ImageData {
        width,
        height,
        bytes: img.into_raw().into(),
    };
    arboard::Clipboard::new()
        .and_then(|mut c| c.set_image(data))
        .map_err(|_| ShotError::Failed)
}

/// Das Snipping Tool legt den Bereich in die Zwischenablage; von dort wird er gespeichert.
/// `None` = abgebrochen.
fn region(folder: Option<&Path>) -> Option<Result<ShotOk, ShotError>> {
    let before = unsafe { GetClipboardSequenceNumber() };
    let started = unsafe {
        ShellExecuteW(
            None,
            w!("open"),
            w!("ms-screenclip:"),
            PCWSTR::null(),
            PCWSTR::null(),
            SW_SHOWNORMAL,
        )
    };
    if started.0 as usize <= 32 {
        return Some(Err(ShotError::Failed));
    }
    let end = Instant::now() + REGION_TIME;
    while Instant::now() < end {
        std::thread::sleep(Duration::from_millis(200));
        let now = unsafe { GetClipboardSequenceNumber() };
        if now == before {
            continue;
        }
        let Ok(img) = arboard::Clipboard::new().and_then(|mut c| c.get_image()) else {
            continue; // Text kopiert oder das Bild ist noch nicht fertig
        };
        let Some(dir) = folder else {
            return Some(Ok(ShotOk::Copied));
        };
        let img = RgbaImage::from_raw(img.width as u32, img.height as u32, img.bytes.into_owned());
        return Some(match img {
            Some(img) => save(&img, dir).map(|()| ShotOk::Saved),
            None => Err(ShotError::Failed),
        });
    }
    None
}

/// `None` = in der Auswahl abgebrochen.
pub fn take(shot: &Shot) -> Option<Result<ShotOk, ShotError>> {
    com(COINIT_APARTMENTTHREADED);
    let rect = match shot.area {
        Area::Region => return region(shot.folder.as_deref()),
        Area::Full => screen_rect(&shot.monitor),
        Area::Window => window_rect(),
    };
    let Some(img) = rect.and_then(capture) else {
        return Some(Err(ShotError::Failed));
    };
    let saved = shot.folder.as_ref().map(|dir| save(&img, dir));
    let copied = shot.copy.then(|| copy(img));
    Some(match (saved, copied) {
        (Some(Err(e)), _) | (_, Some(Err(e))) => Err(e),
        (Some(Ok(())), _) => Ok(ShotOk::Saved),
        _ => Ok(ShotOk::Copied),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rects() {
        let r = |left, top, right, bottom| RECT {
            left,
            top,
            right,
            bottom,
        };
        // zweiter Bildschirm links vom ersten
        let (a, b) = (r(0, 0, 1920, 1080), r(-1280, 0, 0, 1024));
        assert_eq!(union(a, b), r(-1280, 0, 1920, 1080));
        assert_eq!(intersect(r(-8, -8, 500, 400), a), r(0, 0, 500, 400));
        assert!(capture(r(10, 10, 10, 20)).is_none());
    }
}
