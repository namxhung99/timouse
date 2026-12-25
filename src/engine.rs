//! Platform-independent decision logic. The OS hook feeds it input and gets
//! back what to do with the original event plus side effects to run elsewhere.
//!
//! Scroll deltas follow the macOS sign convention: positive `dy` moves the
//! content down (wheel rolled up), positive `dx` moves the content right.

use crate::config::{Action, ButtonRule, Config, Mods, Scroll, Trigger};
use std::collections::HashSet;
use std::time::{Duration, Instant};

/// Ctrl + Alt + Cmd/Win + M always pauses or resumes, so a bad rule can't lock you out.
pub const PANIC_KEY: &str = "M";
const PANIC_MODS: Mods = Mods { cmd: true, ctrl: true, alt: true, shift: false };
const DRAG_GESTURE_PX: f64 = 40.0;
/// A tilted wheel keeps firing; one-shot actions must not repeat that fast.
const TILT_REPEAT: Duration = Duration::from_millis(350);

#[derive(Debug, Clone, PartialEq)]
pub enum Verdict {
    /// Let the original event through.
    Pass,
    /// Drop it.
    Swallow,
    /// Deliver a button-held movement as a plain pointer move.
    AsMove,
    /// Deliver the event as if it came from another button.
    Remap { button: u8, mods: Mods },
    /// Deliver the wheel event with these deltas (in notches).
    Wheel { dx: f64, dy: f64, mods: Mods },
}

#[derive(Debug, Clone, PartialEq)]
pub enum Effect {
    Run(Action),
    /// A full click of the original button (click-through).
    Replay { button: u8, mods: Mods },
    /// Button-down only, to hand a drag back to the app.
    Press { button: u8, mods: Mods },
    /// Immediate pixel scroll (pan).
    Pan { dx: f64, dy: f64 },
    PanEnd,
    /// Animated pixel scroll.
    Smooth { dx: f64, dy: f64, duration_ms: f64 },
    /// Call [`Engine::hold_elapsed`] after the delay.
    ArmHold { id: u64, ms: u64 },
    Toggle,
    Captured { button: Option<u8>, key: Option<String>, mods: Mods },
}

#[derive(Debug, Clone)]
pub struct Outcome {
    pub verdict: Verdict,
    pub effects: Vec<Effect>,
}

impl Outcome {
    fn pass() -> Self {
        Outcome { verdict: Verdict::Pass, effects: Vec::new() }
    }
    fn swallow() -> Self {
        Outcome { verdict: Verdict::Swallow, effects: Vec::new() }
    }
    fn with(mut self, e: Effect) -> Self {
        self.effects.push(e);
        self
    }
}

#[derive(Debug)]
struct Held {
    id: u64,
    button: u8,
    mods: Mods,
    rules: Vec<ButtonRule>,
    remap: Option<(u8, Mods)>,
    /// The original press was handed back to the app.
    released_to_app: bool,
    consumed: bool,
    panning: bool,
    dx: f64,
    dy: f64,
}

impl Held {
    fn action(&self, t: Trigger) -> Option<&Action> {
        self.rules.iter().find(|r| r.trigger == t).map(|r| &r.action)
    }
    fn has(&self, t: Trigger) -> bool {
        self.action(t).is_some()
    }
}

#[derive(Default)]
pub struct Engine {
    pub config: Config,
    /// Frontmost application id.
    pub app: String,
    pub capturing: bool,
    held: Vec<Held>,
    swallowed_keys: HashSet<String>,
    swallowed_buttons: HashSet<u8>,
    next_id: u64,
    last_tilt: Option<Instant>,
}

impl Engine {
    pub fn new(config: Config) -> Self {
        Engine { config, ..Default::default() }
    }

    /// True while some press is being tracked, so pointer movement matters.
    pub fn tracking(&self) -> bool {
        !self.held.is_empty()
    }

    fn button_rules(&self, button: u8, mods: Mods) -> Vec<ButtonRule> {
        let matching = |r: &&ButtonRule| r.button == button && r.mods == mods;
        let mut out: Vec<ButtonRule> = Vec::new();
        if let Some(p) = self.config.profile_for(&self.app) {
            out.extend(p.buttons.iter().filter(matching).cloned());
        }
        for r in self.config.global.buttons.iter().filter(matching) {
            if !out.iter().any(|o| o.trigger == r.trigger) {
                out.push(r.clone());
            }
        }
        // A plain left click is never remappable: it would make the machine unusable.
        if button == 0 && mods.is_empty() {
            out.clear();
        }
        out
    }

