//! Windows back end: low-level mouse/keyboard hooks and SendInput.

use crate::config::{Action, Mods, Pointer};
use crate::engine::Verdict;
use crate::keys;
use crate::runtime::Runtime;
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicI32, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Power::SetSuspendState;
use windows_sys::Win32::System::Registry::*;
use windows_sys::Win32::System::Shutdown::LockWorkStation;
use windows_sys::Win32::System::Threading::*;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;
use windows_sys::Win32::UI::Shell::ShellExecuteW;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

pub const NAME: &str = "windows";

/// Marks our own events so the hooks ignore them.
const TAG: usize = 0x5449_4D4F;

static RUNTIME: OnceLock<Arc<Runtime>> = OnceLock::new();
static LAST_X: AtomicI32 = AtomicI32::new(0);
static LAST_Y: AtomicI32 = AtomicI32::new(0);

fn down(vk: u16) -> bool {
    unsafe { (GetAsyncKeyState(vk as i32) as u16 & 0x8000) != 0 }
}

fn current_mods() -> Mods {
    Mods {
        cmd: down(VK_LWIN) || down(VK_RWIN),
        ctrl: down(VK_CONTROL),
        alt: down(VK_MENU),
        shift: down(VK_SHIFT),
    }
}

// ---------------------------------------------------------------- hooks

unsafe extern "system" fn mouse_hook(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 {
        let info = &*(lparam as *const MSLLHOOKSTRUCT);
        if info.dwExtraInfo != TAG {
            if let Some(rt) = RUNTIME.get() {
                let keep = std::panic::catch_unwind(|| handle_mouse(rt, wparam as u32, info))
                    .unwrap_or(true);
                if !keep {
                    return 1;
                }
            }
        }
    }
    CallNextHookEx(null_mut(), code, wparam, lparam)
}

fn handle_mouse(rt: &Runtime, message: u32, info: &MSLLHOOKSTRUCT) -> bool {
    let high = (info.mouseData >> 16) as u16;
    let x_button = if high == 1 { 3u8 } else { 4 };
    let (x, y) = (info.pt.x, info.pt.y);
    let dx = x - LAST_X.swap(x, Ordering::Relaxed);
    let dy = y - LAST_Y.swap(y, Ordering::Relaxed);

    let (button, pressed) = match message {
        WM_MOUSEMOVE => {
            if rt.tracking() {
                // Never drop a move on Windows: that would freeze the pointer.
                rt.handle(|e| e.motion(dx as f64, dy as f64));
            }
            return true;
        }
        WM_MOUSEWHEEL | WM_MOUSEHWHEEL => {
            let notches = (high as i16) as f64 / 120.0;
            let (wx, wy) = if message == WM_MOUSEHWHEEL { (-notches, 0.0) } else { (0.0, notches) };
            let mods = current_mods();
            // Precision touchpads send fractions of a notch; leave them alone.
            let continuous = (high as i16) % 120 != 0;
            return match rt.handle(|e| e.wheel(wx, wy, mods, continuous)) {
                Verdict::Swallow => false,
                Verdict::Wheel { dx, dy, mods: keep } => {
                    // Lift modifiers the engine consumed while the wheel is replayed.
                    with_mods(keep, || {
                        wheel((dy * 120.0) as i32, (-dx * 120.0) as i32);
                    });
                    false
                }
                _ => true,
            };
        }
        WM_LBUTTONDOWN => (0, true),
        WM_LBUTTONUP => (0, false),
        WM_RBUTTONDOWN => (1, true),
        WM_RBUTTONUP => (1, false),
        WM_MBUTTONDOWN => (2, true),
        WM_MBUTTONUP => (2, false),
        WM_XBUTTONDOWN => (x_button, true),
        WM_XBUTTONUP => (x_button, false),
        _ => return true,
    };
    let verdict = if pressed {
        let mods = current_mods();
        rt.handle(|e| e.button_down(button, mods))
    } else {
        rt.handle(|e| e.button_up(button))
    };
    match verdict {
        Verdict::Swallow => false,
        Verdict::Remap { button: to, mods } => {
            if pressed {
                hold_mods(mods, true);
            }
            mouse_button(to, pressed);
            if !pressed {
                hold_mods(mods, false);
            }
            false
        }
        _ => true,
    }
}

