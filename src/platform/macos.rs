//! macOS back end: a CGEventTap on its own thread, plus synthetic events.

use crate::config::{Action, Mods, Pointer};
use crate::engine::Verdict;
use crate::keys;
use crate::runtime::Runtime;
use objc2::rc::{autoreleasepool, Retained};
use objc2::runtime::AnyObject;
use objc2::{class, msg_send, Encode, Encoding, RefEncode};
use std::ffi::{c_char, c_void, CStr, CString};
use std::process::Command;
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicPtr, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

pub const NAME: &str = "macos";

/// Marks our own events so the tap ignores them.
const TAG: i64 = 0x5449_4D4F;

#[repr(C)]
pub struct CGEvent {
    _private: [u8; 0],
}
unsafe impl RefEncode for CGEvent {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Encoding::Struct("__CGEvent", &[]));
}
type EventRef = *mut CGEvent;

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct CGPoint {
    x: f64,
    y: f64,
}
unsafe impl Encode for CGPoint {
    const ENCODING: Encoding = Encoding::Struct("CGPoint", &[Encoding::Double, Encoding::Double]);
}

type CFRef = *const c_void;
type TapCallback = unsafe extern "C" fn(CFRef, u32, EventRef, *mut c_void) -> EventRef;

#[link(name = "ApplicationServices", kind = "framework")]
extern "C" {
    fn CGEventTapCreate(tap: u32, place: u32, options: u32, mask: u64, cb: TapCallback, user: *mut c_void) -> CFRef;
    fn CGEventTapEnable(tap: CFRef, enable: bool);
    fn CGEventCreate(source: CFRef) -> EventRef;
    fn CGEventCreateMouseEvent(source: CFRef, kind: u32, at: CGPoint, button: u32) -> EventRef;
    fn CGEventCreateKeyboardEvent(source: CFRef, key: u16, down: bool) -> EventRef;
    fn CGEventCreateScrollWheelEvent2(source: CFRef, units: u32, count: u32, w1: i32, w2: i32, w3: i32) -> EventRef;
    fn CGEventGetIntegerValueField(e: EventRef, field: u32) -> i64;
    fn CGEventSetIntegerValueField(e: EventRef, field: u32, value: i64);
    fn CGEventGetDoubleValueField(e: EventRef, field: u32) -> f64;
    fn CGEventSetDoubleValueField(e: EventRef, field: u32, value: f64);
    fn CGEventGetFlags(e: EventRef) -> u64;
    fn CGEventSetFlags(e: EventRef, flags: u64);
    fn CGEventSetType(e: EventRef, kind: u32);
    fn CGEventGetLocation(e: EventRef) -> CGPoint;
    fn CGEventPost(tap: u32, e: EventRef);
    fn AXIsProcessTrusted() -> u8;
    fn AXIsProcessTrustedWithOptions(options: *const c_void) -> u8;
}

#[link(name = "CoreFoundation", kind = "framework")]
extern "C" {
    static kCFRunLoopCommonModes: CFRef;
    static kCFRunLoopDefaultMode: CFRef;
    fn CFMachPortCreateRunLoopSource(alloc: CFRef, port: CFRef, order: isize) -> CFRef;
    fn CFMachPortInvalidate(port: CFRef);
    fn CFRunLoopGetCurrent() -> CFRef;
    fn CFRunLoopAddSource(rl: CFRef, source: CFRef, mode: CFRef);
    fn CFRunLoopRemoveSource(rl: CFRef, source: CFRef, mode: CFRef);
    fn CFRunLoopRunInMode(mode: CFRef, seconds: f64, return_after_source: u8) -> i32;
    fn CFRelease(r: CFRef);
}

#[link(name = "IOKit", kind = "framework")]
extern "C" {
    fn NXOpenEventStatus() -> u32;
    fn NXCloseEventStatus(handle: u32);
    fn IOHIDSetAccelerationWithKey(handle: u32, key: *const AnyObject, acceleration: f64) -> i32;
    fn IOHIDGetAccelerationWithKey(handle: u32, key: *const AnyObject, acceleration: *mut f64) -> i32;
}

#[link(name = "AppKit", kind = "framework")]
extern "C" {}

