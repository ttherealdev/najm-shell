//! Material 3's shapes and the morph between any two of them.
//!
//! The maths is AndroidX's `graphics-shapes` (Apache 2.0), by way of the M3Shapes QML plugin the Quickshell
//! version of najm draws with, so both draw the same outlines.

use std::collections::HashMap;
use std::f32::consts::PI;
use std::ops::{Add, Div, Mul, Sub};
use std::rc::Rc;

const NEAR: f32 = 1e-4;
const ANGLE_NEAR: f32 = 1e-6;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pt {
    pub x: f32,
    pub y: f32,
}
const fn pt(x: f32, y: f32) -> Pt {
    Pt { x, y }
}
impl Add for Pt {
    type Output = Pt;
    fn add(self, o: Pt) -> Pt {
        pt(self.x + o.x, self.y + o.y)
    }
}
impl Sub for Pt {
    type Output = Pt;
    fn sub(self, o: Pt) -> Pt {
        pt(self.x - o.x, self.y - o.y)
    }
}
impl Mul<f32> for Pt {
    type Output = Pt;
    fn mul(self, k: f32) -> Pt {
        pt(self.x * k, self.y * k)
    }
}
impl Div<f32> for Pt {
    type Output = Pt;
    fn div(self, k: f32) -> Pt {
        pt(self.x / k, self.y / k)
    }
}
impl Pt {
    fn len(self) -> f32 {
        self.x.hypot(self.y)
    }
    fn dot(self, o: Pt) -> f32 {
        self.x * o.x + self.y * o.y
    }
    fn unit(self) -> Pt {
        let d = self.len();
        if d <= 0.0 { pt(0.0, 0.0) } else { self / d }
    }
    fn turned(self) -> Pt {
        pt(-self.y, self.x)
    }
    fn lerp(self, o: Pt, k: f32) -> Pt {
        self * (1.0 - k) + o * k
    }
}

/// One Bézier piece of an outline: start, two handles, end
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cubic(pub [Pt; 4]);

impl Cubic {
    fn line(a: Pt, b: Pt) -> Self {
        Self([a, a.lerp(b, 1.0 / 3.0), a.lerp(b, 2.0 / 3.0), b])
    }
    fn arc(c: Pt, a: Pt, b: Pt) -> Self {
        let (da, db) = ((a - c).unit(), (b - c).unit());
        let (ta, tb) = (da.turned(), db.turned());
        let cos = da.dot(db);
        if cos > 0.999 {
            return Self::line(a, b);
        }
        let turn = if ta.dot(b - c) >= 0.0 { 1.0 } else { -1.0 };
        let k = (a - c).len() * 4.0 / 3.0 * ((2.0 * (1.0 - cos)).sqrt() - (1.0 - cos * cos).sqrt()) / (1.0 - cos) * turn;
        Self([a, a + ta * k, b - tb * k, b])
    }
    pub fn at(&self, t: f32) -> Pt {
        let ([a, b, c, d], u) = (self.0, 1.0 - t);
        a * (u * u * u) + b * (3.0 * t * u * u) + c * (3.0 * t * t * u) + d * (t * t * t)
    }
    fn is_point(&self) -> bool {
        let d = self.0[0] - self.0[3];
        d.x.abs() < NEAR && d.y.abs() < NEAR
    }
    fn split(&self, t: f32) -> (Self, Self) {
        let ([a, b, c, d], u, on) = (self.0, 1.0 - t, self.at(t));
        (
            Self([a, a * u + b * t, a * (u * u) + b * (2.0 * u * t) + c * (t * t), on]),
            Self([on, b * (u * u) + c * (2.0 * u * t) + d * (t * t), c * u + d * t, d]),
        )
    }
    fn reversed(&self) -> Self {
        let [a, b, c, d] = self.0;
        Self([d, c, b, a])
    }
    fn map(&self, f: &impl Fn(Pt) -> Pt) -> Self {
        Self(self.0.map(f))
    }
    /// How far along (0…1) you are after `limit` of its length, and that length. Three chords, like the original.
    fn walk(&self, limit: f32) -> (f32, f32) {
        const CHORDS: f32 = 3.0;
        let (mut total, mut left, mut prev) = (0.0, limit, self.0[0]);
        for i in 1..=3 {
            let t = i as f32 / CHORDS;
            let p = self.at(t);
            let step = (p - prev).len();
            if step >= left {
                return (t - (1.0 - left / step) / CHORDS, limit);
            }
            left -= step;
            total += step;
            prev = p;
        }
        (1.0, total)
    }
    fn length(&self) -> f32 {
        self.walk(f32::INFINITY).1
    }
}