    fn key_action(&self, key: &str, mods: Mods) -> Option<Action> {
        let find = |p: &crate::config::Profile| {
            p.keys.iter().find(|r| r.key == key && r.mods == mods).map(|r| r.action.clone())
        };
        self.config.profile_for(&self.app).and_then(find).or_else(|| find(&self.config.global))
    }

    fn scroll_settings(&self) -> Scroll {
        self.config
            .profile_for(&self.app)
            .and_then(|p| p.scroll.clone())
            .unwrap_or_else(|| self.config.scroll.clone())
    }

    pub fn button_down(&mut self, button: u8, mods: Mods) -> Outcome {
        self.held.retain(|h| h.button != button);
        if self.capturing && !(button == 0 && mods.is_empty()) {
            self.capturing = false;
            self.swallowed_buttons.insert(button);
            return Outcome::swallow().with(Effect::Captured { button: Some(button), key: None, mods });
        }
        if !self.config.enabled {
            return Outcome::pass();
        }
        let rules = self.button_rules(button, mods);
        if rules.is_empty() {
            return Outcome::pass();
        }
        self.next_id += 1;
        let mut held = Held {
            id: self.next_id,
            button,
            mods,
            rules,
            remap: None,
            released_to_app: false,
            consumed: false,
            panning: false,
            dx: 0.0,
            dy: 0.0,
        };

        let mut out = Outcome::swallow();
        let click_only = held.rules.len() == 1 && held.rules[0].trigger == Trigger::Click;
        if click_only {
            match held.rules[0].action.clone() {
                // Forward down/up one to one so dragging keeps working.
                Action::Mouse { button: to, clicks: 1, mods: m } => {
                    held.remap = Some((to, m));
                    out.verdict = Verdict::Remap { button: to, mods: m };
                }
                // Nothing else to wait for: fire on press for the lowest latency.
                action => {
                    held.consumed = true;
                    out.effects.push(Effect::Run(action));
                }
            }
        } else if held.has(Trigger::Hold) {
            out.effects.push(Effect::ArmHold { id: held.id, ms: self.config.long_press_ms });
        }
        self.held.push(held);
        out
    }

    pub fn button_up(&mut self, button: u8) -> Outcome {
        if self.swallowed_buttons.remove(&button) {
            return Outcome::swallow();
        }
        let Some(i) = self.held.iter().position(|h| h.button == button) else {
            return Outcome::pass();
        };
        let held = self.held.remove(i);
        if let Some((to, mods)) = held.remap {
            return Outcome { verdict: Verdict::Remap { button: to, mods }, effects: Vec::new() };
        }
        if held.released_to_app {
            return Outcome::pass();
        }
        if held.panning {
            return Outcome::swallow().with(Effect::PanEnd);
        }
        if held.consumed {
            return Outcome::swallow();
        }
        match held.action(Trigger::Click) {
            Some(a) => Outcome::swallow().with(Effect::Run(a.clone())),
            None => Outcome::swallow().with(Effect::Replay { button, mods: held.mods }),
        }
    }

    /// Pointer movement while at least one button is down. `dy` is screen-down positive.
    pub fn motion(&mut self, dx: f64, dy: f64) -> Outcome {
        let threshold = self.config.drag_threshold;
        let pan = self.config.pan.clone();
        let Some(held) = self.held.last_mut() else { return Outcome::pass() };
        if let Some((to, mods)) = held.remap {
            return Outcome { verdict: Verdict::Remap { button: to, mods }, effects: Vec::new() };
        }
        if held.released_to_app {
            return Outcome::pass();
        }
        let mut out = Outcome { verdict: Verdict::AsMove, effects: Vec::new() };
        held.dx += dx;
        held.dy += dy;
        let dist = held.dx.hypot(held.dy);

        let sign = if pan.invert { -1.0 } else { 1.0 };
        let k = pan.speed * sign;
        if held.panning {
            return out.with(Effect::Pan { dx: dx * k, dy: dy * k });
        }
        if held.consumed || dist < threshold {
            return out;
        }
        if held.has(Trigger::DragScroll) {
            held.panning = true;
            held.consumed = true;
            return out.with(Effect::Pan { dx: held.dx * k, dy: held.dy * k });
        }
        let gestures = [Trigger::DragUp, Trigger::DragDown, Trigger::DragLeft, Trigger::DragRight];
        if gestures.iter().any(|t| held.has(*t)) {
            if dist >= DRAG_GESTURE_PX {
                let dir = if held.dx.abs() > held.dy.abs() {
                    if held.dx > 0.0 { Trigger::DragRight } else { Trigger::DragLeft }
                } else if held.dy > 0.0 {
                    Trigger::DragDown
                } else {
                    Trigger::DragUp
                };
                held.consumed = true;
                if let Some(a) = held.action(dir) {
                    out.effects.push(Effect::Run(a.clone()));
                }
            }
            return out;
        }
        // The user is dragging and we have no drag rule: give the drag back to the app.
        // This movement is still dropped so it cannot overtake the synthetic press.
        held.released_to_app = true;
        out.effects.push(Effect::Press { button: held.button, mods: held.mods });
        out
    }