// CGEventType
const LEFT_DOWN: u32 = 1;
const LEFT_UP: u32 = 2;
const RIGHT_DOWN: u32 = 3;
const RIGHT_UP: u32 = 4;
const MOVED: u32 = 5;
const LEFT_DRAG: u32 = 6;
const RIGHT_DRAG: u32 = 7;
const KEY_DOWN: u32 = 10;
const KEY_UP: u32 = 11;
const SYSTEM_DEFINED: u32 = 14;
const SCROLL: u32 = 22;
const OTHER_DOWN: u32 = 25;
const OTHER_UP: u32 = 26;
const OTHER_DRAG: u32 = 27;
const TAP_DISABLED_TIMEOUT: u32 = 0xFFFF_FFFE;
const TAP_DISABLED_INPUT: u32 = 0xFFFF_FFFF;

// CGEventField
const F_CLICK_STATE: u32 = 1;
const F_BUTTON: u32 = 3;
const F_DELTA_X: u32 = 4;
const F_DELTA_Y: u32 = 5;
const F_AUTOREPEAT: u32 = 8;
const F_KEYCODE: u32 = 9;
const F_WHEEL_Y: u32 = 11;
const F_WHEEL_X: u32 = 12;
const F_USER_DATA: u32 = 42;
const F_CONTINUOUS: u32 = 88;
const F_FIXED_Y: u32 = 93;
const F_FIXED_X: u32 = 94;
const F_POINT_Y: u32 = 96;
const F_POINT_X: u32 = 97;

const SHIFT: u64 = 0x0002_0000;
const CTRL: u64 = 0x0004_0000;
const ALT: u64 = 0x0008_0000;
const CMD: u64 = 0x0010_0000;
const NUMPAD: u64 = 0x0020_0000;
const FN: u64 = 0x0080_0000;

fn mods_of(flags: u64) -> Mods {
    Mods { cmd: flags & CMD != 0, ctrl: flags & CTRL != 0, alt: flags & ALT != 0, shift: flags & SHIFT != 0 }
}

fn flags_of(m: Mods) -> u64 {
    [(m.cmd, CMD), (m.ctrl, CTRL), (m.alt, ALT), (m.shift, SHIFT)]
        .iter()
        .filter(|(on, _)| *on)
        .fold(0, |a, (_, f)| a | f)
}

/// Down, up and drag event types for a button.
fn types(button: u8) -> (u32, u32, u32) {
    match button {
        0 => (LEFT_DOWN, LEFT_UP, LEFT_DRAG),
        1 => (RIGHT_DOWN, RIGHT_UP, RIGHT_DRAG),
        _ => (OTHER_DOWN, OTHER_UP, OTHER_DRAG),
    }
}

// ---------------------------------------------------------------- event tap

static TAP: AtomicPtr<c_void> = AtomicPtr::new(null_mut());

unsafe extern "C" fn callback(_proxy: CFRef, kind: u32, event: EventRef, user: *mut c_void) -> EventRef {
    let rt = &*(user as *const Runtime);
    if kind == TAP_DISABLED_TIMEOUT || kind == TAP_DISABLED_INPUT {
        let tap = TAP.load(Ordering::SeqCst);
        if !tap.is_null() && trusted() {
            CGEventTapEnable(tap, true);
        }
        return event;
    }
    // Hot path: pointer movement is only interesting while a mapped button is down.
    if kind == MOVED && !rt.tracking() {
        return event;
    }
    if CGEventGetIntegerValueField(event, F_USER_DATA) == TAG {
        return event;
    }
    // A panic must never unwind into CoreGraphics or swallow input.
    let keep = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| handle(rt, kind, event)))
        .unwrap_or(true);
    if keep {
        event
    } else {
        null_mut()
    }
}