/// A piece of an outline that means something: a corner (bulging out or in) or the edge between two
#[derive(Clone, Debug)]
struct Feature {
    cubics: Vec<Cubic>,
    corner: Option<Corner>,
}
#[derive(Clone, Copy, Debug, PartialEq)]
enum Corner {
    Convex,
    Concave,
}
impl Feature {
    fn middle(&self) -> Pt {
        (self.cubics[0].0[0] + self.cubics[self.cubics.len() - 1].0[3]) / 2.0
    }
}

#[derive(Clone, Copy, Debug, Default)]
struct Round {
    radius: f32,
    smooth: f32,
}

/// A corner being rounded: how much of its two sides that takes, and the curve
struct RoundedCorner {
    p: [Pt; 3],
    d1: Pt,
    d2: Pt,
    round: Round,
    cut: f32,
}
impl RoundedCorner {
    fn new(p0: Pt, p1: Pt, p2: Pt, round: Round) -> Self {
        let (a, b) = (p0 - p1, p2 - p1);
        if a.len() <= 0.0 || b.len() <= 0.0 {
            return Self { p: [p0, p1, p2], d1: pt(0.0, 0.0), d2: pt(0.0, 0.0), round: Round::default(), cut: 0.0 };
        }
        let (d1, d2) = (a / a.len(), b / b.len());
        let cos = d1.dot(d2);
        let sin = (1.0 - cos * cos).sqrt();
        let cut = if sin > 1e-3 { round.radius * (cos + 1.0) / sin } else { 0.0 };
        Self { p: [p0, p1, p2], d1, d2, round, cut }
    }
    fn full_cut(&self) -> f32 {
        (1.0 + self.round.smooth) * self.cut
    }
    fn smoothing(&self, allowed: f32) -> f32 {
        if allowed > self.full_cut() {
            self.round.smooth
        } else if allowed > self.cut {
            self.round.smooth * (allowed - self.cut) / (self.full_cut() - self.cut)
        } else {
            0.0
        }
    }
    fn cubics(&self, allowed0: f32, allowed1: f32) -> Vec<Cubic> {
        let (allowed, [p0, p1, p2]) = (allowed0.min(allowed1), self.p);
        if self.cut < NEAR || allowed < NEAR || self.round.radius < NEAR {
            return vec![Cubic::line(p1, p1)];
        }
        let cut = allowed.min(self.cut);
        let r = self.round.radius * cut / self.cut;
        let centre = p1 + ((self.d1 + self.d2) / 2.0).unit() * r.hypot(cut);
        let (on1, on2) = (p1 + self.d1 * cut, p1 + self.d2 * cut);
        let flank = |smooth: f32, side: Pt, on: Pt, other: Pt| {
            let dir = (side - p1).unit();
            let start = p1 + dir * (cut * (1.0 + smooth));
            let p = on.lerp((on + other) / 2.0, smooth);
            let end = centre + (p - centre).unit() * r;
            let meet = crossing(side, dir, end, (end - centre).turned()).unwrap_or(on);
            Cubic([start, (start + meet * 2.0) / 3.0, meet, end])
        };
        let first = flank(self.smoothing(allowed0), p0, on1, on2);
        let last = flank(self.smoothing(allowed1), p2, on2, on1).reversed();
        vec![first, Cubic::arc(centre, first.0[3], last.0[0]), last]
    }
}

fn crossing(p0: Pt, d0: Pt, p1: Pt, d1: Pt) -> Option<Pt> {
    let across = d1.turned();
    let (den, num) = (d0.dot(across), (p1 - p0).dot(across));
    (den.abs() >= NEAR && den.abs() >= NEAR * num.abs()).then(|| p0 + d0 * (num / den))
}

#[derive(Clone, Debug)]
struct Polygon {
    features: Vec<Feature>,
}

