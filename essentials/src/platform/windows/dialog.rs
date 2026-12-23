//! Auswahldialog von Windows fuer Programme, Dateien und Ordner.

use super::{com, take_string};
use crate::settings::Kind;
use windows::core::{w, Result};
use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_ALL, COINIT_APARTMENTTHREADED};
use windows::Win32::UI::Shell::Common::COMDLG_FILTERSPEC;
use windows::Win32::UI::Shell::{
    FileOpenDialog, IFileOpenDialog, FOS_FORCEFILESYSTEM, FOS_NODEREFERENCELINKS, FOS_PICKFOLDERS,
    SIGDN_FILESYSPATH,
};
use windows::Win32::UI::WindowsAndMessaging::GetForegroundWindow;

fn show(kind: Kind) -> Result<String> {
    com(COINIT_APARTMENTTHREADED);
    unsafe {
        let dialog: IFileOpenDialog = CoCreateInstance(&FileOpenDialog, None, CLSCTX_ALL)?;
        let mut options = dialog.GetOptions()? | FOS_FORCEFILESYSTEM;
        match kind {
            Kind::Folder => options |= FOS_PICKFOLDERS,
            Kind::Program => {
                // Verknuepfungen behalten, sie enthalten oft noetige Startparameter
                options |= FOS_NODEREFERENCELINKS;
                dialog.SetFileTypes(&[
                    COMDLG_FILTERSPEC {
                        pszName: w!("*.exe, *.lnk, *.bat, *.cmd"),
                        pszSpec: w!("*.exe;*.lnk;*.bat;*.cmd"),
                    },
                    COMDLG_FILTERSPEC {
                        pszName: w!("*.*"),
                        pszSpec: w!("*.*"),
                    },
                ])?;
            }
            _ => {}
        }
        dialog.SetOptions(options)?;
        // Vor dem OpenDeck-Fenster anzeigen, in dem gerade geklickt wurde
        dialog.Show(Some(GetForegroundWindow()))?;
        let path = dialog.GetResult()?.GetDisplayName(SIGDN_FILESYSPATH)?;
        Ok(take_string(path))
    }
}

/// `None` = abgebrochen
pub fn pick(kind: Kind) -> Option<String> {
    show(kind).ok().filter(|p| !p.is_empty())
}