/// Returns false to drop the event.
unsafe fn handle(rt: &Runtime, kind: u32, event: EventRef) -> bool {
    let flags = CGEventGetFlags(event);
    let mods = mods_of(flags);
    let button = || match kind {
        LEFT_DOWN | LEFT_UP | LEFT_DRAG => 0,
        RIGHT_DOWN | RIGHT_UP | RIGHT_DRAG => 1,
        _ => CGEventGetIntegerValueField(event, F_BUTTON).clamp(0, 31) as u8,
    };
    let verdict = match kind {
        LEFT_DOWN | RIGHT_DOWN | OTHER_DOWN => {
            let b = button();
            rt.handle(|e| e.button_down(b, mods))
        }
        LEFT_UP | RIGHT_UP | OTHER_UP => {
            let b = button();
            rt.handle(|e| e.button_up(b))
        }
        MOVED | LEFT_DRAG | RIGHT_DRAG | OTHER_DRAG => {
            if !rt.tracking() {
                return true;
            }
            let dx = CGEventGetIntegerValueField(event, F_DELTA_X) as f64;
            let dy = CGEventGetIntegerValueField(event, F_DELTA_Y) as f64;
            rt.handle(|e| e.motion(dx, dy))
        }
        SCROLL => {
            let continuous = CGEventGetIntegerValueField(event, F_CONTINUOUS) != 0;
            let notches = |int: u32, fixed: u32| {
                let n = CGEventGetIntegerValueField(event, int);
                if n != 0 { n as f64 } else { CGEventGetDoubleValueField(event, fixed) }
            };
            let dy = notches(F_WHEEL_Y, F_FIXED_Y);
            let dx = notches(F_WHEEL_X, F_FIXED_X);
            rt.handle(|e| e.wheel(dx, dy, mods, continuous))
        }
        KEY_DOWN | KEY_UP => {
            let code = CGEventGetIntegerValueField(event, F_KEYCODE) as u16;
            let name = keys::mac_name(code);
            if kind == KEY_UP {
                rt.handle(|e| e.key_up(&name))
            } else {
                let repeat = CGEventGetIntegerValueField(event, F_AUTOREPEAT) != 0;
                rt.handle(|e| e.key_down(&name, mods, repeat))
            }
        }
        SYSTEM_DEFINED => match media_key(event) {
            Some((name, true, repeat)) => rt.handle(|e| e.key_down(name, mods, repeat)),
            Some((name, false, _)) => rt.handle(|e| e.key_up(name)),
            None => return true,
        },
        _ => return true,
    };

    match verdict {
        Verdict::Pass => true,
        Verdict::Swallow => false,
        Verdict::AsMove => {
            CGEventSetType(event, MOVED);
            true
        }
        Verdict::Remap { button, mods: extra } => {
            let (down, up, drag) = types(button);
            let new = match kind {
                LEFT_DOWN | RIGHT_DOWN | OTHER_DOWN => down,
                LEFT_UP | RIGHT_UP | OTHER_UP => up,
                _ => drag,
            };
            CGEventSetType(event, new);
            CGEventSetIntegerValueField(event, F_BUTTON, button as i64);
            CGEventSetFlags(event, flags | flags_of(extra));
            true
        }
        Verdict::Wheel { dx, dy, mods: keep } => {
            // The line delta must be written first: it recomputes the other two.
            for (v, line, fixed, point) in [
                (dy, F_WHEEL_Y, F_FIXED_Y, F_POINT_Y),
                (dx, F_WHEEL_X, F_FIXED_X, F_POINT_X),
            ] {
                let whole = if v == 0.0 { 0 } else { (v.abs().round().max(1.0) * v.signum()) as i64 };
                CGEventSetIntegerValueField(event, line, whole);
                CGEventSetDoubleValueField(event, fixed, v);
                CGEventSetIntegerValueField(event, point, (v * 10.0) as i64);
            }
            CGEventSetFlags(event, flags & !(CMD | CTRL | ALT | SHIFT) | flags_of(keep));
            true
        }
    }
}

/// Decodes a media key: (name, is_down, is_repeat).
unsafe fn media_key(event: EventRef) -> Option<(&'static str, bool, bool)> {
    autoreleasepool(|_| {
        let ns: Option<Retained<AnyObject>> = msg_send![class!(NSEvent), eventWithCGEvent: event];
        let ns = ns?;
        let subtype: i16 = msg_send![&*ns, subtype];
        if subtype != 8 {
            return None;
        }
        let data: isize = msg_send![&*ns, data1];
        let code = ((data >> 16) & 0xFFFF) as u16;
        let state = (data >> 8) & 0xFF;
        let name = keys::MAC_MEDIA.iter().find(|k| k.1 == code)?.0;
        match state {
            0x0A => Some((name, true, data & 1 != 0)),
            0x0B => Some((name, false, false)),
            _ => None,
        }
    })
}