    pub fn hold_elapsed(&mut self, id: u64) -> Option<Effect> {
        let held = self.held.iter_mut().find(|h| h.id == id)?;
        if held.consumed || held.released_to_app {
            return None;
        }
        let action = held.action(Trigger::Hold)?.clone();
        held.consumed = true;
        Some(Effect::Run(action))
    }

    /// Wheel tilt and thumb wheels can be bound like keys, as can a wheel
    /// turned with modifiers held. A plain vertical wheel is never taken over
    /// while capturing, so lists stay scrollable.
    fn wheel_key(&mut self, dx: f64, dy: f64, mods: Mods) -> Option<Outcome> {
        let name = if dx.abs() > dy.abs() {
            if dx > 0.0 { "WheelLeft" } else { "WheelRight" }
        } else if dy > 0.0 {
            "WheelUp"
        } else if dy < 0.0 {
            "WheelDown"
        } else {
            return None;
        };
        let horizontal = dx.abs() > dy.abs();
        if self.capturing && (horizontal || !mods.is_empty()) {
            self.capturing = false;
            return Some(Outcome::swallow().with(Effect::Captured {
                button: None,
                key: Some(name.into()),
                mods,
            }));
        }
        let action = self.key_action(name, mods)?;
        if !matches!(action, Action::Keys { .. }) {
            let now = Instant::now();
            let recent = self.last_tilt.is_some_and(|at| now - at < TILT_REPEAT);
            self.last_tilt = Some(now);
            if recent {
                return Some(Outcome::swallow());
            }
        }
        Some(Outcome::swallow().with(Effect::Run(action)))
    }

    /// `continuous` marks trackpads and other pixel-precise devices, which are left alone.
    pub fn wheel(&mut self, mut dx: f64, mut dy: f64, mut mods: Mods, continuous: bool) -> Outcome {
        if !self.config.enabled {
            return Outcome::pass();
        }
        if let Some(held) = self.held.last_mut() {
            let dir = if dy > 0.0 { Trigger::ScrollUp } else { Trigger::ScrollDown };
            if dy != 0.0 {
                if let Some(a) = held.action(dir).cloned() {
                    held.consumed = true;
                    return Outcome::swallow().with(Effect::Run(a));
                }
            }
        }
        if continuous {
            return Outcome::pass();
        }
        if let Some(out) = self.wheel_key(dx, dy, mods) {
            return out;
        }
        let s = self.scroll_settings();
        let original = (dx, dy, mods);
        if s.reverse_vertical {
            dy = -dy;
        }
        if s.reverse_horizontal {
            dx = -dx;
        }
        if s.ctrl_zoom && mods.ctrl && dy != 0.0 {
            let id = if dy > 0.0 { "zoom_in" } else { "zoom_out" };
            return Outcome::swallow().with(Effect::Run(Action::System { id: id.into() }));
        }
        if s.cmd_fast && mods.cmd {
            dx *= s.fast_multiplier;
            dy *= s.fast_multiplier;
            mods.cmd = false;
        }
        if s.shift_horizontal && mods.shift {
            if dx == 0.0 {
                dx = dy;
                dy = 0.0;
            }
            mods.shift = false;
        }
        if s.smooth {
            return Outcome::swallow().with(Effect::Smooth {
                dx: dx * s.step * accel(dx, s.acceleration),
                dy: dy * s.step * accel(dy, s.acceleration),
                duration_ms: s.duration_ms,
            });
        }
        if (dx, dy, mods) == original {
            Outcome::pass()
        } else {
            Outcome { verdict: Verdict::Wheel { dx, dy, mods }, effects: Vec::new() }
        }
    }