unsafe extern "system" fn key_hook(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 {
        let info = &*(lparam as *const KBDLLHOOKSTRUCT);
        let vk = info.vkCode as u16;
        // Modifiers themselves are never remapped.
        let modifier = matches!(vk, 0x10..=0x12 | 0x5B | 0x5C | 0xA0..=0xA5);
        if info.dwExtraInfo != TAG && !modifier {
            if let Some(rt) = RUNTIME.get() {
                let pressed = matches!(wparam as u32, WM_KEYDOWN | WM_SYSKEYDOWN);
                let keep = std::panic::catch_unwind(|| {
                    let name = keys::win_name(vk);
                    let verdict = if pressed {
                        let repeat = set_held(vk, true);
                        let mods = current_mods();
                        rt.handle(|e| e.key_down(&name, mods, repeat))
                    } else {
                        rt.handle(|e| e.key_up(&name))
                    };
                    verdict != Verdict::Swallow
                })
                .unwrap_or(true);
                if !pressed {
                    set_held(vk, false);
                }
                if !keep {
                    return 1;
                }
            }
        }
    }
    CallNextHookEx(null_mut(), code, wparam, lparam)
}

/// Keys currently held, to tell auto-repeat from a fresh press.
static DOWN_KEYS: Mutex<[u64; 4]> = Mutex::new([0; 4]);

fn set_held(vk: u16, value: bool) -> bool {
    let mut held = DOWN_KEYS.lock().unwrap_or_else(|e| e.into_inner());
    let (i, bit) = ((vk as usize / 64) & 3, 1u64 << (vk % 64));
    let was = held[i] & bit != 0;
    if value {
        held[i] |= bit;
    } else {
        held[i] &= !bit;
    }
    was
}

pub fn run_hook(rt: Arc<Runtime>) {
    if RUNTIME.set(rt.clone()).is_err() {
        return;
    }
    unsafe {
        SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_HIGHEST);
        let module = GetModuleHandleW(null());
        let mouse = SetWindowsHookExW(WH_MOUSE_LL, Some(mouse_hook), module, 0);
        let keyboard = SetWindowsHookExW(WH_KEYBOARD_LL, Some(key_hook), module, 0);
        rt.hooked.store(!mouse.is_null() && !keyboard.is_null(), Ordering::SeqCst);
        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        UnhookWindowsHookEx(mouse);
        UnhookWindowsHookEx(keyboard);
    }
}

// ---------------------------------------------------------------- synthesis

fn send(input: INPUT) {
    unsafe {
        SendInput(1, &input, std::mem::size_of::<INPUT>() as i32);
    }
}

fn mouse_input(flags: u32, data: i32) {
    send(INPUT {
        r#type: INPUT_MOUSE,
        Anonymous: INPUT_0 {
            mi: MOUSEINPUT { dx: 0, dy: 0, mouseData: data as u32, dwFlags: flags, time: 0, dwExtraInfo: TAG },
        },
    });
}

fn mouse_button(button: u8, pressed: bool) {
    let (down, up, data) = match button {
        0 => (MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP, 0),
        1 => (MOUSEEVENTF_RIGHTDOWN, MOUSEEVENTF_RIGHTUP, 0),
        2 => (MOUSEEVENTF_MIDDLEDOWN, MOUSEEVENTF_MIDDLEUP, 0),
        3 => (MOUSEEVENTF_XDOWN, MOUSEEVENTF_XUP, 1),
        4 => (MOUSEEVENTF_XDOWN, MOUSEEVENTF_XUP, 2),
        _ => return,
    };
    mouse_input(if pressed { down } else { up }, data);
}

fn wheel(vertical: i32, horizontal: i32) {
    if vertical != 0 {
        mouse_input(MOUSEEVENTF_WHEEL, vertical);
    }
    if horizontal != 0 {
        mouse_input(MOUSEEVENTF_HWHEEL, horizontal);
    }
}

/// `dx`/`dy` follow the engine convention (positive = content right / down).
pub fn scroll_pixels(dx: i32, dy: i32) {
    // One notch (120 units) corresponds to the default 60 px step.
    wheel(dy * 2, -dx * 2);
}