impl Polygon {
    fn new(points: &[(Pt, Round)]) -> Self {
        let n = points.len();
        let at = |i: usize| points[i % n].0;
        let corners: Vec<RoundedCorner> = (0..n).map(|i| RoundedCorner::new(at(i + n - 1), at(i), at(i + 1), points[i].1)).collect();
        // Two corners share a side: when they want more than there is, both give way
        let share: Vec<(f32, f32)> = (0..n)
            .map(|i| {
                let (a, b) = (&corners[i], &corners[(i + 1) % n]);
                let (round, full, side) = (a.cut + b.cut, a.full_cut() + b.full_cut(), (at(i) - at(i + 1)).len());
                if round > side {
                    (side / round, 0.0)
                } else if full > side {
                    (1.0, (side - round) / (full - round))
                } else {
                    (1.0, 1.0)
                }
            })
            .collect();
        let curves: Vec<Vec<Cubic>> = (0..n)
            .map(|i| {
                let c = &corners[i];
                let allowed = |(round, rest): (f32, f32)| c.cut * round + (c.full_cut() - c.cut) * rest;
                c.cubics(allowed(share[(i + n - 1) % n]), allowed(share[i]))
            })
            .collect();
        let mut features = Vec::with_capacity(n * 2);
        for i in 0..n {
            let (into, out) = (at(i) - at(i + n - 1), at(i + 1) - at(i));
            let kind = if into.x * out.y - into.y * out.x > 0.0 { Corner::Convex } else { Corner::Concave };
            features.push(Feature { cubics: curves[i].clone(), corner: Some(kind) });
            let edge = Cubic::line(curves[i][curves[i].len() - 1].0[3], curves[(i + 1) % n][0].0[0]);
            features.push(Feature { cubics: vec![edge], corner: None });
        }
        Self { features }
    }

    fn map(mut self, f: impl Fn(Pt) -> Pt) -> Self {
        for c in self.features.iter_mut().flat_map(|x| &mut x.cubics) {
            *c = c.map(&f);
        }
        self
    }
    fn rotated(self, degrees: f32) -> Self {
        let (s, c) = degrees.to_radians().sin_cos();
        self.map(|p| pt(p.x * c - p.y * s, p.x * s + p.y * c))
    }
    /// Fit it into the unit square, centred. As Material does it, the box goes around the control points, so some shapes
    /// stay a little inside.
    fn normalized(self) -> Self {
        let (mut lo, mut hi) = (pt(f32::MAX, f32::MAX), pt(f32::MIN, f32::MIN));
        for p in self.outline().iter().flat_map(|c| if c.is_point() { [c.0[0]; 4] } else { c.0 }) {
            lo = pt(lo.x.min(p.x), lo.y.min(p.y));
            hi = pt(hi.x.max(p.x), hi.y.max(p.y));
        }
        let size = hi - lo;
        let side = size.x.max(size.y);
        let off = pt((side - size.x) / 2.0 - lo.x, (side - size.y) / 2.0 - lo.y);
        self.map(|p| (p + off) / side)
    }

    /// The closed outline. It starts in the middle of the first corner, so morphs have a natural start.
    fn outline(&self) -> Vec<Cubic> {
        let mut pieces: Vec<Cubic> = self.features.iter().flat_map(|f| f.cubics.iter().copied()).collect();
        if let [a, mid, b] = self.features[0].cubics[..] {
            let (start, end) = mid.split(0.5);
            pieces.splice(0..3, [end, b]);
            pieces.extend([a, start]);
        }
        close(pieces)
    }
}

/// Drop pieces of no length and join the end to the start
fn close(pieces: Vec<Cubic>) -> Vec<Cubic> {
    let mut out: Vec<Cubic> = Vec::with_capacity(pieces.len());
    for c in pieces {
        if !c.is_point() {
            out.push(c);
        } else if let Some(last) = out.last_mut() {
            last.0[3] = c.0[3];
        }
    }
    if let (Some(first), Some(last)) = (out.first().map(|c| c.0[0]), out.last_mut()) {
        last.0[3] = first;
    }
    out
}

// ── The shapes ──────────────────────────────────────────────────────────

