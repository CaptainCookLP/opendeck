//! Befehlszeilen ausfuehren, wie in der Eingabeaufforderung getippt.

use windows::core::{HSTRING, PCWSTR, PWSTR};
use windows::Win32::Foundation::{CloseHandle, HANDLE, WAIT_TIMEOUT};
use windows::Win32::System::Threading::*;

/// Fenster geschlossen oder Strg+C: Das war Absicht und kein Fehler.
const CONTROL_C_EXIT: u32 = 0xC000_013A;

pub struct Process(HANDLE);

impl Drop for Process {
    fn drop(&mut self) {
        unsafe {
            let _ = CloseHandle(self.0);
        }
    }
}

impl Process {
    /// Startet `line` ueber cmd.exe, damit auch `dir`, `|`, `>`, %NAME% und Batchdateien gehen.
    pub fn start(line: &str, window: bool) -> Option<Self> {
        let system = std::env::var("SystemRoot").ok()?;
        let cmd = format!(r"{system}\System32\cmd.exe");
        // Mit /s entfernt cmd nur das erste und letzte Anfuehrungszeichen, alle anderen bleiben.
        let args = format!(r#""{cmd}" /d /s /c "{line}""#);
        let mut args: Vec<u16> = args.encode_utf16().chain([0]).collect();
        // Sonst waere es der Ordner des Plugins.
        let dir = std::env::var("USERPROFILE").ok().map(HSTRING::from);
        let flags = if window {
            CREATE_NEW_CONSOLE
        } else {
            CREATE_NO_WINDOW
        };
        let startup = STARTUPINFOW {
            cb: size_of::<STARTUPINFOW>() as u32,
            ..Default::default()
        };
        let mut info = PROCESS_INFORMATION::default();
        unsafe {
            // Keine Handles vererben: Die Ausgabe gehoert ins Fenster, nicht ins Log von OpenDeck.
            CreateProcessW(
                &HSTRING::from(cmd),
                Some(PWSTR(args.as_mut_ptr())),
                None,
                None,
                false,
                flags,
                None,
                dir.as_ref().map_or(PCWSTR::null(), |d| PCWSTR(d.as_ptr())),
                &startup,
                &mut info,
            )
            .ok()?;
            let _ = CloseHandle(info.hThread);
        }
        Some(Process(info.hProcess))
    }

    /// `None` = laeuft noch, sonst ob der Befehl ohne Fehler beendet wurde
    pub fn finished(&mut self) -> Option<bool> {
        unsafe {
            if WaitForSingleObject(self.0, 0) == WAIT_TIMEOUT {
                return None;
            }
            let mut code = 0;
            let known = GetExitCodeProcess(self.0, &mut code).is_ok();
            Some(known && (code == 0 || code == CONTROL_C_EXIT))
        }
    }
}
