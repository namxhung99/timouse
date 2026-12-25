//! Imports a BetterMouse settings export (`*.plist`), so switching keeps your bindings.
//!
//! The export is a plist whose values are nested binary plists. Swift encodes
//! dictionaries with integer keys as flat `[key, value, key, value]` arrays.

use crate::config::{Action, ButtonRule, Config, Mods, Trigger};
use plist::{Dictionary, Value};
use std::io::Cursor;

pub struct Imported {
    pub config: Config,
    /// Human-readable remarks about anything skipped or approximated.
    pub notes: Vec<String>,
}

const CMD: i64 = 1 << 20;
const ALT: i64 = 1 << 19;
const CTRL: i64 = 1 << 18;
const SHIFT: i64 = 1 << 17;

fn mods_from(flags: i64) -> Mods {
    Mods {
        cmd: flags & CMD != 0,
        ctrl: flags & CTRL != 0,
        alt: flags & ALT != 0,
        shift: flags & SHIFT != 0,
    }
}

fn parse(bytes: &[u8]) -> Result<Value, String> {
    Value::from_reader(Cursor::new(bytes)).map_err(|e| format!("not a plist: {e}"))
}

fn int(v: Option<&Value>) -> i64 {
    v.and_then(|v| v.as_signed_integer()).unwrap_or(0)
}

fn flag(d: &Dictionary, key: &str) -> bool {
    d.get(key).and_then(Value::as_boolean).unwrap_or(false)
}

fn pairs(v: Option<&Value>) -> Vec<(i64, &Value)> {
    let Some(a) = v.and_then(Value::as_array) else { return Vec::new() };
    a.chunks_exact(2).filter_map(|c| Some((c[0].as_signed_integer()?, &c[1]))).collect()
}

/// BetterMouse action numbers, inferred from the order of its action names.
fn action(n: i64, target: &str) -> Option<Action> {
    let keys = |key: &str, flags: i64| Action::Keys { key: key.into(), mods: mods_from(flags) };
    let system = |id: &str| Action::System { id: id.into() };
    let mouse = |button, clicks, flags| Action::Mouse { button, clicks, mods: mods_from(flags) };
    Some(match n {
        0 => mouse(0, 2, 0),
        1 => mouse(0, 3, 0),
        2 => system("look_up"),
        3 => system("smart_zoom"),
        4 => system("forward"),
        5 => system("back"),
        6 => keys("MediaPrev", 0),
        7 => keys("MediaNext", 0),
        8 => keys("Mute", 0),
        9 => keys("VolumeUp", 0),
        10 => keys("VolumeDown", 0),
        13 => system("app_switch"),
        14 => system("space_right"),
        15 => system("space_left"),
        16 => system("mission_control"),
        17 => system("app_expose"),
        18 => mouse(0, 1, CMD),
        19 => mouse(0, 1, SHIFT | CMD),
        20 => mouse(0, 1, SHIFT),
        21 => mouse(0, 1, ALT),
        22 => system("zoom_in"),
        23 => system("zoom_out"),
        24 => mouse(2, 1, 0),
        25 => system("sleep"),
        28 => system("lock_screen"),
        29 => Action::Open { target: target.into() },
        30 => mouse(1, 1, 0),
        31 => system("scroll_left"),
        32 => system("scroll_right"),
        37 => mouse(0, 1, 0),
        39 => mouse(0, 1, CTRL | CMD),
        42 => Action::Open { target: target.into() },
        _ => return None,
    })
}

fn key_name(mac_code: i64) -> String {
    crate::keys::mac_name(mac_code as u16).into_owned()
}

