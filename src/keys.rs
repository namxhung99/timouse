//! Portable key names <-> native key codes. Unknown keys become `Key<code>`,
//! so any key on any keyboard, remote or presenter can still be mapped.

use std::borrow::Cow;

/// (name, macOS virtual keycode, Windows virtual-key code). `NO` = not on that platform.
const NO: u16 = u16::MAX;

#[rustfmt::skip]
const KEYS: &[(&str, u16, u16)] = &[
    ("A",0,0x41),("B",11,0x42),("C",8,0x43),("D",2,0x44),("E",14,0x45),("F",3,0x46),("G",5,0x47),
    ("H",4,0x48),("I",34,0x49),("J",38,0x4A),("K",40,0x4B),("L",37,0x4C),("M",46,0x4D),("N",45,0x4E),
    ("O",31,0x4F),("P",35,0x50),("Q",12,0x51),("R",15,0x52),("S",1,0x53),("T",17,0x54),("U",32,0x55),
    ("V",9,0x56),("W",13,0x57),("X",7,0x58),("Y",16,0x59),("Z",6,0x5A),
    ("0",29,0x30),("1",18,0x31),("2",19,0x32),("3",20,0x33),("4",21,0x34),("5",23,0x35),
    ("6",22,0x36),("7",26,0x37),("8",28,0x38),("9",25,0x39),
    ("F1",122,0x70),("F2",120,0x71),("F3",99,0x72),("F4",118,0x73),("F5",96,0x74),("F6",97,0x75),
    ("F7",98,0x76),("F8",100,0x77),("F9",101,0x78),("F10",109,0x79),("F11",103,0x7A),
    ("F12",111,0x7B),("F13",105,0x7C),("F14",107,0x7D),("F15",113,0x7E),("F16",106,0x7F),
    ("F17",64,0x80),("F18",79,0x81),("F19",80,0x82),("F20",90,0x83),
    ("Enter",36,0x0D),("Tab",48,0x09),("Space",49,0x20),("Backspace",51,0x08),("Delete",117,0x2E),
    ("Escape",53,0x1B),("Insert",114,0x2D),("Home",115,0x24),("End",119,0x23),
    ("PageUp",116,0x21),("PageDown",121,0x22),("Left",123,0x25),("Right",124,0x27),
    ("Up",126,0x26),("Down",125,0x28),
    ("Minus",27,0xBD),("Equal",24,0xBB),("LeftBracket",33,0xDB),("RightBracket",30,0xDD),
    ("Semicolon",41,0xBA),("Quote",39,0xDE),("Comma",43,0xBC),("Period",47,0xBE),
    ("Slash",44,0xBF),("Backslash",42,0xDC),("Grave",50,0xC0),
    ("Num0",82,0x60),("Num1",83,0x61),("Num2",84,0x62),("Num3",85,0x63),("Num4",86,0x64),
    ("Num5",87,0x65),("Num6",88,0x66),("Num7",89,0x67),("Num8",91,0x68),("Num9",92,0x69),
    ("PrintScreen",NO,0x2C),("ContextMenu",110,0x5D),
    ("VolumeUp",NO,0xAF),("VolumeDown",NO,0xAE),("Mute",NO,0xAD),
    ("MediaPlayPause",NO,0xB3),("MediaNext",NO,0xB0),("MediaPrev",NO,0xB1),("MediaStop",NO,0xB2),
    ("BrightnessUp",NO,NO),("BrightnessDown",NO,NO),
    ("BrowserBack",NO,0xA6),("BrowserForward",NO,0xA7),("BrowserRefresh",NO,0xA8),
    ("BrowserSearch",NO,0xAA),("BrowserHome",NO,0xAC),
];

/// macOS "system defined" media key codes (NX_KEYTYPE_*).
pub const MAC_MEDIA: &[(&str, u16)] = &[
    ("VolumeUp", 0),
    ("VolumeDown", 1),
    ("BrightnessUp", 2),
    ("BrightnessDown", 3),
    ("Mute", 7),
    ("MediaPlayPause", 16),
    ("MediaNext", 17),
    ("MediaPrev", 18),
    ("MediaNext", 19),
    ("MediaPrev", 20),
];

fn name_by(code: u16, column: fn(&(&'static str, u16, u16)) -> u16) -> Cow<'static, str> {
    KEYS.iter()
        .find(|k| column(k) == code)
        .map(|k| Cow::Borrowed(k.0))
        .unwrap_or_else(|| Cow::Owned(format!("Key{code}")))
}

fn raw(name: &str) -> Option<u16> {
    name.strip_prefix("Key").and_then(|n| n.parse().ok())
}

pub fn mac_name(code: u16) -> Cow<'static, str> {
    name_by(code, |k| k.1)
}

pub fn mac_code(name: &str) -> Option<u16> {
    KEYS.iter().find(|k| k.0 == name).map(|k| k.1).filter(|c| *c != NO).or_else(|| raw(name))
}

#[cfg_attr(not(windows), allow(dead_code))]
pub fn win_name(vk: u16) -> Cow<'static, str> {
    name_by(vk, |k| k.2)
}

#[cfg_attr(not(windows), allow(dead_code))]
pub fn win_code(name: &str) -> Option<u16> {
    KEYS.iter().find(|k| k.0 == name).map(|k| k.2).filter(|c| *c != NO).or_else(|| raw(name))
}

pub fn all_names() -> Vec<&'static str> {
    KEYS.iter().map(|k| k.0).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_round_trip() {
        assert_eq!(mac_name(121), "PageDown");
        assert_eq!(win_code("PageDown"), Some(0x22));
        assert_eq!(mac_name(200), "Key200");
        assert_eq!(mac_code("Key200"), Some(200));
    }
}
