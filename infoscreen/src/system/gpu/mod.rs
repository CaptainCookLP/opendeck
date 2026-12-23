//! GPU-Auslastung in Prozent; bei mehreren Karten zaehlt die am staerksten ausgelastete.

#[cfg(target_os = "linux")]
#[path = "linux.rs"]
mod imp;
#[cfg(windows)]
#[path = "windows.rs"]
mod imp;

pub use imp::Gpu;