macro_rules! kinds {
    ($($name:ident),* $(,)?) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub enum Kind { $($name),* }
        impl Kind {
            pub const ALL: &[Kind] = &[$(Kind::$name),*];
        }
    };
}
kinds! {
    Circle, Square, Slanted, Arch, Fan, Arrow, SemiCircle, Oval, Pill, Triangle, Diamond, ClamShell, Pentagon, Gem, Sunny,
    VerySunny, Cookie4Sided, Cookie6Sided, Cookie7Sided, Cookie9Sided, Cookie12Sided, Ghostish, Clover4Leaf, Clover8Leaf,
    Burst, SoftBurst, Boom, SoftBoom, Flower, Puffy, PuffyDiamond, PixelCircle, PixelTriangle, Bun, Heart,
}

/// `(x, y, radius, smoothing)`
type Row = (f32, f32, f32, f32);

/// Points repeated around the middle, or repeated and mirrored
fn around(points: &[Row], times: usize, mirror: bool) -> Polygon {
    let mid = pt(0.5, 0.5);
    let p = |i: usize| (pt(points[i].0, points[i].1) - mid, Round { radius: points[i].2, smooth: points[i].3 });
    let mut all = vec![];
    if mirror {
        let angle = |i: usize| p(i).0.y.atan2(p(i).0.x).to_degrees();
        let section = 360.0 / (times * 2) as f32;
        for rep in 0..times * 2 {
            for n in 0..points.len() {
                let i = if rep % 2 == 0 { n } else { points.len() - 1 - n };
                if i == 0 && rep % 2 == 1 {
                    continue;
                }
                let turn = if rep % 2 == 0 { angle(i) } else { section - angle(i) + 2.0 * angle(0) };
                let (s, c) = (section * rep as f32 + turn).to_radians().sin_cos();
                all.push((pt(c, s) * p(i).0.len() + mid, p(i).1));
            }
        }
    } else {
        for rep in 0..times {
            let (s, c) = (360.0 / times as f32 * rep as f32).to_radians().sin_cos();
            all.extend((0..points.len()).map(|i| {
                let (d, round) = p(i);
                (pt(d.x * c - d.y * s, d.x * s + d.y * c) + mid, round)
            }));
        }
    }
    Polygon::new(&all)
}
fn regular(n: usize, radius: f32, round: Round) -> Polygon {
    Polygon::new(&spokes(n, |_| radius).map(|p| (p, round)).collect::<Vec<_>>())
}
fn star(points: usize, inner: f32, radius: f32) -> Polygon {
    let round = Round { radius, smooth: 0.0 };
    Polygon::new(&spokes(points * 2, |i| if i % 2 == 0 { 1.0 } else { inner }).map(|p| (p, round)).collect::<Vec<_>>())
}
fn spokes(n: usize, radius: impl Fn(usize) -> f32) -> impl Iterator<Item = Pt> {
    (0..n).map(move |i| {
        let (s, c) = (PI / n as f32 * 2.0 * i as f32).sin_cos();
        pt(c, s) * radius(i)
    })
}
fn circle(n: usize) -> Polygon {
    regular(n, 1.0 / (PI / n as f32).cos(), Round { radius: 1.0, smooth: 0.0 })
}
fn rectangle(w: f32, h: f32, radii: [f32; 4]) -> Polygon {
    let (w, h) = (w / 2.0, h / 2.0);
    let corners = [pt(w, h), pt(-w, h), pt(-w, -h), pt(w, -h)];
    Polygon::new(&std::array::from_fn::<_, 4, _>(|i| (corners[i], Round { radius: radii[i], smooth: 0.0 })))
}

