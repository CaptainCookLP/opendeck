pub mod audio;
pub mod dialog;
pub mod media;
pub mod open;
pub mod screenshot;
mod window;

use windows::core::PWSTR;
use windows::Win32::System::Com::{CoInitializeEx, CoTaskMemFree, COINIT};
use windows::Win32::UI::HiDpi::{
    SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
};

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