/// Installs the tap and pumps it. Waits for the Accessibility permission, and
/// removes the tap if it is revoked (a dead tap would freeze all input).
pub fn run_hook(rt: Arc<Runtime>) {
    loop {
        while !trusted() {
            thread::sleep(Duration::from_secs(1));
        }
        let kinds = [
            LEFT_DOWN, LEFT_UP, RIGHT_DOWN, RIGHT_UP, MOVED, LEFT_DRAG, RIGHT_DRAG, KEY_DOWN, KEY_UP,
            SYSTEM_DEFINED, SCROLL, OTHER_DOWN, OTHER_UP, OTHER_DRAG,
        ];
        let mask = kinds.iter().fold(0u64, |m, k| m | 1 << k);
        unsafe {
            let user = Arc::as_ptr(&rt) as *mut c_void;
            // Session tap, inserted at the head, able to modify events.
            let tap = CGEventTapCreate(1, 0, 0, mask, callback, user);
            if tap.is_null() {
                thread::sleep(Duration::from_secs(2));
                continue;
            }
            TAP.store(tap as *mut c_void, Ordering::SeqCst);
            let source = CFMachPortCreateRunLoopSource(null(), tap, 0);
            let run_loop = CFRunLoopGetCurrent();
            CFRunLoopAddSource(run_loop, source, kCFRunLoopCommonModes);
            CGEventTapEnable(tap, true);
            rt.hooked.store(true, Ordering::SeqCst);
            eprintln!("TiMouse: input hook active");
            while trusted() {
                CFRunLoopRunInMode(kCFRunLoopDefaultMode, 1.0, 0);
            }
            rt.hooked.store(false, Ordering::SeqCst);
            TAP.store(null_mut(), Ordering::SeqCst);
            CGEventTapEnable(tap, false);
            CFRunLoopRemoveSource(run_loop, source, kCFRunLoopCommonModes);
            CFMachPortInvalidate(tap);
            CFRelease(source);
            CFRelease(tap);
        }
    }
}

// ---------------------------------------------------------------- synthesis

unsafe fn post(e: EventRef) {
    if e.is_null() {
        return;
    }
    CGEventSetIntegerValueField(e, F_USER_DATA, TAG);
    CGEventPost(0, e);
    CFRelease(e as CFRef);
}

unsafe fn pointer_location() -> CGPoint {
    let e = CGEventCreate(null());
    let p = CGEventGetLocation(e);
    CFRelease(e as CFRef);
    p
}

unsafe fn mouse_event(kind: u32, button: u8, mods: Mods, click: i64) {
    let e = CGEventCreateMouseEvent(null(), kind, pointer_location(), button as u32);
    if e.is_null() {
        return;
    }
    CGEventSetIntegerValueField(e, F_CLICK_STATE, click);
    CGEventSetFlags(e, flags_of(mods));
    post(e);
}

pub fn press(button: u8, mods: Mods) {
    unsafe { mouse_event(types(button).0, button, mods, 1) }
}

pub fn click(button: u8, count: u8, mods: Mods) {
    let (down, up, _) = types(button);
    for n in 1..=count.max(1) as i64 {
        unsafe {
            mouse_event(down, button, mods, n);
            mouse_event(up, button, mods, n);
        }
    }
}

pub fn scroll_pixels(dx: i32, dy: i32) {
    // Units 0 = pixels.
    unsafe { post(CGEventCreateScrollWheelEvent2(null(), 0, 2, dy, dx, 0)) }
}

fn key_code(code: u16, flags: u64) {
    // Arrows and function keys carry these flags on real keyboards; system
    // shortcuts such as Ctrl+Arrow are not recognised without them.
    let extra = match code {
        123..=126 => FN | NUMPAD,
        96..=122 => FN,
        _ => 0,
    };
    unsafe {
        for down in [true, false] {
            let e = CGEventCreateKeyboardEvent(null(), code, down);
            if !e.is_null() {
                CGEventSetFlags(e, flags | extra);
                post(e);
            }
        }
    }
}

fn media(code: u16) {
    autoreleasepool(|_| {
        for state in [0x0Au64, 0x0B] {
            unsafe {
                let ns: Option<Retained<AnyObject>> = msg_send![
                    class!(NSEvent),
                    otherEventWithType: 14usize,
                    location: CGPoint::default(),
                    modifierFlags: (state << 8) as usize,
                    timestamp: 0.0f64,
                    windowNumber: 0isize,
                    context: null::<AnyObject>(),
                    subtype: 8i16,
                    data1: ((code as isize) << 16) | ((state as isize) << 8),
                    data2: -1isize
                ];
                let Some(ns) = ns else { return };
                let e: EventRef = msg_send![&*ns, CGEvent];
                if !e.is_null() {
                    CGEventSetIntegerValueField(e, F_USER_DATA, TAG);
                    CGEventPost(0, e);
                }
            }
        }
    })
}