impl Kind {
    fn polygon(self) -> Polygon {
        let shape = match self {
            Self::Circle => circle(10),
            Self::Square => rectangle(1.0, 1.0, [0.3; 4]),
            Self::Slanted => around(&[(0.926, 0.970, 0.189, 0.811), (-0.021, 0.967, 0.187, 0.057)], 2, false),
            Self::Arch => {
                let radii = [1.0, 1.0, 0.2, 0.2];
                let p: Vec<_> = spokes(4, |_| 1.0).zip(radii).map(|(p, radius)| (p, Round { radius, smooth: 0.0 })).collect();
                Polygon::new(&p).rotated(-135.0)
            }
            Self::Fan => around(&[(1.004, 1.0, 0.148, 0.417), (0.0, 1.0, 0.151, 0.0), (0.0, -0.003, 0.148, 0.0), (0.978, 0.020, 0.803, 0.0)], 1, false),
            Self::Arrow => around(&[(0.5, 0.892, 0.313, 0.0), (-0.216, 1.050, 0.207, 0.0), (0.499, -0.160, 0.215, 1.0), (1.225, 1.060, 0.211, 0.0)], 1, false),
            Self::SemiCircle => rectangle(1.6, 1.0, [0.2, 0.2, 1.0, 1.0]),
            Self::Oval => circle(8).map(|p| pt(p.x, p.y * 0.64)).rotated(-45.0),
            Self::Pill => around(&[(0.961, 0.039, 0.426, 0.0), (1.001, 0.428, 0.0, 0.0), (1.0, 0.609, 1.0, 0.0)], 2, true),
            Self::Triangle => regular(3, 1.0, Round { radius: 0.2, smooth: 0.0 }).rotated(-90.0),
            Self::Diamond => around(&[(0.5, 1.096, 0.151, 0.524), (0.040, 0.5, 0.159, 0.0)], 2, false),
            Self::ClamShell => around(&[(0.171, 0.841, 0.159, 0.0), (-0.020, 0.5, 0.140, 0.0), (0.170, 0.159, 0.159, 0.0)], 2, false),
            Self::Pentagon => around(&[(0.5, -0.009, 0.172, 0.0), (1.030, 0.365, 0.164, 0.0), (0.828, 0.970, 0.169, 0.0)], 1, true),
            Self::Gem => around(&[(0.499, 1.023, 0.241, 0.778), (-0.005, 0.792, 0.208, 0.0), (0.073, 0.258, 0.228, 0.0), (0.433, 0.0, 0.491, 0.0)], 1, true),
            Self::Sunny => star(8, 0.8, 0.15),
            Self::VerySunny => around(&[(0.5, 1.080, 0.085, 0.0), (0.358, 0.843, 0.085, 0.0)], 8, false),
            Self::Cookie4Sided => around(&[(1.237, 1.236, 0.258, 0.0), (0.5, 0.918, 0.233, 0.0)], 4, false),
            Self::Cookie6Sided => around(&[(0.723, 0.884, 0.394, 0.0), (0.5, 1.099, 0.398, 0.0)], 6, false),
            Self::Cookie7Sided => star(7, 0.75, 0.5).rotated(-90.0),
            Self::Cookie9Sided => star(9, 0.8, 0.5).rotated(-90.0),
            Self::Cookie12Sided => star(12, 0.8, 0.5).rotated(-90.0),
            Self::Ghostish => around(&[(0.5, 0.0, 1.0, 0.0), (1.0, 0.0, 1.0, 0.0), (1.0, 1.140, 0.254, 0.106), (0.575, 0.906, 0.253, 0.0)], 1, true),
            Self::Clover4Leaf => around(&[(0.5, 0.074, 0.0, 0.0), (0.725, -0.099, 0.476, 0.0)], 4, true),
            Self::Clover8Leaf => around(&[(0.5, 0.036, 0.0, 0.0), (0.758, -0.101, 0.209, 0.0)], 8, false),
            Self::Burst => around(&[(0.5, -0.006, 0.006, 0.0), (0.592, 0.158, 0.006, 0.0)], 12, false),
            Self::SoftBurst => around(&[(0.193, 0.277, 0.053, 0.0), (0.176, 0.055, 0.053, 0.0)], 10, false),
            Self::Boom => around(&[(0.457, 0.296, 0.007, 0.0), (0.5, -0.051, 0.007, 0.0)], 15, false),
            Self::SoftBoom => around(&[(0.733, 0.454, 0.0, 0.0), (0.839, 0.437, 0.532, 0.0), (0.949, 0.449, 0.439, 1.0), (0.998, 0.478, 0.174, 0.0)], 16, true),
            Self::Flower => around(&[(0.370, 0.187, 0.0, 0.0), (0.416, 0.049, 0.381, 0.0), (0.479, 0.001, 0.095, 0.0)], 8, true),
            Self::Puffy => {
                let half = [
                    (0.5, 0.053, 0.0, 0.0),
                    (0.545, -0.040, 0.405, 0.0),
                    (0.670, -0.035, 0.426, 0.0),
                    (0.717, 0.066, 0.574, 0.0),
                    (0.722, 0.128, 0.0, 0.0),
                    (0.777, 0.002, 0.360, 0.0),
                    (0.914, 0.149, 0.660, 0.0),
                    (0.926, 0.289, 0.660, 0.0),
                    (0.881, 0.346, 0.0, 0.0),
                    (0.940, 0.344, 0.126, 0.0),
                    (1.003, 0.437, 0.255, 0.0),
                ];
                around(&half, 2, true).map(|p| pt(p.x, p.y * 0.742))
            }
            Self::PuffyDiamond => around(&[(0.870, 0.130, 0.146, 0.0), (0.818, 0.357, 0.0, 0.0), (1.0, 0.332, 0.853, 0.0)], 4, true),
            Self::PixelCircle => around(
                &[(0.5, 0.0), (0.704, 0.0), (0.704, 0.065), (0.843, 0.065), (0.843, 0.148), (0.926, 0.148), (0.926, 0.296), (1.0, 0.296)]
                    .map(|(x, y)| (x, y, 0.0, 0.0)),
                2,
                true,
            ),
            Self::PixelTriangle => around(
                &[
                    (0.110, 0.5),
                    (0.113, 0.0),
                    (0.287, 0.0),
                    (0.287, 0.087),
                    (0.421, 0.087),
                    (0.421, 0.170),
                    (0.560, 0.170),
                    (0.560, 0.265),
                    (0.674, 0.265),
                    (0.675, 0.344),
                    (0.789, 0.344),
                    (0.789, 0.439),
                    (0.888, 0.439),
                ]
                .map(|(x, y)| (x, y, 0.0, 0.0)),
                1,
                true,
            ),
            Self::Bun => around(&[(0.796, 0.5, 0.0, 0.0), (0.853, 0.518, 1.0, 0.0), (0.992, 0.631, 1.0, 0.0), (0.968, 1.0, 1.0, 0.0)], 2, true),
            Self::Heart => around(&[(0.5, 0.268, 0.016, 0.0), (0.792, -0.066, 0.958, 0.0), (1.064, 0.276, 1.0, 0.0), (0.501, 0.946, 0.129, 0.0)], 1, true),
        };
        shape.normalized()
    }
}

