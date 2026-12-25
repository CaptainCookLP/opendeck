//! Programme, Dateien, Ordner und Webseiten oeffnen; Programme und Ordner auch schliessen.

use super::{com, launch, window};
use crate::cover;
use crate::platform::OpenInfo;
use crate::settings::{Kind, Target};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use windows::core::{w, Interface, Result, BSTR, HSTRING, PCWSTR, PWSTR};
use windows::Win32::Foundation::{CloseHandle, HWND, MAX_PATH, SIZE};
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::Storage::FileSystem::SearchPathW;
use windows::Win32::System::Com::*;
use windows::Win32::System::Diagnostics::ToolHelp::*;
use windows::Win32::System::Threading::*;
use windows::Win32::System::Variant::VARIANT;
use windows::Win32::UI::Shell::*;

/// Eintrag aus "shell:AppsFolder" (Store-Apps); die Datei dahinter ist nicht direkt erreichbar.
fn is_shell(path: &str) -> bool {
    path.get(..6)
        .is_some_and(|p| p.eq_ignore_ascii_case("shell:"))
}

/// Ersetzt %NAME% durch Umgebungsvariablen; Unbekanntes bleibt stehen.
fn expand(path: &str) -> String {
    let mut out = String::new();
    let mut rest = path;
    while let Some((before, after)) = rest.split_once('%') {
        out.push_str(before);
        match after.split_once('%') {
            Some((name, tail)) if std::env::var(name).is_ok() => {
                out.push_str(&std::env::var(name).unwrap_or_default());
                rest = tail;
            }
            _ => {
                out.push('%');
                rest = after;
            }
        }
    }
    out + rest
}

/// Voller Pfad; "notepad.exe" ohne Ordner wird wie in "Ausfuehren" gesucht.
fn resolve(path: &str) -> Option<PathBuf> {
    let path = expand(path);
    let p = Path::new(&path);
    if p.is_absolute() {
        return p.exists().then(|| p.to_path_buf());
    }
    let mut buf = [0u16; 1024];
    let n = unsafe {
        SearchPathW(
            PCWSTR::null(),
            &HSTRING::from(path.as_str()),
            w!(".exe"),
            Some(&mut buf),
            None,
        )
    } as usize;
    (n > 0 && n < buf.len()).then(|| PathBuf::from(String::from_utf16_lossy(&buf[..n])))
}

pub fn exists(t: &Target) -> bool {
    match t.kind {
        Kind::Url | Kind::Command => true,
        Kind::Folder => is_shell(&t.path) || resolve(&t.path).is_some_and(|p| p.is_dir()),
        _ => is_shell(&t.path) || resolve(&t.path).is_some_and(|p| p.is_file()),
    }
}

/// Woran ein laufendes Programm erkannt wird.
#[derive(Clone, Debug, PartialEq)]
struct Program {
    /// Name der EXE in Kleinbuchstaben
    exe: String,
    /// Voller Pfad in Kleinbuchstaben; `None` = der Name genuegt
    path: Option<String>,
}

/// Einheitliche Schreibweise zum Vergleichen: Kurznamen (RUNNER~1) und Verknuepfungen im
/// Dateisystem aufgeloest, Kleinbuchstaben.
fn real_path(path: &Path) -> String {
    let full = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    full.to_string_lossy().to_lowercase()
}

fn file_name(path: &Path) -> String {
    let name = path.file_name().unwrap_or_default();
    name.to_string_lossy().to_lowercase()
}

/// `--processStart Discord.exe`: So starten Discord und andere ueber ihren Updater (Squirrel).
fn squirrel_target(args: &str) -> Option<String> {
    let mut words = args.split_whitespace();
    words.find(|a| a.eq_ignore_ascii_case("--processStart"))?;
    Some(words.next()?.trim_matches('"').to_lowercase())
}

