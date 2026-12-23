//! Oeffnet beim Druecken die Claude-App oder ein eigenes Programm.

use crate::settings::Target;

/// Links aus der offiziellen Doku:
/// https://support.claude.com/en/articles/14729294-open-claude-desktop-with-a-link
/// https://code.claude.com/docs/en/deep-links
const CLAUDE_APP: &str = "claude://code/new";
const TERMINAL: &str = "claude-cli://open";
const VSCODE: &str = "vscode://anthropic.claude-code/open";
const USAGE_PAGE: &str = "https://claude.ai/settings/usage";

/// `false`, wenn sich das Ziel nicht oeffnen liess.
pub fn open(target: &Target) -> bool {
    match target {
        Target::Nothing => true,
        Target::ClaudeApp => launch(CLAUDE_APP, ""),
        Target::Terminal => launch(TERMINAL, ""),
        Target::VsCode => launch(VSCODE, ""),
        Target::UsagePage => launch(USAGE_PAGE, ""),
        Target::Custom { path, args } => !path.is_empty() && launch(path, args),
    }
}

/// Programme, Dateien, Ordner, Verknuepfungen und Links, wie im Dialog "Ausfuehren".
#[cfg(windows)]
fn launch(what: &str, args: &str) -> bool {
    use windows::core::{w, HSTRING};
    use windows::Win32::System::Com::{
        CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE,
    };
    use windows::Win32::UI::Shell::ShellExecuteW;
    use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

    let (what, args) = (what.to_string(), args.to_string());
    // Eigener Thread: ShellExecute braucht COM und soll den Zustand des Hauptthreads nicht aendern
    std::thread::spawn(move || {
        let dir = std::path::Path::new(&what)
            .parent()
            .filter(|p| p.is_dir())
            .map(|p| HSTRING::from(p.as_os_str()))
            .unwrap_or_default();
        unsafe {
            let com = CoInitializeEx(None, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE);
            let result = ShellExecuteW(
                None,
                w!("open"),
                &HSTRING::from(what),
                &HSTRING::from(args),
                &dir,
                SW_SHOWNORMAL,
            );
            if com.is_ok() {
                CoUninitialize();
            }
            // Laut Doku bedeutet ein Wert ueber 32 Erfolg
            result.0 as isize > 32
        }
    })
    .join()
    .unwrap_or(false)
}

#[cfg(not(windows))]
fn launch(what: &str, args: &str) -> bool {
    use std::process::{Command, Stdio};
    let is_link = what.contains("://");
    // Dateien und Ordner oeffnet xdg-open, Programme werden direkt gestartet
    let is_document = !is_link && what.contains('/') && !is_executable(what);
    let mut command = if is_link || is_document {
        let mut c = Command::new("xdg-open");
        c.arg(what);
        c
    } else {
        let mut c = Command::new(what);
        c.args(split_args(args));
        c
    };
    let child = command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
    match child {
        Ok(mut child) => {
            // Auf das Ende warten, damit kein Zombie-Prozess bleibt
            std::thread::spawn(move || child.wait());
            true
        }
        Err(_) => false,
    }
}

#[cfg(not(windows))]
fn is_executable(path: &str) -> bool {
    use std::os::unix::fs::PermissionsExt;
    std::fs::metadata(path).is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
}

/// Trennt an Leerzeichen; Text in Anfuehrungszeichen bleibt zusammen.
#[cfg(not(windows))]
fn split_args(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut word: Option<String> = None;
    let mut quote = None;
    for c in s.chars() {
        match quote {
            Some(q) if c == q => quote = None,
            Some(_) => word.get_or_insert_default().push(c),
            None if c == '"' || c == '\'' => {
                quote = Some(c);
                word.get_or_insert_default();
            }
            None if c.is_whitespace() => out.extend(word.take()),
            None => word.get_or_insert_default().push(c),
        }
    }
    out.extend(word);
    out
}

#[cfg(all(test, not(windows)))]
mod tests {
    use super::*;

    #[test]
    fn splits_arguments() {
        assert_eq!(
            split_args(r#" -a "b c"  --x='1 2' "" "#),
            ["-a", "b c", "--x=1 2", ""]
        );
        assert!(split_args("  ").is_empty());
    }

    #[test]
    fn reports_missing_programs() {
        let custom = |path: &str| Target::Custom {
            path: path.into(),
            args: String::new(),
        };
        assert!(!open(&custom("")));
        assert!(!open(&custom("gibt-es-nicht-4711")));
        assert!(open(&Target::Nothing));
    }
}
