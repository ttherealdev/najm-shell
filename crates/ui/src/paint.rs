//! What a frame looks like, as data. A [`Scene`] is a list of things to draw, in order; comparing it with the last
//! one tells which part of the screen has to be drawn again.

use crate::effect::Drawn;
use crate::liquid::Liquid;
use crate::shapes::Cubic;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}
impl Rect {
    pub const fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }
    pub fn right(&self) -> f32 {
        self.x + self.w
    }
    pub fn bottom(&self) -> f32 {
        self.y + self.h
    }
    pub fn centre(&self) -> (f32, f32) {
        (self.x + self.w / 2.0, self.y + self.h / 2.0)
    }
    pub fn contains(&self, x: f32, y: f32) -> bool {
        x >= self.x && x < self.right() && y >= self.y && y < self.bottom()
    }
    pub fn grow(&self, by: f32) -> Self {
        Self::new(self.x - by, self.y - by, self.w + by * 2.0, self.h + by * 2.0)
    }
    pub fn is_empty(&self) -> bool {
        self.w <= 0.0 || self.h <= 0.0
    }
    pub fn meet(&self, o: &Self) -> Self {
        let (x, y) = (self.x.max(o.x), self.y.max(o.y));
        Self::new(x, y, (self.right().min(o.right()) - x).max(0.0), (self.bottom().min(o.bottom()) - y).max(0.0))
    }
    pub fn join(&self, o: &Self) -> Self {
        if self.is_empty() {
            return *o;
        }
        if o.is_empty() {
            return *self;
        }
        let (x, y) = (self.x.min(o.x), self.y.min(o.y));
        Self::new(x, y, self.right().max(o.right()) - x, self.bottom().max(o.bottom()) - y)
    }
}

/// Red, green, blue, alpha, 0…1, not premultiplied
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Color(pub [f32; 4]);
impl Color {
    pub const CLEAR: Self = Self([0.0; 4]);
    pub const BLACK: Self = Self([0.0, 0.0, 0.0, 1.0]);
    pub const WHITE: Self = Self([1.0; 4]);
    /// `#rrggbb` or `#rrggbbaa`
    pub fn hex(s: &str) -> Option<Self> {
        let s = s.strip_prefix('#')?;
        let byte = |i: usize| u8::from_str_radix(s.get(i..i + 2)?, 16).ok().map(|v| v as f32 / 255.0);
        let a = if s.len() == 8 { byte(6)? } else { 1.0 };
        Some(Self([byte(0)?, byte(2)?, byte(4)?, a]))
    }
    pub fn alpha(self, a: f32) -> Self {
        Self([self.0[0], self.0[1], self.0[2], a])
    }
    pub fn fade(self, k: f32) -> Self {
        self.alpha(self.0[3] * k)
    }
    pub fn mix(self, o: Self, k: f32) -> Self {
        Self(std::array::from_fn(|i| self.0[i] + (o.0[i] - self.0[i]) * k))
    }
}