// ── Morphing ────────────────────────────────────────────────────────────

fn wrap(v: f32) -> f32 {
    v.rem_euclid(1.0)
}
/// Around the outline, 0.95 and 0.05 are 0.1 apart
fn apart(a: f32, b: f32) -> f32 {
    let d = (a - b).abs();
    d.min(1.0 - d)
}
fn between(v: f32, from: f32, to: f32) -> bool {
    if to >= from { v >= from && v <= to } else { v >= from || v <= to }
}

#[derive(Clone, Copy)]
struct Piece {
    cubic: Cubic,
    start: f32,
    end: f32,
    length: f32,
}
impl Piece {
    fn cut(&self, at: f32) -> (Piece, Piece) {
        let at = at.clamp(self.start, self.end);
        let along = (at - self.start) / (self.end - self.start);
        let (a, b) = self.cubic.split(self.cubic.walk(along * self.length).0);
        (Piece { cubic: a, start: self.start, end: at, length: a.length() }, Piece { cubic: b, start: at, end: self.end, length: b.length() })
    }
}

/// An outline where every piece knows how far around it is
#[derive(Clone)]
struct Measured {
    pieces: Vec<Piece>,
}
impl Measured {
    fn new(cubics: &[Cubic], progress: &[f32]) -> Self {
        let mut pieces: Vec<Piece> = vec![];
        let mut start = 0.0;
        for (i, &cubic) in cubics.iter().enumerate() {
            if progress[i + 1] - progress[i] > NEAR {
                pieces.push(Piece { cubic, start, end: progress[i + 1], length: cubic.length() });
                start = progress[i + 1];
            }
        }
        if let Some(last) = pieces.last_mut() {
            last.end = 1.0;
        }
        Self { pieces }
    }
    /// With the corners and where on the outline they are
    fn of(shape: &Polygon) -> (Self, Vec<(f32, &Feature)>) {
        let mut cubics = vec![];
        let mut corners = vec![];
        for f in &shape.features {
            for (i, &c) in f.cubics.iter().enumerate() {
                if f.corner.is_some() && i == f.cubics.len() / 2 {
                    corners.push((cubics.len(), f));
                }
                cubics.push(c);
            }
        }
        let mut progress = vec![0.0];
        for c in &cubics {
            progress.push(progress[progress.len() - 1] + c.length());
        }
        let total = progress[progress.len() - 1];
        progress.iter_mut().for_each(|p| *p /= total);
        let at = corners.into_iter().map(|(i, f)| (wrap((progress[i] + progress[i + 1]) / 2.0), f)).collect();
        (Self::new(&cubics, &progress), at)
    }
    /// The same outline, starting at `at`
    fn starting(&self, at: f32) -> Self {
        if at < NEAR {
            return self.clone();
        }
        let n = self.pieces.len();
        let t = self.pieces.iter().position(|p| at >= p.start && at <= p.end).unwrap_or(0);
        let (before, after) = self.pieces[t].cut(at);
        let mut cubics = vec![after.cubic];
        cubics.extend((1..n).map(|i| self.pieces[(i + t) % n].cubic));
        cubics.push(before.cubic);
        let mut progress = vec![0.0];
        progress.extend((0..n).map(|i| wrap(self.pieces[(t + i) % n].end - at)));
        progress.push(1.0);
        Self::new(&cubics, &progress)
    }
}