    pub fn key_down(&mut self, key: &str, mods: Mods, repeat: bool) -> Outcome {
        if key == PANIC_KEY && mods == PANIC_MODS {
            self.swallowed_keys.insert(key.to_owned());
            return if repeat { Outcome::swallow() } else { Outcome::swallow().with(Effect::Toggle) };
        }
        if self.capturing && !repeat {
            self.capturing = false;
            self.swallowed_keys.insert(key.to_owned());
            return Outcome::swallow().with(Effect::Captured {
                button: None,
                key: Some(key.to_owned()),
                mods,
            });
        }
        if !self.config.enabled {
            return Outcome::pass();
        }
        if repeat {
            if !self.swallowed_keys.contains(key) {
                return Outcome::pass();
            }
            // Holding a mapped key repeats key actions (arrows, volume) but nothing else.
            return match self.key_action(key, mods) {
                Some(a @ Action::Keys { .. }) => Outcome::swallow().with(Effect::Run(a)),
                _ => Outcome::swallow(),
            };
        }
        match self.key_action(key, mods) {
            Some(a) => {
                self.swallowed_keys.insert(key.to_owned());
                Outcome::swallow().with(Effect::Run(a))
            }
            None => Outcome::pass(),
        }
    }

    pub fn key_up(&mut self, key: &str) -> Outcome {
        if self.swallowed_keys.remove(key) {
            Outcome::swallow()
        } else {
            Outcome::pass()
        }
    }
}

