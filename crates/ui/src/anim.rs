//! Motion. A value is asked for by name every frame with where it should be; it gets there by itself.
//! That is QML's `Behavior`: a new target starts from wherever the value is now, with the full duration.

use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Id(pub u64);

impl Id {
    pub fn new(key: impl Hash) -> Self {
        Self(0).with(key)
    }
    pub fn with(self, key: impl Hash) -> Self {
        let mut h = DefaultHasher::new();
        self.0.hash(&mut h);
        key.hash(&mut h);
        Self(h.finish())
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Curve {
    Linear,
    InCubic,
    OutCubic,
    OutQuint,
    InOutCubic,
    InOutQuad,
    InOutSine,
    /// Goes past the end by this much and comes back (Qt's `Easing.OutBack`)
    OutBack(f32),
    /// A cubic from (0,0) to (1,1) through two control points
    Bezier(f32, f32, f32, f32),
}

/// The curves najm uses
pub const STANDARD: Curve = Curve::Bezier(0.2, 0.0, 0.0, 1.0);
pub const EMPHASIZED: Curve = Curve::Bezier(0.05, 0.7, 0.1, 1.0);
pub const EMPHASIZED_ACCEL: Curve = Curve::Bezier(0.3, 0.0, 0.8, 0.15);
pub const EXPRESSIVE: Curve = Curve::Bezier(0.38, 1.21, 0.22, 1.0);
pub const SPRING: Curve = Curve::Bezier(0.3, 1.25, 0.4, 1.0);
pub const ISLAND: Curve = Curve::OutBack(1.2);

impl Curve {
    pub fn at(self, t: f32) -> f32 {
        let t = t.clamp(0.0, 1.0);
        match self {
            Self::Linear => t,
            Self::InCubic => t.powi(3),
            Self::OutCubic => 1.0 - (1.0 - t).powi(3),
            Self::OutQuint => 1.0 - (1.0 - t).powi(5),
            Self::InOutCubic if t < 0.5 => 4.0 * t.powi(3),
            Self::InOutCubic => 1.0 - (2.0 - 2.0 * t).powi(3) / 2.0,
            Self::InOutQuad if t < 0.5 => 2.0 * t * t,
            Self::InOutQuad => 1.0 - (2.0 - 2.0 * t).powi(2) / 2.0,
            Self::InOutSine => (1.0 - (std::f32::consts::PI * t).cos()) / 2.0,
            Self::OutBack(s) => {
                let u = t - 1.0;
                u * u * ((s + 1.0) * u + s) + 1.0
            }
            Self::Bezier(x1, y1, x2, y2) => {
                let along = |a: f32, b: f32, p: f32| 3.0 * (1.0 - p).powi(2) * p * a + 3.0 * (1.0 - p) * p * p * b + p.powi(3);
                // x only grows between 0 and 1, so halving always finds it
                let (mut lo, mut hi) = (0.0, 1.0);
                for _ in 0..20 {
                    let mid = (lo + hi) / 2.0;
                    if along(x1, x2, mid) < t { lo = mid } else { hi = mid }
                }
                along(y1, y2, (lo + hi) / 2.0)
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tween {
    pub ms: f32,
    pub delay: f32,
    pub curve: Curve,
}
impl Tween {
    pub const fn new(ms: f32, curve: Curve) -> Self {
        Self { ms, delay: 0.0, curve }
    }
    pub const fn after(self, delay: f32) -> Self {
        Self { delay, ..self }
    }
}

/// Up to four numbers that move together: a length, a point, a colour
pub type Value = [f32; 4];

struct Moving {
    from: Value,
    to: Value,
    now: Value,
    /// Seconds since the target changed
    since: f64,
    tween: Tween,
    done: bool,
    seen: u64,
}

/// Every value in motion on one surface
#[derive(Default)]
pub struct Motion {
    values: HashMap<Id, Moving>,
    time: f64,
    frame: u64,
    moving: bool,
}

impl Motion {
    /// Start a frame at `time` (seconds)
    pub fn begin(&mut self, time: f64) {
        self.time = time;
        self.frame += 1;
        self.moving = false;
    }
    /// End it: what nobody asked for is gone, and starts fresh if it comes back
    pub fn end(&mut self) {
        let frame = self.frame;
        self.values.retain(|_, v| v.seen == frame);
    }
    /// Something still moves, so there has to be another frame
    pub fn moving(&self) -> bool {
        self.moving
    }
    pub fn keep_going(&mut self) {
        self.moving = true;
    }

    pub fn to(&mut self, id: Id, target: Value, tween: Tween) -> Value {
        self.from(id, target, target, tween)
    }
    /// Like [`Self::to`], but the first time it is seen it comes from `start`
    pub fn from(&mut self, id: Id, start: Value, target: Value, tween: Tween) -> Value {
        let (time, frame) = (self.time, self.frame);
        let v = self.values.entry(id).or_insert_with(|| Moving {
            from: start,
            to: target,
            now: start,
            since: time,
            tween,
            done: start == target,
            seen: frame,
        });
        v.seen = frame;
        if v.to != target {
            (v.from, v.to, v.since, v.tween, v.done) = (v.now, target, time, tween, false);
        }
        if !v.done {
            let ms = ((time - v.since) * 1000.0) as f32 - v.tween.delay;
            if ms >= v.tween.ms {
                (v.now, v.done) = (v.to, true);
            } else {
                let k = if ms <= 0.0 { 0.0 } else { v.tween.curve.at(ms / v.tween.ms) };
                v.now = std::array::from_fn(|i| v.from[i] + (v.to[i] - v.from[i]) * k);
                self.moving = true;
            }
        }
        v.now
    }
    pub fn peek(&self, id: Id) -> Option<Value> {
        self.values.get(&id).map(|v| v.now)
    }
    /// Put it there at once
    pub fn jump(&mut self, id: Id, to: Value) {
        if let Some(v) = self.values.get_mut(&id) {
            (v.from, v.to, v.now, v.done) = (to, to, to, true);
        }
    }
}

/// What gives a panel its jelly: it stretches along the way it moves and wobbles back.
/// `components/JellyBody.qml`, number for number.
#[derive(Clone, Copy, Debug)]
pub struct Jelly {
    m: [f32; 3],
    v: [f32; 3],
    last: Option<(f32, f32)>,
    active: bool,
}
impl Default for Jelly {
    fn default() -> Self {
        Self { m: [1.0, 0.0, 1.0], v: [0.0; 3], last: None, active: false }
    }
}
impl Jelly {
    const STIFFNESS: f32 = 200.0;
    const DAMPING: f32 = 16.0;
    const MAX_STRETCH: f32 = 0.35;

    /// The 2×2 matrix as it is now
    pub fn matrix(&self) -> [f32; 4] {
        [self.m[0], self.m[1], self.m[1], self.m[2]]
    }
    pub fn rest(&mut self) {
        *self = Self::default();
    }
    /// The body's centre is at `at` now, `dt` seconds after last time. True while it still wobbles.
    pub fn follow(&mut self, at: (f32, f32), dt: f32, amount: f32) -> bool {
        let Some(last) = self.last.replace(at) else { return true };
        if !(0.001..=0.1).contains(&dt) || amount <= 0.0 {
            return self.active;
        }
        let (vx, vy) = ((at.0 - last.0) / dt, (at.1 - last.1) / dt);
        let speed = vx.hypot(vy);
        if !self.active {
            if speed < 5.0 {
                return false;
            }
            self.active = true;
        }
        let mut target = [1.0, 0.0, 1.0];
        if speed > 5.0 {
            let stretch = 1.0 + (speed * amount / 10000.0).min(Self::MAX_STRETCH);
            let squeeze = 1.0 / stretch;
            let (c, s) = (vx / speed, vy / speed);
            target = [stretch * c * c + squeeze * s * s, (stretch - squeeze) * c * s, stretch * s * s + squeeze * c * c];
        }
        let brake = 1.0 / (1.0 + Self::DAMPING * dt);
        for ((m, v), t) in self.m.iter_mut().zip(&mut self.v).zip(target) {
            *v = (*v - Self::STIFFNESS * (*m - t) * dt) * brake;
            *m += *v * dt;
        }
        let off = (self.m[0] - 1.0).abs() + self.m[1].abs() + (self.m[2] - 1.0).abs();
        let still = self.v.iter().map(|v| v.abs()).sum::<f32>() < 0.05;
        if off < 0.004 && still && speed < 5.0 {
            *self = Self { last: self.last, ..Self::default() };
        }
        self.active
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn near(a: f32, b: f32) {
        assert!((a - b).abs() < 1e-3, "{a} is not {b}");
    }

    #[test]
    fn curves_start_and_end_where_they_should() {
        for c in [STANDARD, EMPHASIZED, EMPHASIZED_ACCEL, EXPRESSIVE, SPRING, ISLAND, Curve::InOutCubic, Curve::InOutQuad, Curve::InOutSine] {
            near(c.at(0.0), 0.0);
            near(c.at(1.0), 1.0);
        }
        near(Curve::Bezier(0.25, 0.1, 0.25, 1.0).at(0.5), 0.8024); // CSS "ease"
        near(ISLAND.at(0.5), 0.5 * 0.5 * (2.2 * -0.5 + 1.2) + 1.0);
        assert!((1..100).any(|i| EXPRESSIVE.at(i as f32 / 100.0) > 1.0), "the expressive curve overshoots");
    }

    #[test]
    fn a_new_target_starts_from_where_it_is() {
        let (mut m, id, t) = (Motion::default(), Id::new("x"), Tween::new(100.0, Curve::Linear));
        let mut at = |time: f64, to: f32| {
            m.begin(time);
            let v = m.to(id, [to, 0.0, 0.0, 0.0], t)[0];
            let moving = m.moving();
            m.end();
            (v, moving)
        };
        assert_eq!(at(0.0, 10.0), (10.0, false));
        assert_eq!(at(1.0, 20.0), (10.0, true));
        near(at(1.05, 20.0).0, 15.0);
        near(at(1.05, 0.0).0, 15.0);
        near(at(1.10, 0.0).0, 7.5);
        assert_eq!(at(1.15, 0.0), (0.0, false));
    }

    #[test]
    fn jelly_wobbles_and_settles() {
        let (mut j, mut y, mut peak) = (Jelly::default(), 0.0, 1.0f32);
        for _ in 0..12 {
            y += 40.0;
            j.follow((0.0, y), 1.0 / 60.0, 0.14 * 10.0);
            peak = peak.max(j.matrix()[3]);
        }
        assert!(peak > 1.05, "stretches along the way it moves: {peak}");
        let mut frames = 0;
        while j.follow((0.0, y), 1.0 / 60.0, 1.4) {
            frames += 1;
            assert!(frames < 200, "never settles");
        }
        assert_eq!(j.matrix(), [1.0, 0.0, 0.0, 1.0]);
    }
}
