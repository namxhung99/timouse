//! Cross-platform configuration model and persistence.

use serde::{Deserialize, Serialize};
use std::{fs, io, path::PathBuf};

#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(default)]
pub struct Mods {
    /// Command on macOS, Windows key on Windows.
    pub cmd: bool,
    pub ctrl: bool,
    /// Option on macOS.
    pub alt: bool,
    pub shift: bool,
}

impl Mods {
    pub const NONE: Mods = Mods { cmd: false, ctrl: false, alt: false, shift: false };

    pub fn is_empty(self) -> bool {
        self == Mods::NONE
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Trigger {
    Click,
    Hold,
    DragUp,
    DragDown,
    DragLeft,
    DragRight,
    ScrollUp,
    ScrollDown,
    /// Hold the button and move to scroll ("pan").
    DragScroll,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Action {
    /// Press a key (or media key) with modifiers.
    Keys {
        key: String,
        #[serde(default)]
        mods: Mods,
    },
    /// Emit a mouse click. 0 = left, 1 = right, 2 = middle, 3 = back, 4 = forward.
    Mouse {
        button: u8,
        #[serde(default = "one")]
        clicks: u8,
        #[serde(default)]
        mods: Mods,
    },
    /// A named system action, e.g. `mission_control`.
    System { id: String },
    /// Open an app, file, folder or URL.
    Open { target: String },
    /// Swallow the input.
    #[default]
    Disabled,
}

fn one() -> u8 {
    1
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct ButtonRule {
    pub button: u8,
    #[serde(default)]
    pub mods: Mods,
    pub trigger: Trigger,
    #[serde(default)]
    pub action: Action,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct KeyRule {
    pub key: String,
    #[serde(default)]
    pub mods: Mods,
    pub action: Action,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Scroll {
    pub reverse_vertical: bool,
    pub reverse_horizontal: bool,
    pub smooth: bool,
    /// Pixels per wheel notch when smooth scrolling.
    pub step: f64,
    /// Roughly how long one notch keeps gliding.
    pub duration_ms: f64,
    /// 0 = none, 1 = strong.
    pub acceleration: f64,
    pub shift_horizontal: bool,
    pub ctrl_zoom: bool,
    pub cmd_fast: bool,
    pub fast_multiplier: f64,
}

impl Default for Scroll {
    fn default() -> Self {
        Scroll {
            reverse_vertical: false,
            reverse_horizontal: false,
            smooth: true,
            step: 60.0,
            duration_ms: 260.0,
            acceleration: 0.4,
            shift_horizontal: true,
            ctrl_zoom: false,
            cmd_fast: false,
            fast_multiplier: 3.0,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Pan {
    pub invert: bool,
    pub inertia: bool,
    pub speed: f64,
}

impl Default for Pan {
    fn default() -> Self {
        Pan { invert: false, inertia: true, speed: 1.5 }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Pointer {
    /// Leave the system pointer settings alone unless this is on.
    pub enabled: bool,
    /// 0..1
    pub speed: f64,
    pub acceleration: bool,
}

impl Default for Pointer {
    fn default() -> Self {
        Pointer { enabled: false, speed: 0.5, acceleration: true }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Profile {
    pub name: String,
    /// Bundle identifiers (macOS) or executable names (Windows). Empty for the global profile.
    pub apps: Vec<String>,
    pub buttons: Vec<ButtonRule>,
    pub keys: Vec<KeyRule>,
    /// `None` means "use the global scroll settings".
    pub scroll: Option<Scroll>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Config {
    pub version: u32,
    pub enabled: bool,
    pub language: String,
    /// Settings window look: "system", "light" or "dark".
    pub theme: String,
    /// Which mouse picture and button list the settings window shows.
    pub mouse_type: String,
    pub launch_at_login: bool,
    pub long_press_ms: u64,
    /// Movement (px) before a press turns into a drag gesture.
    pub drag_threshold: f64,
    pub scroll: Scroll,
    pub pan: Pan,
    pub pointer: Pointer,
    pub global: Profile,
    pub profiles: Vec<Profile>,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            version: 1,
            enabled: true,
            language: "vi".into(),
            theme: "system".into(),
            mouse_type: "5".into(),
            launch_at_login: true,
            long_press_ms: 450,
            drag_threshold: 4.0,
            scroll: Scroll::default(),
            pan: Pan::default(),
            pointer: Pointer::default(),
            global: Profile::default(),
            profiles: Vec::new(),
        }
    }
}

impl Config {
    pub fn profile_for(&self, app: &str) -> Option<&Profile> {
        if app.is_empty() {
            return None;
        }
        self.profiles.iter().find(|p| p.apps.iter().any(|a| a.eq_ignore_ascii_case(app)))
    }
}

pub fn dir() -> PathBuf {
    if let Some(d) = std::env::var_os("TIMOUSE_CONFIG_DIR") {
        return PathBuf::from(d);
    }
    #[cfg(windows)]
    let base = std::env::var_os("APPDATA").map(PathBuf::from);
    #[cfg(not(windows))]
    let base = std::env::var_os("HOME").map(|h| PathBuf::from(h).join("Library/Application Support"));
    base.unwrap_or_else(std::env::temp_dir).join("TiMouse")
}

pub fn path() -> PathBuf {
    dir().join("config.json")
}

/// Loads the config. A damaged file is kept aside instead of being overwritten.
pub fn load() -> Config {
    let p = path();
    let Ok(text) = fs::read_to_string(&p) else { return Config::default() };
    match serde_json::from_str(&text) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("config unreadable ({e}); keeping a copy as config.broken.json");
            let _ = fs::copy(&p, p.with_file_name("config.broken.json"));
            Config::default()
        }
    }
}

pub fn save(cfg: &Config) -> io::Result<()> {
    fs::create_dir_all(dir())?;
    let tmp = path().with_extension("json.tmp");
    fs::write(&tmp, serde_json::to_vec_pretty(cfg)?)?;
    fs::rename(tmp, path())
}
