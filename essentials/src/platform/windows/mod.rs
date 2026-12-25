pub mod audio;
pub mod command;
pub mod dialog;
pub mod media;
pub mod open;
pub mod screenshot;
mod window;

use windows::core::{w, HSTRING, PCWSTR, PWSTR};
use windows::Win32::System::Com::{CoInitializeEx, CoTaskMemFree, COINIT};
use windows::Win32::UI::HiDpi::{
    SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
};
use windows::Win32::UI::Shell::{
    ShellExecuteExW, SEE_MASK_FLAG_NO_UI, SEE_MASK_NOASYNC, SHELLEXECUTEINFOW,
};
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

pub fn init() {
    // Ohne das liefert Windows bei skalierten Bildschirmen verkleinerte Screenshots.
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    }
}

/// Meldet den aktuellen Thread bei COM an; mehrfach aufrufen schadet nicht.
fn com(model: COINIT) {
    unsafe {
        let _ = CoInitializeEx(None, model);
    }
}

/// Uebernimmt einen von COM angelegten Text und gibt dessen Speicher frei.
fn take_string(p: PWSTR) -> String {
    if p.is_null() {
        return String::new();
    }
    unsafe {
        let s = p.to_string().unwrap_or_default();
        CoTaskMemFree(Some(p.0 as _));
        s
    }
}

/// Oeffnet Programm, Datei, Ordner oder Adresse wie ein Doppelklick im Explorer.
fn launch(target: &HSTRING, dir: Option<&HSTRING>) -> bool {
    let mut info = SHELLEXECUTEINFOW {
        cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
        // Unsere Threads haben keine Nachrichtenschleife. Ohne NOASYNC wuerde Windows den Start
        // manchmal an sie zurueckgeben und er bliebe haengen.
        fMask: SEE_MASK_NOASYNC | SEE_MASK_FLAG_NO_UI,
        lpVerb: w!("open"),
        lpFile: PCWSTR(target.as_ptr()),
        lpDirectory: dir.map_or(PCWSTR::null(), |d| PCWSTR(d.as_ptr())),
        nShow: SW_SHOWNORMAL.0,
        ..Default::default()
    };
    unsafe { ShellExecuteExW(&mut info) }.is_ok()
}