pub fn better_mouse(bytes: &[u8], mut base: Config) -> Result<Imported, String> {
    let root = parse(bytes)?;
    let root = root.as_dictionary().ok_or("unexpected file layout")?;
    let blob = root
        .get("appitems")
        .and_then(Value::as_data)
        .ok_or("this is not a BetterMouse export (no `appitems`)")?;
    let items = parse(blob)?;
    let apps = items
        .as_dictionary()
        .and_then(|d| d.get("apps"))
        .and_then(Value::as_dictionary)
        .ok_or("no app settings in the file")?;

    let vi = base.language != "en";
    let mut notes = Vec::new();
    for (app_id, value) in apps {
        let Some(app) = value.as_dictionary() else { continue };
        if !app_id.is_empty() && !app.get("enabled").and_then(Value::as_boolean).unwrap_or(true) {
            continue;
        }
        let mut buttons = Vec::new();
        for (button, by_mods) in pairs(app.get("btn")) {
            for (mods_flags, triggers) in pairs(Some(by_mods)) {
                let Some(list) = triggers.as_array() else { continue };
                for chunk in list.chunks_exact(2) {
                    let trigger_name = chunk[0]
                        .as_dictionary()
                        .and_then(|d| d.keys().next())
                        .cloned()
                        .unwrap_or_default();
                    // The binding is stored as [tag, settings].
                    let Some(set) = chunk[1]
                        .as_array()
                        .and_then(|a| a.get(1))
                        .or(Some(&chunk[1]))
                        .and_then(Value::as_dictionary)
                    else {
                        continue;
                    };
                    let number = int(set.get("actionSel"));
                    let hotkey = flag(set, "isHotkey");
                    // A left/right "click-through only" entry carries no action.
                    if button <= 1 && !hotkey && number == 0 && mods_flags & (CMD | CTRL | ALT | SHIFT) == 0 {
                        continue;
                    }
                    let trigger = match trigger_name.as_str() {
                        "Click" => Trigger::Click,
                        "LongPress" | "Hold" => Trigger::Hold,
                        "DragUp" => Trigger::DragUp,
                        "DragDown" => Trigger::DragDown,
                        "DragLeft" => Trigger::DragLeft,
                        "DragRight" => Trigger::DragRight,
                        "ScrollUp" => Trigger::ScrollUp,
                        "ScrollDown" => Trigger::ScrollDown,
                        other => {
                            notes.push(if vi {
                                format!("Nút {button}: bỏ qua thao tác lạ `{other}`")
                            } else {
                                format!("button {button}: unknown trigger `{other}` skipped")
                            });
                            continue;
                        }
                    };
                    let act = if hotkey {
                        Action::Keys {
                            key: key_name(int(set.get("hotkeyKey"))),
                            mods: mods_from(int(set.get("hotkeyMod"))),
                        }
                    } else {
                        let target = set.get("appName").and_then(Value::as_string).unwrap_or("");
                        match action(number, target) {
                            Some(a) => a,
                            None => {
                                notes.push(if vi {
                                    format!("Nút {button}: chưa hỗ trợ hành động #{number}, đã bỏ qua")
                                } else {
                                    format!("button {button}: action #{number} not supported, skipped")
                                });
                                continue;
                            }
                        }
                    };
                    buttons.push(ButtonRule {
                        button: button as u8,
                        mods: mods_from(mods_flags),
                        trigger,
                        action: act,
                    });
                }
            }
        }

        let pan_button = app.get("panBtn").and_then(Value::as_signed_integer);
        if let Some(b) = pan_button.filter(|b| (1..=31).contains(b)) {
            buttons.push(ButtonRule {
                button: b as u8,
                mods: mods_from(int(app.get("panMod"))),
                trigger: Trigger::DragScroll,
                action: Action::Disabled,
            });
        }

        let scroll = app.get("scl").and_then(Value::as_dictionary).map(|s| {
            let mut out = base.scroll.clone();
            out.smooth = flag(s, "smoothEn");
            out.reverse_vertical = flag(s, "vertInvEn");
            out.reverse_horizontal = flag(s, "horiInvEn");
            // Each modifier behaviour is on when a modifier is assigned to it.
            out.shift_horizontal = int(s.get("shiftSclMod")) != 0;
            out.ctrl_zoom = int(s.get("ctrlSclMod")) != 0;
            out.cmd_fast = int(s.get("cmdSclMod")) != 0;
            if let Some(g) = s.get("cmdSclGain").and_then(Value::as_real) {
                out.fast_multiplier = g;
            }
            out
        });

        if app_id.is_empty() {
            base.global.buttons = buttons;
            if let Some(s) = scroll {
                base.scroll = s;
            }
            base.pan.invert = flag(app, "panInvert");
            base.pan.inertia = flag(app, "panInertia");
            if !app.get("key").and_then(Value::as_array).is_none_or(Vec::is_empty) {
                notes.push(
                    if vi {
                        "Chưa nhập được phím đã gán; thêm lại ở tab Phím"
                    } else {
                        "keyboard mappings are not imported; add them in the Keys tab"
                    }
                    .into(),
                );
            }
        } else {
            base.profiles.retain(|p| !p.apps.contains(app_id));
            let name = app_id.rsplit('.').next().unwrap_or(app_id).to_owned();
            base.profiles.push(crate::config::Profile {
                name,
                apps: vec![app_id.clone()],
                buttons,
                keys: Vec::new(),
                scroll,
            });
        }
    }
    notes.push(
        if vi {
            "Tốc độ cuộn và độ lướt khác đơn vị; chỉnh lại ở tab Cuộn"
        } else {
            "scroll speed and glide length use different units; tune them in the Scroll tab"
        }
        .into(),
    );
    Ok(Imported { config: base, notes })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dict(pairs: Vec<(&str, Value)>) -> Value {
        Value::Dictionary(pairs.into_iter().map(|(k, v)| (k.to_owned(), v)).collect())
    }

    fn bplist(v: &Value) -> Vec<u8> {
        let mut out = Vec::new();
        v.to_writer_binary(&mut out).unwrap();
        out
    }

    fn binding(button: i64, hotkey: bool, sel: i64, key: i64, mods: i64) -> [Value; 2] {
        let set = dict(vec![
            ("isHotkey", hotkey.into()),
            ("actionSel", sel.into()),
            ("hotkeyKey", key.into()),
            ("hotkeyMod", mods.into()),
            ("appName", "Notes".into()),
        ]);
        let trigger = dict(vec![("Click", dict(vec![]))]);
        let entry = Value::Array(vec![trigger, Value::Array(vec![2.into(), set])]);
        [button.into(), Value::Array(vec![0.into(), entry])]
    }

    #[test]
    fn imports_buttons_and_pan() {
        let mut btn = Vec::new();
        btn.extend(binding(2, false, 42, 0, 0));
        btn.extend(binding(3, false, 24, 0, 0));
        btn.extend(binding(4, true, 0, 21, CMD | SHIFT));
        let global = dict(vec![("btn", Value::Array(btn)), ("panBtn", 1.into())]);
        let items = dict(vec![("apps", dict(vec![("", global)]))]);
        let file = dict(vec![("appitems", Value::Data(bplist(&items)))]);

        let got = better_mouse(&bplist(&file), Config::default()).unwrap().config;
        let b = &got.global.buttons;
        assert_eq!(b.len(), 4);
        assert_eq!(b[0].action, Action::Open { target: "Notes".into() });
        assert_eq!(b[1].action, Action::Mouse { button: 2, clicks: 1, mods: Mods::NONE });
        assert_eq!(
            b[2].action,
            Action::Keys { key: "4".into(), mods: Mods { cmd: true, shift: true, ..Mods::NONE } }
        );
        assert_eq!(b[3].trigger, Trigger::DragScroll);
    }

    #[test]
    fn rejects_other_files() {
        assert!(better_mouse(b"hello", Config::default()).is_err());
    }
}