/// `x' = a·x + c·y + e`, `y' = b·x + d·y + f`
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Affine(pub [f32; 6]);
impl Default for Affine {
    fn default() -> Self {
        Self([1.0, 0.0, 0.0, 1.0, 0.0, 0.0])
    }
}
impl Affine {
    pub fn shift(x: f32, y: f32) -> Self {
        Self([1.0, 0.0, 0.0, 1.0, x, y])
    }
    /// A 2×2 matrix `[xx, xy, yx, yy]` around a point
    pub fn around(cx: f32, cy: f32, m: [f32; 4]) -> Self {
        let [xx, xy, yx, yy] = m;
        Self([xx, yx, xy, yy, cx - xx * cx - xy * cy, cy - yx * cx - yy * cy])
    }
    pub fn turn(cx: f32, cy: f32, degrees: f32, sx: f32, sy: f32) -> Self {
        let (s, c) = degrees.to_radians().sin_cos();
        Self::around(cx, cy, [c * sx, -s * sy, s * sx, c * sy])
    }
    /// First `inner`, then this
    pub fn then(&self, inner: &Self) -> Self {
        let ([a, b, c, d, e, f], i) = (self.0, inner.0);
        Self([
            a * i[0] + c * i[1],
            b * i[0] + d * i[1],
            a * i[2] + c * i[3],
            b * i[2] + d * i[3],
            a * i[4] + c * i[5] + e,
            b * i[4] + d * i[5] + f,
        ])
    }
    pub fn at(&self, x: f32, y: f32) -> (f32, f32) {
        let [a, b, c, d, e, f] = self.0;
        (a * x + c * y + e, b * x + d * y + f)
    }
    pub fn back(&self, x: f32, y: f32) -> (f32, f32) {
        let [a, b, c, d, e, f] = self.0;
        let det = a * d - b * c;
        let (x, y) = (x - e, y - f);
        if det.abs() < 1e-9 { (f32::NAN, f32::NAN) } else { ((d * x - c * y) / det, (a * y - b * x) / det) }
    }
    /// The box around a transformed box
    pub fn cover(&self, r: &Rect) -> Rect {
        let p = [self.at(r.x, r.y), self.at(r.right(), r.y), self.at(r.x, r.bottom()), self.at(r.right(), r.bottom())];
        let (mut lo, mut hi) = (p[0], p[0]);
        for (x, y) in p {
            (lo, hi) = ((lo.0.min(x), lo.1.min(y)), (hi.0.max(x), hi.1.max(y)));
        }
        Rect::new(lo.0, lo.1, hi.0 - lo.0, hi.1 - lo.1)
    }
    fn zoom(&self) -> f32 {
        let [a, b, c, d, ..] = self.0;
        (a * d - b * c).abs().sqrt()
    }
}

/// Nothing is drawn outside: a box on the screen with round corners
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Clip {
    pub rect: Rect,
    pub radius: f32,
}
impl Clip {
    pub const NONE: Self = Self { rect: Rect::new(-1e5, -1e5, 2e5, 2e5), radius: 0.0 };
}

#[repr(i32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fill {
    Solid = 0,
    /// A solid with an edge this soft: a shadow
    Soft = 1,
    /// One letter or icon from the mask atlas, in `color`
    Glyph = 2,
    /// One emoji from the colour atlas
    Emoji = 3,
    Image = 4,
    /// `color` at the left to `edge` at the right
    Gradient = 5,
}

