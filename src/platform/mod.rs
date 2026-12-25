//! Everything that talks to the operating system. Both back ends export the
//! same set of functions.

#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
pub use macos::*;

#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub use windows::*;

#[cfg(not(any(windows, target_os = "macos")))]
compile_error!("TiMouse supports macOS and Windows");

/// Other remappers that would fight over the same events.
pub const RIVALS: &[&str] = &[
    "bettermouse",
    "mac-mouse-fix",
    "linearmouse",
    "steermouse",
    "usboverdrive",
    "scrollreverser",
    "com.caldis.mos",
    "optionsplus",
    "logioptions",
    "x-mousebuttoncontrol",
    "xmousebuttoncontrol",
];
