//! Fenster finden, nach vorn holen und schliessen.

use windows::core::{w, BOOL, PCWSTR};
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_CLOAKED};
use windows::Win32::System::Threading::{AttachThreadInput, GetCurrentThreadId};
use windows::Win32::UI::WindowsAndMessaging::*;

/// Desktop und Taskleiste gehoeren zu explorer.exe. WM_CLOSE an sie wuerde "Herunterfahren" oeffnen.
const SHELL_CLASSES: [&str; 5] = [
    "Progman",
    "WorkerW",
    "Shell_TrayWnd",
    "Shell_SecondaryTrayWnd",
    "NotifyIconOverflowWindow",
];

fn class(hwnd: HWND) -> String {
    let mut buf = [0u16; 128];
    let n = unsafe { GetClassNameW(hwnd, &mut buf) };
    String::from_utf16_lossy(&buf[..n.max(0) as usize])
}

fn pid(hwnd: HWND) -> u32 {
    let mut pid = 0;
    unsafe { GetWindowThreadProcessId(hwnd, Some(&mut pid)) };
    pid
}

/// Store-Apps stecken in einem Rahmen, der zu ApplicationFrameHost.exe gehoert.
fn app_pid(hwnd: HWND) -> u32 {
    unsafe {
        FindWindowExW(
            Some(hwnd),
            None,
            w!("Windows.UI.Core.CoreWindow"),
            PCWSTR::null(),
        )
    }
    .map_or_else(|_| pid(hwnd), pid)
}

fn is_main_window(hwnd: HWND) -> bool {
    unsafe {
        if !IsWindowVisible(hwnd).as_bool()
            || GetWindowTextLengthW(hwnd) == 0
            || GetWindow(hwnd, GW_OWNER).is_ok_and(|o| !o.is_invalid())
            || GetWindowLongPtrW(hwnd, GWL_EXSTYLE) as u32 & WS_EX_TOOLWINDOW.0 != 0
        {
            return false;
        }
        // Unsichtbar gehaltene Fenster angehaltener Store-Apps
        let mut cloaked = 0u32;
        let _ = DwmGetWindowAttribute(hwnd, DWMWA_CLOAKED, &mut cloaked as *mut _ as _, 4);
        cloaked == 0 && !SHELL_CLASSES.contains(&class(hwnd).as_str())
    }
}

unsafe extern "system" fn collect(hwnd: HWND, list: LPARAM) -> BOOL {
    let list = &mut *(list.0 as *mut Vec<HWND>);
    list.push(hwnd);
    true.into()
}

/// Sichtbare Hauptfenster der Prozesse, das vorderste zuerst.
pub fn of_processes(pids: &[u32]) -> Vec<HWND> {
    let mut all: Vec<HWND> = Vec::new();
    if !pids.is_empty() {
        unsafe {
            let _ = EnumWindows(Some(collect), LPARAM(&mut all as *mut _ as isize));
        }
    }
    all.retain(|h| is_main_window(*h) && pids.contains(&app_pid(*h)));
    all
}

/// Bittet das Fenster, sich zu schliessen. Bei ungespeicherten Aenderungen fragt das Programm nach.
pub fn close(hwnd: HWND) -> bool {
    unsafe { PostMessageW(Some(hwnd), WM_CLOSE, WPARAM(0), LPARAM(0)) }.is_ok()
}

pub fn focus(hwnd: HWND) -> bool {
    unsafe {
        if IsIconic(hwnd).as_bool() {
            let _ = ShowWindowAsync(hwnd, SW_RESTORE);
        }
        if SetForegroundWindow(hwnd).as_bool() {
            return true;
        }
        // Windows erlaubt den Wechsel nur dem Programm im Vordergrund, also kurz bei ihm anhaengen.
        let front = GetWindowThreadProcessId(GetForegroundWindow(), None);
        let own = GetCurrentThreadId();
        if front == 0 || !AttachThreadInput(own, front, true).as_bool() {
            return false;
        }
        let _ = BringWindowToTop(hwnd);
        let done = SetForegroundWindow(hwnd).as_bool();
        let _ = AttachThreadInput(own, front, false);
        done
    }
}