fn key(name: &str, mods: Mods) {
    if let Some((_, code)) = keys::MAC_MEDIA.iter().find(|k| k.0 == name) {
        media(*code);
    } else if let Some(code) = keys::mac_code(name) {
        key_code(code, flags_of(mods));
    }
}

fn run(program: &str, args: &[&str]) {
    match Command::new(program).args(args).spawn() {
        // Reap the child so it does not linger as a zombie.
        Ok(mut child) => {
            thread::spawn(move || child.wait());
        }
        Err(e) => eprintln!("{program}: {e}"),
    }
}

pub fn open_target(target: &str) {
    let t = target.trim();
    if t.is_empty() {
        return;
    }
    if t.starts_with('/') || t.starts_with('~') || t.contains("://") || t.starts_with("mailto:") {
        let expanded = match (t.strip_prefix("~/"), std::env::var("HOME")) {
            (Some(rest), Ok(home)) => format!("{home}/{rest}"),
            _ => t.to_owned(),
        };
        run("/usr/bin/open", &[&expanded]);
    } else {
        // An app name, or failing that a Shortcut. The name is passed as an argument, not spliced in.
        run("/bin/sh", &["-c", r#"/usr/bin/open -a "$1" || /usr/bin/shortcuts run "$1""#, "sh", t]);
    }
}

fn system(id: &str) {
    let ctrl = Mods { ctrl: true, ..Mods::NONE };
    let cmd = Mods { cmd: true, ..Mods::NONE };
    let cmd_shift = Mods { cmd: true, shift: true, ..Mods::NONE };
    let ctrl_cmd = Mods { ctrl: true, cmd: true, ..Mods::NONE };
    match id {
        "mission_control" => key("Up", ctrl),
        "app_expose" => key("Down", ctrl),
        "space_left" => key("Left", ctrl),
        "space_right" => key("Right", ctrl),
        "show_desktop" => key("F11", Mods::NONE),
        "launchpad" => open_target("Launchpad"),
        "app_switch" => key("Tab", cmd),
        "lock_screen" => key("Q", ctrl_cmd),
        "sleep" => run("/usr/bin/pmset", &["sleepnow"]),
        "screenshot" => key("3", cmd_shift),
        "screenshot_area" => key("4", cmd_shift),
        "look_up" => key("D", ctrl_cmd),
        "zoom_in" => key("Equal", cmd),
        "zoom_out" => key("Minus", cmd),
        "smart_zoom" => key("0", cmd),
        "back" => key("LeftBracket", cmd),
        "forward" => key("RightBracket", cmd),
        "scroll_left" => scroll_pixels(120, 0),
        "scroll_right" => scroll_pixels(-120, 0),
        other => eprintln!("unknown system action: {other}"),
    }
}

pub fn perform(action: &Action) {
    match action {
        Action::Keys { key: name, mods } => key(name, *mods),
        Action::Mouse { button, clicks, mods } => click(*button, *clicks, *mods),
        Action::System { id } => system(id),
        Action::Open { target } => open_target(target),
        Action::Disabled => {}
    }
}

// ---------------------------------------------------------------- system info

pub fn trusted() -> bool {
    unsafe { AXIsProcessTrusted() != 0 }
}

unsafe fn ns_string(s: &str) -> Retained<AnyObject> {
    let c = CString::new(s).unwrap_or_default();
    msg_send![class!(NSString), stringWithUTF8String: c.as_ptr()]
}

unsafe fn rust_string(s: Option<Retained<AnyObject>>) -> String {
    let Some(s) = s else { return String::new() };
    let p: *const c_char = msg_send![&*s, UTF8String];
    if p.is_null() {
        String::new()
    } else {
        CStr::from_ptr(p).to_string_lossy().into_owned()
    }
}

/// Shows the system prompt and adds the app to the Accessibility list.
pub fn prompt_permission() {
    autoreleasepool(|_| unsafe {
        let yes: Retained<AnyObject> = msg_send![class!(NSNumber), numberWithBool: true];
        let key = ns_string("AXTrustedCheckOptionPrompt");
        let options: Retained<AnyObject> =
            msg_send![class!(NSDictionary), dictionaryWithObject: &*yes, forKey: &*key];
        AXIsProcessTrustedWithOptions(Retained::as_ptr(&options) as *const c_void);
    });
}

pub fn request_permission() {
    prompt_permission();
    run("/usr/bin/open", &["x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility"]);
}

/// Must be called on the main thread.
pub fn frontmost_app() -> String {
    autoreleasepool(|_| unsafe {
        let ws: Retained<AnyObject> = msg_send![class!(NSWorkspace), sharedWorkspace];
        let app: Option<Retained<AnyObject>> = msg_send![&*ws, frontmostApplication];
        match app {
            Some(app) => rust_string(msg_send![&*app, bundleIdentifier]),
            None => String::new(),
        }
    })
}

/// (bundle id, name, has a Dock icon). Must be called on the main thread.
fn applications() -> Vec<(String, String, bool)> {
    autoreleasepool(|_| unsafe {
        let ws: Retained<AnyObject> = msg_send![class!(NSWorkspace), sharedWorkspace];
        let apps: Retained<AnyObject> = msg_send![&*ws, runningApplications];
        let count: usize = msg_send![&*apps, count];
        (0..count)
            .map(|i| {
                let app: Retained<AnyObject> = msg_send![&*apps, objectAtIndex: i];
                let id = rust_string(msg_send![&*app, bundleIdentifier]);
                let name = rust_string(msg_send![&*app, localizedName]);
                let policy: isize = msg_send![&*app, activationPolicy];
                (id, name, policy == 0)
            })
            .filter(|a| !a.0.is_empty())
            .collect()
    })
}

pub fn running_apps() -> Vec<(String, String)> {
    let mut v: Vec<_> = applications().into_iter().filter(|a| a.2).map(|a| (a.0, a.1)).collect();
    v.sort_by_key(|a| a.1.to_lowercase());
    v
}

pub fn conflicting_apps() -> Vec<String> {
    applications()
        .into_iter()
        .filter(|a| super::RIVALS.iter().any(|r| a.0.to_lowercase().contains(r)))
        .map(|a| a.1)
        .collect()
}

pub fn set_autostart(on: bool) -> std::io::Result<()> {
    let home = std::env::var_os("HOME").map(std::path::PathBuf::from).unwrap_or_default();
    let plist = home.join("Library/LaunchAgents/io.github.namxhung99.timouse.plist");
    if !on {
        return match std::fs::remove_file(plist) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e),
            _ => Ok(()),
        };
    }
    let exe = std::env::current_exe()?
        .to_string_lossy()
        .replace('&', "&amp;")
        .replace('<', "&lt;");
    std::fs::create_dir_all(plist.parent().unwrap())?;
    std::fs::write(
        plist,
        format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
  <key>Label</key><string>io.github.namxhung99.timouse</string>
  <key>ProgramArguments</key><array><string>{exe}</string><string>--hidden</string></array>
  <key>RunAtLoad</key><true/>
</dict></plist>
"#
        ),
    )
}

/// The acceleration value in effect before we first changed it.
static ORIGINAL_ACCEL: Mutex<Option<f64>> = Mutex::new(None);

pub fn apply_pointer(p: &Pointer) {
    let mut original = ORIGINAL_ACCEL.lock().unwrap();
    if !p.enabled && original.is_none() {
        return;
    }
    autoreleasepool(|_| unsafe {
        let handle = NXOpenEventStatus();
        if handle == 0 {
            return;
        }
        let key = ns_string("HIDMouseAcceleration");
        let key = Retained::as_ptr(&key);
        if p.enabled {
            if original.is_none() {
                let mut now = 0.0;
                if IOHIDGetAccelerationWithKey(handle, key, &mut now) == 0 {
                    *original = Some(now);
                }
            }
            let value = if p.acceleration { p.speed.clamp(0.0, 1.0) * 3.0 } else { -1.0 };
            IOHIDSetAccelerationWithKey(handle, key, value);
        } else if let Some(value) = original.take() {
            IOHIDSetAccelerationWithKey(handle, key, value);
        }
        NXCloseEventStatus(handle);
    })
}
