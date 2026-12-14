// GIFs from the emoji picker: download once, turn into what the chat app wants, put the file on the clipboard.
//
//   gif      the .gif itself
//   mp4      a small video (lighter than a GIF; apps play it like one)
//   sticker  WhatsApp animated sticker: 512×512 WebP, transparent edges, under 500 KB
//   still    WhatsApp static sticker: 512×512 WebP, under 100 KB
//   tg       Telegram video sticker: 512 px VP9 WebM, 3 s at most, under 256 KB (for @Stickers)
//   save     keep the GIF in ~/Pictures/GIFs (nothing copied)
//
// Files go on the clipboard as a file (text/uri-list), the way a file manager copies them,
// so pasting sends the file itself and not a link.

use anyhow::{bail, Context, Result};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

fn home() -> PathBuf {
    PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| "/tmp".into()))
}
fn cache() -> PathBuf {
    std::env::var("XDG_CACHE_HOME").map(PathBuf::from).unwrap_or_else(|_| home().join(".cache")).join("najm/gifs")
}
fn pictures() -> PathBuf {
    home().join("Pictures")
}

fn safe(s: &str) -> String {
    let out: String = s
        .chars()
        .map(|c| if c.is_alphanumeric() || c == '-' || c == '_' { c } else { '-' })
        .collect::<String>()
        .split('-')
        .filter(|p| !p.is_empty())
        .collect::<Vec<_>>()
        .join("-");
    let out: String = out.chars().take(48).collect();
    if out.is_empty() { "gif".into() } else { out }
}

fn download(url: &str, to: &Path) -> Result<()> {
    if to.metadata().map(|m| m.len() > 0).unwrap_or(false) {
        return Ok(());
    }
    let part = to.with_extension("part");
    let ok = Command::new("curl")
        .args(["-fsSL", "--max-time", "40", "-A", "najm-shell", "-o"])
        .arg(&part)
        .arg(url)
        .status()
        .context("curl isn't installed")?
        .success();
    if !ok {
        let _ = fs::remove_file(&part);
        bail!("couldn't download the GIF");
    }
    fs::rename(&part, to)?;
    Ok(())
}

fn ffmpeg(args: &[&str]) -> Result<()> {
    let out = Command::new("ffmpeg")
        .args(["-hide_banner", "-loglevel", "error", "-y"])
        .args(args)
        .stdout(Stdio::null())
        .output()
        .context("ffmpeg isn't installed")?;
    if !out.status.success() {
        bail!("ffmpeg: {}", String::from_utf8_lossy(&out.stderr).lines().last().unwrap_or("failed"));
    }
    Ok(())
}

fn size(p: &Path) -> u64 {
    p.metadata().map(|m| m.len()).unwrap_or(u64::MAX)
}

// Fit inside 512×512 on a transparent square
const SQUARE: &str = "scale=512:512:force_original_aspect_ratio=decrease:flags=lanczos,pad=512:512:(ow-iw)/2:(oh-ih)/2:color=0x00000000";

fn sticker(src: &Path, out: &Path) -> Result<()> {
    // Try good quality first, then trade frames and quality until it fits WhatsApp's 500 KB
    for (fps, q, secs) in [(20, 70, 8), (15, 60, 8), (12, 50, 7), (10, 40, 6), (8, 30, 5)] {
        let vf = format!("fps={fps},{SQUARE},format=yuva420p");
        ffmpeg(&[
            "-i", &src.to_string_lossy(), "-t", &secs.to_string(), "-vf", &vf, "-c:v", "libwebp_anim", "-lossless", "0", "-q:v",
            &q.to_string(), "-compression_level", "4", "-loop", "0", "-an", &out.to_string_lossy(),
        ])?;
        if size(out) <= 500 * 1024 {
            return Ok(());
        }
    }
    Ok(())
}

