//! Richtet den Mod in Claude Code ein: Er liegt als Plugin-Ordner unter ~/.claude/skills/tokenmeter
//! und wird dort von Claude Code (Terminal, Claude-App, VS Code) in neuen Sitzungen geladen.
//! https://code.claude.com/docs/en/plugins/loading#find-where-a-plugin-came-from

use std::io;
use std::path::PathBuf;

const FILES: [(&str, &str); 3] = [
    (
        ".claude-plugin/plugin.json",
        include_str!("../claude-mod/.claude-plugin/plugin.json"),
    ),
    (
        "hooks/hooks.json",
        include_str!("../claude-mod/hooks/hooks.json"),
    ),
    (
        "hooks/register.js",
        include_str!("../claude-mod/hooks/register.js"),
    ),
];

pub enum Error {
    /// Es gibt keinen Claude-Ordner, Claude Code wurde also noch nie gestartet.
    NoClaude,
    Io,
}

impl From<io::Error> for Error {
    fn from(_: io::Error) -> Self {
        Error::Io
    }
}

fn config_dir() -> Option<PathBuf> {
    std::env::var_os("CLAUDE_CONFIG_DIR")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .or_else(|| crate::usage::home().map(|h| h.join(".claude")))
}

fn target() -> Option<PathBuf> {
    config_dir().map(|c| c.join("skills").join("tokenmeter"))
}

pub fn is_installed() -> bool {
    target().is_some_and(|t| FILES.iter().all(|(f, _)| t.join(f).is_file()))
}

pub fn install() -> Result<(), Error> {
    let config = config_dir().filter(|c| c.is_dir()).ok_or(Error::NoClaude)?;
    let target = config.join("skills").join("tokenmeter");
    for (name, content) in FILES {
        let path = target.join(name);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        if std::fs::read_to_string(&path).ok().as_deref() != Some(content) {
            std::fs::write(&path, content)?;
        }
    }
    Ok(())
}

/// Nach einem Update des Plugins auch den schon eingerichteten Mod erneuern.
pub fn update() {
    if is_installed() {
        let _ = install();
    }
}

/// Loescht nur die eigenen Dateien und danach leere Ordner.
pub fn remove() -> Result<(), Error> {
    let Some(target) = target() else {
        return Ok(());
    };
    for (name, _) in FILES {
        match std::fs::remove_file(target.join(name)) {
            Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(e.into()),
            _ => {}
        }
    }
    for dir in [".claude-plugin", "hooks", ""] {
        let _ = std::fs::remove_dir(target.join(dir));
    }
    Ok(())
}
