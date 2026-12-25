//! Smooth scrolling: each wheel notch adds distance, which is paid out with an
//! exponential ease. The thread sleeps on a condvar when idle (zero CPU).

use std::sync::{Arc, Condvar, Mutex};
use std::thread;
use std::time::{Duration, Instant};

const FRAME: Duration = Duration::from_millis(8);

#[derive(Default)]
struct Axis {
    remaining: f64,
    fraction: f64,
}

impl Axis {
    fn push(&mut self, d: f64) {
        // Reversing direction must react at once instead of fighting the glide.
        if d != 0.0 && d.signum() != self.remaining.signum() {
            self.remaining = 0.0;
            self.fraction = 0.0;
        }
        self.remaining += d;
    }

    /// Whole pixels to emit for this frame.
    fn step(&mut self, k: f64) -> i32 {
        if self.remaining == 0.0 {
            return 0;
        }
        let mut m = self.remaining * k;
        if m.abs() < 0.6 {
            m = self.remaining.signum() * self.remaining.abs().min(0.6);
        }
        self.remaining -= m;
        self.fraction += m;
        if self.remaining.abs() < 1e-9 {
            self.remaining = 0.0;
            self.fraction = self.fraction.round();
        }
        let whole = self.fraction.trunc();
        self.fraction -= whole;
        whole as i32
    }
}

#[derive(Default)]
struct Glide {
    x: Axis,
    y: Axis,
    tau_ms: f64,
}

impl Glide {
    fn idle(&self) -> bool {
        self.x.remaining == 0.0 && self.y.remaining == 0.0
    }

    fn frame(&mut self, dt_ms: f64) -> (i32, i32) {
        let k = 1.0 - (-dt_ms / self.tau_ms.max(1.0)).exp();
        (self.x.step(k), self.y.step(k))
    }
}

#[derive(Clone)]
pub struct Animator(Arc<(Mutex<Glide>, Condvar)>);

impl Animator {
    pub fn start(emit: fn(i32, i32)) -> Animator {
        let a = Animator(Arc::new((Mutex::new(Glide::default()), Condvar::new())));
        let inner = a.0.clone();
        thread::Builder::new()
            .name("glide".into())
            .spawn(move || {
                let (lock, wake) = &*inner;
                loop {
                    let mut g = lock.lock().unwrap();
                    while g.idle() {
                        g = wake.wait(g).unwrap();
                    }
                    drop(g);
                    let mut last = Instant::now();
                    loop {
                        thread::sleep(FRAME);
                        let now = Instant::now();
                        let dt = (now - last).as_secs_f64() * 1000.0;
                        last = now;
                        let mut g = lock.lock().unwrap();
                        let (x, y) = g.frame(dt);
                        let done = g.idle();
                        drop(g);
                        if x != 0 || y != 0 {
                            emit(x, y);
                        }
                        if done {
                            break;
                        }
                    }
                }
            })
            .expect("spawn glide thread");
        a
    }

    pub fn push(&self, dx: f64, dy: f64, duration_ms: f64) {
        let mut g = self.0 .0.lock().unwrap();
        g.tau_ms = duration_ms / 4.0;
        g.x.push(dx);
        g.y.push(dy);
        self.0 .1.notify_one();
    }

    pub fn stop(&self) {
        let mut g = self.0 .0.lock().unwrap();
        g.x = Axis::default();
        g.y = Axis::default();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pays_out_the_whole_distance_and_reverses_at_once() {
        let mut g = Glide { tau_ms: 60.0, ..Default::default() };
        g.y.push(60.0);
        let mut total = 0;
        while !g.idle() {
            total += g.frame(8.0).1;
        }
        assert_eq!(total, 60);
        g.y.push(60.0);
        g.y.push(-10.0);
        assert_eq!(g.y.remaining, -10.0);
    }
}