fn still(src: &Path, out: &Path) -> Result<()> {
    for q in [85, 70, 55, 40] {
        let vf = format!("{SQUARE},format=yuva420p");
        ffmpeg(&[
            "-i", &src.to_string_lossy(), "-frames:v", "1", "-vf", &vf, "-c:v", "libwebp", "-q:v", &q.to_string(),
            &out.to_string_lossy(),
        ])?;
        if size(out) <= 100 * 1024 {
            return Ok(());
        }
    }
    Ok(())
}

fn telegram(src: &Path, out: &Path) -> Result<()> {
    // One side exactly 512, the other at most 512; VP9 with alpha; ≤ 3 s; ≤ 256 KB
    let vf = "fps=30,scale='if(gt(iw,ih),512,-2)':'if(gt(iw,ih),-2,512)':flags=lanczos,format=yuva420p";
    for br in ["600k", "400k", "250k", "150k"] {
        ffmpeg(&[
            "-i", &src.to_string_lossy(), "-t", "2.9", "-vf", vf, "-c:v", "libvpx-vp9", "-b:v", br, "-deadline", "good", "-an",
            &out.to_string_lossy(),
        ])?;
        if size(out) <= 256 * 1024 {
            return Ok(());
        }
    }
    Ok(())
}

fn mp4(src: &Path, out: &Path) -> Result<()> {
    ffmpeg(&[
        "-i", &src.to_string_lossy(), "-movflags", "+faststart", "-pix_fmt", "yuv420p", "-vf", "scale=trunc(iw/2)*2:trunc(ih/2)*2",
        "-c:v", "libx264", "-crf", "23", "-an", &out.to_string_lossy(),
    ])
}

fn copy_file(p: &Path) -> Result<()> {
    let uri = format!("file://{}\n", p.canonicalize().unwrap_or(p.to_path_buf()).display());
    let mut child = Command::new("wl-copy").args(["-t", "text/uri-list"]).stdin(Stdio::piped()).spawn().context("wl-copy isn't installed")?;
    child.stdin.take().context("wl-copy")?.write_all(uri.as_bytes())?;
    child.wait()?;
    Ok(())
}

pub fn run(how: &str, url: &str, id: Option<String>, mp4_url: Option<String>, title: Option<String>) -> Result<()> {
    let dir = cache();
    fs::create_dir_all(&dir)?;
    let id = safe(id.as_deref().unwrap_or(url.rsplit('/').nth(1).unwrap_or("gif")));
    let gif = dir.join(format!("{id}.gif"));
    download(url, &gif)?;

    let out = match how {
        "gif" => gif.clone(),
        "mp4" => {
            let out = dir.join(format!("{id}.mp4"));
            if size(&out) == u64::MAX || size(&out) == 0 {
                match mp4_url {
                    Some(u) if !u.is_empty() => download(&u, &out).or_else(|_| mp4(&gif, &out))?,
                    _ => mp4(&gif, &out)?,
                }
            }
            out
        }
        "sticker" | "still" | "tg" => {
            let sub = pictures().join("Stickers");
            fs::create_dir_all(&sub)?;
            let name = safe(title.as_deref().unwrap_or(&id));
            let out = match how {
                "sticker" => sub.join(format!("{name}.webp")),
                "still" => sub.join(format!("{name}-still.webp")),
                _ => sub.join(format!("{name}.webm")),
            };
            match how {
                "sticker" => sticker(&gif, &out)?,
                "still" => still(&gif, &out)?,
                _ => telegram(&gif, &out)?,
            }
            out
        }
        "save" => {
            let sub = pictures().join("GIFs");
            fs::create_dir_all(&sub)?;
            let out = sub.join(format!("{}.gif", safe(title.as_deref().unwrap_or(&id))));
            fs::copy(&gif, &out)?;
            println!("{}", out.display());
            return Ok(());
        }
        other => bail!("unknown: {other} (gif, mp4, sticker, still, tg, save)"),
    };
    copy_file(&out)?;
    println!("{}", out.display());
    Ok(())
}