fn shortcut(path: &Path) -> Result<(PathBuf, String)> {
    unsafe {
        let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_ALL)?;
        let file: IPersistFile = link.cast()?;
        file.Load(&HSTRING::from(path), STGM_READ)?;
        let mut target = [0u16; MAX_PATH as usize];
        link.GetPath(&mut target, std::ptr::null_mut(), 0)?;
        let mut args = [0u16; 1024];
        link.GetArguments(&mut args)?;
        let text = |b: &[u16]| {
            let end = b.iter().position(|c| *c == 0).unwrap_or(b.len());
            String::from_utf16_lossy(&b[..end])
        };
        Ok((PathBuf::from(text(&target)), text(&args)))
    }
}

fn program(t: &Target) -> Option<Program> {
    let by_name = |exe: String| Program { exe, path: None };
    if !t.process.is_empty() {
        let mut exe = file_name(Path::new(&t.process));
        if !exe.ends_with(".exe") {
            exe += ".exe";
        }
        return Some(by_name(exe));
    }
    if is_shell(&t.path) {
        return None;
    }
    let mut path = resolve(&t.path)?;
    if file_name(&path).ends_with(".lnk") {
        let (target, args) = shortcut(&path).ok()?;
        if let Some(exe) = squirrel_target(&args) {
            return Some(by_name(exe));
        }
        path = target;
    }
    let exe = file_name(&path);
    let full = real_path(&path);
    // In Windows 11 startet Notepad & Co. aus dem Windows-Ordner nur noch die Store-App.
    let windows = std::env::var("SystemRoot").unwrap_or_default();
    if full.starts_with(&real_path(Path::new(&windows))) {
        return Some(by_name(if exe == "calc.exe" {
            "calculatorapp.exe".into()
        } else {
            exe
        }));
    }
    exe.ends_with(".exe").then_some(Program {
        exe,
        path: Some(full),
    })
}

fn process_path(pid: u32) -> Option<String> {
    unsafe {
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut buf = [0u16; 1024];
        let mut n = buf.len() as u32;
        let r = QueryFullProcessImageNameW(h, PROCESS_NAME_WIN32, PWSTR(buf.as_mut_ptr()), &mut n);
        let _ = CloseHandle(h);
        r.ok()?;
        let path = String::from_utf16_lossy(&buf[..n as usize]);
        Some(real_path(Path::new(&path)))
    }
}

fn pids(p: &Program) -> Vec<u32> {
    let mut out = Vec::new();
    unsafe {
        let Ok(snapshot) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else {
            return out;
        };
        let mut e = PROCESSENTRY32W {
            dwSize: size_of::<PROCESSENTRY32W>() as u32,
            ..Default::default()
        };
        let mut more = Process32FirstW(snapshot, &mut e).is_ok();
        while more {
            let end = e.szExeFile.iter().position(|c| *c == 0).unwrap_or(0);
            let exe = String::from_utf16_lossy(&e.szExeFile[..end]).to_lowercase();
            if exe == p.exe {
                // Bei Programmen mit Adminrechten ist der Pfad nicht lesbar, dann zaehlt der Name.
                let same = match (&p.path, process_path(e.th32ProcessID)) {
                    (Some(want), Some(is)) => *want == is,
                    _ => true,
                };
                if same {
                    out.push(e.th32ProcessID);
                }
            }
            more = Process32NextW(snapshot, &mut e).is_ok();
        }
        let _ = CloseHandle(snapshot);
    }
    out
}

fn url_to_path(url: &BSTR) -> Option<String> {
    let mut buf = [0u16; 1024];
    let mut n = buf.len() as u32;
    unsafe {
        PathCreateFromUrlW(
            &HSTRING::from(url.to_string()),
            PWSTR(buf.as_mut_ptr()),
            &mut n,
            0,
        )
        .ok()?;
    }
    Some(String::from_utf16_lossy(&buf[..n as usize]))
}

