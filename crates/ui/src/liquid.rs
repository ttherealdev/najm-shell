//! The one surface the frame, the bar and everything that melts out of them is made of: `shaders/surface.frag`,
//! the same file the Quickshell version compiles. This is `components/LiquidSurface.qml`'s half of it: the numbers.

use crate::paint::{Color, Rect};

/// How a shape joins the frame
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Melt {
    /// It floats
    No,
    #[default]
    Yes,
    /// It melts evenly, not less along the edges
    Full,
}

/// One body in the liquid. There are eight places: left, clock and right island, two drawers, three panels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Body {
    pub rect: Rect,
    /// Top left, top right, bottom right, bottom left
    pub radii: [f32; 4],
    /// Its jelly, `[xx, xy, yx, yy]`
    pub m: [f32; 4],
    pub melt: Melt,
}
impl Body {
    pub fn new(rect: Rect, radius: f32) -> Self {
        Self { rect, radii: [radius; 4], m: [1.0, 0.0, 0.0, 1.0], melt: Melt::Yes }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Liquid {
    pub size: (f32, f32),
    /// Thickness of the frame: left, top, right, bottom
    pub frame: [f32; 4],
    pub frame_radius: f32,
    pub color: Color,
    /// How far things reach for each other
    pub reach: f32,
    pub shadow: bool,
    pub bodies: [Option<Body>; 8],
    /// Which of the last three hang from an island
    pub attached: [bool; 3],
}

/// How far the frame's outer edge lies outside the screen
const MARGIN: f32 = 50.0;

fn smoothstep(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

impl Liquid {
    /// The shader's uniform block (std140): a matrix, the globals, then five vectors per body
    pub fn uniforms(&self) -> [f32; 200] {
        let mut u = [0.0; 200];
        let (w, h) = self.size;
        let k = self.reach.max(1.0);
        let [l, t, r, b] = self.frame;
        let inner = [(l + w - r) / 2.0, (t + h - b) / 2.0, ((w - l - r) / 2.0).max(1.0), ((h - t - b) / 2.0).max(1.0)];
        let mut put = |at: usize, v: &[f32]| u[at..at + v.len()].copy_from_slice(v);
        put(16, &[1.0, 0.0, w, h, k, self.frame_radius]);
        put(24, &[w / 2.0, h / 2.0, w / 2.0 + MARGIN, h / 2.0 + MARGIN]);
        put(28, &inner);
        put(32, &self.color.0);
        put(36, &self.attached.map(|a| if a { 1.0 } else { 0.0 }));
        for (i, body) in self.bodies.iter().enumerate() {
            if let Some(b) = body.filter(|b| !b.rect.is_empty()) {
                put(40 + i * 20, &b.uniforms(inner, k));
            }
        }
        u
    }
}

impl Body {
    fn uniforms(&self, inner: [f32; 4], k: f32) -> [f32; 20] {
        let [m00, m01, m10, m11] = self.m;
        let ((cx, cy), hw, hh) = (self.rect.centre(), self.rect.w / 2.0, self.rect.h / 2.0);
        let det = m00 * m11 - m01 * m10;
        let inv = if det.abs() > 1e-6 { 1.0 / det } else { 1.0 };
        let least = 0.5 * (m00 + m11) - (0.25 * (m00 - m11) * (m00 - m11) + m01 * m01).sqrt();

        // A corner that has gone into the frame is square: the frame's own corner takes over
        let into_frame = |x: f32, y: f32| {
            let (dx, dy) = ((x - inner[0]).abs() - inner[2], (y - inner[1]).abs() - inner[3]);
            dx.max(0.0).hypot(dy.max(0.0)) + dx.max(dy).min(0.0)
        };
        let most = self.rect.w.min(self.rect.h) / 2.0;
        let [tl, tr, br, bl] = self.radii;
        let corners = [(tr, hw, -hh), (br, hw, hh), (bl, -hw, hh), (tl, -hw, -hh)];
        let r = corners.map(|(r, x, y)| {
            let free = if self.melt == Melt::No { 1.0 } else { smoothstep(0.0, k, -into_frame(cx + x, cy + y)) };
            (r.min(most) * free).max(2.0)
        });
        let melt = match self.melt {
            Melt::No => 0.0,
            Melt::Yes => 1.0,
            Melt::Full => 2.0,
        };
        let seen = [m00.abs() * hw + m01.abs() * hh, m10.abs() * hw + m11.abs() * hh];
        let mut u = [0.0; 20];
        u[..4].copy_from_slice(&[cx, cy, hw, hh]);
        u[4..8].copy_from_slice(&[melt, 0.0, 0.0, least]);
        u[8..12].copy_from_slice(&[m11 * inv, -m10 * inv, -m01 * inv, m00 * inv]);
        u[12..14].copy_from_slice(&seen);
        u[16..].copy_from_slice(&r);
        u
    }
}
