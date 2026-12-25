//! Glue between the OS hook (which must return fast) and the slower side effects.

use crate::config::{self, Config, Mods};
use crate::engine::{Effect, Engine, Outcome, Verdict};
use crate::platform;
use crate::smooth::Animator;
use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Sender};
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread;
use std::time::{Duration, Instant};

/// Things the UI wants to hear about.
#[derive(Debug, Clone)]
pub enum Notice {
    Captured { button: Option<u8>, key: Option<String>, mods: Mods },
    ConfigChanged,
}

type Notify = Box<dyn Fn(Notice) + Send + Sync>;

pub struct Runtime {
    engine: Mutex<Engine>,
    tracking: AtomicBool,
    /// Set by the hook thread once it is really receiving events.
    pub hooked: AtomicBool,
    tx: Sender<Effect>,
}

impl Runtime {
    /// Starts the effect and animation threads (not the OS hook).
    pub fn start(config: Config, notify: Notify) -> Arc<Runtime> {
        let (tx, rx) = channel::<Effect>();
        let rt = Arc::new(Runtime {
            engine: Mutex::new(Engine::new(config)),
            tracking: AtomicBool::new(false),
            hooked: AtomicBool::new(false),
            tx,
        });
        let worker = rt.clone();
        thread::Builder::new()
            .name("effects".into())
            .spawn(move || {
                let glide = Animator::start(platform::scroll_pixels);
                let mut pan = PanState::default();
                for effect in rx {
                    match effect {
                        Effect::Run(action) => platform::perform(&action),
                        Effect::Replay { button, mods } => platform::click(button, 1, mods),
                        Effect::Press { button, mods } => platform::press(button, mods),
                        Effect::Pan { dx, dy } => {
                            glide.stop();
                            pan.push(dx, dy);
                        }
                        Effect::PanEnd => {
                            let inertia = worker.engine().config.pan.inertia;
                            if let Some((dx, dy)) = pan.release().filter(|_| inertia) {
                                glide.push(dx, dy, 700.0);
                            }
                        }
                        Effect::Smooth { dx, dy, duration_ms } => glide.push(dx, dy, duration_ms),
                        Effect::ArmHold { id, ms } => {
                            let rt = worker.clone();
                            thread::spawn(move || {
                                thread::sleep(Duration::from_millis(ms));
                                let effect = rt.engine().hold_elapsed(id);
                                if let Some(e) = effect {
                                    let _ = rt.tx.send(e);
                                }
                            });
                        }
                        Effect::Toggle => {
                            let cfg = {
                                let mut engine = worker.engine();
                                engine.config.enabled = !engine.config.enabled;
                                engine.config.clone()
                            };
                            let _ = config::save(&cfg);
                            notify(Notice::ConfigChanged);
                        }
                        Effect::Captured { button, key, mods } => {
                            notify(Notice::Captured { button, key, mods })
                        }
                    }
                }
            })
            .expect("spawn effects thread");
        rt
    }

    pub fn engine(&self) -> MutexGuard<'_, Engine> {
        self.engine.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Cheap check used to skip pointer movement without taking the lock.
    pub fn tracking(&self) -> bool {
        self.tracking.load(Ordering::Relaxed)
    }

    pub fn handle(&self, f: impl FnOnce(&mut Engine) -> Outcome) -> Verdict {
        let out = {
            let mut engine = self.engine();
            let out = f(&mut engine);
            self.tracking.store(engine.tracking(), Ordering::Relaxed);
            out
        };
        for effect in out.effects {
            let _ = self.tx.send(effect);
        }
        out.verdict
    }
}

/// Scrolls while dragging and remembers recent speed for the inertia glide.
#[derive(Default)]
struct PanState {
    recent: VecDeque<(Instant, f64, f64)>,
    rest: (f64, f64),
}

impl PanState {
    fn push(&mut self, dx: f64, dy: f64) {
        let now = Instant::now();
        self.recent.push_back((now, dx, dy));
        while self.recent.front().is_some_and(|s| now - s.0 > Duration::from_millis(80)) {
            self.recent.pop_front();
        }
        self.rest.0 += dx;
        self.rest.1 += dy;
        let (x, y) = (self.rest.0.trunc(), self.rest.1.trunc());
        self.rest.0 -= x;
        self.rest.1 -= y;
        if x != 0.0 || y != 0.0 {
            platform::scroll_pixels(x as i32, y as i32);
        }
    }

    /// Distance still to travel if the pointer was moving when released.
    fn release(&mut self) -> Option<(f64, f64)> {
        let fresh = self.recent.back().is_some_and(|s| s.0.elapsed() < Duration::from_millis(60));
        let (x, y) = self.recent.drain(..).fold((0.0, 0.0), |a, s| (a.0 + s.1, a.1 + s.2));
        self.rest = (0.0, 0.0);
        // px over an 80 ms window, carried for ~175 ms (the glide time constant).
        (fresh && f64::hypot(x, y) > 12.0).then_some((x * 2.2, y * 2.2))
    }
}
