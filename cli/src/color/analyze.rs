use crate::paths::{cache, file_key};
use anyhow::{Context, Result, bail};
use material_colors::color::Rgb;
use material_colors::hct::Hct;
use material_colors::quantize::{Quantizer, QuantizerCelebi};
use material_colors::score::Score;
use std::path::{Path, PathBuf};
use std::process::Command;

const SIZE: u32 = 192;

const GREY_CHROMA: f64 = 6.0;

const ACCENT_CHROMA: f64 = 36.0;
const ACCENT_SHARE: f64 = 0.0008;

pub struct Candidate {
    pub color: Rgb,

    pub share: f64,
}

pub struct Analysis {
    pub candidates: Vec<Candidate>,

    pub lightness: f64,
    pub lightness_top: f64,

    pub light_share: f64,
    pub dark_share: f64,
    pub grey: bool,

    pub mostly_grey: bool,

    pub dominant: Rgb,
}

impl Analysis {
    pub fn prefers_dark(&self) -> bool {
        let lead = self.light_share - self.dark_share;
        if lead.abs() >= 0.15 {
            return lead < 0.0;
        }
        if (self.lightness - 50.0).abs() >= 4.0 {
            return self.lightness < 50.0;
        }
        self.lightness_top < 50.0
    }
}

pub fn analyze(path: &Path, candidates: usize) -> Result<Analysis> {
    let mut pixels: Vec<Rgb> = Vec::new();
    let mut top: Vec<Rgb> = Vec::new();
    for still in stills_of(path)? {
        let img = image::open(&still).with_context(|| format!("reading {}", still.display()))?.thumbnail(SIZE, SIZE).to_rgb8();
        let (w, h) = img.dimensions();
        let top_rows = (h as f64 * 0.08).ceil().max(1.0) as usize;
        let these: Vec<Rgb> = img.pixels().map(|p| Rgb::new(p[0], p[1], p[2])).collect();
        top.extend(these.iter().take(top_rows * w as usize).copied());
        pixels.extend(these);
    }
    if pixels.is_empty() {
        bail!("{} has no pixels", path.display());
    }
    let lightness = mean_lstar(pixels.iter());
    let lightness_top = mean_lstar(top.iter());
    let ls: Vec<f64> = pixels.iter().map(lstar).collect();
    let light_share = ls.iter().filter(|l| **l > 60.0).count() as f64 / ls.len() as f64;
    let dark_share = ls.iter().filter(|l| **l < 40.0).count() as f64 / ls.len() as f64;

    let quantized = QuantizerCelebi::quantize(&pixels, 128);
    let total: u32 = quantized.color_to_count.values().sum();
    let colourful: u32 = quantized.color_to_count.iter().filter(|(c, _)| Hct::new(**c).get_chroma() >= GREY_CHROMA).map(|(_, n)| *n).sum();
    let mostly_grey = total == 0 || (colourful as f64) / (total as f64) < 0.02;

    let mut accents: Vec<Rgb> = Vec::new();
    if mostly_grey {
        let vivid: Vec<Rgb> = pixels.iter().copied().filter(|p| Hct::new(*p).get_chroma() >= ACCENT_CHROMA).collect();
        if vivid.len() as f64 / pixels.len() as f64 >= ACCENT_SHARE {
            let q = QuantizerCelebi::quantize(&vivid, 8);
            let mut ranked: Vec<(Rgb, u32)> = q.color_to_count.into_iter().collect();
            ranked.sort_by(|a, b| b.1.cmp(&a.1));
            for (c, _) in ranked {
                let h = Hct::new(c).get_hue();
                if accents.iter().all(|o| hue_distance(Hct::new(*o).get_hue(), h) >= 15.0) {
                    accents.push(c);
                }
                if accents.len() >= candidates {
                    break;
                }
            }
        }
    }
    let mut grey = mostly_grey && accents.is_empty();

    let mut picked: Vec<Rgb> = if grey {
        Vec::new()
    } else if mostly_grey {
        accents.clone()
    } else {
        Score::score(&quantized.color_to_count, Some(candidates), None, Some(true))
    };

    picked.retain(|c| {
        let h = Hct::new(*c);
        h.get_chroma() >= GREY_CHROMA && h.get_tone() > 8.0 && h.get_tone() < 96.0
    });

    if picked.is_empty() || grey {
        let tinted = quantized
            .color_to_count
            .iter()
            .filter(|(c, _)| {
                let h = Hct::new(**c);
                h.get_chroma() >= GREY_CHROMA && h.get_tone() > 8.0 && h.get_tone() < 96.0
            })
            .max_by_key(|(_, n)| **n)
            .map(|(c, _)| *c);
        match tinted {
            Some(c) if !grey => picked = vec![c],
            _ => {
                grey = true;
                let most = quantized.color_to_count.iter().max_by_key(|(_, n)| **n).map(|(c, _)| *c).unwrap_or(Rgb::new(128, 128, 128));
                picked = vec![most];
            }
        }
    }

    let hues: Vec<f64> = picked.iter().map(|c| Hct::new(*c).get_hue()).collect();
    let mut counts = vec![0u32; picked.len()];
    for (k, n) in &quantized.color_to_count {
        let hk = Hct::new(*k);
        if hk.get_chroma() < GREY_CHROMA {
            continue;
        }
        let nearest = hues.iter().enumerate().map(|(i, h)| (i, hue_distance(*h, hk.get_hue()))).min_by(|a, b| a.1.total_cmp(&b.1));
        if let Some((i, d)) = nearest {
            if d < 40.0 {
                counts[i] += n;
            }
        }
    }
    let candidates = picked
        .into_iter()
        .zip(counts)
        .map(|(color, n)| {
            let share = if mostly_grey && !grey {
                let h = Hct::new(color).get_hue();
                pixels
                    .iter()
                    .filter(|p| {
                        let hp = Hct::new(**p);
                        hp.get_chroma() >= ACCENT_CHROMA && hue_distance(hp.get_hue(), h) < 30.0
                    })
                    .count() as f64
                    / pixels.len() as f64
            } else if total == 0 {
                0.0
            } else {
                n as f64 / total as f64
            };
            Candidate { color, share }
        })
        .collect();
    let dominant = quantized.color_to_count.iter().max_by_key(|(_, n)| **n).map(|(c, _)| *c).unwrap_or(Rgb::new(128, 128, 128));
    Ok(Analysis { candidates, lightness, lightness_top, light_share, dark_share, grey, mostly_grey, dominant })
}