/// Fast wheel flicks report more than one notch per event; boost those.
fn accel(notches: f64, strength: f64) -> f64 {
    1.0 + strength * (notches.abs() - 1.0).clamp(0.0, 4.0) * 0.5
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{KeyRule, Profile};

    fn keys(k: &str) -> Action {
        Action::Keys { key: k.into(), mods: Mods::NONE }
    }

    fn rule(button: u8, trigger: Trigger, action: Action) -> ButtonRule {
        ButtonRule { button, mods: Mods::NONE, trigger, action }
    }

    fn engine(buttons: Vec<ButtonRule>) -> Engine {
        let mut c = Config::default();
        c.global.buttons = buttons;
        Engine::new(c)
    }

    #[test]
    fn click_only_fires_on_press_and_swallows_release() {
        let mut e = engine(vec![rule(4, Trigger::Click, keys("A"))]);
        let down = e.button_down(4, Mods::NONE);
        assert_eq!(down.verdict, Verdict::Swallow);
        assert_eq!(down.effects, vec![Effect::Run(keys("A"))]);
        let up = e.button_up(4);
        assert_eq!(up.verdict, Verdict::Swallow);
        assert!(up.effects.is_empty());
    }

    #[test]
    fn mouse_to_mouse_is_remapped_in_place() {
        let to = Action::Mouse { button: 2, clicks: 1, mods: Mods::NONE };
        let mut e = engine(vec![rule(3, Trigger::Click, to)]);
        let remap = Verdict::Remap { button: 2, mods: Mods::NONE };
        assert_eq!(e.button_down(3, Mods::NONE).verdict, remap);
        assert_eq!(e.motion(5.0, 0.0).verdict, remap);
        assert_eq!(e.button_up(3).verdict, remap);
    }

    #[test]
    fn right_drag_pans_and_right_click_still_works() {
        let mut e = engine(vec![rule(1, Trigger::DragScroll, Action::Disabled)]);
        e.button_down(1, Mods::NONE);
        assert_eq!(e.button_up(1).effects, vec![Effect::Replay { button: 1, mods: Mods::NONE }]);

        e.button_down(1, Mods::NONE);
        let m = e.motion(0.0, 10.0);
        assert_eq!(m.effects, vec![Effect::Pan { dx: 0.0, dy: 15.0 }]);
        assert_eq!(e.button_up(1).effects, vec![Effect::PanEnd]);
    }

    #[test]
    fn unmapped_drag_is_handed_back() {
        let mut e = engine(vec![rule(1, Trigger::Hold, keys("B"))]);
        let down = e.button_down(1, Mods::NONE);
        let Effect::ArmHold { id, .. } = down.effects[0] else { panic!("hold not armed") };
        let m = e.motion(20.0, 0.0);
        assert_eq!(m.effects, vec![Effect::Press { button: 1, mods: Mods::NONE }]);
        assert_eq!(e.hold_elapsed(id), None);
        assert_eq!(e.button_up(1).verdict, Verdict::Pass);
    }

    #[test]
    fn hold_and_gesture_and_wheel() {
        let mut e = engine(vec![
            rule(2, Trigger::Click, keys("C")),
            rule(2, Trigger::Hold, keys("H")),
            rule(2, Trigger::DragLeft, keys("L")),
            rule(2, Trigger::ScrollUp, keys("U")),
        ]);
        let Effect::ArmHold { id, .. } = e.button_down(2, Mods::NONE).effects[0] else { panic!() };
        assert_eq!(e.hold_elapsed(id), Some(Effect::Run(keys("H"))));
        assert!(e.button_up(2).effects.is_empty());

        e.button_down(2, Mods::NONE);
        assert_eq!(e.motion(-50.0, 3.0).effects, vec![Effect::Run(keys("L"))]);
        assert!(e.button_up(2).effects.is_empty());

        e.button_down(2, Mods::NONE);
        assert_eq!(e.wheel(0.0, 1.0, Mods::NONE, false).effects, vec![Effect::Run(keys("U"))]);
        assert!(e.button_up(2).effects.is_empty());
    }

    #[test]
    fn plain_left_click_cannot_be_remapped() {
        let mut e = engine(vec![rule(0, Trigger::Click, Action::Disabled)]);
        assert_eq!(e.button_down(0, Mods::NONE).verdict, Verdict::Pass);
    }

    #[test]
    fn scroll_reverse_and_trackpad_untouched() {
        let mut e = engine(vec![]);
        e.config.scroll.smooth = false;
        e.config.scroll.reverse_vertical = true;
        assert_eq!(
            e.wheel(0.0, 1.0, Mods::NONE, false).verdict,
            Verdict::Wheel { dx: 0.0, dy: -1.0, mods: Mods::NONE }
        );
        assert_eq!(e.wheel(0.0, 1.0, Mods::NONE, true).verdict, Verdict::Pass);
    }

    #[test]
    fn wheel_tilt_binds_like_a_key() {
        let mut e = engine(vec![]);
        e.config.global.keys = vec![KeyRule {
            key: "WheelLeft".into(),
            mods: Mods::NONE,
            action: Action::System { id: "space_left".into() },
        }];
        assert_eq!(e.wheel(1.0, 0.0, Mods::NONE, false).effects.len(), 1);
        // Still tilted: swallowed, but not fired again.
        let again = e.wheel(1.0, 0.0, Mods::NONE, false);
        assert_eq!((again.verdict, again.effects.len()), (Verdict::Swallow, 0));
        e.capturing = true;
        let got = e.wheel(-1.0, 0.0, Mods::NONE, false).effects;
        assert_eq!(
            got,
            vec![Effect::Captured { button: None, key: Some("WheelRight".into()), mods: Mods::NONE }]
        );
    }

    #[test]
    fn keys_app_profile_overrides_global_and_panic_key_toggles() {
        let mut e = engine(vec![]);
        e.config.global.keys =
            vec![KeyRule { key: "PageDown".into(), mods: Mods::NONE, action: keys("Right") }];
        e.config.profiles.push(Profile {
            apps: vec!["com.apple.Keynote".into()],
            keys: vec![KeyRule { key: "PageDown".into(), mods: Mods::NONE, action: keys("Space") }],
            ..Default::default()
        });
        assert_eq!(e.key_down("PageDown", Mods::NONE, false).effects, vec![Effect::Run(keys("Right"))]);
        assert_eq!(e.key_up("PageDown").verdict, Verdict::Swallow);
        e.app = "com.apple.Keynote".into();
        assert_eq!(e.key_down("PageDown", Mods::NONE, false).effects, vec![Effect::Run(keys("Space"))]);
        e.config.enabled = false;
        assert_eq!(e.key_down("M", PANIC_MODS, false).effects, vec![Effect::Toggle]);
    }
}