/// Where a point of one outline is on the other, so that corners meet corners
struct Mapping(Vec<(f32, f32)>);
impl Mapping {
    fn new(a: &[(f32, &Feature)], b: &[(f32, &Feature)]) -> Self {
        let mut pairs: Vec<(f32, usize, usize)> = vec![];
        for (i, (_, fa)) in a.iter().enumerate() {
            for (j, (_, fb)) in b.iter().enumerate() {
                if fa.corner == fb.corner {
                    let d = fa.middle() - fb.middle();
                    pairs.push((d.dot(d), i, j));
                }
            }
        }
        pairs.sort_by(|x, y| x.0.total_cmp(&y.0));
        match pairs[..] {
            [] => return Self(vec![(0.0, 0.0), (0.5, 0.5)]),
            [(_, i, j)] => return Self(vec![(a[i].0, b[j].0), (wrap(a[i].0 + 0.5), wrap(b[j].0 + 0.5))]),
            _ => {}
        }
        // Nearest corners first, as long as the order around the outline stays the same on both
        let (mut map, mut used_a, mut used_b) = (Vec::<(f32, f32)>::new(), vec![false; a.len()], vec![false; b.len()]);
        for (_, i, j) in pairs {
            if used_a[i] || used_b[j] {
                continue;
            }
            let (x, y) = (a[i].0, b[j].0);
            let (slot, n) = (map.partition_point(|m| m.0 < x), map.len());
            if n >= 1 {
                let (before, after) = (map[(slot + n - 1) % n], map[slot % n]);
                let too_near = [apart(x, before.0), apart(x, after.0), apart(y, before.1), apart(y, after.1)].iter().any(|d| *d < NEAR);
                if too_near || n > 1 && !between(y, before.1, after.1) {
                    continue;
                }
            }
            map.insert(slot, (x, y));
            (used_a[i], used_b[j]) = (true, true);
        }
        Self(map)
    }
    fn there(&self, x: f32) -> f32 {
        Self::follow(&self.0, x, |m| (m.0, m.1))
    }
    fn back(&self, y: f32) -> f32 {
        Self::follow(&self.0, y, |m| (m.1, m.0))
    }
    fn follow(map: &[(f32, f32)], v: f32, side: impl Fn((f32, f32)) -> (f32, f32)) -> f32 {
        let n = map.len();
        let at = |i: usize| side(map[i % n]);
        let i = (0..n).find(|&i| between(v, at(i).0, at(i + 1).0)).unwrap_or(0);
        let ((x0, y0), (x1, y1)) = (at(i), at(i + 1));
        let size = wrap(x1 - x0);
        let along = if size < 0.001 { 0.5 } else { wrap(v - x0) / size };
        wrap(y0 + wrap(y1 - y0) * along)
    }
}

/// Two outlines cut into the same number of pieces, so one can flow into the other
pub struct Morph(Vec<(Cubic, Cubic)>);

