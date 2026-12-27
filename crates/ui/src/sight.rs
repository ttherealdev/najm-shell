use image::imageops::{FilterType, fast_blur, resize};
use image::{Rgb, Rgb32FImage};
use std::path::Path;

pub const TONES: usize = 5;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tone {
    pub from: f32,
    pub color: [f32; 3],
}

#[derive(Clone, Debug, PartialEq)]
pub struct Sight {
    pub light: (f32, f32),
    pub glow: [f32; 3],
    pub focus: (f32, f32),
    pub tones: [Tone; TONES],
    aspect: f32,
}
impl Default for Sight {
    fn default() -> Self {
        let tones = std::array::from_fn(|i| {
            let from = i as f32 / TONES as f32;
            Tone { from, color: [from + 0.1; 3] }
        });
        Self { light: (0.5, 0.35), glow: [1.0, 0.9, 0.75], focus: (0.5, 0.5), tones, aspect: 16.0 / 9.0 }
    }
}

const W: u32 = 64;

fn grey(c: [f32; 3]) -> f32 {
    c[0] * 0.2126 + c[1] * 0.7152 + c[2] * 0.0722
}

impl Sight {
    pub fn of(file: &Path) -> Option<Self> {
        let whole = image::ImageReader::open(file).ok()?.with_guessed_format().ok()?.decode().ok()?;
        let aspect = whole.width() as f32 / whole.height().max(1) as f32;
        let h = ((W as f32 / aspect).round() as u32).clamp(8, 160);
        Some(Self::read(&resize(&whole.thumbnail(W * 4, h * 4).to_rgb32f(), W, h, FilterType::Triangle), aspect))
    }

    fn read(small: &Rgb32FImage, aspect: f32) -> Self {
        let (w, h) = small.dimensions();
        let soft = fast_blur(small, 1.6);
        let around = fast_blur(small, 9.0);
        let at = |i: usize| ((i as u32 % w) as f32 + 0.5, (i as u32 / w) as f32 + 0.5);
        let best = |score: &dyn Fn(usize, [f32; 3]) -> f32| {
            let all = soft.pixels().enumerate().map(|(i, p)| (i, score(i, p.0)));
            let i = all.max_by(|a, b| a.1.total_cmp(&b.1)).map_or(0, |b| b.0);
            let (x, y) = at(i);
            (i, (x / w as f32, y / h as f32))
        };
        // NOTE: How far from the middle, 0 to 1: what a picture is about is seldom at its edge.
        let out = |i: usize| {
            let (x, y) = at(i);
            ((x / w as f32 - 0.5).powi(2) + (y / h as f32 - 0.5).powi(2)).sqrt() * std::f32::consts::SQRT_2
        };
        let (i, light) = best(&|i, c| grey(c) - 0.12 * out(i));
        let Rgb(glow) = *soft.get_pixel(i as u32 % w, i as u32 / w);
        let (_, focus) = best(&|i, c| {
            let b = around.get_pixel(i as u32 % w, i as u32 / w).0;
            let far = c.iter().zip(b).map(|(a, b)| (a - b).powi(2)).sum::<f32>().sqrt();
            far * (1.0 - 0.75 * out(i)) - 0.02 * out(i)
        });
        Self { light, glow, focus, tones: tones(&soft), aspect }
    }

    pub fn on_screen(&self, at: (f32, f32), screen: f32, cover: bool) -> [f32; 2] {
        let wider = self.aspect / screen;
        let (kx, ky) = if (wider > 1.0) == cover { (wider, 1.0) } else { (1.0, 1.0 / wider) };
        [((at.0 - 0.5) * kx + 0.5).clamp(0.08, 0.92), ((at.1 - 0.5) * ky + 0.5).clamp(0.08, 0.92)]
    }
}

fn tones(soft: &Rgb32FImage) -> [Tone; TONES] {
    let mut all: Vec<[f32; 3]> = soft.pixels().map(|p| p.0).collect();
    all.sort_by(|a, b| grey(*a).total_cmp(&grey(*b)));
    let part = all.len() / TONES;
    // NOTE: A picture of the night has five kinds of black: the paper is lit enough to tell them apart.
    let top = all[4 * part..].iter().map(|c| grey(*c)).sum::<f32>() / part.max(1) as f32;
    let lamp = (0.6 / top.max(0.01)).clamp(1.0, 3.5);
    std::array::from_fn(|i| {
        let mine = &all[i * part..(i + 1) * part];
        let color: [f32; 3] = std::array::from_fn(|c| mine.iter().map(|p| p[c]).sum::<f32>() / part.max(1) as f32);
        let color = std::array::from_fn(|c: usize| (color[c] * lamp).min(1.0));
        Tone { from: if i == 0 { -1.0 } else { grey(mine[0]) }, color }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_the_moon_and_the_red_door() {
        let night = Rgb32FImage::from_fn(64, 36, |x, y| {
            let moon = (x as f32 - 48.0).hypot(y as f32 - 9.0) < 3.5;
            let door = (18..23).contains(&x) && (18..25).contains(&y);
            Rgb(if moon { [0.95, 0.95, 0.9] } else if door { [0.9, 0.05, 0.1] } else { [0.05, 0.07, 0.2] })
        });
        let s = Sight::read(&night, 64.0 / 36.0);
        assert!((s.light.0 - 0.75).abs() < 0.05 && (s.light.1 - 0.26).abs() < 0.06, "{:?}", s.light);
        let day = Rgb32FImage::from_fn(64, 36, |x, y| Rgb(if (18..23).contains(&x) && (18..25).contains(&y) { [0.9, 0.05, 0.1] } else { [0.6, 0.7, 0.8] }));
        let s = Sight::read(&day, 64.0 / 36.0);
        assert!((s.focus.0 - 0.32).abs() < 0.05 && (s.focus.1 - 0.6).abs() < 0.08, "{:?}", s.focus);
    }

    #[test]
    fn tones_go_from_dark_to_light() {
        let s = Sight::read(&Rgb32FImage::from_fn(64, 36, |x, _| Rgb([x as f32 / 63.0; 3])), 16.0 / 9.0);
        assert!(s.tones.windows(2).all(|t| t[0].from < t[1].from && t[0].color[0] < t[1].color[0]));
    }

    #[test]
    fn follows_the_crop() {
        let s = Sight { aspect: 2.0, ..Sight::default() };
        assert_eq!(s.on_screen((0.75, 0.6), 1.0, true), [0.92, 0.6]);
        assert_eq!(s.on_screen((0.6, 0.75), 1.0, false), [0.6, 0.625]);
        assert_eq!(s.on_screen((0.0, 0.5), 1.0, true), [0.08, 0.5]);
    }
}
