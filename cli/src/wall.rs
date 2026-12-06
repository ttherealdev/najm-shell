use crate::color::analyze::{extract_frame, is_video, video_length};
use crate::paths::{cache, file_key};
use anyhow::Result;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

const IMAGES: [&str; 6] = ["png", "jpg", "jpeg", "webp", "bmp", "gif"];

pub fn list(dirs: &[PathBuf], size: u32) -> Result<()> {
    let mut found: Vec<PathBuf> = Vec::new();
    for dir in dirs {
        collect(dir, &mut found, 0);
    }
    found.sort_by_key(|p| p.file_name().map(|n| n.to_ascii_lowercase()));
    found.dedup();

    let out: Vec<Value> = found
        .iter()
        .map(|p| {
            let video = is_video(p);
            let thumb = thumbnail(p, video, size);
            json!({
                "path": p.to_string_lossy(),
                "name": pretty_name(p),
                "kind": if video { "video" } else { "image" },
                "hue": thumb.as_deref().and_then(hue),
                "thumb": thumb.map(|t| t.to_string_lossy().into_owned()),
            })
        })
        .collect();
    println!("{}", Value::Array(out));
    Ok(())
}

fn collect(dir: &Path, out: &mut Vec<PathBuf>, depth: u8) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for e in entries.flatten() {
        let p = e.path();
        if p.is_dir() {
            if depth < 2 {
                collect(&p, out, depth + 1);
            }
        } else if is_video(&p) || is_image(&p) {
            out.push(p);
        }
    }
}

fn is_image(p: &Path) -> bool {
    p.extension().and_then(|e| e.to_str()).is_some_and(|e| IMAGES.contains(&e.to_ascii_lowercase().as_str()))
}

fn pretty_name(p: &Path) -> String {
    let stem = p.file_stem().and_then(|s| s.to_str()).unwrap_or("");
    let cleaned: Vec<&str> = stem
        .split(['-', '_', '.', ' '])
        .filter(|w| !w.is_empty())
        .filter(|w| !matches!(w.to_ascii_lowercase().as_str(), "wallsflow" | "com" | "live" | "wallpaper" | "unsplash" | "ultrahd" | "4k"))
        .filter(|w| !(w.len() >= 6 && w.chars().all(|c| c.is_ascii_hexdigit() || c.is_ascii_digit())))
        .filter(|w| !w.contains('x') || !w.chars().any(|c| c.is_ascii_digit()))
        .collect();
    let mut name = cleaned.join(" ");
    if name.is_empty() {
        name = stem.to_string();
    }
    let mut chars = name.chars();
    match chars.next() {
        Some(f) => f.to_uppercase().collect::<String>() + chars.as_str(),
        None => name,
    }
}

fn thumbnail(p: &Path, video: bool, size: u32) -> Option<PathBuf> {
    let out = cache("thumbs").join(format!("{}-{}.jpg", file_key(p), size));
    if out.exists() {
        return Some(out);
    }
    std::fs::create_dir_all(out.parent()?).ok()?;
    if video {
        let at = video_length(p).unwrap_or(5.0) * 0.2;
        return extract_frame(p, at, size, &out).ok().map(|_| out);
    }
    let img = image::open(p).ok()?;
    img.thumbnail(size, size * 2).to_rgb8().save(&out).ok()?;
    Some(out)
}

fn hue(thumb: &Path) -> Option<f64> {
    let img = image::open(thumb).ok()?.thumbnail(48, 48).to_rgb8();
    let (mut x, mut y, mut wsum, mut n) = (0.0f64, 0.0f64, 0.0f64, 0.0f64);
    for px in img.pixels() {
        let [r, g, b] = px.0.map(|c| c as f64 / 255.0);
        let (mx, mn) = (r.max(g).max(b), r.min(g).min(b));
        let c = mx - mn;
        n += 1.0;
        if c < 0.08 || mx < 0.12 {
            continue;
        }
        let h = if mx == r {
            ((g - b) / c).rem_euclid(6.0)
        } else if mx == g {
            (b - r) / c + 2.0
        } else {
            (r - g) / c + 4.0
        } * 60.0;
        let w = c * c;
        x += w * h.to_radians().cos();
        y += w * h.to_radians().sin();
        wsum += w;
    }
    if n == 0.0 || wsum / n < 0.004 {
        return None;
    }
    Some((y.atan2(x).to_degrees().rem_euclid(360.0) * 10.0).round() / 10.0)
}