/// Explorer-Fenster: (Fenster, Ordner). Mehrere Tabs liefern dasselbe Fenster mehrfach.
fn explorer() -> Result<Vec<(HWND, String)>> {
    let mut out = Vec::new();
    unsafe {
        let shell: IShellWindows = CoCreateInstance(&ShellWindows, None, CLSCTX_ALL)?;
        for i in 0..shell.Count()? {
            let Ok(browser) = shell
                .Item(&VARIANT::from(i))
                .and_then(|d| d.cast::<IWebBrowser2>())
            else {
                continue; // inzwischen geschlossen
            };
            if let (Ok(hwnd), Ok(url)) = (browser.HWND(), browser.LocationURL()) {
                // "Dieser PC" und andere Ansichten ohne Pfad zaehlen als Tab mit
                let path = url_to_path(&url).unwrap_or_default();
                out.push((HWND(hwnd.0 as _), real_path(Path::new(&path))));
            }
        }
    }
    Ok(out)
}

pub struct Client {
    icons: HashMap<String, Option<String>>, // Pfad -> Data-URI
}

impl Client {
    pub fn new() -> Self {
        com(COINIT_APARTMENTTHREADED);
        Client {
            icons: HashMap::new(),
        }
    }

    pub fn info(&mut self, t: &Target) -> OpenInfo {
        let exists = exists(t);
        let program = (t.kind == Kind::Program && exists)
            .then(|| program(t))
            .flatten();
        let icon = (t.kind == Kind::Program && exists)
            .then(|| {
                let load = || icon(&t.path);
                self.icons
                    .entry(t.path.clone())
                    .or_insert_with(load)
                    .clone()
            })
            .flatten();
        OpenInfo {
            exists,
            running: program.is_some_and(|p| !pids(&p).is_empty()),
            icon,
            logo: None,
        }
    }

    fn windows(&self, t: &Target) -> Vec<HWND> {
        match t.kind {
            Kind::Program => program(t)
                .map(|p| window::of_processes(&pids(&p)))
                .unwrap_or_default(),
            Kind::Folder => {
                let Some(path) = resolve(&t.path) else {
                    return Vec::new();
                };
                let path = real_path(&path);
                let all = explorer().unwrap_or_default();
                let found = all.iter().filter(|(_, p)| *p == path).map(|(h, _)| *h);
                found.collect()
            }
            _ => Vec::new(),
        }
    }

    /// Hat das Ziel ein offenes Fenster?
    pub fn is_open(&mut self, t: &Target) -> bool {
        !self.windows(t).is_empty()
    }

    pub fn open(&mut self, t: &Target) -> bool {
        let (path, dir) = match t.kind {
            Kind::Url => (t.url(), None),
            _ if is_shell(&t.path) => (t.path.clone(), None),
            _ => {
                let Some(p) = resolve(&t.path) else {
                    return false;
                };
                // Manche Programme finden ihre Dateien nur mit dem eigenen Ordner als Arbeitsordner.
                let dir = p.parent().filter(|_| t.kind == Kind::Program);
                (p.to_string_lossy().into_owned(), dir.map(HSTRING::from))
            }
        };
        launch(&HSTRING::from(path), dir.as_ref())
    }

    pub fn focus(&mut self, t: &Target) -> bool {
        self.windows(t).first().is_some_and(|h| window::focus(*h))
    }

    pub fn close(&mut self, t: &Target) -> bool {
        let windows = self.windows(t);
        if t.kind == Kind::Folder {
            // Ein Fenster mit weiteren Tabs bleibt offen, sonst gingen die anderen Ordner mit zu.
            let all = explorer().unwrap_or_default();
            let tabs = |h: &HWND| all.iter().filter(|(x, _)| x == h).count();
            let (single, shared): (Vec<_>, Vec<_>) = windows.iter().partition(|h| tabs(h) == 1);
            if single.is_empty() {
                return shared.first().is_some_and(|h| window::focus(*h));
            }
            return single.into_iter().all(window::close);
        }
        !windows.is_empty() && windows.into_iter().all(window::close)
    }
}