/// One box the uber shader draws. Laid out for the GPU: this is an instance.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Quad {
    pub rect: [f32; 4],
    pub matrix: [f32; 4],
    pub shift: [f32; 2],
    /// Edge width, softness
    pub params: [f32; 2],
    /// Top left, top right, bottom right, bottom left
    pub radii: [f32; 4],
    pub color: [f32; 4],
    pub edge: [f32; 4],
    pub uv: [f32; 4],
    pub clip: [f32; 4],
    pub clip_radius: f32,
    pub fill: f32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vertex {
    pub at: [f32; 2],
    /// Premultiplied
    pub color: [f32; 4],
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Corner {
    pub at: [f32; 2],
    pub uv: [f32; 2],
    /// How much of it is there: 0 at the soft edge
    pub there: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Texture(pub u32);

#[derive(Clone, Debug, PartialEq)]
pub enum Item {
    Quad(Quad),
    Picture(Texture, Quad),
    Mesh(Vec<Vertex>, Clip),
    /// A picture cut out along a line; its vertices say where in it they are
    Cut(Texture, u64, Vec<Corner>, Clip),
    /// A shader's picture, filling this box
    Effect(Rect, Box<Drawn>),
    Liquid(Box<Liquid>),
}

#[derive(Default)]
pub struct Scene {
    pub items: Vec<(Rect, Item)>,
}

impl Scene {
    pub fn clear(&mut self) {
        self.items.clear();
    }
    /// The part of the screen that differs from `old`
    pub fn changed_since(&self, old: &Self) -> Rect {
        let mut out = Rect::default();
        // most frames change a few things in the middle: skip the same start and the same end
        let head = self.items.iter().zip(&old.items).take_while(|(a, b)| a == b).count();
        let (a, b) = (&self.items[head..], &old.items[head..]);
        let tail = a.iter().rev().zip(b.iter().rev()).take_while(|(a, b)| a == b).count();
        let (a, b) = (&a[..a.len() - tail], &b[..b.len() - tail]);
        if a.len() == b.len() {
            for (x, y) in a.iter().zip(b).filter(|(x, y)| x != y) {
                out = out.join(&x.0).join(&y.0);
            }
        } else {
            for (r, _) in a.iter().chain(b) {
                out = out.join(r);
            }
        }
        out
    }
}

/// Draws into a [`Scene`]. Where, how see-through and inside what are set around a piece of drawing with [`Painter::within`].
pub struct Painter<'a> {
    pub scene: &'a mut Scene,
    pub at: Affine,
    pub opacity: f32,
    pub clip: Clip,
}

/// Corner radii: top left, top right, bottom right, bottom left
pub type Radii = [f32; 4];

impl<'a> Painter<'a> {
    pub fn new(scene: &'a mut Scene) -> Self {
        Self { scene, at: Affine::default(), opacity: 1.0, clip: Clip::NONE }
    }

    pub fn within(&mut self, at: Affine, opacity: f32, clip: Option<(Rect, f32)>, draw: impl FnOnce(&mut Self)) {
        let before = (self.at, self.opacity, self.clip);
        self.at = self.at.then(&at);
        self.opacity *= opacity.clamp(0.0, 1.0);
        if let Some((r, radius)) = clip {
            let rect = self.at.cover(&r);
            let inner = rect.meet(&self.clip.rect);
            // round corners only make sense where this clip decides; a cut-off corner is square
            let radius = if inner == rect { radius * self.at.zoom() } else if radius == 0.0 { self.clip.radius.min(1.0) } else { radius * self.at.zoom() };
            self.clip = if inner == rect { Clip { rect, radius } } else { Clip { rect: inner, radius } };
        }
        if self.opacity > 0.002 && !self.clip.rect.is_empty() {
            draw(self);
        }
        (self.at, self.opacity, self.clip) = before;
    }

    fn quad(&self, r: Rect, fill: Fill, color: Color) -> Quad {
        let m = self.at.0;
        Quad {
            rect: [r.x, r.y, r.w, r.h],
            matrix: [m[0], m[1], m[2], m[3]],
            shift: [m[4], m[5]],
            params: [0.0; 2],
            radii: [0.0; 4],
            color: color.fade(self.opacity).0,
            edge: [0.0; 4],
            uv: [0.0; 4],
            clip: [self.clip.rect.x, self.clip.rect.y, self.clip.rect.right(), self.clip.rect.bottom()],
            clip_radius: self.clip.radius,
            fill: fill as i32 as f32,
        }
    }
    fn add(&mut self, r: Rect, item: Item) {
        let seen = self.at.cover(&r).grow(1.0).meet(&self.clip.rect);
        if !seen.is_empty() {
            self.scene.items.push((seen, item));
        }
    }

    pub fn boxed(&mut self, r: Rect, radii: Radii, color: Color, edge: Option<(f32, Color)>) {
        let edge = edge.filter(|(w, c)| *w > 0.0 && c.0[3] > 0.0);
        if r.is_empty() || color.0[3] <= 0.0 && edge.is_none() {
            return;
        }
        let max = r.w.min(r.h) / 2.0;
        let mut q = self.quad(r, Fill::Solid, color);
        q.radii = radii.map(|v| v.clamp(0.0, max));
        if let Some((w, c)) = edge {
            q.params[0] = w;
            q.edge = c.fade(self.opacity).0;
        }
        self.add(r, Item::Quad(q));
    }
    pub fn gradient(&mut self, r: Rect, radii: Radii, left: Color, right: Color) {
        let mut q = self.quad(r, Fill::Gradient, left);
        q.radii = radii;
        q.edge = right.fade(self.opacity).0;
        self.add(r, Item::Quad(q));
    }
    /// The same from top to bottom
    pub fn gradient_down(&mut self, r: Rect, radius: f32, top: Color, bottom: Color) {
        let (cx, cy) = r.centre();
        let lying = Rect::new(cx - r.h / 2.0, cy - r.w / 2.0, r.h, r.w);
        self.within(Affine::turn(cx, cy, 90.0, 1.0, 1.0), 1.0, None, |p| p.gradient(lying, [radius; 4], top, bottom));
    }
    pub fn shadow(&mut self, r: Rect, radii: Radii, blur: f32, color: Color) {
        let mut q = self.quad(r, Fill::Soft, color);
        q.radii = radii;
        q.params[1] = blur;
        self.add(r.grow(blur * 1.5), Item::Quad(q));
    }
    /// A piece of the letter atlas. `uv` is where, 0…1.
    pub fn glyph(&mut self, r: Rect, uv: [f32; 4], color: Option<Color>) {
        let fill = if color.is_some() { Fill::Glyph } else { Fill::Emoji };
        let mut q = self.quad(r, fill, color.unwrap_or(Color::WHITE));
        q.uv = uv;
        self.add(r, Item::Quad(q));
    }
    /// `frame` tells one picture of a video from the next: they are all in the same texture
    pub fn picture(&mut self, (tex, frame): (Texture, u64), r: Rect, uv: [f32; 4], radii: Radii) {
        let max = r.w.min(r.h) / 2.0;
        let mut q = self.quad(r, Fill::Image, Color::WHITE);
        // pictures have no edge, so its place is free
        q.edge[0] = frame as f32;
        (q.uv, q.radii) = (uv, radii.map(|v| v.clamp(0.0, max)));
        self.add(r, Item::Picture(tex, q));
    }
    pub fn effect(&mut self, r: Rect, d: Drawn) {
        self.add(r, Item::Effect(self.at.cover(&r), Box::new(d)));
    }
    /// A picture that covers `r`, but only inside a closed line of points whose middle sees all of it
    pub fn cut(&mut self, (tex, frame): (Texture, u64), r: Rect, line: &[(f32, f32)]) {
        let n = line.len();
        if n < 3 {
            return;
        }
        let pts: Vec<(f32, f32)> = line.iter().map(|p| self.at.at(p.0, p.1)).collect();
        let turn = (0..n).map(|i| cross(pts[i], pts[(i + 1) % n])).sum::<f32>().signum();
        let there = self.opacity;
        let corner = |(x, y): (f32, f32), there: f32| {
            let (lx, ly) = self.at.back(x, y);
            Corner { at: [x, y], uv: [(lx - r.x) / r.w, (ly - r.y) / r.h], there }
        };
        let edge = |i: usize, off: f32| {
            let i = i % n;
            let (nx, ny) = corner_normal(pts[(i + n - 1) % n], pts[i], pts[(i + 1) % n], turn);
            (pts[i].0 + nx * off, pts[i].1 + ny * off)
        };
        // from the middle of the line, which may be anywhere in the picture
        let sum = pts.iter().fold((0.0, 0.0), |s, p| (s.0 + p.0, s.1 + p.1));
        let c = corner((sum.0 / n as f32, sum.1 / n as f32), there);
        let mut v = Vec::with_capacity(n * 9);
        for i in 0..n {
            let (a, b) = (corner(edge(i, -0.5), there), corner(edge(i + 1, -0.5), there));
            let (x, y) = (corner(edge(i, 0.5), 0.0), corner(edge(i + 1, 0.5), 0.0));
            v.extend([c, a, b, a, x, y, a, y, b]);
        }
        let (mut lo, mut hi) = (pts[0], pts[0]);
        for p in &pts {
            (lo, hi) = ((lo.0.min(p.0), lo.1.min(p.1)), (hi.0.max(p.0), hi.1.max(p.1)));
        }
        let seen = Rect::new(lo.0, lo.1, hi.0 - lo.0, hi.1 - lo.1).grow(1.0).meet(&self.clip.rect);
        if !seen.is_empty() {
            self.scene.items.push((seen, Item::Cut(tex, frame, v, self.clip)));
        }
    }
    /// The inside of the same kind of line in one colour
    pub fn filled(&mut self, line: &[(f32, f32)], color: Color) {
        let pts: Vec<(f32, f32)> = line.iter().map(|p| self.at.at(p.0, p.1)).collect();
        let (x, y) = pts.iter().fold((0.0, 0.0), |a, p| (a.0 + p.0, a.1 + p.1));
        let n = pts.len().max(1) as f32;
        self.fill_points(&pts, (x / n, y / n), color);
    }
    pub fn liquid(&mut self, area: Rect, liquid: Liquid) {
        self.scene.items.push((area, Item::Liquid(Box::new(liquid))));
    }

    /// A closed outline in the unit square, stretched over `r`. Its middle has to see all of its edge, as Material's
    /// shapes do.
    pub fn outline(&mut self, r: Rect, cubics: &[Cubic], color: Color) {
        let pts: Vec<(f32, f32)> = self.flatten(cubics, |x, y| (r.x + x * r.w, r.y + y * r.h));
        self.fill_points(&pts, self.at.at(r.x + r.w / 2.0, r.y + r.h / 2.0), color);
    }
    /// A closed line of points on the screen, all of it seen from `c`
    fn fill_points(&mut self, pts: &[(f32, f32)], c: (f32, f32), color: Color) {
        let n = pts.len();
        if n < 3 {
            return;
        }
        let ink = premultiplied(color.fade(self.opacity));
        // Half a pixel in is solid, half a pixel out is gone: that is the smooth edge
        let turn = (0..n).map(|i| cross(pts[i], pts[(i + 1) % n])).sum::<f32>().signum();
        let edge: Vec<_> = (0..n).map(|i| (pts[i], corner_normal(pts[(i + n - 1) % n], pts[i], pts[(i + 1) % n], turn))).collect();
        let solid = |i: usize| Vertex { at: [edge[i % n].0.0 - edge[i % n].1.0 * 0.5, edge[i % n].0.1 - edge[i % n].1.1 * 0.5], color: ink };
        let gone = |i: usize| Vertex { at: [edge[i % n].0.0 + edge[i % n].1.0 * 0.5, edge[i % n].0.1 + edge[i % n].1.1 * 0.5], color: [0.0; 4] };
        let mut v = Vec::with_capacity(n * 9);
        for i in 0..n {
            v.extend([Vertex { at: [c.0, c.1], color: ink }, solid(i), solid(i + 1)]);
            v.extend([solid(i), gone(i), gone(i + 1), solid(i), gone(i + 1), solid(i + 1)]);
        }
        self.mesh(v);
    }

    /// A line through points, `width` thick, with round ends and joints
    pub fn stroke(&mut self, points: &[(f32, f32)], width: f32, color: Color) {
        let pts: Vec<_> = points.iter().map(|p| self.at.at(p.0, p.1)).collect();
        let (n, half) = (pts.len(), width * self.at.zoom() / 2.0);
        if n < 2 {
            return;
        }
        let ink = premultiplied(color.fade(self.opacity));
        // Which way is beside each piece of it
        let beside: Vec<(f32, f32)> = pts
            .windows(2)
            .map(|w| {
                let (dx, dy) = (w[1].0 - w[0].0, w[1].1 - w[0].1);
                let l = dx.hypot(dy).max(1e-6);
                (-dy / l, dx / l)
            })
            .collect();
        // Where two pieces meet, both end on the line between them. Around a sharp corner that would be far away:
        // there each ends straight, and a dot fills the gap.
        let mut sharp = vec![];
        let mut ends = vec![[(0.0, 0.0); 2]; n - 1];
        (ends[0][0], ends[n - 2][1]) = (beside[0], beside[n - 2]);
        for i in 1..n - 1 {
            let (a, b) = (beside[i - 1], beside[i]);
            let (mx, my) = (a.0 + b.0, a.1 + b.1);
            // twice the square of the cosine of half the angle
            let k = 1.0 + a.0 * b.0 + a.1 * b.1;
            let met = k > 0.8;
            (ends[i - 1][1], ends[i][0]) = if met { ((mx / k, my / k), (mx / k, my / k)) } else { (a, b) };
            if !met {
                sharp.push(i);
            }
        }
        let rail = |i: usize, (nx, ny): (f32, f32), off: f32, c: [f32; 4]| Vertex { at: [pts[i].0 + nx * off, pts[i].1 + ny * off], color: c };
        let lanes = [(-half - 0.5, [0.0; 4]), (-half + 0.5, ink), (half - 0.5, ink), (half + 0.5, [0.0; 4])];
        let mut v = Vec::with_capacity(n * 18);
        for (i, [from, to]) in ends.into_iter().enumerate() {
            for w in lanes.windows(2) {
                let [a, b, c, d] = [rail(i, from, w[0].0, w[0].1), rail(i, from, w[1].0, w[1].1), rail(i + 1, to, w[0].0, w[0].1), rail(i + 1, to, w[1].0, w[1].1)];
                v.extend([a, b, c, b, d, c]);
            }
        }
        self.mesh(v);
        let radius = width / 2.0;
        for (x, y) in [0, n - 1].into_iter().chain(sharp).map(|i| points[i]) {
            self.boxed(Rect::new(x - radius, y - radius, width, width), [radius; 4], color, None);
        }
    }

    /// What is between a line and the height `floor`, in a colour that depends on the height
    pub fn under(&mut self, points: &[(f32, f32)], floor: f32, ink: impl Fn(f32) -> Color) {
        let vertex = |x: f32, y: f32| {
            let at = self.at.at(x, y);
            Vertex { at: [at.0, at.1], color: premultiplied(ink(y).fade(self.opacity)) }
        };
        let mut v = Vec::with_capacity(points.len() * 6);
        for w in points.windows(2) {
            let [a, b] = [w[0], w[1]];
            let corners = [vertex(a.0, a.1), vertex(b.0, b.1), vertex(a.0, floor), vertex(b.0, floor)];
            v.extend([corners[0], corners[1], corners[2], corners[1], corners[3], corners[2]]);
        }
        if !v.is_empty() {
            self.mesh(v);
        }
    }

    fn mesh(&mut self, v: Vec<Vertex>) {
        let (mut lo, mut hi) = ([f32::MAX; 2], [f32::MIN; 2]);
        for p in &v {
            lo = [lo[0].min(p.at[0]), lo[1].min(p.at[1])];
            hi = [hi[0].max(p.at[0]), hi[1].max(p.at[1])];
        }
        let seen = Rect::new(lo[0], lo[1], hi[0] - lo[0], hi[1] - lo[1]).grow(1.0).meet(&self.clip.rect);
        if !seen.is_empty() {
            self.scene.items.push((seen, Item::Mesh(v, self.clip)));
        }
    }

    /// Curves to points on the screen, as many as their size needs
    fn flatten(&self, cubics: &[Cubic], place: impl Fn(f32, f32) -> (f32, f32)) -> Vec<(f32, f32)> {
        let mut out: Vec<(f32, f32)> = Vec::with_capacity(cubics.len() * 6);
        let on = |p: crate::shapes::Pt| {
            let (x, y) = place(p.x, p.y);
            self.at.at(x, y)
        };
        for c in cubics {
            let (a, b) = (on(c.0[0]), on(c.0[3]));
            let reach = c.0[1..3].iter().map(|p| on(*p)).map(|p| (p.0 - a.0).hypot(p.1 - a.1)).fold((b.0 - a.0).hypot(b.1 - a.1), f32::max);
            let steps = ((reach * 1.5).sqrt().ceil() as usize).clamp(1, 24);
            for i in 0..steps {
                let p = on(c.at(i as f32 / steps as f32));
                if out.last().is_none_or(|q| (q.0 - p.0).hypot(q.1 - p.1) > 0.05) {
                    out.push(p);
                }
            }
        }
        out
    }
}

/// A box with round corners as a closed line of points, for [`Painter::cut`]
pub fn rounded(r: Rect, radius: f32) -> Vec<(f32, f32)> {
    let k = radius.clamp(0.0, r.w.min(r.h) / 2.0);
    let corners = [(r.x + k, r.y + k, 2.0), (r.right() - k, r.y + k, 3.0), (r.right() - k, r.bottom() - k, 0.0), (r.x + k, r.bottom() - k, 1.0)];
    let arc = |(x, y, quarter): (f32, f32, f32)| {
        (0..=8).map(move |i| {
            let (s, c) = ((quarter + i as f32 / 8.0) * std::f32::consts::FRAC_PI_2).sin_cos();
            (x + c * k, y + s * k)
        })
    };
    corners.into_iter().flat_map(arc).collect()
}

fn premultiplied(c: Color) -> [f32; 4] {
    let [r, g, b, a] = c.0;
    [r * a, g * a, b * a, a]
}
fn cross(a: (f32, f32), b: (f32, f32)) -> f32 {
    a.0 * b.1 - b.0 * a.1
}
/// Which way is out at a corner, long enough that both edges move out by one
fn corner_normal(a: (f32, f32), b: (f32, f32), c: (f32, f32), turn: f32) -> (f32, f32) {
    let out = |p: (f32, f32), q: (f32, f32)| {
        let (dx, dy) = (q.0 - p.0, q.1 - p.1);
        let l = dx.hypot(dy).max(1e-6);
        (dy / l * turn, -dx / l * turn)
    };
    let (n1, n2) = (out(a, b), out(b, c));
    let (x, y) = (n1.0 + n2.0, n1.1 + n2.1);
    let k = 2.0 / (x * x + y * y).max(0.5);
    (x * k, y * k)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transforms_nest_and_undo() {
        let t = Affine::shift(10.0, 5.0).then(&Affine::turn(20.0, 20.0, 90.0, 2.0, 1.0));
        let (x, y) = t.at(30.0, 20.0);
        assert!((x - 30.0).abs() < 1e-4 && (y - 45.0).abs() < 1e-4, "{x} {y}");
        let (x, y) = t.back(x, y);
        assert!((x - 30.0).abs() < 1e-3 && (y - 20.0).abs() < 1e-3, "{x} {y}");
    }

    #[test]
    fn only_what_changed_is_drawn_again() {
        let frame = |hot: bool| {
            let mut s = Scene::default();
            let mut p = Painter::new(&mut s);
            for i in 0..5 {
                let c = if hot && i == 2 { Color::WHITE } else { Color::BLACK };
                p.boxed(Rect::new(i as f32 * 100.0, 0.0, 50.0, 50.0), [8.0; 4], c, None);
            }
            s
        };
        assert!(frame(true).changed_since(&frame(true)).is_empty());
        assert_eq!(frame(true).changed_since(&frame(false)), Rect::new(199.0, -1.0, 52.0, 52.0));
    }

    #[test]
    fn clips_nest() {
        let mut s = Scene::default();
        let mut p = Painter::new(&mut s);
        p.within(Affine::shift(100.0, 0.0), 1.0, Some((Rect::new(0.0, 0.0, 50.0, 50.0), 10.0)), |p| {
            p.within(Affine::default(), 1.0, Some((Rect::new(25.0, 0.0, 50.0, 50.0), 0.0)), |p| {
                assert_eq!(p.clip.rect, Rect::new(125.0, 0.0, 25.0, 50.0));
                p.boxed(Rect::new(60.0, 0.0, 10.0, 10.0), [0.0; 4], Color::WHITE, None);
            });
        });
        assert!(s.items.is_empty(), "outside the clip is not even listed");
    }
}