fn key_event(vk: u16, pressed: bool) {
    let extended = matches!(vk, 0x21..=0x28 | 0x2C..=0x2E | 0x5B | 0x5C | 0xA6..=0xB7);
    let mut flags = if pressed { 0 } else { KEYEVENTF_KEYUP };
    if extended {
        flags |= KEYEVENTF_EXTENDEDKEY;
    }
    let scan = unsafe { MapVirtualKeyW(vk as u32, MAPVK_VK_TO_VSC) as u16 };
    send(INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT { wVk: vk, wScan: scan, dwFlags: flags, time: 0, dwExtraInfo: TAG },
        },
    });
}

const MOD_KEYS: [u16; 4] = [VK_LWIN, VK_CONTROL, VK_MENU, VK_SHIFT];

fn mod_flags(m: Mods) -> [bool; 4] {
    [m.cmd, m.ctrl, m.alt, m.shift]
}

fn hold_mods(m: Mods, pressed: bool) {
    for (vk, on) in MOD_KEYS.iter().zip(mod_flags(m)) {
        if on {
            key_event(*vk, pressed);
        }
    }
}

/// Runs `f` with exactly the requested modifiers down, then restores the real state.
fn with_mods(want: Mods, f: impl FnOnce()) {
    let have = mod_flags(current_mods());
    let want = mod_flags(want);
    for i in 0..4 {
        if have[i] != want[i] {
            key_event(MOD_KEYS[i], want[i]);
        }
    }
    f();
    for i in (0..4).rev() {
        if have[i] != want[i] {
            key_event(MOD_KEYS[i], have[i]);
        }
    }
}

fn key(name: &str, mods: Mods) {
    let Some(vk) = keys::win_code(name) else { return };
    with_mods(mods, || {
        key_event(vk, true);
        key_event(vk, false);
    });
}

pub fn press(button: u8, mods: Mods) {
    hold_mods(mods, true);
    mouse_button(button, true);
    hold_mods(mods, false);
}

pub fn click(button: u8, count: u8, mods: Mods) {
    hold_mods(mods, true);
    for _ in 0..count.max(1) {
        mouse_button(button, true);
        mouse_button(button, false);
    }
    hold_mods(mods, false);
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}

pub fn open_target(target: &str) {
    let t = target.trim();
    if t.is_empty() {
        return;
    }
    let (verb, file) = (wide("open"), wide(t));
    unsafe {
        ShellExecuteW(null_mut(), verb.as_ptr(), file.as_ptr(), null(), null(), SW_SHOWNORMAL);
    }
}