/// Programmsymbol wie im Explorer.
fn icon(path: &str) -> Option<String> {
    const EDGE: i32 = 96;
    let name = if is_shell(path) {
        HSTRING::from(path)
    } else {
        HSTRING::from(resolve(path)?.as_path())
    };
    unsafe {
        let factory: IShellItemImageFactory = SHCreateItemFromParsingName(&name, None).ok()?;
        let size = SIZE { cx: EDGE, cy: EDGE };
        let bitmap = factory.GetImage(size, SIIGBF_ICONONLY).ok()?;
        let pixels = bitmap_pixels(bitmap);
        let _ = DeleteObject(bitmap.into());
        let (w, h, mut px) = pixels?;
        let opaque = px.as_chunks::<4>().0.iter().all(|p| p[3] == 0);
        for p in px.as_chunks_mut::<4>().0 {
            p.swap(0, 2); // BGRA -> RGBA
            if opaque {
                p[3] = 255;
            } else if p[3] > 0 {
                // Windows liefert die Farben schon mit der Deckkraft multipliziert.
                for i in 0..3 {
                    p[i] = (u32::from(p[i]) * 255 / u32::from(p[3])).min(255) as u8;
                }
            }
        }
        cover::png(image::RgbaImage::from_raw(w, h, px)?)
    }
}

fn bitmap_pixels(bitmap: HBITMAP) -> Option<(u32, u32, Vec<u8>)> {
    unsafe {
        let mut b = BITMAP::default();
        let size = size_of::<BITMAP>() as i32;
        if GetObjectW(bitmap.into(), size, Some(&mut b as *mut _ as _)) == 0 {
            return None;
        }
        let dc = GetDC(None);
        let px = super::screenshot::read_pixels(dc, bitmap, b.bmWidth, b.bmHeight.abs());
        ReleaseDC(None, dc);
        Some((b.bmWidth as u32, b.bmHeight.unsigned_abs(), px?))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn target(kind: Kind, path: &str) -> Target {
        Target {
            kind,
            path: path.into(),
            process: String::new(),
            logo: String::new(),
            window: false,
        }
    }

    #[test]
    fn finds_programs_and_variables() {
        assert_eq!(expand("100%"), "100%");
        assert_eq!(expand("%GibtEsNicht%x"), "%GibtEsNicht%x");
        assert!(exists(&target(Kind::Program, "cmd.exe")));
        assert!(exists(&target(
            Kind::Program,
            r"%SystemRoot%\System32\cmd.exe"
        )));
        assert!(exists(&target(Kind::Folder, "%SystemRoot%")));
        assert!(!exists(&target(Kind::Program, "%SystemRoot%")));
        assert!(!exists(&target(Kind::File, r"C:\gibt\es\nicht.txt")));
    }

    #[test]
    fn folder_opens_and_closes() {
        let name = format!("essentials ordner {}", std::process::id());
        let dir = std::env::temp_dir().join(name);
        std::fs::create_dir_all(&dir).unwrap();
        let t = target(Kind::Folder, &dir.to_string_lossy());
        let mut c = Client::new();
        let wait_for = |c: &mut Client, open: bool| {
            let start = std::time::Instant::now();
            while c.is_open(&t) != open {
                let seen = explorer();
                assert!(start.elapsed().as_secs() < 30, "offen={open}: {seen:?}");
                std::thread::sleep(std::time::Duration::from_millis(200));
            }
        };
        assert!(c.open(&t));
        wait_for(&mut c, true);
        assert!(c.close(&t));
        wait_for(&mut c, false);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn reads_icon() {
        let icon = Client::new().info(&target(Kind::Program, "cmd.exe")).icon;
        assert!(icon.unwrap().starts_with("data:image/png;base64,"));
    }

    #[test]
    fn recognizes_programs() {
        let args = r#"--processStart "Discord.exe" --x"#;
        assert_eq!(squirrel_target(args).as_deref(), Some("discord.exe"));
        assert_eq!(squirrel_target("--other"), None);
        // Der Test selbst laeuft mit bekanntem Pfad
        let own = std::env::current_exe().unwrap();
        let p = program(&target(Kind::Program, &own.to_string_lossy())).unwrap();
        assert!(pids(&p).contains(&std::process::id()));
        let mut other = p.clone();
        other.path = Some(r"c:\anderer\ordner\x.exe".into());
        assert!(pids(&other).is_empty());
    }
}