impl Morph {
    fn new(a: &Polygon, b: &Polygon) -> Self {
        let ((ma, ca), (mb, cb)) = (Measured::of(a), Measured::of(b));
        let map = Mapping::new(&ca, &cb);
        let shift = map.there(0.0);
        let mb = mb.starting(shift);
        let (mut ia, mut ib) = (ma.pieces.iter().copied().peekable(), mb.pieces.iter().copied().peekable());
        let (mut pa, mut pb) = (ia.next(), ib.next());
        let mut out = vec![];
        while let (Some(x), Some(y)) = (pa, pb) {
            let end_a = if ia.peek().is_none() { 1.0 } else { x.end };
            let end_b = if ib.peek().is_none() { 1.0 } else { map.back(wrap(y.end + shift)) };
            let end = end_a.min(end_b);
            let (mut sa, mut sb) = (x, y);
            if end_a > end + ANGLE_NEAR {
                let (first, rest) = x.cut(end);
                (sa, pa) = (first, Some(rest));
            } else {
                pa = ia.next();
            }
            if end_b > end + ANGLE_NEAR {
                let (first, rest) = y.cut(wrap(map.there(end) - shift));
                (sb, pb) = (first, Some(rest));
            } else {
                pb = ib.next();
            }
            out.push((sa.cubic, sb.cubic));
        }
        Self(out)
    }

    /// The outline at `t` (0 = the first shape, 1 = the second; past 1 overshoots), in the unit square
    pub fn at(&self, t: f32) -> Vec<Cubic> {
        let mut out: Vec<Cubic> = self.0.iter().map(|(a, b)| Cubic(std::array::from_fn(|i| a.0[i].lerp(b.0[i], t)))).collect();
        if let (Some(first), Some(last)) = (out.first().map(|c| c.0[0]), out.last_mut()) {
            last.0[3] = first;
        }
        out
    }
}

/// Shapes and morphs, each made once, when first wanted
#[derive(Default)]
pub struct Shapes {
    polygons: HashMap<Kind, Rc<Polygon>>,
    morphs: HashMap<(Kind, Kind), Rc<Morph>>,
}
impl Shapes {
    fn polygon(&mut self, k: Kind) -> Rc<Polygon> {
        self.polygons.entry(k).or_insert_with(|| Rc::new(k.polygon())).clone()
    }
    pub fn morph(&mut self, from: Kind, to: Kind) -> Rc<Morph> {
        if let Some(m) = self.morphs.get(&(from, to)) {
            return m.clone();
        }
        let (a, b) = (self.polygon(from), self.polygon(to));
        self.morphs.entry((from, to)).or_insert_with(|| Rc::new(Morph::new(&a, &b))).clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn area(c: &[Cubic]) -> f32 {
        let p: Vec<Pt> = c.iter().flat_map(|c| (0..16).map(|i| c.at(i as f32 / 16.0))).collect();
        (0..p.len()).map(|i| (p[i], p[(i + 1) % p.len()])).map(|(a, b)| a.x * b.y - b.x * a.y).sum::<f32>().abs() / 2.0
    }

    #[test]
    fn every_shape_fits_the_unit_square() {
        for &k in Kind::ALL {
            let outline = k.polygon().outline();
            let on: Vec<Pt> = outline.iter().flat_map(|c| (0..16).map(|i| c.at(i as f32 / 16.0))).collect();
            let (lo, hi) = on.iter().fold((f32::MAX, f32::MIN), |(lo, hi), p| (lo.min(p.x).min(p.y), hi.max(p.x).max(p.y)));
            assert!((-2e-3..0.1).contains(&lo) && (0.9..1.002).contains(&hi), "{k:?}: {lo}..{hi}");
            assert!(area(&outline) > 0.3, "{k:?} is nearly empty");
        }
        let circle = area(&Kind::Circle.polygon().outline());
        assert!(circle > 0.74 && circle <= PI / 4.0, "{circle}");
    }

    #[test]
    fn a_morph_begins_and_ends_as_its_shapes() {
        let mut s = Shapes::default();
        for &a in Kind::ALL {
            for &b in Kind::ALL {
                let m = s.morph(a, b);
                for (t, k) in [(0.0, a), (1.0, b)] {
                    let (got, want) = (area(&m.at(t)), area(&k.polygon().outline()));
                    assert!((got - want).abs() < 0.01, "{a:?} to {b:?} at {t}: {got} instead of {want}");
                }
                let half = m.at(0.5);
                for i in 0..half.len() {
                    let gap = (half[i].0[3] - half[(i + 1) % half.len()].0[0]).len();
                    assert!(gap < 0.02, "{a:?} to {b:?} is torn: {gap}");
                }
            }
        }
    }
}