fn stills_of(path: &Path) -> Result<Vec<PathBuf>> {
    if !is_video(path) {
        return Ok(vec![path.to_path_buf()]);
    }
    let key = file_key(path);
    let length = video_length(path).unwrap_or(10.0);
    let mut out = Vec::new();
    for (i, at) in [0.2, 0.5, 0.8].into_iter().enumerate() {
        let frame = cache("frames").join(format!("{key}-{i}.png"));
        if !frame.exists() {
            extract_frame(path, length * at, 320, &frame)?;
        }
        out.push(frame);
    }
    Ok(out)
}

pub fn video_length(path: &Path) -> Option<f64> {
    let out = Command::new("ffprobe")
        .args(["-v", "error", "-show_entries", "format=duration", "-of", "default=nw=1:nk=1"])
        .arg(path)
        .output()
        .ok()?;
    String::from_utf8_lossy(&out.stdout).trim().parse().ok()
}

pub fn extract_frame(path: &Path, at: f64, width: u32, out: &Path) -> Result<()> {
    if let Some(dir) = out.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let ok = Command::new("ffmpeg")
        .args(["-loglevel", "error", "-y", "-ss", &format!("{at:.2}"), "-i"])
        .arg(path)
        .args(["-frames:v", "1", "-vf", &format!("scale={width}:-2"), "-q:v", "4"])
        .arg(out)
        .status()
        .context("running ffmpeg (needed for video wallpapers)")?
        .success();
    if !ok || !out.exists() {
        bail!("ffmpeg could not read a frame of {}", path.display());
    }
    Ok(())
}

pub fn is_video(path: &Path) -> bool {
    matches!(
        path.extension().and_then(|e| e.to_str()).map(str::to_ascii_lowercase).as_deref(),
        Some("mp4" | "webm" | "mkv" | "mov" | "avi" | "m4v")
    )
}

fn hue_distance(a: f64, b: f64) -> f64 {
    let d = (a - b).abs() % 360.0;
    d.min(360.0 - d)
}

fn mean_lstar<'a>(pixels: impl Iterator<Item = &'a Rgb>) -> f64 {
    let lin = |c: u8| {
        let c = c as f64 / 255.0;
        if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
    };
    let (mut sum, mut n) = (0.0, 0usize);
    for p in pixels {
        let y = 0.2126 * lin(p.red) + 0.7152 * lin(p.green) + 0.0722 * lin(p.blue);
        sum += if y > 216.0 / 24389.0 { 116.0 * y.cbrt() - 16.0 } else { y * 24389.0 / 27.0 };
        n += 1;
    }
    if n == 0 { 50.0 } else { sum / n as f64 }
}

fn lstar(p: &Rgb) -> f64 {
    mean_lstar(std::iter::once(p))
}