fn system(id: &str) {
    let win = Mods { cmd: true, ..Mods::NONE };
    let ctrl = Mods { ctrl: true, ..Mods::NONE };
    let alt = Mods { alt: true, ..Mods::NONE };
    let ctrl_win = Mods { ctrl: true, cmd: true, ..Mods::NONE };
    let win_shift = Mods { cmd: true, shift: true, ..Mods::NONE };
    match id {
        "mission_control" | "app_expose" => key("Tab", win),
        "space_left" => key("Left", ctrl_win),
        "space_right" => key("Right", ctrl_win),
        "show_desktop" => key("D", win),
        "launchpad" => {
            key_event(VK_LWIN, true);
            key_event(VK_LWIN, false);
        }
        "app_switch" => key("Tab", alt),
        "lock_screen" => unsafe {
            LockWorkStation();
        },
        "sleep" => unsafe {
            SetSuspendState(false, false, false);
        },
        "screenshot" => key("PrintScreen", win),
        "screenshot_area" => key("S", win_shift),
        "look_up" => key("S", win),
        "zoom_in" => key("Equal", ctrl),
        "zoom_out" => key("Minus", ctrl),
        "smart_zoom" => key("0", ctrl),
        "back" => key("Left", alt),
        "forward" => key("Right", alt),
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
    true
}

pub fn request_permission() {}

pub fn prompt_permission() {}

fn process_name(pid: u32) -> String {
    unsafe {
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if process.is_null() {
            return String::new();
        }
        let mut buf = [0u16; 520];
        let mut len = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(process, 0, buf.as_mut_ptr(), &mut len);
        CloseHandle(process);
        if ok == 0 {
            return String::new();
        }
        let path = String::from_utf16_lossy(&buf[..len as usize]);
        path.rsplit('\\').next().unwrap_or("").to_owned()
    }
}

pub fn frontmost_app() -> String {
    unsafe {
        let window = GetForegroundWindow();
        let mut pid = 0;
        GetWindowThreadProcessId(window, &mut pid);
        process_name(pid)
    }
}

unsafe extern "system" fn collect_window(window: HWND, list: LPARAM) -> windows_sys::core::BOOL {
    if IsWindowVisible(window) != 0 && GetWindowTextLengthW(window) > 0 {
        let mut pid = 0;
        GetWindowThreadProcessId(window, &mut pid);
        let name = process_name(pid);
        let list = &mut *(list as *mut Vec<(String, String)>);
        if !name.is_empty() && !list.iter().any(|a| a.0 == name) {
            let title = name.trim_end_matches(".exe").to_owned();
            list.push((name, title));
        }
    }
    1
}

pub fn running_apps() -> Vec<(String, String)> {
    let mut list: Vec<(String, String)> = Vec::new();
    unsafe {
        EnumWindows(Some(collect_window), &mut list as *mut _ as LPARAM);
    }
    list.sort_by_key(|a| a.1.to_lowercase());
    list
}

pub fn conflicting_apps() -> Vec<String> {
    running_apps()
        .into_iter()
        .filter(|a| super::RIVALS.iter().any(|r| a.0.to_lowercase().contains(r)))
        .map(|a| a.1)
        .collect()
}

pub fn set_autostart(on: bool) -> std::io::Result<()> {
    let path = wide(r"Software\Microsoft\Windows\CurrentVersion\Run");
    let name = wide("TiMouse");
    let exe = std::env::current_exe()?;
    let command = wide(&format!("\"{}\" --hidden", exe.display()));
    unsafe {
        let mut key: HKEY = null_mut();
        let opened = RegOpenKeyExW(HKEY_CURRENT_USER, path.as_ptr(), 0, KEY_SET_VALUE, &mut key);
        if opened != ERROR_SUCCESS {
            return Err(std::io::Error::from_raw_os_error(opened as i32));
        }
        let result = if on {
            RegSetValueExW(key, name.as_ptr(), 0, REG_SZ, command.as_ptr() as *const u8, (command.len() * 2) as u32)
        } else {
            RegDeleteValueW(key, name.as_ptr())
        };
        RegCloseKey(key);
        match result {
            ERROR_SUCCESS | ERROR_FILE_NOT_FOUND => Ok(()),
            code => Err(std::io::Error::from_raw_os_error(code as i32)),
        }
    }
}

/// Speed and "enhance pointer precision" as they were before our first change.
static ORIGINAL: Mutex<Option<(i32, [i32; 3])>> = Mutex::new(None);

unsafe fn set_pointer(speed: i32, mouse: &mut [i32; 3]) {
    // Not written to the profile, so signing out always restores the user's own values.
    SystemParametersInfoW(SPI_SETMOUSESPEED, 0, speed as usize as *mut _, SPIF_SENDCHANGE);
    SystemParametersInfoW(SPI_SETMOUSE, 0, mouse.as_mut_ptr() as *mut _, SPIF_SENDCHANGE);
}

pub fn apply_pointer(p: &Pointer) {
    let mut original = ORIGINAL.lock().unwrap();
    unsafe {
        if p.enabled {
            if original.is_none() {
                let mut speed = 10i32;
                let mut mouse = [0i32; 3];
                SystemParametersInfoW(SPI_GETMOUSESPEED, 0, &mut speed as *mut _ as *mut _, 0);
                SystemParametersInfoW(SPI_GETMOUSE, 0, mouse.as_mut_ptr() as *mut _, 0);
                *original = Some((speed, mouse));
            }
            let speed = 1 + (p.speed.clamp(0.0, 1.0) * 19.0).round() as i32;
            let mut mouse = if p.acceleration { [6, 10, 1] } else { [0, 0, 0] };
            set_pointer(speed, &mut mouse);
        } else if let Some((speed, mut mouse)) = original.take() {
            set_pointer(speed, &mut mouse);
        }
    }
}
